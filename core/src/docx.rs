//! Leerstof als Word-bestand (.docx). Zonder extra bibliotheek: een .docx is een zip met
//! een paar XML-bestanden. We schrijven de zip "ongecomprimeerd" (stored), dat mag volgens
//! de standaard en Word, LibreOffice, Pages en Google Docs openen het gewoon.
use crate::{
    formats::clock,
    notes::Notes,
    profile::{labels, Lang, Profile},
    templates::{parse_hex, Style},
};

pub struct DocxOptions {
    pub app_name: String,
    pub credit: Option<String>,
    /// Leesbare datum, bv. "25 november 2026".
    pub date: String,
    pub lang: Lang,
    /// Opmaak uit een sjabloon.
    pub style: Style,
    /// Studiegids: vragen heten dan "Proefexamen", begrippen "Begrippenlijst".
    pub exam: bool,
}

impl Default for DocxOptions {
    fn default() -> Self {
        Self { app_name: "Observer".into(), credit: None, date: String::new(), lang: Lang::Nl, style: Style::default(), exam: false }
    }
}

// ---------- minimale zip-schrijver ----------

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    !crc
}

fn zip_stored(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    // Vaste datum (1 jan 2026): de inhoud van een export hangt dan niet af van de klok.
    let (time, date): (u16, u16) = (0, ((2026 - 1980) << 9) | (1 << 5) | 1);
    for (name, data) in files {
        let crc = crc32(data);
        let offset = out.len() as u32;
        let size = data.len() as u32;
        let n = name.as_bytes();
        let mut local = Vec::new();
        local.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        local.extend_from_slice(&20u16.to_le_bytes()); // versie nodig
        local.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 namen
        local.extend_from_slice(&0u16.to_le_bytes()); // stored
        local.extend_from_slice(&time.to_le_bytes());
        local.extend_from_slice(&date.to_le_bytes());
        local.extend_from_slice(&crc.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&(n.len() as u16).to_le_bytes());
        local.extend_from_slice(&0u16.to_le_bytes());
        local.extend_from_slice(n);
        out.extend_from_slice(&local);
        out.extend_from_slice(data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // gemaakt door
        central.extend_from_slice(&20u16.to_le_bytes());
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&time.to_le_bytes());
        central.extend_from_slice(&date.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(n.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0u8; 12]); // extra, commentaar, schijf, attributen
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(n);
    }
    let cd_offset = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

// ---------- WordprocessingML ----------

/// XML-veilig, en zonder tekens die in XML 1.0 niet mogen (sommige modellen sturen die mee).
fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\t' | '\n' | '\r' => o.push(' '),
            c if (c as u32) < 0x20 => {}
            c => o.push(c),
        }
    }
    o
}

fn one_line(s: &str) -> String {
    s.replace("**", "").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Default, Clone, Copy)]
struct Fmt<'a> {
    bold: bool,
    italic: bool,
    color: Option<&'a str>,
    size: Option<u32>, // halve punten
}

fn run(text: &str, f: Fmt<'_>) -> String {
    let mut rpr = String::new();
    if f.bold {
        rpr.push_str("<w:b/>");
    }
    if f.italic {
        rpr.push_str("<w:i/>");
    }
    if let Some(c) = f.color {
        rpr.push_str(&format!("<w:color w:val=\"{c}\"/>"));
    }
    if let Some(s) = f.size {
        rpr.push_str(&format!("<w:sz w:val=\"{s}\"/>"));
    }
    let rpr = if rpr.is_empty() { String::new() } else { format!("<w:rPr>{rpr}</w:rPr>") };
    format!("<w:r>{rpr}<w:t xml:space=\"preserve\">{}</w:t></w:r>", esc(text))
}

struct Doc {
    body: String,
}

