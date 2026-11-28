//! Vakdossier: alle lessen van één vak samen tot een studiegids met overzicht,
//! begrippenlijst en proefexamen. De begrippenlijst wordt zonder AI samengevoegd
//! (dus niets verzonnen); het overzicht en het proefexamen maakt het lokale taalmodel.
use crate::{
    error::*,
    notes::{KeyTerm, Notes, NotesOptions, Question, Section},
    ollama::Llm,
};
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Eén les als bron voor de studiegids.
#[derive(Debug, Clone)]
pub struct LessonInput {
    pub title: String,
    pub created_ms: u64,
    pub notes: Notes,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct GlossaryEntry {
    pub term: String,
    pub explanation: String,
    /// Titels van de lessen waarin het begrip voorkwam.
    pub lessons: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct GuideLesson {
    pub title: String,
    pub created_ms: u64,
    pub summary: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct StudyGuide {
    pub subject: String,
    pub created_ms: u64,
    pub overview: String,
    pub lessons: Vec<GuideLesson>,
    pub glossary: Vec<GlossaryEntry>,
    pub exam: Vec<Question>,
    /// Lessen zonder leerstof (alleen transcript): niet meegenomen.
    #[serde(default)]
    pub skipped: Vec<String>,
}

fn key(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Begrippen van alle lessen samenvoegen. Hetzelfde begrip in meerdere lessen = één regel.
pub fn merge_glossary(lessons: &[LessonInput]) -> Vec<GlossaryEntry> {
    let mut out: Vec<GlossaryEntry> = Vec::new();
    for l in lessons {
        for KeyTerm { term, explanation } in &l.notes.key_terms {
            let (t, e) = (term.trim(), explanation.trim());
            if t.is_empty() {
                continue;
            }
            match out.iter_mut().find(|g| key(&g.term) == key(t)) {
                Some(g) => {
                    if g.explanation.is_empty() && !e.is_empty() {
                        g.explanation = e.into();
                    }
                    if !g.lessons.contains(&l.title) {
                        g.lessons.push(l.title.clone());
                    }
                }
                None => out.push(GlossaryEntry { term: t.into(), explanation: e.into(), lessons: vec![l.title.clone()] }),
            }
        }
    }
    out.sort_by_key(|g| g.term.to_lowercase());
    out
}

/// De bron voor het model, ingekort tot `max_chars`. Elke les krijgt een gelijk deel,
/// zodat een lange les de rest niet wegdrukt.
pub fn source_text(lessons: &[LessonInput], max_chars: usize) -> String {
    let per = (max_chars / lessons.len().max(1)).max(300);
    lessons
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let mut s = format!("LES {}: {}\nSamenvatting: {}\n", i + 1, l.title.trim(), l.notes.summary.trim());
            let terms: Vec<String> = l.notes.key_terms.iter().filter(|k| !k.term.trim().is_empty()).map(|k| format!("{} ({})", k.term.trim(), k.explanation.trim())).collect();
            if !terms.is_empty() {
                s.push_str(&format!("Begrippen: {}\n", terms.join("; ")));
            }
            for Section { heading, content } in &l.notes.sections {
                s.push_str(&format!("- {}: {}\n", heading.trim(), content.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
            s.chars().take(per).collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Deserialize)]
struct Raw {
    #[serde(default)]
    overview: String,
    #[serde(default)]
    exam: Vec<Question>,
}

fn schema() -> serde_json::Value {
    let s = json!({ "type": "string" });
    json!({
        "type": "object",
        "properties": {
            "overview": s,
            "exam": { "type": "array", "items": { "type": "object", "properties": { "question": s, "answer": s }, "required": ["question", "answer"] } }
        },
        "required": ["overview", "exam"]
    })
}

pub struct GuideOptions {
    pub subject: String,
    pub notes: NotesOptions,
    pub num_ctx: u32,
    pub exam_questions: usize,
}

pub async fn build_guide<L: Llm>(llm: &L, mut lessons: Vec<LessonInput>, skipped: Vec<String>, o: &GuideOptions, now_ms: u64) -> Result<StudyGuide> {
    if lessons.is_empty() {
        return Err(Error::Msg("Er zijn nog geen uitgewerkte lessen voor dit vak.".into()));
    }
    lessons.sort_by_key(|l| l.created_ms);
    let max_chars = ((o.num_ctx.saturating_sub(3000)) as f64 * 2.5) as usize;
    let source = source_text(&lessons, max_chars.max(3000));
    let n = o.exam_questions.clamp(5, 30);
    // Student en docent: studiegids met proefexamen. Andere rollen (werknemer, onderzoeker, maker …):
    // een dossier met alleen een overzicht, want een examen past daar niet.
    let practice = o.notes.profile.practices();
    let system = if practice {
        format!(
            "Je helpt een student examen voorbereiden voor het vak {}. Je krijgt de uitgewerkte notities van alle lessen. \
             Schrijf in het {}. Gebruik ALLEEN wat in de notities staat. Verzin geen feiten.",
            o.subject, o.notes.language
        )
    } else {
        format!(
            "Je maakt een dossier over {} voor {}. Je krijgt de uitgewerkte notities van alle opnames. \
             Schrijf in het {}. Gebruik ALLEEN wat in de notities staat. Verzin geen feiten.",
            o.subject,
            o.notes.profile.who().0,
            o.notes.language
        )
    };
    let prompt = if practice {
        format!(
            "Maak als JSON:\n- overview: een overzicht van het hele vak in 5 tot 8 zinnen: wat er behandeld werd en hoe de lessen samenhangen\n\
             - exam: een proefexamen van {n} vragen, verspreid over ALLE lessen, van eenvoudig (begrip uitleggen) tot moeilijker \
             (toepassen, vergelijken), elk met een volledig modelantwoord\nGeef ALLEEN geldige JSON.\n\nNOTITIES PER LES:\n{source}"
        )
    } else {
        format!(
            "Maak als JSON:\n- overview: een overzicht in 5 tot 8 zinnen: wat er besproken werd, wat er beslist of besloten werd, \
             en hoe alle opnames samenhangen\n- exam: een lege lijst []\nGeef ALLEEN geldige JSON.\n\nNOTITIES PER OPNAME:\n{source}"
        )
    };
    let mut last = String::new();
    for attempt in 0..2 {
        let p = if attempt == 0 { prompt.clone() } else { format!("{prompt}\n\nJe vorige antwoord was geen geldige JSON ({last}). Geef nu ALLEEN geldige JSON.") };
        let raw = llm.chat(&system, &p, Some(schema())).await?;
        let cleaned = raw.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
        let start = cleaned.find('{').unwrap_or(0);
        let end = cleaned.rfind('}').map(|e| e + 1).unwrap_or(cleaned.len());
        match serde_json::from_str::<Raw>(&cleaned[start..end]) {
            Ok(r) => {
                let exam: Vec<Question> = if practice { r.exam.into_iter().filter(|q| !q.question.trim().is_empty()).collect() } else { Vec::new() };
                if exam.is_empty() && r.overview.trim().is_empty() {
                    last = "leeg resultaat".into();
                    continue;
                }
                return Ok(StudyGuide {
                    subject: o.subject.clone(),
                    created_ms: now_ms,
                    overview: r.overview.trim().to_string(),
                    glossary: merge_glossary(&lessons),
                    lessons: lessons.iter().map(|l| GuideLesson { title: l.title.clone(), created_ms: l.created_ms, summary: l.notes.summary.trim().to_string() }).collect(),
                    exam,
                    skipped,
                });
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(Error::Msg(format!("Het model gaf geen bruikbare studiegids terug ({last}). Probeer een groter model.")))
}

impl StudyGuide {
    /// Als `Notes`, zodat PDF, Word en Markdown dezelfde opmaak gebruiken.
    /// `date_of` zet een tijdstip om naar een leesbare datum.
    pub fn to_notes(&self, profile: &str, title: &str, date_of: impl Fn(u64) -> String) -> Notes {
        Notes {
            profile: profile.into(),
            title: title.into(),
            summary: self.overview.clone(),
            key_terms: self
                .glossary
                .iter()
                .map(|g| KeyTerm { term: g.term.clone(), explanation: if g.lessons.len() > 1 { format!("{} ({})", g.explanation, g.lessons.join(", ")) } else { g.explanation.clone() } })
                .collect(),
            sections: self.lessons.iter().map(|l| Section { heading: format!("{} · {}", l.title, date_of(l.created_ms)), content: l.summary.clone() }).collect(),
            questions: self.exam.clone(),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn lesson(title: &str, ms: u64, terms: &[(&str, &str)]) -> LessonInput {
        LessonInput {
            title: title.into(),
            created_ms: ms,
            notes: Notes {
                summary: format!("Samenvatting van {title}"),
                key_terms: terms.iter().map(|(t, e)| KeyTerm { term: (*t).into(), explanation: (*e).into() }).collect(),
                sections: vec![Section { heading: "Deel".into(), content: "inhoud ".repeat(400) }],
                ..Default::default()
            },
        }
    }

    #[test]
    fn glossary_merges_and_sorts() {
        let g = merge_glossary(&[lesson("Les 1", 1, &[("VLAN", "Virtueel netwerk"), ("Subnet", "")]), lesson("Les 2", 2, &[("vlan", "anders"), ("subnet", "Deel van een netwerk"), ("ARP", "Adres opzoeken")])]);
        let terms: Vec<&str> = g.iter().map(|x| x.term.as_str()).collect();
        assert_eq!(terms, ["ARP", "Subnet", "VLAN"]);
        assert_eq!(g[2].explanation, "Virtueel netwerk", "eerste uitleg blijft");
        assert_eq!(g[2].lessons, ["Les 1", "Les 2"]);
        assert_eq!(g[1].explanation, "Deel van een netwerk", "lege uitleg wordt aangevuld");
    }

    #[test]
    fn source_is_shared_fairly() {
        let src = source_text(&[lesson("A", 1, &[]), lesson("B", 2, &[])], 2000);
        assert!(src.contains("LES 1: A") && src.contains("LES 2: B"), "beide lessen staan erin");
        assert!(src.chars().count() <= 2100);
    }

    struct Fake(Mutex<Vec<String>>);
    impl Llm for Fake {
        async fn chat(&self, _s: &str, user: &str, _schema: Option<serde_json::Value>) -> Result<String> {
            self.0.lock().unwrap().push(user.into());
            Ok(r#"```json
{"overview":"Het vak gaat over netwerken.","exam":[{"question":"Wat is een VLAN?","answer":"Een virtueel netwerk."},{"question":"  ","answer":"x"}]}
```"#.into())
        }
    }

    #[tokio::test]
    async fn builds_guide_in_chronological_order() {
        let fake = Fake(Mutex::new(vec![]));
        let o = GuideOptions { subject: "Netwerken".into(), notes: NotesOptions::default(), num_ctx: 8192, exam_questions: 12 };
        let g = build_guide(&fake, vec![lesson("Les 2", 20, &[("ARP", "x")]), lesson("Les 1", 10, &[("VLAN", "y")])], vec!["Les 3".into()], &o, 99).await.unwrap();
        assert_eq!(g.lessons[0].title, "Les 1");
        assert_eq!(g.exam.len(), 1, "lege vraag valt weg");
        assert_eq!(g.skipped, ["Les 3"]);
        assert!(fake.0.lock().unwrap()[0].contains("12 vragen"));
        let n = g.to_notes("student", "Studiegids", |ms| format!("d{ms}"));
        assert_eq!(n.sections[0].heading, "Les 1 · d10");
        assert_eq!(n.questions.len(), 1);
        assert!(build_guide(&fake, vec![], vec![], &o, 1).await.is_err());
    }

    #[tokio::test]
    async fn dossier_without_exam_for_other_roles() {
        let fake = Fake(Mutex::new(vec![]));
        let notes = NotesOptions { profile: crate::profile::Profile::Employee, ..Default::default() };
        let o = GuideOptions { subject: "Project X".into(), notes, num_ctx: 8192, exam_questions: 12 };
        let g = build_guide(&fake, vec![lesson("Overleg 1", 10, &[])], vec![], &o, 99).await.unwrap();
        assert!(g.exam.is_empty(), "geen examen voor een werknemer, ook als het model vragen teruggeeft");
        assert!(!g.overview.is_empty());
        let prompt = &fake.0.lock().unwrap()[0];
        assert!(prompt.contains("lege lijst") && !prompt.contains("12 vragen"));
    }
}
