//! Leerstof naar een nette PDF, via Typst (werkt identiek op macOS en Windows).
//! Alle tekst van het model gaat als *string* de Typst-code in, nooit als markup,
//! zodat tekens als # $ * _ @ de opmaak niet kunnen breken of code kunnen uitvoeren.
use crate::{
    error::*,
    formats::clock,
    notes::Notes,
    profile::{labels, Lang, Profile},
    templates::Style,
};
use typst_as_lib::{typst_kit_options::TypstKitFontOptions, TypstEngine};

pub struct Logo {
    /// "png", "jpg" of "svg"
    pub ext: String,
    pub bytes: Vec<u8>,
}

pub struct PdfOptions {
    /// Naam van de app (bovenaan als er geen datum is).
    pub app_name: String,
    /// Naam van de gebruiker, bv. "Jan Peeters".
    pub credit: Option<String>,
    /// Datumtekst, bv. "25 november 2026".
    pub date: String,
    pub logo: Option<Logo>,
    /// Taal van de koppen en vaste teksten.
    pub lang: Lang,
    /// Opmaak uit een sjabloon.
    pub style: Style,
    /// Studiegids: vragen heten dan "Proefexamen", begrippen "Begrippenlijst".
    pub exam: bool,
}

impl Default for PdfOptions {
    fn default() -> Self {
        Self {
            app_name: "Observer".into(),
            credit: None,
            date: String::new(),
            logo: None,
            lang: Lang::Nl,
            style: Style::default(),
            exam: false,
        }
    }
}

/// Zet tekst om naar een Typst-stringliteral.
fn lit(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => {}
            '\t' => out.push(' '),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Haalt Markdown-achtige tekens weg die modellen graag toevoegen.
fn clean_inline(s: &str) -> String {
    s.replace("**", "").replace("__", "").replace('`', "").trim().to_string()
}

/// Zet vrije tekst om naar Typst-markup: alinea's en opsommingen.
fn body(s: &str) -> String {
    let mut out = String::new();
    let mut para: Vec<String> = Vec::new();
    let flush = |para: &mut Vec<String>, out: &mut String| {
        if !para.is_empty() {
            out.push_str(&format!("#{}\n\n", lit(&para.join(" "))));
            para.clear();
        }
    };
    for line in s.lines() {
        let t = line.trim();
        if t.is_empty() {
            flush(&mut para, &mut out);
        } else if let Some(item) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")).or_else(|| t.strip_prefix("• ")) {
            flush(&mut para, &mut out);
            out.push_str(&format!("- #{}\n", lit(&clean_inline(item))));
        } else {
            if out.ends_with('\n') && out.contains("- #") && para.is_empty() && !out.ends_with("\n\n") {
                out.push('\n'); // lijst netjes afsluiten
            }
            para.push(clean_inline(t.trim_start_matches('#').trim()));
        }
    }
    flush(&mut para, &mut out);
    out
}

