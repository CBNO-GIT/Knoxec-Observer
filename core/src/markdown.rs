//! Leerstof als Markdown-bestand (.md), handig voor Obsidian, Notion of Git.
use crate::{
    notes::Notes,
    profile::{labels, Lang, Profile},
};

pub struct MarkdownOptions {
    pub app_name: String,
    pub credit: Option<String>,
    /// Leesbare datum, bv. "25 november 2026".
    pub date: String,
    /// ISO-datum voor de frontmatter, bv. "2026-11-25".
    pub date_iso: String,
    pub frontmatter: bool,
    /// Taal van de koppen en vaste teksten.
    pub lang: Lang,
    /// Studiegids: vragen heten dan "Proefexamen", begrippen "Begrippenlijst".
    pub exam: bool,
}

impl Default for MarkdownOptions {
    fn default() -> Self {
        Self {
            app_name: "Observer".into(),
            credit: None,
            date: String::new(),
            date_iso: String::new(),
            frontmatter: true,
            lang: Lang::Nl,
            exam: false,
        }
    }
}

/// Een JSON-string is ook een geldige YAML-string: veilig voor titels met ':' of '"'.
fn yaml_str(s: &str) -> String {
    serde_json::to_string(s.trim()).unwrap_or_else(|_| "\"\"".into())
}

