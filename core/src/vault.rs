//! Versleutelde opslag van transcripten en leerstof.
//! De sleutel staat in de keychain van het besturingssysteem (macOS Sleutelhanger,
//! Windows Credential Manager), nooit naast de versleutelde bestanden.
use crate::error::*;
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use chacha20poly1305::{aead::Aead, ChaCha20Poly1305, KeyInit};
use serde::{de::DeserializeOwned, Serialize};
use std::path::Path;

const MAGIC: &[u8; 4] = b"CSV1";
const NONCE_LEN: usize = 12;

pub struct Vault {
    key: [u8; 32],
}

impl Vault {
    pub fn from_key(key: [u8; 32]) -> Self {
        Self { key }
    }

    /// Haalt de sleutel uit de keychain, of maakt er een aan bij het eerste gebruik.
    pub fn open_or_create(service: &str) -> Result<Self> {
        let entry = keyring::Entry::new(service, "vault-key").map_err(|e| Error::Vault(e.to_string()))?;
        match entry.get_password() {
            Ok(s) => {
                let bytes = B64.decode(s.trim()).map_err(|e| Error::Vault(e.to_string()))?;
                let key: [u8; 32] = bytes.try_into().map_err(|_| Error::Vault("sleutel heeft verkeerde lengte".into()))?;
                Ok(Self { key })
            }
            Err(keyring::Error::NoEntry) => {
                let mut key = [0u8; 32];
                rand::fill(&mut key[..]);
                entry.set_password(&B64.encode(key)).map_err(|e| Error::Vault(e.to_string()))?;
                Ok(Self { key })
            }
            Err(e) => Err(Error::Vault(e.to_string())),
        }
    }

    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>> {
        let cipher = ChaCha20Poly1305::new_from_slice(&self.key).map_err(|e| Error::Vault(e.to_string()))?;
        let mut nonce = [0u8; NONCE_LEN];
        rand::fill(&mut nonce[..]);
        let ct = cipher
            .encrypt((&nonce).into(), plaintext)
            .map_err(|_| Error::Vault("versleutelen mislukt".into()))?;
        let mut out = Vec::with_capacity(4 + NONCE_LEN + ct.len());
        out.extend_from_slice(MAGIC);
        out.extend_from_slice(&nonce);
        out.extend_from_slice(&ct);
        Ok(out)
    }

    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>> {
        if data.len() < 4 + NONCE_LEN + 16 || &data[..4] != MAGIC {
            return Err(Error::Vault("geen geldig versleuteld bestand".into()));
        }
        let cipher = ChaCha20Poly1305::new_from_slice(&self.key).map_err(|e| Error::Vault(e.to_string()))?;
        let nonce: [u8; NONCE_LEN] = data[4..4 + NONCE_LEN].try_into().unwrap();
        cipher
            .decrypt((&nonce).into(), &data[4 + NONCE_LEN..])
            .map_err(|_| Error::Vault("ontsleutelen mislukt (verkeerde sleutel of beschadigd bestand)".into()))
    }

    /// Schrijft atomisch: eerst naar een tijdelijk bestand, dan hernoemen.
    pub fn save_json<T: Serialize>(&self, path: &Path, value: &T) -> Result<()> {
        let enc = self.encrypt(&serde_json::to_vec(value)?)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, enc)?;
        std::fs::rename(&tmp, path)?;
        Ok(())
    }

    pub fn load_json<T: DeserializeOwned>(&self, path: &Path) -> Result<T> {
        let data = std::fs::read(path)?;
        Ok(serde_json::from_slice(&self.decrypt(&data)?)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::Notes;

    fn vault() -> Vault {
        let mut k = [0u8; 32];
        rand::fill(&mut k[..]);
        Vault::from_key(k)
    }

    #[test]
    fn roundtrip_and_unique_nonce() {
        let v = vault();
        let a = v.encrypt(b"geheime les").unwrap();
        let b = v.encrypt(b"geheime les").unwrap();
        assert_ne!(a, b, "nonce moet per keer anders zijn");
        assert!(!a.windows(11).any(|w| w == b"geheime les"));
        assert_eq!(v.decrypt(&a).unwrap(), b"geheime les");
    }

    #[test]
    fn wrong_key_and_tampering_fail() {
        let v = vault();
        let mut enc = v.encrypt(b"data").unwrap();
        assert!(vault().decrypt(&enc).is_err());
        let last = enc.len() - 1;
        enc[last] ^= 1;
        assert!(v.decrypt(&enc).is_err());
        assert!(v.decrypt(b"kort").is_err());
    }

    #[test]
    fn json_file_roundtrip() {
        let v = vault();
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("sub/notes.enc");
        let n = Notes { title: "Les 1".into(), summary: "Samenvatting".into(), ..Default::default() };
        v.save_json(&p, &n).unwrap();
        let raw = std::fs::read(&p).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("Les 1"));
        let back: Notes = v.load_json(&p).unwrap();
        assert_eq!(back, n);
    }
}
