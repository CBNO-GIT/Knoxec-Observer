//! Sjablonen: hoe de export eruitziet (kleur, lettertype, kop- en voettekst, logo)
//! en welke secties de AI moet maken. Een sjabloon is gewone JSON, zodat je het kunt
//! delen met klasgenoten of collega's. Er zit nooit uitvoerbare code in: alles wordt
//! als tekst of als kleurwaarde gelezen en gecontroleerd.
use crate::{error::*, notes::SectionSpec};
use base64::Engine;
use serde::{Deserialize, Serialize};

/// Opmaak die PDF en Word gebruiken.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Style {
    /// Accentkleur als hex zonder '#', bv. "1f3a5f".
    pub accent: String,
    /// Schreefloze letter (Arial-achtig) i.p.v. een boekletter.
    pub sans: bool,
    /// Tekst bovenaan elke pagina, bv. de naam van de school.
    pub header: Option<String>,
    /// Extra tekst in de voettekst.
    pub footer: Option<String>,
}

impl Default for Style {
    fn default() -> Self {
        Self { accent: "1f3a5f".into(), sans: false, header: None, footer: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Template {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_accent")]
    pub accent: String,
    #[serde(default)]
    pub sans: bool,
    #[serde(default)]
    pub header: String,
    #[serde(default)]
    pub footer: String,
    /// Eigen logo als PNG of JPG, base64. Leeg = het Observer-logo.
    #[serde(default)]
    pub logo: String,
    /// Logo helemaal weglaten.
    #[serde(default)]
    pub hide_logo: bool,
    /// Inhoudssjabloon. Leeg = de secties die bij de rol horen.
    #[serde(default)]
    pub sections: Vec<SectionSpec>,
    /// Ingebouwd sjabloon (niet te wijzigen, wel te dupliceren).
    #[serde(default)]
    pub builtin: bool,
}

fn default_accent() -> String {
    "1f3a5f".into()
}

pub const MAX_LOGO_BYTES: usize = 400 * 1024;
const MAX_SECTIONS: usize = 20;

fn clip(s: &str, n: usize) -> String {
    s.trim().chars().filter(|c| !c.is_control()).take(n).collect()
}

/// Accepteert "#1F3A5F", "1f3a5f" of "#abc". Anders `None`.
pub fn parse_hex(s: &str) -> Option<String> {
    let h = s.trim().trim_start_matches('#').to_lowercase();
    let full = match h.len() {
        3 => h.chars().flat_map(|c| [c, c]).collect::<String>(),
        6 => h,
        _ => return None,
    };
    full.chars().all(|c| c.is_ascii_hexdigit()).then_some(full)
}

/// Herkent PNG of JPG aan de eerste bytes; geeft de extensie terug.
pub fn image_kind(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else {
        None
    }
}

impl Template {
    /// Maakt een sjabloon veilig en netjes: lengtes begrenzen, kleur en logo controleren.
    pub fn sanitized(mut self) -> Result<Self> {
        self.name = clip(&self.name, 60);
        if self.name.is_empty() {
            return Err(Error::Msg("Geef het sjabloon een naam.".into()));
        }
        self.description = clip(&self.description, 200);
        self.accent = parse_hex(&self.accent).ok_or_else(|| Error::Msg("Ongeldige kleur. Gebruik bv. #1f3a5f.".into()))?;
        self.header = clip(&self.header, 120);
        self.footer = clip(&self.footer, 160);
        self.sections = self
            .sections
            .into_iter()
            .map(|s| SectionSpec { heading: clip(&s.heading, 120), instruction: clip(&s.instruction, 400) })
            .filter(|s| !s.heading.is_empty())
            .take(MAX_SECTIONS)
            .collect();
        if !self.logo.is_empty() {
            let bytes = self.logo_bytes().ok_or_else(|| Error::Msg("Het logo moet een PNG- of JPG-afbeelding zijn.".into()))?;
            if bytes.len() > MAX_LOGO_BYTES {
                return Err(Error::Msg("Het logo is te groot (maximaal 400 KB).".into()));
            }
        }
        if !self.id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-') || self.id.len() > 40 {
            self.id = String::new();
        }
        Ok(self)
    }

    pub fn logo_bytes(&self) -> Option<Vec<u8>> {
        let bytes = base64::engine::general_purpose::STANDARD.decode(self.logo.trim()).ok()?;
        image_kind(&bytes)?;
        Some(bytes)
    }

    pub fn style(&self) -> Style {
        Style {
            accent: parse_hex(&self.accent).unwrap_or_else(default_accent),
            sans: self.sans,
            header: Some(self.header.clone()).filter(|h| !h.trim().is_empty()),
            footer: Some(self.footer.clone()).filter(|f| !f.trim().is_empty()),
        }
    }
}

/// Maakt een sjabloon uit een Word-document (.docx/.dotx): kleur van de koppen, lettertype,
/// tekst in kop- en voettekst en het eerste logo. Secties neemt Word niet mee.
pub fn from_word(path: &std::path::Path) -> Result<Template> {
    use std::io::Read;
    if std::fs::metadata(path)?.len() > 30 * 1024 * 1024 {
        return Err(Error::Msg("Dit Word-bestand is te groot.".into()));
    }
    let mut z = zip::ZipArchive::new(std::fs::File::open(path)?).map_err(|_| Error::Msg("Dit is geen geldig Word-bestand (.docx).".into()))?;
    let names: Vec<String> = z.file_names().filter_map(|n| n.ok().map(|n| n.to_string())).collect();
    let mut read = |name: &str| -> Option<Vec<u8>> {
        let mut f = z.by_name(name).ok()?;
        if f.size() > 5 * 1024 * 1024 {
            return None; // zip-bom: niet uitpakken
        }
        let mut v = Vec::new();
        f.by_ref().take(5 * 1024 * 1024).read_to_end(&mut v).ok()?;
        Some(v)
    };
    let styles = read("word/styles.xml").map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    // Kleur van Kop 1 (styleId "Heading1", in het Nederlands vaak "Kop1").
    let accent = ["w:styleId=\"Heading1\"", "w:styleId=\"Kop1\"", "w:styleId=\"Title\"", "w:styleId=\"Titel\""]
        .iter()
        .find_map(|id| {
            let rest = &styles[styles.find(id)?..];
            let block = &rest[..rest.find("</w:style>").unwrap_or(rest.len())];
            let c = block.find("<w:color w:val=\"")? + "<w:color w:val=\"".len();
            parse_hex(block.get(c..c + 6)?).filter(|h| h != "000000")
        })
        .unwrap_or_else(default_accent);
    let font = styles.find("w:ascii=\"").map(|i| styles[i + 9..].split('"').next().unwrap_or("").to_lowercase()).unwrap_or_default();
    let sans = ["calibri", "arial", "helvetica", "segoe", "aptos", "verdana", "tahoma", "open sans", "roboto", "lato", "inter"].iter().any(|f| font.contains(f));
    let text_of = |xml: &[u8]| -> String {
        let x = String::from_utf8_lossy(xml);
        let mut out = String::new();
        for part in x.split("<w:t").skip(1) {
            if let (Some(start), true) = (part.find('>'), part.starts_with('>') || part.starts_with(' ')) {
                if let Some(end) = part[start..].find("</w:t>") {
                    out.push_str(&part[start + 1..start + end]);
                    out.push(' ');
                }
            }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let mut header = String::new();
    let mut footer = String::new();
    let mut logo = String::new();
    for n in &names {
        if header.is_empty() && n.starts_with("word/header") && n.ends_with(".xml") {
            header = read(n).map(|b| text_of(&b)).unwrap_or_default();
        } else if footer.is_empty() && n.starts_with("word/footer") && n.ends_with(".xml") {
            let t = read(n).map(|b| text_of(&b)).unwrap_or_default();
            if !t.chars().all(|c| c.is_ascii_digit() || c.is_whitespace()) {
                footer = t;
            }
        } else if logo.is_empty() && n.starts_with("word/media/") {
            if let Some(b) = read(n).filter(|b| image_kind(b).is_some() && b.len() <= MAX_LOGO_BYTES) {
                logo = base64::engine::general_purpose::STANDARD.encode(b);
            }
        }
    }
    let file = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    Template {
        id: String::new(),
        name: path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Word-sjabloon".into()),
        description: format!("Uit Word: {file}"),
        accent,
        sans,
        header,
        footer,
        logo,
        hide_logo: false,
        sections: vec![],
        builtin: false,
    }
    .sanitized()
}

fn spec(h: &str, i: &str) -> SectionSpec {
    SectionSpec { heading: h.into(), instruction: i.into() }
}

/// Ingebouwde sjablonen als vertrekpunt.
pub fn builtins() -> Vec<Template> {
    let base = |id: &str, name: &str, description: &str, accent: &str, sans: bool, sections: Vec<SectionSpec>| Template {
        id: id.into(),
        name: name.into(),
        description: description.into(),
        accent: accent.into(),
        sans,
        header: String::new(),
        footer: String::new(),
        logo: String::new(),
        hide_logo: false,
        sections,
        builtin: true,
    };
    vec![
        base("builtin-verslag", "Verslag (school)", "Klassiek verslag: inleiding, kern, besluit en reflectie.", "1f3a5f", false, vec![
            spec("Inleiding", "waarover ging de les en waarom is het belangrijk"),
            spec("Kern", "de inhoud, geordend per onderwerp, met uitleg en voorbeelden"),
            spec("Besluit", "de belangrijkste conclusies in een paar zinnen"),
            spec("Reflectie en vragen", "wat nog onduidelijk is of verder uitgezocht moet worden"),
        ]),
        base("builtin-notulen", "Notulen (vergadering)", "Agenda, besproken punten, beslissingen en volgende stappen.", "0f5132", true, vec![
            spec("Agenda", "de onderwerpen die op de agenda stonden"),
            spec("Besproken punten", "per agendapunt kort wat er gezegd werd"),
            spec("Volgende stappen", "wat er nu gebeurt en wanneer de volgende vergadering is, als dat genoemd werd"),
        ]),
        base("builtin-samenvatting", "Samenvatting per hoofdstuk", "Handig als de les een cursus of handboek volgt.", "6b21a8", false, vec![
            spec("Overzicht", "in 3 tot 5 zinnen waar de les over ging"),
            spec("Per hoofdstuk", "voor elk behandeld hoofdstuk of deel: de kern in opsommingstekens, met de naam van het hoofdstuk als die genoemd werd"),
            spec("Examentips", "wat de docent benadrukte, herhaalde of als examenstof noemde"),
        ]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> Template {
        builtins().remove(0)
    }

    #[test]
    fn hex_colors() {
        assert_eq!(parse_hex("#1F3A5F").as_deref(), Some("1f3a5f"));
        assert_eq!(parse_hex("abc").as_deref(), Some("aabbcc"));
        assert!(parse_hex("red").is_none());
        assert!(parse_hex("#12345g").is_none());
        assert!(parse_hex("\"); evil").is_none());
    }

    #[test]
    fn sanitize_clips_and_validates() {
        let mut x = t();
        x.name = format!("  {}  ", "n".repeat(200));
        x.header = "Hogeschool\u{1}X".into();
        x.id = "../../etc".into();
        x.sections.push(spec("   ", "leeg"));
        let s = x.sanitized().unwrap();
        assert_eq!(s.name.len(), 60);
        assert_eq!(s.header, "HogeschoolX");
        assert_eq!(s.id, "", "vreemde id wordt gewist");
        assert_eq!(s.sections.len(), 4, "lege sectie valt weg");

        let mut bad = t();
        bad.accent = "blauw".into();
        assert!(bad.sanitized().is_err());
        let mut noname = t();
        noname.name = " ".into();
        assert!(noname.sanitized().is_err());
    }

    #[test]
    fn logo_must_be_png_or_jpg() {
        let mut x = t();
        x.logo = base64::engine::general_purpose::STANDARD.encode(b"<svg onload=alert(1)>");
        assert!(x.clone().sanitized().is_err());
        x.logo = base64::engine::general_purpose::STANDARD.encode(b"\x89PNG\r\n\x1a\nrest");
        let ok = x.sanitized().unwrap();
        assert_eq!(ok.logo_bytes().map(|b| image_kind(&b)), Some(Some("png")));
    }

    #[test]
    fn word_template_is_read() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("Huisstijl AP.docx");
        let mut z = zip::ZipWriter::new(std::fs::File::create(&p).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        z.start_file("word/styles.xml", o).unwrap();
        z.write_all(br#"<w:styles><w:docDefaults><w:rFonts w:ascii="Aptos" w:hAnsi="Aptos"/></w:docDefaults><w:style w:styleId="Kop1"><w:rPr><w:color w:val="C00000"/></w:rPr></w:style></w:styles>"#).unwrap();
        z.start_file("word/header1.xml", o).unwrap();
        z.write_all(br#"<w:hdr><w:p><w:r><w:t>AP Hogeschool</w:t></w:r><w:r><w:t xml:space="preserve"> Antwerpen</w:t></w:r></w:p></w:hdr>"#).unwrap();
        z.start_file("word/footer1.xml", o).unwrap();
        z.write_all(br#"<w:ftr><w:p><w:r><w:t>12</w:t></w:r></w:p></w:ftr>"#).unwrap();
        z.start_file("word/media/image1.png", o).unwrap();
        z.write_all(b"\x89PNG\r\n\x1a\nrest").unwrap();
        z.finish().unwrap();
        let t = from_word(&p).unwrap();
        assert_eq!(t.name, "Huisstijl AP");
        assert_eq!(t.accent, "c00000");
        assert!(t.sans);
        assert_eq!(t.header, "AP Hogeschool Antwerpen");
        assert_eq!(t.footer, "", "alleen een paginanummer: geen voettekst");
        assert!(!t.logo.is_empty());
    }

    #[test]
    fn old_or_partial_json_still_loads() {
        let x: Template = serde_json::from_str(r#"{"name":"Mijn sjabloon"}"#).unwrap();
        assert_eq!(x.accent, "1f3a5f");
        assert!(x.sections.is_empty());
        assert_eq!(x.style(), Style::default());
    }
}
