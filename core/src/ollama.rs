//! Praat met de lokale Ollama-server (http://127.0.0.1:11434).
use crate::error::*;
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub const DEFAULT_BASE: &str = "http://127.0.0.1:11434";

/// Client zonder proxy: verkeer naar localhost mag nooit via een schoolproxy lopen.
pub fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .no_proxy()
        .connect_timeout(Duration::from_secs(3))
        .build()?)
}

#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub running: bool,
    pub version: Option<String>,
    pub models: Vec<String>,
}

pub async fn status(c: &reqwest::Client, base: &str) -> Status {
    let version = async {
        let v: Value = c.get(format!("{base}/api/version")).send().await.ok()?.json().await.ok()?;
        v.get("version")?.as_str().map(String::from)
    }
    .await;
    if version.is_none() {
        return Status { running: false, version: None, models: vec![] };
    }
    let models = async {
        let v: Value = c.get(format!("{base}/api/tags")).send().await.ok()?.json().await.ok()?;
        Some(
            v.get("models")?
                .as_array()?
                .iter()
                .filter_map(|m| m.get("name")?.as_str().map(String::from))
                .collect::<Vec<_>>(),
        )
    }
    .await
    .unwrap_or_default();
    Status { running: true, version, models }
}

/// Staat `tag` (bv. "qwen3:8b") al in de lijst? Ollama voegt soms ":latest" toe.
pub fn has_model(models: &[String], tag: &str) -> bool {
    models.iter().any(|m| m == tag || m == &format!("{tag}:latest"))
}

async fn for_each_ndjson<F: FnMut(Value) -> Result<()>>(resp: reqwest::Response, mut f: F) -> Result<()> {
    let mut stream = resp.bytes_stream();
    let mut buf: Vec<u8> = Vec::new();
    while let Some(chunk) = stream.next().await {
        buf.extend_from_slice(&chunk?);
        while let Some(pos) = buf.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = buf.drain(..=pos).collect();
            let line = &line[..line.len() - 1];
            if line.iter().all(|b| b.is_ascii_whitespace()) {
                continue;
            }
            f(serde_json::from_slice(line)?)?;
        }
    }
    if !buf.iter().all(|b| b.is_ascii_whitespace()) {
        f(serde_json::from_slice(&buf)?)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct PullProgress {
    pub status: String,
    pub completed: u64,
    pub total: u64,
}

pub async fn pull<F: FnMut(PullProgress)>(
    c: &reqwest::Client,
    base: &str,
    tag: &str,
    mut on_progress: F,
) -> Result<()> {
    let resp = c
        .post(format!("{base}/api/pull"))
        .json(&json!({ "model": tag, "stream": true }))
        .send()
        .await
        .map_err(|_| Error::OllamaDown)?
        .error_for_status()?;
    for_each_ndjson(resp, |v| {
        if let Some(e) = v.get("error").and_then(|e| e.as_str()) {
            return Err(Error::Msg(format!("Ollama: {e}")));
        }
        on_progress(PullProgress {
            status: v.get("status").and_then(|s| s.as_str()).unwrap_or("").into(),
            completed: v.get("completed").and_then(|n| n.as_u64()).unwrap_or(0),
            total: v.get("total").and_then(|n| n.as_u64()).unwrap_or(0),
        });
        Ok(())
    })
    .await
}

/// Eenvoudige abstractie zodat de notitie-logica getest kan worden zonder Ollama.
pub trait Llm {
    fn chat(
        &self,
        system: &str,
        user: &str,
        json_schema: Option<Value>,
    ) -> impl std::future::Future<Output = Result<String>> + Send;
}

pub struct OllamaLlm {
    pub client: reqwest::Client,
    pub base: String,
    pub model: String,
    pub num_ctx: u32,
}

impl OllamaLlm {
    pub fn new(model: &str, num_ctx: u32) -> Result<Self> {
        Ok(Self { client: client()?, base: DEFAULT_BASE.into(), model: model.into(), num_ctx })
    }
}

#[derive(Deserialize)]
struct ChatLine {
    message: Option<ChatMsg>,
    error: Option<String>,
}
#[derive(Deserialize)]
struct ChatMsg {
    content: Option<String>,
}

/// Verwijdert <think>…</think> blokken die sommige modellen toch meesturen.
pub fn strip_think(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(start) = rest.find("<think>") {
        out.push_str(&rest[..start]);
        match rest[start..].find("</think>") {
            Some(end) => rest = &rest[start + end + "</think>".len()..],
            None => {
                rest = "";
                break;
            }
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

impl Llm for OllamaLlm {
    async fn chat(&self, system: &str, user: &str, json_schema: Option<Value>) -> Result<String> {
        let mut body = json!({
            "model": self.model,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user },
            ],
            "stream": true,
            "think": false,
            "keep_alive": "10m",
            "options": { "num_ctx": self.num_ctx, "temperature": 0.3 },
        });
        if let Some(schema) = json_schema {
            body["format"] = schema;
        }
        let resp = self
            .client
            .post(format!("{}/api/chat", self.base))
            .json(&body)
            .send()
            .await
            .map_err(|_| Error::OllamaDown)?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(Error::Msg(format!("Ollama gaf fout {status}: {text}")));
        }
        let mut out = String::new();
        for_each_ndjson(resp, |v| {
            let line: ChatLine = serde_json::from_value(v)?;
            if let Some(e) = line.error {
                return Err(Error::Msg(format!("Ollama: {e}")));
            }
            if let Some(c) = line.message.and_then(|m| m.content) {
                out.push_str(&c);
            }
            Ok(())
        })
        .await?;
        Ok(strip_think(&out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn think_is_stripped() {
        assert_eq!(strip_think("<think>hmm</think>Hallo"), "Hallo");
        assert_eq!(strip_think("Hallo"), "Hallo");
        assert_eq!(strip_think("a<think>x</think>b<think>y</think>c"), "abc");
        assert_eq!(strip_think("a<think>onafgemaakt"), "a");
    }
    #[test]
    fn model_lookup() {
        let m = vec!["qwen3:8b".to_string(), "foo:latest".to_string()];
        assert!(has_model(&m, "qwen3:8b"));
        assert!(has_model(&m, "foo"));
        assert!(!has_model(&m, "qwen3:4b"));
    }
}
