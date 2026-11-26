//! Hervatbaar downloaden met controlesom en schijfruimte-check.
use crate::{error::*, hardware};
use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Serialize)]
pub struct Progress {
    pub downloaded: u64,
    pub total: u64,
}

pub fn http_client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(concat!("observer/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(15))
        // Geen totale timeout: grote bestanden op trage netwerken mogen lang duren.
        .read_timeout(Duration::from_secs(60))
        .build()?)
}

fn host_allowed(url: &reqwest::Url, allowed: &[String]) -> bool {
    // Gewone http is alleen toegestaan naar de eigen computer (voor tests), nooit naar internet.
    let loopback_http = url.scheme() == "http" && matches!(url.host_str(), Some("127.0.0.1") | Some("localhost"));
    (url.scheme() == "https" || loopback_http)
        && url
            .host_str()
            .map(|h| allowed.iter().any(|a| h == a || h.ends_with(&format!(".{a}"))))
            .unwrap_or(false)
}

pub async fn sha256_file(path: &Path) -> Result<String> {
    let mut f = tokio::fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn part_path(dest: &Path) -> PathBuf {
    let mut s = dest.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

/// Is het bestand er al en klopt het? (Voor de wizard-checklist.)
pub async fn is_complete(dest: &Path, sha256: Option<&str>) -> bool {
    if !dest.exists() {
        return false;
    }
    match sha256 {
        Some(expected) => sha256_file(dest).await.map(|h| h.eq_ignore_ascii_case(expected)).unwrap_or(false),
        None => true,
    }
}

/// Downloadt `url` naar `dest`. Hervat een eerdere `.part` als de server dat ondersteunt.
/// `on_progress` wordt hooguit ~10x per seconde aangeroepen.
pub async fn download_file<F: FnMut(Progress)>(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    sha256: Option<&str>,
    allowed_hosts: &[String],
    mut on_progress: F,
) -> Result<()> {
    let parsed = reqwest::Url::parse(url).map_err(|e| Error::Msg(e.to_string()))?;
    if !host_allowed(&parsed, allowed_hosts) {
        return Err(Error::HostNotAllowed(parsed.host_str().unwrap_or("?").into()));
    }
    if is_complete(dest, sha256).await {
        return Ok(());
    }
    if let Some(dir) = dest.parent() {
        tokio::fs::create_dir_all(dir).await?;
    }
    let part = part_path(dest);
    let mut existing = tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);

    let mut req = client.get(parsed);
    if existing > 0 {
        req = req.header(reqwest::header::RANGE, format!("bytes={existing}-"));
    }
    let resp = req.send().await?;
    let status = resp.status();

    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
        // De .part is al compleet (of corrupt): laat de controlesom beslissen.
        return finish(&part, dest, sha256).await;
    }
    let resp = resp.error_for_status()?;

    let resuming = status == reqwest::StatusCode::PARTIAL_CONTENT;
    if !resuming {
        existing = 0; // server negeert Range: opnieuw beginnen
    }
    let total = resp.content_length().map(|l| l + existing).unwrap_or(0);

    if total > 0 {
        let needed = total.saturating_sub(existing);
        if let Some(free) = hardware::free_space(dest) {
            // 5% marge voor tijdelijke bestanden
            if (needed as f64 * 1.05) as u64 > free {
                const GB: f64 = 1024.0 * 1024.0 * 1024.0;
                return Err(Error::DiskSpace { needed_gb: needed as f64 / GB, free_gb: free as f64 / GB });
            }
        }
    }

    let mut file = tokio::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(resuming)
        .truncate(!resuming)
        .open(&part)
        .await?;

    let mut downloaded = existing;
    let mut last = Instant::now();
    let mut stream = resp.bytes_stream();
    on_progress(Progress { downloaded, total });
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        file.write_all(&chunk).await?;
        downloaded += chunk.len() as u64;
        if last.elapsed() >= Duration::from_millis(100) {
            on_progress(Progress { downloaded, total });
            last = Instant::now();
        }
    }
    file.flush().await?;
    drop(file);
    on_progress(Progress { downloaded, total: total.max(downloaded) });
    finish(&part, dest, sha256).await
}

async fn finish(part: &Path, dest: &Path, sha256: Option<&str>) -> Result<()> {
    if let Some(expected) = sha256 {
        let actual = sha256_file(part).await?;
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(part).await;
            return Err(Error::Checksum {
                file: dest.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            });
        }
    }
    tokio::fs::rename(part, dest).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_check() {
        let allowed = vec!["huggingface.co".to_string(), "ollama.com".to_string()];
        let ok = |u: &str| host_allowed(&reqwest::Url::parse(u).unwrap(), &allowed);
        assert!(ok("https://huggingface.co/x"));
        assert!(ok("https://cdn.huggingface.co/x"));
        assert!(ok("https://ollama.com/download/a"));
        assert!(!ok("http://huggingface.co/x")); // geen http
        assert!(!ok("https://evilhuggingface.co/x")); // geen losse suffix-match
        assert!(!ok("https://example.com/x"));
    }

    #[tokio::test]
    async fn sha_and_complete() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.bin");
        tokio::fs::write(&p, b"hallo").await.unwrap();
        // sha256("hallo")
        let h = sha256_file(&p).await.unwrap();
        assert_eq!(h.len(), 64);
        assert!(is_complete(&p, Some(&h)).await);
        assert!(!is_complete(&p, Some(&"0".repeat(64))).await);
        assert!(!is_complete(&dir.path().join("nope"), None).await);
    }
}
