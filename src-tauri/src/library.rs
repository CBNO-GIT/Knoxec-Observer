//! Bibliotheek van lessen. Versleuteld op schijf (zie `scribe_core::vault`).
//! Als de keychain niet beschikbaar is, bewaren we niets op schijf: alleen in het geheugen.
use scribe_core::{
    docs::Document,
    notes::{Notes, OwnNote, Segment},
    vault::Vault,
    Error, Result,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::PathBuf, sync::Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub source_name: String,
    pub created_ms: u64,
    pub transcript: Vec<Segment>,
    pub notes: Option<Notes>,
    /// Momenten (ms) die tijdens live opnemen als belangrijk gemarkeerd werden.
    #[serde(default)]
    pub marks: Vec<u64>,
    /// Vak of onderwerp, voor het vakdossier. Leeg = geen vak.
    #[serde(default)]
    pub subject: String,
    /// Wat de gebruiker zelf noteerde.
    #[serde(default)]
    pub own_notes: Vec<OwnNote>,
    /// Dia's of documenten bij de les (alleen de tekst).
    #[serde(default)]
    pub documents: Vec<Document>,
    /// Is er audio bewaard om terug te spelen?
    #[serde(default)]
    pub has_audio: bool,
    /// Spreker per zin (zelfde volgorde als `transcript`); leeg = geen sprekerherkenning.
    #[serde(default)]
    pub speakers: Vec<u8>,
    /// Namen voor spreker 0, 1, … (bv. "Docent", "Student").
    #[serde(default)]
    pub speaker_names: Vec<String>,
}

impl Item {
    /// Naam van de spreker van zin `i`, als er sprekers zijn.
    pub fn speaker_of(&self, i: usize) -> Option<String> {
        if self.speakers.len() != self.transcript.len() || self.speakers.iter().all(|s| *s == self.speakers[0]) {
            return None;
        }
        let n = *self.speakers.get(i)? as usize;
        Some(self.speaker_names.get(n).filter(|s| !s.trim().is_empty()).cloned().unwrap_or_else(|| format!("Spreker {}", n + 1)))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub id: String,
    pub title: String,
    pub source_name: String,
    pub created_ms: u64,
    pub has_notes: bool,
    pub segments: usize,
    pub subject: String,
}

/// Een zoekresultaat.
#[derive(Debug, Clone, Serialize)]
pub struct Hit {
    pub id: String,
    pub title: String,
    pub subject: String,
    pub created_ms: u64,
    /// "title" | "notes" | "transcript" | "own" | "doc"
    pub field: &'static str,
    pub snippet: String,
    /// Positie van de treffer in `snippet` (in tekens), voor markering.
    pub start: usize,
    pub len: usize,
    pub at_ms: Option<u64>,
}

pub struct Library {
    dir: PathBuf,
    vault: Option<Vault>,
    mem: Mutex<HashMap<String, Item>>,
    blobs: Mutex<HashMap<String, serde_json::Value>>,
    audio: Mutex<HashMap<String, Vec<u8>>>,
}

/// Kleine letters en zonder accenten, zodat "categorieen" ook "categorieën" vindt.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}

/// Stukje tekst rond de treffer, met de positie van de treffer erin.
fn snippet(text: &str, folded: &str, q: &str) -> Option<(String, usize, usize)> {
    // `fold` behoudt het aantal tekens (op een paar zeldzame tekens na), dus we werken in tekens.
    let chars: Vec<char> = text.chars().collect();
    let fchars: Vec<char> = folded.chars().collect();
    if chars.len() != fchars.len() {
        return folded.contains(q).then(|| (chars.iter().take(160).collect(), 0, 0));
    }
    let qc: Vec<char> = q.chars().collect();
    let pos = fchars.windows(qc.len()).position(|w| w == qc.as_slice())?;
    let from = pos.saturating_sub(60);
    let to = (pos + qc.len() + 90).min(chars.len());
    let mut s: String = chars[from..to].iter().collect();
    let mut start = pos - from;
    if from > 0 {
        s = format!("…{}", s.trim_start());
        start = start + 1 - (chars[from..to].iter().take_while(|c| c.is_whitespace()).count());
    }
    if to < chars.len() {
        s.push('…');
    }
    Some((s.split_whitespace().collect::<Vec<_>>().join(" ").chars().collect::<String>(), start, qc.len()))
}

pub fn new_id() -> String {
    format!("{:016x}", rand::random::<u64>())
}

fn valid_id(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

impl Library {
    pub fn new(dir: PathBuf, vault: Option<Vault>) -> Self {
        Self { dir, vault, mem: Mutex::new(HashMap::new()), blobs: Mutex::new(HashMap::new()), audio: Mutex::new(HashMap::new()) }
    }

    /// Wordt er versleuteld op schijf bewaard?
    pub fn persistent(&self) -> bool {
        self.vault.is_some()
    }

    fn path(&self, id: &str) -> Result<PathBuf> {
        if !valid_id(id) {
            return Err(Error::Msg("Ongeldig id".into()));
        }
        Ok(self.dir.join(format!("{id}.enc")))
    }

    pub fn save(&self, item: &Item) -> Result<()> {
        match &self.vault {
            Some(v) => v.save_json(&self.path(&item.id)?, item),
            None => {
                self.mem.lock().unwrap().insert(item.id.clone(), item.clone());
                Ok(())
            }
        }
    }

    pub fn load(&self, id: &str) -> Result<Item> {
        match &self.vault {
            Some(v) => v.load_json(&self.path(id)?),
            None => self.mem.lock().unwrap().get(id).cloned().ok_or_else(|| Error::Msg("Les niet gevonden".into())),
        }
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        let _ = self.delete_audio(id);
        match &self.vault {
            Some(_) => {
                let p = self.path(id)?;
                if p.exists() {
                    std::fs::remove_file(p)?;
                }
            }
            None => {
                self.mem.lock().unwrap().remove(id);
            }
        }
        Ok(())
    }

    fn audio_path(&self, id: &str) -> Result<PathBuf> {
        self.path(id)?;
        Ok(self.dir.join("audio").join(format!("{id}.enc")))
    }

    /// Audio (µ-law) versleuteld bewaren.
    pub fn save_audio(&self, id: &str, mulaw: &[u8]) -> Result<()> {
        match &self.vault {
            Some(v) => {
                let p = self.audio_path(id)?;
                if let Some(d) = p.parent() {
                    std::fs::create_dir_all(d)?;
                }
                std::fs::write(p, v.encrypt(mulaw)?)?;
                Ok(())
            }
            None => {
                self.audio.lock().unwrap().insert(id.to_string(), mulaw.to_vec());
                Ok(())
            }
        }
    }

    pub fn load_audio(&self, id: &str) -> Result<Vec<u8>> {
        match &self.vault {
            Some(v) => v.decrypt(&std::fs::read(self.audio_path(id)?).map_err(|_| Error::Msg("Er is geen audio bewaard bij deze les.".into()))?),
            None => self.audio.lock().unwrap().get(id).cloned().ok_or_else(|| Error::Msg("Er is geen audio bewaard bij deze les.".into())),
        }
    }

    pub fn delete_audio(&self, id: &str) -> Result<()> {
        match &self.vault {
            Some(_) => {
                let p = self.audio_path(id)?;
                if p.exists() {
                    std::fs::remove_file(p)?;
                }
            }
            None => {
                self.audio.lock().unwrap().remove(id);
            }
        }
        Ok(())
    }

    /// Bewaart een los gegeven (herhaalschema, studiegids …), versleuteld zoals de lessen.
    pub fn save_blob<T: Serialize>(&self, name: &str, value: &T) -> Result<()> {
        if name.is_empty() || name.len() > 64 || !name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') {
            return Err(Error::Msg("Ongeldige naam".into()));
        }
        match &self.vault {
            Some(v) => v.save_json(&self.dir.join("meta").join(format!("{name}.enc")), value),
            None => {
                self.blobs.lock().unwrap().insert(name.into(), serde_json::to_value(value)?);
                Ok(())
            }
        }
    }

    pub fn load_blob<T: serde::de::DeserializeOwned>(&self, name: &str) -> Option<T> {
        if !name.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') {
            return None;
        }
        match &self.vault {
            Some(v) => v.load_json(&self.dir.join("meta").join(format!("{name}.enc"))).ok(),
            None => self.blobs.lock().unwrap().get(name).and_then(|x| serde_json::from_value(x.clone()).ok()),
        }
    }