fn one_line(s: &str) -> String {
    s.replace("**", "").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Zorgt dat tekst van het model de structuur van het bestand niet kan breken:
/// geen eigen kopjes, geen vreemde regeleinden.
fn body(s: &str) -> String {
    s.replace('\r', "")
        .lines()
        .map(|l| {
            let t = l.trim_end();
            if t.trim_start().starts_with('#') {
                t.trim_start().trim_start_matches('#').trim().to_string()
            } else {
                t.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

pub fn render_markdown(n: &Notes, o: &MarkdownOptions) -> String {
    let profile = Profile::parse(&n.profile);
    let mut l = labels(profile, o.lang);
    if o.exam {
        l.questions = l.exam;
        l.key_terms = l.glossary;
    }
    let title = if n.title.trim().is_empty() { l.fallback_title } else { n.title.trim() };
    let mut s = String::new();

    if o.frontmatter {
        s.push_str("---\n");
        s.push_str(&format!("title: {}\n", yaml_str(title)));
        if !o.date_iso.is_empty() {
            s.push_str(&format!("date: {}\n", o.date_iso));
        }
        s.push_str(&format!("source: {}\n", yaml_str(&o.app_name)));
        s.push_str(&format!("type: {}\n", profile.id()));
        s.push_str("---\n\n");
    }

    s.push_str(&format!("# {}\n\n", one_line(title)));
    let mut meta: Vec<String> = vec![];
    if !o.date.is_empty() {
        meta.push(o.date.clone());
    }
    if let Some(c) = o.credit.as_ref().filter(|c| !c.trim().is_empty()) {
        meta.push(one_line(c));
    }
    if !meta.is_empty() {
        s.push_str(&format!("*{}*\n\n", meta.join(" · ")));
    }

    if !n.summary.trim().is_empty() {
        s.push_str(&format!("## {}\n\n{}\n\n", l.summary, body(&n.summary)));
    }
    let decisions: Vec<_> = n.decisions.iter().filter(|d| !d.trim().is_empty()).collect();
    if !decisions.is_empty() {
        s.push_str(&format!("## {}\n\n", l.decisions));
        for d in decisions {
            s.push_str(&format!("- {}\n", one_line(d)));
        }
        s.push('\n');
    }
    let actions: Vec<_> = n.action_items.iter().filter(|a| !a.task.trim().is_empty()).collect();
    if !actions.is_empty() {
        s.push_str(&format!("## {}\n\n", l.action_items));
        s.push_str(&format!("| {} | {} | {} |\n|---|---|---|\n", l.col_task, l.col_owner, l.col_deadline));
        let cell = |x: &str| {
            let v = one_line(x).replace('|', "\\|");
            if v.is_empty() { "–".to_string() } else { v }
        };
        for a in actions {
            s.push_str(&format!("| {} | {} | {} |\n", cell(&a.task), cell(&a.owner), cell(&a.deadline)));
        }
        s.push('\n');
    }
    let terms: Vec<_> = n.key_terms.iter().filter(|t| !t.term.trim().is_empty()).collect();
    if !terms.is_empty() {
        s.push_str(&format!("## {}\n\n", l.key_terms));
        for t in terms {
            s.push_str(&format!("- **{}**: {}\n", one_line(&t.term), one_line(&t.explanation)));
        }
        s.push('\n');
    }
    for sec in &n.sections {
        if sec.heading.trim().is_empty() && sec.content.trim().is_empty() {
            continue;
        }
        let h = one_line(&sec.heading);
        s.push_str(&format!("## {}\n\n{}\n\n", if h.is_empty() { "–".into() } else { h }, body(&sec.content)));
    }
    let own: Vec<_> = n.own_notes.iter().filter(|x| !x.text.trim().is_empty()).collect();
    if !own.is_empty() {
        s.push_str(&format!("## {}\n\n", l.own_notes));
        for x in own {
            match x.at_ms {
                Some(at) => s.push_str(&format!("- **{}** {}\n", crate::formats::clock(at), one_line(&x.text))),
                None => s.push_str(&format!("- {}\n", one_line(&x.text))),
            }
        }
        s.push('\n');
    }
    let highlights: Vec<_> = n.highlights.iter().filter(|h| !h.text.trim().is_empty()).collect();
    if !highlights.is_empty() {
        s.push_str(&format!("## {}\n\n", l.highlights));
        for h in highlights {
            s.push_str(&format!("- **{}** {}\n", crate::formats::clock(h.at_ms), one_line(&h.text)));
        }
        s.push('\n');
    }
    let quotes: Vec<_> = n.quotes.iter().filter(|q| !q.quote.trim().is_empty()).collect();
    if !quotes.is_empty() {
        s.push_str(&format!("## {}\n\n", l.quotes));
        for q in quotes {
            s.push_str(&format!("> {}\n", one_line(&q.quote)));
            if !q.context.trim().is_empty() {
                s.push_str(&format!(">\n> — {}\n", one_line(&q.context)));
            }
            s.push('\n');
        }
    }
    if !n.questions.is_empty() {
        s.push_str(&format!("## {}\n\n", l.questions));
        for (i, q) in n.questions.iter().enumerate() {
            s.push_str(&format!("{}. {}\n", i + 1, one_line(&q.question)));
        }
        s.push_str(&format!("\n## {}\n\n", l.answers));
        for (i, q) in n.questions.iter().enumerate() {
            s.push_str(&format!("{}. {}\n", i + 1, one_line(&q.answer)));
        }
        s.push('\n');
    }
    let unclear: Vec<_> = n.unclear.iter().filter(|u| !u.trim().is_empty()).collect();
    if !unclear.is_empty() {
        s.push_str(&format!("## {}\n\n", l.unclear));
        if let Some(intro) = l.unclear_intro {
            s.push_str(&format!("{intro}\n\n"));
        }
        for u in unclear {
            s.push_str(&format!("- {}\n", one_line(u)));
        }
        s.push('\n');
    }
    s.push_str(&format!("---\n*{} · {}*\n", l.made_with, l.disclaimer));
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::*;

    fn sample() -> Notes {
        Notes {
            title: "Netwerken: \"IP\" & meer".into(),
            summary: "Korte samenvatting.\n# Valse kop van het model".into(),
            key_terms: vec![KeyTerm { term: "**IP**".into(), explanation: "Een\nadres".into() }],
            sections: vec![Section { heading: "Basis".into(), content: "Intro\n- punt 1\n- punt 2\n## Nog een valse kop".into() }],
            questions: vec![
                Question { question: "Wat is IP?".into(), answer: "Een adres.".into() },
                Question { question: "Wat is DNS?".into(), answer: "Namen naar IP.".into() },
            ],
            unclear: vec!["Woord 'gateway' onzeker".into()],
            ..Default::default()
        }
    }

    #[test]
    fn full_document_structure() {
        let o = MarkdownOptions { date: "25 november 2026".into(), date_iso: "2026-11-25".into(), credit: Some("Student".into()), ..Default::default() };
        let md = render_markdown(&sample(), &o);
        assert!(md.starts_with("---\ntitle: \"Netwerken: \\\"IP\\\" & meer\"\ndate: 2026-11-25\nsource: \"Observer\"\ntype: student\n---\n"));
        assert!(md.contains("# Netwerken: \"IP\" & meer\n"));
        assert!(md.contains("*25 november 2026 · Student*"));
        assert!(md.contains("- **IP**: Een adres\n"));
        assert!(md.contains("## Oefenvragen\n\n1. Wat is IP?\n2. Wat is DNS?\n"));
        assert!(md.contains("## Antwoorden\n\n1. Een adres.\n2. Namen naar IP.\n"));
        assert!(md.contains("- punt 1\n- punt 2"));
        assert!(md.contains("## Controleer dit nog"));
        assert!(md.trim_end().ends_with("Gemaakt met Observer van Ilias Belkhou · Automatisch gemaakt uit een transcript. Controleer de inhoud.*"));
    }

    #[test]
    fn model_cannot_inject_headings() {
        let md = render_markdown(&sample(), &MarkdownOptions { frontmatter: false, ..Default::default() });
        assert!(!md.contains("# Valse kop"));
        assert!(!md.contains("## Nog een valse kop"));
        assert!(md.contains("Valse kop van het model"));
        assert!(!md.starts_with("---"));
        // Precies de verwachte kopjes
        let headings: Vec<&str> = md.lines().filter(|l| l.starts_with('#')).collect();
        assert_eq!(headings, vec!["# Netwerken: \"IP\" & meer", "## Samenvatting", "## Kernbegrippen", "## Basis", "## Oefenvragen", "## Antwoorden", "## Controleer dit nog"]);
    }

    #[test]
    fn employee_notes_in_english() {
        let n = Notes {
            profile: "employee".into(),
            title: "Weekly".into(),
            summary: "Short.".into(),
            decisions: vec!["Go live Monday".into()],
            action_items: vec![ActionItem { task: "Update | docs".into(), owner: "".into(), deadline: "Friday".into() }],
            quotes: vec![Quote { quote: "We ship.".into(), context: "Lead".into() }],
            unclear: vec!["Budget".into()],
            ..Default::default()
        };
        let md = render_markdown(&n, &MarkdownOptions { lang: Lang::En, frontmatter: false, ..Default::default() });
        assert!(md.contains("## Decisions\n\n- Go live Monday\n"));
        assert!(md.contains("| Task | Owner | Deadline |"));
        assert!(md.contains("| Update \\| docs | – | Friday |"), "{md}");
        assert!(md.contains("> We ship.\n>\n> — Lead\n"));
        assert!(md.contains("## Open questions\n\n- Budget"));
        assert!(md.contains("Made with Observer by Ilias Belkhou"));
    }

    #[test]
    fn empty_notes_are_fine() {
        let md = render_markdown(&Notes::default(), &MarkdownOptions::default());
        assert!(md.contains("# Leerstof"));
    }
}
