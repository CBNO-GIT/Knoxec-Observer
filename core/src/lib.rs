//! Kernlogica van de app, los van de UI zodat het testbaar is.
pub mod ask;
pub mod audio;
pub mod denoise;
pub mod diarize;
pub mod docs;
pub mod docx;
pub mod download;
pub mod error;
pub mod exam;
pub mod formats;
pub mod hardware;
pub mod ics;
pub mod integrations;
pub mod manifest;
pub mod mcp;
pub mod markdown;
pub mod notes;
pub mod ollama;
pub mod pdf;
pub mod profile;
pub mod share;
pub mod srs;
pub mod guide;
pub mod templates;
pub mod translate;
pub mod vault;

#[cfg(feature = "whisper")]
pub mod live;
#[cfg(feature = "whisper")]
pub mod transcribe;

pub use error::{Error, Result};