impl Doc {
    fn para(&mut self, style: Option<&str>, indent_twips: u32, runs: &[String]) {
        let mut ppr = String::new();
        if let Some(s) = style {
            ppr.push_str(&format!("<w:pStyle w:val=\"{s}\"/>"));
        }
        if indent_twips > 0 {
            ppr.push_str(&format!("<w:ind w:left=\"{}\" w:hanging=\"260\"/>", indent_twips));
        }
        let ppr = if ppr.is_empty() { String::new() } else { format!("<w:pPr>{ppr}</w:pPr>") };
        self.body.push_str(&format!("<w:p>{ppr}{}</w:p>", runs.concat()));
    }
    fn text(&mut self, t: &str) {
        self.para(None, 0, &[run(t, Fmt::default())]);
    }
    fn heading(&mut self, t: &str) {
        self.para(Some("Heading1"), 0, &[run(t, Fmt::default())]);
    }
    fn bullet(&mut self, runs: &[String]) {
        let mut all = vec![run("•\u{a0}\u{a0}", Fmt::default())];
        all.extend_from_slice(runs);
        self.para(None, 360, &all);
    }
    fn numbered(&mut self, i: usize, t: &str) {
        self.para(None, 360, &[run(&format!("{i}.\u{a0}"), Fmt::default()), run(t, Fmt::default())]);
    }
    /// Lopende tekst: regels die met "- " of "* " beginnen worden opsommingen.
    fn body_text(&mut self, s: &str) {
        let mut para = String::new();
        let flush = |doc: &mut Doc, p: &mut String| {
            if !p.trim().is_empty() {
                doc.text(p.trim());
            }
            p.clear();
        };
        for line in s.replace('\r', "").lines() {
            let l = line.trim();
            if let Some(item) = l.strip_prefix("- ").or_else(|| l.strip_prefix("* ")).or_else(|| l.strip_prefix("• ")) {
                flush(self, &mut para);
                self.bullet(&[run(&one_line(item), Fmt::default())]);
            } else if l.is_empty() {
                flush(self, &mut para);
            } else {
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(&l.replace("**", "").trim_start_matches('#').trim().to_string());
            }
        }
        flush(self, &mut para);
    }
    fn table(&mut self, header: [&str; 3], rows: &[[String; 3]]) {
        let border = "<w:top w:val=\"single\" w:sz=\"4\" w:color=\"C8C8C8\"/><w:left w:val=\"single\" w:sz=\"4\" w:color=\"C8C8C8\"/><w:bottom w:val=\"single\" w:sz=\"4\" w:color=\"C8C8C8\"/><w:right w:val=\"single\" w:sz=\"4\" w:color=\"C8C8C8\"/><w:insideH w:val=\"single\" w:sz=\"4\" w:color=\"C8C8C8\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:color=\"C8C8C8\"/>";
        let widths = [5200u32, 2000, 1800];
        let cell = |text: &str, w: u32, bold: bool| {
            format!(
                "<w:tc><w:tcPr><w:tcW w:w=\"{w}\" w:type=\"dxa\"/></w:tcPr><w:p>{}</w:p></w:tc>",
                run(text, Fmt { bold, ..Default::default() })
            )
        };
        let mut t = format!(
            "<w:tbl><w:tblPr><w:tblW w:w=\"9000\" w:type=\"dxa\"/><w:tblBorders>{border}</w:tblBorders><w:tblCellMar><w:top w:w=\"60\" w:type=\"dxa\"/><w:left w:w=\"100\" w:type=\"dxa\"/><w:bottom w:w=\"60\" w:type=\"dxa\"/><w:right w:w=\"100\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr><w:tblGrid><w:gridCol w:w=\"5200\"/><w:gridCol w:w=\"2000\"/><w:gridCol w:w=\"1800\"/></w:tblGrid><w:tr><w:trPr><w:tblHeader/></w:trPr>{}{}{}</w:tr>",
            cell(header[0], widths[0], true),
            cell(header[1], widths[1], true),
            cell(header[2], widths[2], true)
        );
        for r in rows {
            t.push_str(&format!("<w:tr>{}{}{}</w:tr>", cell(&r[0], widths[0], false), cell(&r[1], widths[1], false), cell(&r[2], widths[2], false)));
        }
        t.push_str("</w:tbl>");
        self.body.push_str(&t);
        self.text("");
    }
}

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="Calibri" w:cs="Calibri"/><w:sz w:val="22"/><w:szCs w:val="22"/><w:lang w:val="nl-BE"/></w:rPr></w:rPrDefault><w:pPrDefault><w:pPr><w:spacing w:after="120" w:line="276" w:lineRule="auto"/></w:pPr></w:pPrDefault></w:docDefaults>
<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:qFormat/></w:style>
<w:style w:type="paragraph" w:styleId="Title"><w:name w:val="Title"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:spacing w:after="80"/></w:pPr><w:rPr><w:b/><w:sz w:val="44"/><w:szCs w:val="44"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:basedOn w:val="Normal"/><w:next w:val="Normal"/><w:qFormat/><w:pPr><w:keepNext/><w:spacing w:before="360" w:after="120"/><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/><w:color w:val="1F3A5F"/><w:sz w:val="28"/><w:szCs w:val="28"/></w:rPr></w:style>
<w:style w:type="paragraph" w:styleId="Footer"><w:name w:val="footer"/><w:basedOn w:val="Normal"/><w:rPr><w:color w:val="6E6E6E"/><w:sz w:val="15"/></w:rPr></w:style>
</w:styles>"#;

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
<Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/>
<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"#;

