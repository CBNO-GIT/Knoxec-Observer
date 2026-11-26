//! Dia's en documenten bij een les: tekst uit PDF, PowerPoint (.pptx), Word (.docx) of tekstbestanden.
//! De tekst helpt het taalmodel (juiste termen, structuur) en Whisper (vaktermen als hint).
use crate::error::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

pub const MAX_CHARS: usize = 200_000;
const MAX_FILE: u64 = 80 * 1024 * 1024;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub name: String,
    pub text: String,
}

fn clean(s: &str) -> String {
    let mut out = String::new();
    for line in s.lines() {
        let l = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !l.is_empty() {
            out.push_str(&l);
            out.push('\n');
        }
    }
    out.chars().filter(|c| !c.is_control() || *c == '\n').take(MAX_CHARS).collect()
}

/// Tekst tussen <tag>…</tag> (bv. a:t of w:t), met een regeleinde na elk `para`-element.
fn xml_text(xml: &str, text_tag: &str, para_tag: &str) -> String {
    let mut out = String::new();
    let mut reader = quick_xml::Reader::from_str(xml);
    let mut inside = false;
    loop {
        match reader.read_event() {
            Ok(quick_xml::events::Event::Start(e)) if e.name().as_ref() == text_tag.as_bytes() => inside = true,
            Ok(quick_xml::events::Event::End(e)) if e.name().as_ref() == text_tag.as_bytes() => inside = false,
            Ok(quick_xml::events::Event::End(e)) if e.name().as_ref() == para_tag.as_bytes() => out.push('\n'),
            Ok(quick_xml::events::Event::Text(t)) if inside => {
                if let Ok(s) = t.decode() {
                    out.push_str(&quick_xml::escape::unescape(&s).map(|c| c.into_owned()).unwrap_or_else(|_| s.into_owned()));
                }
            }
            Ok(quick_xml::events::Event::GeneralRef(r)) if inside => {
                let name = String::from_utf8_lossy(r.as_ref()).into_owned();
                out.push_str(match name.as_str() {
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                });
            }
            Ok(quick_xml::events::Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    out
}

fn zip_entry(z: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut f = z.by_name(name).ok()?;
    if f.size() > 20 * 1024 * 1024 {
        return None; // zip-bom: niet uitpakken
    }
    let mut s = String::new();
    f.by_ref().take(20 * 1024 * 1024).read_to_string(&mut s).ok()?;
    Some(s)
}

fn pptx(path: &Path) -> Result<String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(|_| Error::Msg("Dit PowerPoint-bestand kan niet gelezen worden.".into()))?;
    let mut slides: Vec<(u32, String)> = z
        .file_names()
        .filter_map(|n| n.ok().map(|n| n.to_string()))
        .filter_map(|n| n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse::<u32>().ok().map(|i| (i, n.clone())))
        .collect();
    slides.sort();
    let mut out = String::new();
    for (i, name) in slides.into_iter().take(500) {
        if let Some(xml) = zip_entry(&mut z, &name) {
            let t = xml_text(&xml, "a:t", "a:p");
            if !t.trim().is_empty() {
                out.push_str(&format!("Dia {i}:\n{}\n", t.trim()));
            }
        }
    }
    Ok(out)
}

fn docx(path: &Path) -> Result<String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(|_| Error::Msg("Dit Word-bestand kan niet gelezen worden.".into()))?;
    let xml = zip_entry(&mut z, "word/document.xml").ok_or_else(|| Error::Msg("Dit Word-bestand kan niet gelezen worden.".into()))?;
    Ok(xml_text(&xml, "w:t", "w:p"))
}

/// Leest de tekst uit een document. Ondersteund: pdf, pptx, docx, txt, md.
pub fn extract(path: &Path) -> Result<Document> {
    let meta = std::fs::metadata(path)?;
    if meta.len() > MAX_FILE {
        return Err(Error::Msg("Dit bestand is te groot (maximaal 80 MB).".into()));
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let raw = match ext.as_str() {
        "pdf" => {
            let bytes = std::fs::read(path)?;
            // pdf-extract kan bij rare PDF's in paniek raken: afvangen.
            std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(&bytes))
                .map_err(|_| Error::Msg("Deze PDF kan niet gelezen worden.".into()))?
                .map_err(|_| Error::Msg("Deze PDF kan niet gelezen worden (beveiligd of alleen afbeeldingen?).".into()))?
        }
        "pptx" => pptx(path)?,
        "docx" => docx(path)?,
        "txt" | "md" => String::from_utf8_lossy(&std::fs::read(path)?).into_owned(),
        "ppt" | "doc" => return Err(Error::Msg("Oude Office-bestanden (.ppt/.doc) worden niet ondersteund. Bewaar ze eerst als .pptx/.docx of PDF.".into())),
        _ => return Err(Error::Msg("Dit bestandstype wordt niet ondersteund. Gebruik PDF, PowerPoint (.pptx) of Word (.docx).".into())),
    };
    let text = clean(&raw);
    if text.trim().is_empty() {
        return Err(Error::Msg("Er staat geen leesbare tekst in dit bestand (misschien alleen afbeeldingen).".into()));
    }
    Ok(Document { name, text })
}

const STOP: &[&str] = &[
    "de", "het", "een", "en", "van", "in", "op", "is", "dat", "die", "met", "voor", "zijn", "te", "aan", "er", "niet", "ook", "als", "bij", "of", "om", "dan", "door", "naar", "wat", "wordt", "worden", "deze", "dit", "the", "and", "for", "with", "this", "that", "are", "from", "dia", "hoofdstuk", "les",
];

/// Vaktermen uit dia's voor Whisper: afkortingen en woorden met hoofdletters of cijfers die
/// meer dan één keer voorkomen. Hoogstens `n`, de vaakste eerst.
pub fn keywords(text: &str, n: usize) -> Vec<String> {
    let mut count: HashMap<String, (usize, String)> = HashMap::new();
    for w in text.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '.')) {
        let w = w.trim_matches(|c: char| c == '.' || c == '-');
        let len = w.chars().count();
        if !(2..=30).contains(&len) || STOP.contains(&w.to_lowercase().as_str()) || w.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let technical = w.chars().skip(1).any(|c| c.is_uppercase()) || (w.chars().any(|c| c.is_ascii_digit()) && w.chars().any(|c| c.is_alphabetic())) || (len >= 3 && w.chars().all(|c| c.is_uppercase()));
        let capitalized = w.chars().next().is_some_and(|c| c.is_uppercase()) && len >= 5;
        if technical || capitalized {
            let e = count.entry(w.to_lowercase()).or_insert((0, w.to_string()));
            e.0 += if technical { 2 } else { 1 };
        }
    }
    let mut v: Vec<(usize, String)> = count.into_values().filter(|(c, _)| *c >= 2).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v.into_iter().take(n).map(|(_, w)| w).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn make_zip(path: &Path, files: &[(&str, &str)]) {
        let f = std::fs::File::create(path).unwrap();
        let mut z = zip::ZipWriter::new(f);
        for (n, c) in files {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(c.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    #[test]
    fn reads_pptx_in_slide_order() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("les.pptx");
        let slide = |t: &str| format!(r#"<p:sld xmlns:a="a" xmlns:p="p"><a:p><a:r><a:t>{t}</a:t></a:r></a:p><a:p><a:r><a:t>VLAN &amp; trunk</a:t></a:r></a:p></p:sld>"#);
        make_zip(&p, &[("ppt/slides/slide10.xml", &slide("Tien")), ("ppt/slides/slide2.xml", &slide("Twee")), ("ppt/slides/slide1.xml", &slide("Een"))]);
        let d = extract(&p).unwrap();
        assert_eq!(d.name, "les.pptx");
        let i1 = d.text.find("Dia 1:").unwrap();
        let i2 = d.text.find("Dia 2:").unwrap();
        let i10 = d.text.find("Dia 10:").unwrap();
        assert!(i1 < i2 && i2 < i10, "{}", d.text);
        assert!(d.text.contains("VLAN & trunk"));
    }

    #[test]
    fn reads_docx_paragraphs() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("cursus.docx");
        make_zip(&p, &[("word/document.xml", r#"<w:document xmlns:w="w"><w:body><w:p><w:r><w:t>Hoofdstuk 1</w:t></w:r></w:p><w:p><w:r><w:t xml:space="preserve">Een </w:t></w:r><w:r><w:t>subnet.</w:t></w:r></w:p></w:body></w:document>"#)]);
        assert_eq!(extract(&p).unwrap().text, "Hoofdstuk 1\nEen subnet.\n");
    }

    #[test]
    fn rejects_unknown_and_empty() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.exe");
        std::fs::write(&p, b"MZ").unwrap();
        assert!(extract(&p).is_err());
        let q = dir.path().join("leeg.txt");
        std::fs::write(&q, b"   \n  ").unwrap();
        assert!(extract(&q).is_err());
        let r = dir.path().join("kapot.pdf");
        std::fs::write(&r, b"%PDF-1.4 kapot").unwrap();
        assert!(extract(&r).is_err());
    }

    #[test]
    fn keywords_pick_technical_terms() {
        let k = keywords("Een SIEM verzamelt logs. Het SIEM en de IDS werken samen. IDS meldt. IPv4 en IPv4 adressen. de de de Netwerken Netwerken.", 5);
        assert!(k.contains(&"SIEM".to_string()) && k.contains(&"IDS".to_string()) && k.contains(&"IPv4".to_string()), "{k:?}");
        assert!(!k.iter().any(|w| w == "de"));
    }
}