    /// Zoekt in titels, leerstof, eigen notities en transcripten. Hoogstens 3 treffers per les.
    pub fn search(&self, query: &str, limit: usize) -> Vec<Hit> {
        let q = fold(query.trim());
        if q.chars().count() < 2 {
            return vec![];
        }
        let mut items = self.items();
        items.sort_by(|a, b| b.created_ms.cmp(&a.created_ms));
        let mut hits = Vec::new();
        for it in items {
            let mut mine: Vec<Hit> = Vec::new();
            let add = |field: &'static str, text: &str, at_ms: Option<u64>, mine: &mut Vec<Hit>| {
                if mine.len() >= 3 || text.trim().is_empty() {
                    return;
                }
                let f = fold(text);
                if !f.contains(&q) {
                    return;
                }
                if let Some((snippet, start, len)) = snippet(text, &f, &q) {
                    mine.push(Hit { id: it.id.clone(), title: it.title.clone(), subject: it.subject.clone(), created_ms: it.created_ms, field, snippet, start, len, at_ms });
                }
            };
            add("title", &it.title, None, &mut mine);
            if !it.subject.is_empty() && mine.is_empty() {
                add("title", &it.subject, None, &mut mine);
            }
            if let Some(n) = &it.notes {
                add("notes", &n.summary, None, &mut mine);
                for k in &n.key_terms {
                    add("notes", &format!("{}: {}", k.term, k.explanation), None, &mut mine);
                }
                for sec in &n.sections {
                    add("notes", &format!("{}: {}", sec.heading, sec.content), None, &mut mine);
                }
                for q2 in &n.questions {
                    add("notes", &format!("{} {}", q2.question, q2.answer), None, &mut mine);
                }
            }
            for o in &it.own_notes {
                add("own", &o.text, o.at_ms, &mut mine);
            }
            for d in &it.documents {
                add("doc", &d.text, None, &mut mine);
            }
            for seg in &it.transcript {
                add("transcript", &seg.text, Some(seg.start_ms), &mut mine);
            }
            hits.extend(mine);
            if hits.len() >= limit {
                break;
            }
        }
        hits.truncate(limit);
        hits
    }

    /// Alle lessen, volledig geladen.
    pub fn items(&self) -> Vec<Item> {
        match &self.vault {
            Some(v) => std::fs::read_dir(&self.dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().extension().map(|x| x == "enc").unwrap_or(false))
                .filter_map(|e| v.load_json::<Item>(&e.path()).ok())
                .collect(),
            None => self.mem.lock().unwrap().values().cloned().collect(),
        }
    }

    pub fn list(&self) -> Vec<Summary> {
        let items: Vec<Item> = match &self.vault {
            Some(v) => std::fs::read_dir(&self.dir)
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().extension().map(|x| x == "enc").unwrap_or(false))
                .filter_map(|e| v.load_json::<Item>(&e.path()).ok())
                .collect(),
            None => self.mem.lock().unwrap().values().cloned().collect(),
        };
        let mut out: Vec<Summary> = items
            .into_iter()
            .map(|i| Summary {
                id: i.id,
                title: i.title,
                source_name: i.source_name,
                created_ms: i.created_ms,
                has_notes: i.notes.is_some(),
                segments: i.transcript.len(),
                subject: i.subject,
            })
            .collect();
        out.sort_by(|a, b| b.created_ms.cmp(&a.created_ms));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str) -> Item {
        Item { id: id.into(), title: "Les".into(), source_name: "a.mp3".into(), created_ms: 5, transcript: vec![], notes: None, marks: vec![], subject: String::new(), own_notes: vec![], documents: vec![], has_audio: false, speakers: vec![], speaker_names: vec![] }
    }

    #[test]
    fn search_finds_text_without_accents_and_marks_position() {
        let lib = Library::new(std::env::temp_dir(), None);
        let mut a = item("0000000000000001");
        a.title = "Netwerken les 1".into();
        a.transcript = vec![Segment { start_ms: 65_000, end_ms: 66_000, text: "We bekijken de categorieën van firewalls en ook de stateful inspection.".into() }];
        lib.save(&a).unwrap();
        let mut b = item("0000000000000002");
        b.own_notes = vec![OwnNote { at_ms: Some(1000), text: "Vraag 3 komt op het EXAMEN".into() }];
        lib.save(&b).unwrap();

        let h = lib.search("categorieen", 10);
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].field, "transcript");
        assert_eq!(h[0].at_ms, Some(65_000));
        let hit: String = h[0].snippet.chars().skip(h[0].start).take(h[0].len).collect();
        assert_eq!(fold(&hit), "categorieen");

        let h = lib.search("examen", 10);
        assert_eq!((h.len(), h[0].field), (1, "own"));
        assert_eq!(lib.search("netwerken", 10)[0].field, "title");
        assert!(lib.search("x", 10).is_empty(), "te kort");
    }

    #[test]
    fn blobs_roundtrip_and_reject_bad_names() {
        let lib = Library::new(std::env::temp_dir(), None);
        lib.save_blob("srs", &vec![1, 2, 3]).unwrap();
        assert_eq!(lib.load_blob::<Vec<i32>>("srs"), Some(vec![1, 2, 3]));
        assert!(lib.save_blob("../x", &1).is_err());
        assert!(lib.load_blob::<i32>("../x").is_none());
    }

    #[test]
    fn rejects_path_traversal_ids() {
        let lib = Library::new(std::env::temp_dir(), Some(Vault::from_key([1; 32])));
        assert!(lib.load("../../etc/passwd").is_err());
        assert!(lib.delete("..\\..\\x").is_err());
        assert!(lib.path("0123456789abcdef").is_ok());
        assert!(lib.path("0123456789ABCDEF").is_err());
    }

    #[test]
    fn encrypted_roundtrip_and_memory_fallback() {
        let dir = tempfile::tempdir().unwrap();
        let lib = Library::new(dir.path().to_path_buf(), Some(Vault::from_key([7; 32])));
        lib.save(&item("0123456789abcdef")).unwrap();
        assert_eq!(lib.list().len(), 1);
        assert_eq!(lib.load("0123456789abcdef").unwrap().title, "Les");
        lib.delete("0123456789abcdef").unwrap();
        assert!(lib.list().is_empty());

        let mem = Library::new(dir.path().to_path_buf(), None);
        mem.save(&item("0123456789abcdef")).unwrap();
        assert!(!mem.persistent());
        assert_eq!(mem.list().len(), 1);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "geheugenmodus schrijft niets");
    }

    #[test]
    fn ids_are_valid() {
        for _ in 0..50 {
            assert!(valid_id(&new_id()), "{}", new_id());
        }
    }
}
