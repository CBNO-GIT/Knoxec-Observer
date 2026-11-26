use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Bestandsfout: {0}")]
    Io(#[from] std::io::Error),
    #[error("Netwerkfout: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Dataformaat-fout: {0}")]
    Json(#[from] serde_json::Error),
    #[error("De controlesom van {file} klopt niet. Het bestand is verwijderd, probeer opnieuw.")]
    Checksum { file: String },
    #[error("Te weinig vrije schijfruimte: {needed_gb:.1} GB nodig, {free_gb:.1} GB vrij.")]
    DiskSpace { needed_gb: f64, free_gb: f64 },
    #[error("Downloaden van deze website is niet toegestaan: {0}")]
    HostNotAllowed(String),
    #[error("Ollama draait niet. Start Ollama en probeer opnieuw.")]
    OllamaDown,
    #[error("Beveiligde opslag niet beschikbaar: {0}")]
    Vault(String),
    #[error("{0}")]
    Msg(String),
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