fn build_source(n: &Notes, o: &PdfOptions) -> String {
    let profile = Profile::parse(&n.profile);
    let mut l = labels(profile, o.lang);
    if o.exam {
        l.questions = l.exam;
        l.key_terms = l.glossary;
    }
    let title = if n.title.trim().is_empty() { l.fallback_title } else { n.title.trim() };
    // Het document is van de gebruiker; de voettekst vermeldt alleen waarmee het gemaakt is.
    let mut parts: Vec<String> = vec![];
    if let Some(f) = o.style.footer.as_ref().filter(|f| !f.trim().is_empty()) {
        parts.push(f.trim().to_string());
    }
    if let Some(c) = o.credit.as_ref().filter(|c| !c.trim().is_empty()) {
        parts.push(c.trim().to_string());
    }
    parts.push(l.made_with.to_string());
    parts.push(l.disclaimer.to_string());
    let footer = parts.join(" · ");
    // Kleur komt alleen als gecontroleerde hex in de code (zie templates::parse_hex).
    let accent = crate::templates::parse_hex(&o.style.accent).unwrap_or_else(|| "1f3a5f".into());
    // Arabisch: lettertypes met Arabische tekens (die van het systeem); typst zet de richting zelf op rtl.
    let font = if o.lang.rtl() {
        r#"("Arial", "Segoe UI", "Tahoma", "Geeza Pro", "Noto Naskh Arabic", "Noto Sans Arabic", "DejaVu Sans", "Libertinus Serif")"#
    } else if o.style.sans {
        r#"("Arial", "Helvetica", "Liberation Sans", "DejaVu Sans", "Libertinus Serif")"#
    } else {
        r#""Libertinus Serif""#
    };
    let header = match o.style.header.as_ref().filter(|h| !h.trim().is_empty()) {
        Some(h) => format!("header: [#set text(size: 8pt, fill: luma(110)); #{} #h(1fr)],", lit(h.trim())),
        None => String::new(),
    };
    let mut s = String::new();
    s.push_str(&format!(
        r##"#set document(title: {title_lit})
#set page(paper: "a4", margin: (x: 2.3cm, top: 2.3cm, bottom: 2.6cm),
  {header}
  footer: context [
    #set text(size: 7.5pt, fill: luma(110))
    #{footer_lit}
    #h(1fr)
    #counter(page).display()
  ])
#set text(font: {font}, size: 11pt, lang: "{lang}")
#set par(justify: false, leading: 0.7em, spacing: 1em)
#show heading.where(level: 1): set text(size: 22pt, weight: "bold")
#show heading.where(level: 2): it => block(above: 1.6em, below: 0.7em, text(size: 14pt, weight: "bold", fill: rgb("#{accent}"), it.body))
#set list(indent: 0.6em, body-indent: 0.6em)
#set enum(indent: 0.6em, body-indent: 0.6em)
"##,
        title_lit = lit(title),
        footer_lit = lit(&footer),
        lang = o.lang.code(),
        font = font,
        header = header,
        accent = accent,
    ));
    s.push_str("#{ set text(size: 9.5pt, fill: luma(110)); ");
    if o.logo.is_some() {
        let name = match o.logo.as_ref().map(|l| l.ext.as_str()).unwrap_or("png") {
            "svg" => "logo.svg",
            "jpg" | "jpeg" => "logo.jpg",
            _ => "logo.png",
        };
        s.push_str(&format!("box(image(\"{name}\", height: 1.1cm)); h(0.6em); "));
    }
    s.push_str(&format!("{} }}\n\n", lit_as_call(&if o.date.is_empty() { o.app_name.clone() } else { o.date.clone() })));
    s.push_str(&format!("= #{}\n\n", lit(title)));

    let h2 = |s: &mut String, text: &str| s.push_str(&format!("== #{}\n", lit(text)));

    if !n.summary.trim().is_empty() {
        h2(&mut s, l.summary);
        s.push_str(&body(&n.summary));
    }
    let decisions: Vec<&String> = n.decisions.iter().filter(|d| !d.trim().is_empty()).collect();
    if !decisions.is_empty() {
        h2(&mut s, l.decisions);
        for d in decisions {
            s.push_str(&format!("- #{}\n", lit(&clean_inline(d))));
        }
        s.push('\n');
    }
    let actions: Vec<_> = n.action_items.iter().filter(|a| !a.task.trim().is_empty()).collect();
    if !actions.is_empty() {
        h2(&mut s, l.action_items);
        s.push_str("#table(columns: (1fr, auto, auto), inset: 6pt, stroke: 0.5pt + luma(200),\n");
        s.push_str(&format!(
            "  table.header([*#{}*], [*#{}*], [*#{}*]),\n",
            lit(l.col_task),
            lit(l.col_owner),
            lit(l.col_deadline)
        ));
        for a in actions {
            let dash = |x: &str| if x.trim().is_empty() { "–".to_string() } else { clean_inline(x) };
            s.push_str(&format!(
                "  [#{}], [#{}], [#{}],\n",
                lit(&clean_inline(&a.task)),
                lit(&dash(&a.owner)),
                lit(&dash(&a.deadline))
            ));
        }
        s.push_str(")\n\n");
    }
    if !n.key_terms.is_empty() {
        h2(&mut s, l.key_terms);
        for t in &n.key_terms {
            if t.term.trim().is_empty() {
                continue;
            }
            s.push_str(&format!("- #strong[#{}]: #{}\n", lit(&clean_inline(&t.term)), lit(&clean_inline(&t.explanation))));
        }
        s.push('\n');
    }
    for sec in &n.sections {
        if sec.heading.trim().is_empty() && sec.content.trim().is_empty() {
            continue;
        }
        h2(&mut s, &clean_inline(&sec.heading));
        s.push_str(&body(&sec.content));
    }
    let own: Vec<_> = n.own_notes.iter().filter(|x| !x.text.trim().is_empty()).collect();
    if !own.is_empty() {
        h2(&mut s, l.own_notes);
        for x in own {
            match x.at_ms {
                Some(at) => s.push_str(&format!("- #text(fill: rgb(\"#{accent}\"), weight: \"bold\")[#{}] #h(0.4em) #{}\n", lit(&clock(at)), lit(&clean_inline(&x.text)))),
                None => s.push_str(&format!("- #{}\n", lit(&clean_inline(&x.text)))),
            }
        }
        s.push('\n');
    }
    let highlights: Vec<_> = n.highlights.iter().filter(|h| !h.text.trim().is_empty()).collect();
    if !highlights.is_empty() {
        h2(&mut s, l.highlights);
        for h in highlights {
            s.push_str(&format!(
                "- #text(fill: rgb(\"#{accent}\"), weight: \"bold\")[#{}] #h(0.4em) #{}\n",
                lit(&clock(h.at_ms)),
                lit(&clean_inline(&h.text))
            ));
        }
        s.push('\n');
    }
    let quotes: Vec<_> = n.quotes.iter().filter(|q| !q.quote.trim().is_empty()).collect();
    if !quotes.is_empty() {
        h2(&mut s, l.quotes);
        for q in quotes {
            let attribution = if q.context.trim().is_empty() {
                "none".to_string()
            } else {
                lit(&clean_inline(&q.context))
            };
            s.push_str(&format!(
                "#quote(block: true, attribution: {attribution})[#{}]\n",
                lit(&clean_inline(&q.quote))
            ));
        }
        s.push('\n');
    }
    if !n.questions.is_empty() {
        s.push_str("#pagebreak(weak: true)\n");
        h2(&mut s, l.questions);
        for q in &n.questions {
            s.push_str(&format!("+ #{}\n", lit(&clean_inline(&q.question))));
        }
        s.push_str("\n#v(1em)\n");
        h2(&mut s, l.answers);
        for q in &n.questions {
            s.push_str(&format!("+ #{}\n", lit(&clean_inline(&q.answer))));
        }
        s.push('\n');
    }
    let unclear: Vec<&String> = n.unclear.iter().filter(|u| !u.trim().is_empty()).collect();
    if !unclear.is_empty() {
        h2(&mut s, l.unclear);
        if let Some(intro) = l.unclear_intro {
            s.push_str(&format!("#{}\n\n", lit(intro)));
        }
        for u in unclear {
            s.push_str(&format!("- #{}\n", lit(&clean_inline(u))));
        }
    }
    s
}