const DOC_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/>
</Relationships>"#;

pub fn render_docx(n: &Notes, o: &DocxOptions) -> Vec<u8> {
    let profile = Profile::parse(&n.profile);
    let mut l = labels(profile, o.lang);
    if o.exam {
        l.questions = l.exam;
        l.key_terms = l.glossary;
    }
    let title = if n.title.trim().is_empty() { l.fallback_title.to_string() } else { one_line(&n.title) };
    let accent = parse_hex(&o.style.accent).unwrap_or_else(|| "1f3a5f".into()).to_uppercase();
    let accent_ref: &str = &accent;
    let mut d = Doc { body: String::new() };
    if let Some(h) = o.style.header.as_ref().filter(|h| !h.trim().is_empty()) {
        d.para(None, 0, &[run(&one_line(h), Fmt { color: Some("6E6E6E"), size: Some(17), ..Default::default() })]);
    }

    d.para(Some("Title"), 0, &[run(&title, Fmt::default())]);
    let mut meta = vec![if o.date.is_empty() { o.app_name.clone() } else { o.date.clone() }];
    if let Some(c) = o.credit.as_ref().filter(|c| !c.trim().is_empty()) {
        meta.push(one_line(c));
    }
    d.para(None, 0, &[run(&meta.join(" · "), Fmt { color: Some("6E6E6E"), size: Some(19), ..Default::default() })]);

    if !n.summary.trim().is_empty() {
        d.heading(l.summary);
        d.body_text(&n.summary);
    }
    let decisions: Vec<_> = n.decisions.iter().filter(|x| !x.trim().is_empty()).collect();
    if !decisions.is_empty() {
        d.heading(l.decisions);
        for x in decisions {
            d.bullet(&[run(&one_line(x), Fmt::default())]);
        }
    }
    let actions: Vec<_> = n.action_items.iter().filter(|a| !a.task.trim().is_empty()).collect();
    if !actions.is_empty() {
        d.heading(l.action_items);
        let dash = |x: &str| if x.trim().is_empty() { "–".to_string() } else { one_line(x) };
        let rows: Vec<[String; 3]> = actions.iter().map(|a| [one_line(&a.task), dash(&a.owner), dash(&a.deadline)]).collect();
        d.table([l.col_task, l.col_owner, l.col_deadline], &rows);
    }
    let terms: Vec<_> = n.key_terms.iter().filter(|t| !t.term.trim().is_empty()).collect();
    if !terms.is_empty() {
        d.heading(l.key_terms);
        for t in terms {
            d.bullet(&[run(&one_line(&t.term), Fmt { bold: true, ..Default::default() }), run(&format!(": {}", one_line(&t.explanation)), Fmt::default())]);
        }
    }
    for sec in &n.sections {
        if sec.heading.trim().is_empty() && sec.content.trim().is_empty() {
            continue;
        }
        let h = one_line(&sec.heading);
        d.heading(if h.is_empty() { "–" } else { &h });
        d.body_text(&sec.content);
    }
    let own: Vec<_> = n.own_notes.iter().filter(|x| !x.text.trim().is_empty()).collect();
    if !own.is_empty() {
        d.heading(l.own_notes);
        for x in own {
            let mut runs = vec![];
            if let Some(at) = x.at_ms {
                runs.push(run(&format!("{}  ", clock(at)), Fmt { bold: true, color: Some(accent_ref), ..Default::default() }));
            }
            runs.push(run(&one_line(&x.text), Fmt::default()));
            d.bullet(&runs);
        }
    }
    let highlights: Vec<_> = n.highlights.iter().filter(|h| !h.text.trim().is_empty()).collect();
    if !highlights.is_empty() {
        d.heading(l.highlights);
        for h in highlights {
            d.bullet(&[run(&format!("{}  ", clock(h.at_ms)), Fmt { bold: true, color: Some(accent_ref), ..Default::default() }), run(&one_line(&h.text), Fmt::default())]);
        }
    }
    let quotes: Vec<_> = n.quotes.iter().filter(|q| !q.quote.trim().is_empty()).collect();
    if !quotes.is_empty() {
        d.heading(l.quotes);
        for q in quotes {
            let mut runs = vec![run(&format!("“{}”", one_line(&q.quote)), Fmt { italic: true, ..Default::default() })];
            if !q.context.trim().is_empty() {
                runs.push(run(&format!(" — {}", one_line(&q.context)), Fmt { color: Some("6E6E6E"), ..Default::default() }));
            }
            d.para(None, 360, &runs);
        }
    }
    let questions: Vec<_> = n.questions.iter().filter(|q| !q.question.trim().is_empty()).collect();
    if !questions.is_empty() {
        d.heading(l.questions);
        for (i, q) in questions.iter().enumerate() {
            d.numbered(i + 1, &one_line(&q.question));
        }
        d.heading(l.answers);
        for (i, q) in questions.iter().enumerate() {
            d.numbered(i + 1, &one_line(&q.answer));
        }
    }
    let unclear: Vec<_> = n.unclear.iter().filter(|u| !u.trim().is_empty()).collect();
    if !unclear.is_empty() {
        d.heading(l.unclear);
        if let Some(intro) = l.unclear_intro {
            d.text(intro);
        }
        for u in unclear {
            d.bullet(&[run(&one_line(u), Fmt::default())]);
        }
    }

    let mut parts: Vec<String> = vec![];
    if let Some(f) = o.style.footer.as_ref().filter(|f| !f.trim().is_empty()) {
        parts.push(one_line(f));
    }
    if let Some(c) = o.credit.as_ref().filter(|c| !c.trim().is_empty()) {
        parts.push(one_line(c));
    }
    parts.push(l.made_with.to_string());
    parts.push(l.disclaimer.to_string());
    let footer_text = parts.join(" · ");
    const NS: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"";
    let document = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:document {NS}><w:body>{}<w:sectPr><w:footerReference w:type=\"default\" r:id=\"rId2\"/><w:pgSz w:w=\"11906\" w:h=\"16838\"/><w:pgMar w:top=\"1304\" w:right=\"1304\" w:bottom=\"1474\" w:left=\"1304\" w:header=\"708\" w:footer=\"567\" w:gutter=\"0\"/></w:sectPr></w:body></w:document>",
        d.body
    );
    let footer = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:ftr {NS}><w:p><w:pPr><w:pStyle w:val=\"Footer\"/></w:pPr>{}</w:p></w:ftr>",
        run(&footer_text, Fmt::default())
    );
    let core = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title><dc:creator>{}</dc:creator><dc:description>{}</dc:description><dc:language>{}</dc:language></cp:coreProperties>",
        esc(&title),
        esc(o.credit.as_deref().filter(|c| !c.trim().is_empty()).unwrap_or(&o.app_name)),
        esc(l.made_with),
        o.lang.code()
    );
    let mut styles = STYLES.replace("1F3A5F", &accent).replace("nl-BE", o.lang.locale());
    if o.lang.rtl() {
        // Arabisch: alinea's en tekst van rechts naar links.
        let loc = o.lang.locale();
        styles = styles
            .replace(&format!("<w:lang w:val=\"{loc}\"/>"), &format!("<w:rtl/><w:lang w:val=\"{loc}\" w:bidi=\"{loc}\"/>"))
            .replace("<w:pPrDefault><w:pPr><w:spacing", "<w:pPrDefault><w:pPr><w:bidi/><w:spacing");
    }
    if !o.style.sans {
        styles = styles.replace("Calibri", "Cambria");
    }
    zip_stored(&[
        ("[Content_Types].xml", CONTENT_TYPES.as_bytes().to_vec()),
        ("_rels/.rels", ROOT_RELS.as_bytes().to_vec()),
        ("word/document.xml", document.into_bytes()),
        ("word/_rels/document.xml.rels", DOC_RELS.as_bytes().to_vec()),
        ("word/styles.xml", styles.into_bytes()),
        ("word/footer1.xml", footer.into_bytes()),
        ("docProps/core.xml", core.into_bytes()),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::*;

    #[test]
    fn crc_matches_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn escapes_xml_and_control_chars() {
        assert_eq!(esc("a<b>&\"c\u{1}\td"), "a&lt;b&gt;&amp;&quot;c d");
    }

    #[test]
    fn docx_is_a_zip_with_the_content() {
        let n = Notes {
            profile: "employee".into(),
            title: "Teamoverleg <Q4>".into(),
            summary: "We bespraken de planning.\n- punt één\n- punt twee".into(),
            decisions: vec!["Release op 1 december".into()],
            action_items: vec![ActionItem { task: "Demo maken".into(), owner: "Sara".into(), deadline: "".into() }],
            highlights: vec![Highlight { at_ms: 125_000, text: "Dit komt op het examen.".into() }],
            ..Default::default()
        };
        let bytes = render_docx(&n, &DocxOptions { credit: Some("Jan".into()), date: "26 November 2026".into(), lang: Lang::En, ..Default::default() });
        assert_eq!(&bytes[..4], b"PK\x03\x04");
        assert_eq!(&bytes[bytes.len() - 22..bytes.len() - 18], b"PK\x05\x06");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("word/document.xml"));
        assert!(text.contains("Teamoverleg &lt;Q4&gt;"));
        assert!(text.contains("Action items") && text.contains("Demo maken") && text.contains("Sara"));
        assert!(text.contains("02:05"), "tijd bij gemarkeerd moment");
        assert!(text.contains("Made with Observer by Ilias Belkhou"));
        assert!(text.contains("punt twee"));
    }

    #[test]
    fn arabic_word_is_right_to_left() {
        let n = Notes { title: "الشبكات".into(), summary: "ملخص".into(), ..Default::default() };
        let bytes = render_docx(&n, &DocxOptions { lang: Lang::Ar, ..Default::default() });
        let styles = String::from_utf8_lossy(&bytes).to_string();
        assert!(styles.contains("<w:bidi/>") && styles.contains("w:bidi=\"ar-SA\""));
    }
}
