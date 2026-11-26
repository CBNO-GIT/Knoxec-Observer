//! Hardware uitlezen en een passend model voorstellen.
use crate::manifest::Manifest;
use serde::Serialize;
use std::path::Path;
use sysinfo::{Disks, System};

#[derive(Debug, Clone, Serialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    pub total_ram_gb: f64,
    pub free_disk_gb: f64,
    pub cpu_cores: usize,
    pub cpu_brand: String,
    pub apple_silicon: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Recommendation {
    pub whisper_id: String,
    pub llm_id: String,
}

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

/// Windows geeft bij canonicalize een pad als `\\?\C:\...`; de schijven heten gewoon `C:\`.
/// Zonder deze stap vindt de vergelijking nooit een schijf en lijkt er 0 GB vrij.
fn strip_verbatim(p: std::path::PathBuf) -> std::path::PathBuf {
    let s = p.to_string_lossy().into_owned();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => std::path::PathBuf::from(rest),
        _ => p,
    }
}

pub fn free_space(path: &Path) -> Option<u64> {
    // Zoek de bestaande bovenliggende map, want de doelmap bestaat misschien nog niet.
    let mut p = path.to_path_buf();
    while !p.exists() {
        if !p.pop() {
            break;
        }
    }
    let p = strip_verbatim(p.canonicalize().ok()?);
    let disks = Disks::new_with_refreshed_list().ok()?;
    disks
        .iter()
        .filter(|d| p.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space())
}

pub fn system_info(data_dir: &Path) -> SystemInfo {
    let sys = System::new().ok().map(|mut s| {
        s.refresh_memory();
        s.refresh_cpu_all();
        s
    });
    let (total_memory, cpu_cores, cpu_brand) = match &sys {
        Some(s) => (
            s.total_memory(),
            s.cpus().len(),
            s.cpus().first().map(|c| c.brand().to_string()).unwrap_or_default(),
        ),
        None => (0, 0, String::new()),
    };
    SystemInfo {
        os: format!(
            "{} {}",
            System::name().unwrap_or_default(),
            System::os_version().unwrap_or_default()
        ),
        arch: std::env::consts::ARCH.to_string(),
        total_ram_gb: total_memory as f64 / GB,
        free_disk_gb: free_space(data_dir).unwrap_or(0) as f64 / GB,
        cpu_cores,
        cpu_brand,
        apple_silicon: cfg!(all(target_os = "macos", target_arch = "aarch64")),
    }
}

/// Kiest op basis van RAM. Zonder GPU-detectie blijft de Whisper-keuze bewust voorzichtig:
/// het grootste model alleen op Apple Silicon (Metal) met genoeg geheugen.
pub fn recommend(info: &SystemInfo, m: &Manifest) -> Recommendation {
    let ram = info.total_ram_gb.round() as u64;
    // Marge: het OS en Whisper hebben zelf ook geheugen nodig.
    let whisper_id = if info.apple_silicon && ram >= 16 {
        "large-turbo"
    } else if ram >= 8 {
        "small"
    } else {
        "base"
    };
    let llm_id = m
        .llm_models
        .iter()
        .filter(|l| l.min_ram_gb <= ram)
        .last()
        .map(|l| l.id.clone())
        .unwrap_or_else(|| m.llm_models[0].id.clone());
    Recommendation { whisper_id: whisper_id.into(), llm_id }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn verbatim_prefix_is_removed() {
        assert_eq!(strip_verbatim(PathBuf::from(r"\\?\C:\Users\a")), PathBuf::from(r"C:\Users\a"));
        assert_eq!(strip_verbatim(PathBuf::from(r"\\?\UNC\server\share")), PathBuf::from(r"\\?\UNC\server\share"));
        assert_eq!(strip_verbatim(PathBuf::from("/home/a")), PathBuf::from("/home/a"));
    }

    #[test]
    fn free_space_found_for_existing_and_missing_dirs() {
        let tmp = std::env::temp_dir();
        assert!(free_space(&tmp).unwrap_or(0) > 0);
        assert!(free_space(&tmp.join("bestaat/niet/nog")).unwrap_or(0) > 0);
    }
}