/// `lit` voor gebruik binnen een codeblok (zonder voorafgaande '#').
fn lit_as_call(s: &str) -> String {
    lit(s)
}

pub fn render_pdf(notes: &Notes, opts: &PdfOptions) -> Result<Vec<u8>> {
    let source = build_source(notes, opts);
    let mut builder = TypstEngine::builder()
        .main_file(source)
        .search_fonts_with(TypstKitFontOptions::default().include_system_fonts(opts.lang.rtl()).include_embedded_fonts(true));
    let engine = if let Some(logo) = &opts.logo {
        let name: &'static str = match logo.ext.as_str() {
            "svg" => "logo.svg",
            "jpg" | "jpeg" => "logo.jpg",
            _ => "logo.png",
        };
        builder = builder.with_static_file_resolver([(name, logo.bytes.clone())]);
        builder.build()
    } else {
        builder.build()
    };
    let doc = engine
        .compile()
        .output
        .map_err(|e| Error::Msg(format!("PDF maken mislukt: {e}")))?;
    typst_pdf::pdf(&doc, &Default::default()).map_err(|e| Error::Msg(format!("PDF schrijven mislukt: {e:?}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::*;

    fn sample() -> Notes {
        Notes {
            title: "Netwerken: IP & #hashtags $5 *ster* _onder_ @x <b>".into(),
            summary: "Een **korte** samenvatting met `code` en \"quotes\" en \\ backslash.\n\nTweede alinea.".into(),
            key_terms: vec![KeyTerm { term: "IP-adres".into(), explanation: "Uniek adres #1 van een apparaat".into() }],
            sections: vec![Section {
                heading: "Basis".into(),
                content: "Inleiding\n- punt één\n- punt twee met $ en [haakjes]\nNog een zin.".into(),
            }],
            questions: vec![Question { question: "Wat is IP?".into(), answer: "Een protocol.".into() }],
            unclear: vec!["Het woord 'subnet' klonk als 'sub net'".into()],
            ..Default::default()
        }
    }

    #[test]
    fn literal_escaping() {
        assert_eq!(lit("a\"b\\c\nd"), "\"a\\\"b\\\\c\\nd\"");
    }

    #[test]
    fn renders_valid_pdf_with_hostile_text() {
        let pdf = render_pdf(&sample(), &PdfOptions::default()).expect("render");
        assert!(pdf.starts_with(b"%PDF-"));
        assert!(pdf.len() > 5_000);
    }

    #[test]
    fn employee_notes_with_actions_and_quotes_render_in_english() {
        let n = Notes {
            profile: "employee".into(),
            title: "Sprint review".into(),
            summary: "We reviewed the sprint.".into(),
            decisions: vec!["Release on Friday".into(), " ".into()],
            action_items: vec![
                ActionItem { task: "Fix login #bug".into(), owner: "Sam".into(), deadline: "".into() },
                ActionItem { task: "".into(), owner: "x".into(), deadline: "y".into() },
            ],
            quotes: vec![Quote { quote: "Ship it \"now\" $".into(), context: "".into() }],
            highlights: vec![Highlight { at_ms: 125_000, text: "Remember #this [x] \\ ok".into() }],
            unclear: vec!["Budget?".into()],
            ..Default::default()
        };
        let src = build_source(&n, &PdfOptions { lang: Lang::En, credit: Some("Jan".into()), ..Default::default() });
        assert!(src.contains("Action items") && src.contains("Decisions") && src.contains("Open questions"));
        assert!(!src.contains("These points were unclear"), "werknemer heeft geen intro");
        assert!(src.contains("Made with Observer by Ilias Belkhou"));
        assert!(src.contains("lang: \"en\""));
        let pdf = render_pdf(&n, &PdfOptions { lang: Lang::En, ..Default::default() }).expect("render");
        assert!(pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn arabic_renders_right_to_left() {
        let n = Notes { title: "الشبكات".into(), summary: "هذا ملخص قصير للدرس.".into(), ..Default::default() };
        let src = build_source(&n, &PdfOptions { lang: Lang::Ar, ..Default::default() });
        assert!(src.contains("lang: \"ar\"") && src.contains("ملخص"));
        let pdf = render_pdf(&n, &PdfOptions { lang: Lang::Ar, ..Default::default() }).expect("render");
        assert!(pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn teacher_gets_test_questions_heading() {
        let n = Notes { profile: "teacher".into(), questions: vec![Question { question: "Q".into(), answer: "A".into() }], summary: "S".into(), ..Default::default() };
        let src = build_source(&n, &PdfOptions::default());
        assert!(src.contains("Toetsvragen") && !src.contains("Oefenvragen"));
    }

    #[test]
    fn template_style_and_exam_render() {
        use crate::templates::Style;
        let n = Notes {
            summary: "S".into(),
            key_terms: vec![KeyTerm { term: "T".into(), explanation: "E".into() }],
            questions: vec![Question { question: "Q".into(), answer: "A".into() }],
            own_notes: vec![OwnNote { at_ms: Some(61_000), text: "eigen #notitie".into() }, OwnNote { at_ms: None, text: "achteraf".into() }],
            ..Default::default()
        };
        let o = PdfOptions {
            style: Style { accent: "b91c1c".into(), sans: true, header: Some("Hogeschool \"X\" #1".into()), footer: Some("Vak: Netwerken".into()) },
            exam: true,
            ..Default::default()
        };
        let src = build_source(&n, &o);
        assert!(src.contains("rgb(\"#b91c1c\")") && src.contains("Arial"));
        assert!(src.contains("Proefexamen") && src.contains("Begrippenlijst") && src.contains("Eigen notities"));
        assert!(src.contains("Vak: Netwerken · Gemaakt met Observer"));
        let pdf = render_pdf(&n, &o).expect("render met sjabloon");
        assert!(pdf.starts_with(b"%PDF-"));
        // Een kapotte kleur komt nooit in de code terecht.
        let bad = PdfOptions { style: Style { accent: "\"); evil(".into(), ..Default::default() }, ..Default::default() };
        assert!(build_source(&n, &bad).contains("#1f3a5f"));
    }

    #[test]
    fn minimal_and_empty_notes_render() {
        let pdf = render_pdf(&Notes::default(), &PdfOptions::default()).expect("render");
        assert!(pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn renders_with_logo_and_credit() {
        let png = include_bytes!("../../assets/logo.png").to_vec();
        let o = PdfOptions {
            credit: Some("Gemaakt door een student".into()),
            date: "25 november 2026".into(),
            logo: Some(Logo { ext: "png".into(), bytes: png }),
            ..Default::default()
        };
        let pdf = render_pdf(&sample(), &o).expect("render");
        assert!(pdf.starts_with(b"%PDF-"));
    }
}
