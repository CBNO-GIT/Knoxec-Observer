//! Het manifest beschrijft alles wat de wizard mag downloaden.
//! Nieuw model? Pas `manifest.json` aan, niet de code.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub allowed_hosts: Vec<String>,
    pub whisper_models: Vec<WhisperModel>,
    pub llm_models: Vec<LlmModel>,
    pub ollama_installers: OllamaInstallers,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhisperModel {
    pub id: String,
    pub label: String,
    pub description: String,
    pub file: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
    pub min_ram_gb: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmModel {
    pub id: String,
    pub label: String,
    pub ollama_tag: String,
    pub approx_gb: f64,
    pub min_ram_gb: u64,
    pub num_ctx: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Installer {
    pub url: String,
    pub file: String,
    pub approx_gb: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaInstallers {
    pub windows: Installer,
    pub macos: Installer,
}

pub fn load() -> Manifest {
    serde_json::from_str(include_str!("../manifest.json")).expect("manifest.json is ongeldig")
}

impl Manifest {
    pub fn whisper(&self, id: &str) -> Option<&WhisperModel> {
        self.whisper_models.iter().find(|m| m.id == id)
    }
    pub fn llm(&self, id: &str) -> Option<&LlmModel> {
        self.llm_models.iter().find(|m| m.id == id)
    }
}
