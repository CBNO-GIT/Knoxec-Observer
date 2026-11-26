//! Vragen stellen over al je lessen: de relevantste stukken zoeken (lokaal, zonder AI)
//! en het taalmodel alleen daarop laten antwoorden, met bronnen.
use crate::{error::*, notes::NotesOptions, ollama::Llm};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Passage {
    pub item_id: String,
    pub title: String,
    /// "notes" | "transcript" | "own" | "doc"
    pub kind: String,
    pub at_ms: Option<u64>,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatTurn {
    pub question: String,
    pub answer: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Answer {
    pub text: String,
    /// Bronnen in volgorde van [1], [2] …
    pub sources: Vec<Passage>,
}

const STOP: &[&str] = &[
    "de", "het", "een", "en", "van", "in", "op", "is", "dat", "die", "met", "voor", "zijn", "te", "aan", "er", "niet", "ook", "als", "bij", "of", "om", "dan",
    "door", "naar", "wat", "wie", "hoe", "waar", "wanneer", "waarom", "welke", "zei", "zegt", "over", "docent", "les", "lessen", "heeft", "hebben", "was",
    "were", "he", "she", "it", "they", "we", "you", "hij", "zij", "ze", "ik", "je", "jij", "the", "and", "what", "did", "does", "about", "say", "said", "teacher", "lesson", "how", "why", "when", "which", "who", "is", "are", "of", "to",
];

fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            c => c,
        })
        .collect()
}

pub fn terms(q: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    fold(q)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() >= 2 && !STOP.contains(w))
        .map(|w| {
            // Eenvoudig meervoud weg: "trunks" vindt ook "trunk".
            let w = w.trim_end_matches("'s");
            if w.chars().count() > 4 && w.ends_with('s') { w[..w.len() - 1].to_string() } else { w.to_string() }
        })
        .filter(|w| seen.insert(w.clone()))
        .collect()
}

/// Score: hoeveel verschillende zoektermen erin staan (zwaar) + hoe vaak (licht).
/// Een term telt ook als hij aan het begin van een woord staat ("vlan" in "vlans").
fn score(text: &str, terms: &[String]) -> f64 {
    let t = fold(text);
    let words: Vec<&str> = t.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let mut distinct = 0.0;
    let mut freq = 0.0;
    for term in terms {
        let n = words.iter().filter(|w| if term.chars().count() <= 3 { **w == term.as_str() } else { w.starts_with(term.as_str()) }).count();
        if n > 0 {
            distinct += 1.0;
            freq += (n as f64).ln_1p();
        }
    }
    if distinct == 0.0 {
        return 0.0;
    }
    distinct * 10.0 + freq - (words.len() as f64 / 400.0)
}

/// De beste passages, samen hoogstens `max_chars` tekens.
pub fn retrieve(question: &str, all: &[Passage], max_chars: usize, max_n: usize) -> Vec<Passage> {
    let terms = terms(question);
    if terms.is_empty() {
        return vec![];
    }
    let mut scored: Vec<(f64, &Passage)> = all.iter().map(|p| (score(&p.text, &terms), p)).filter(|(s, _)| *s > 0.0).collect();
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = Vec::new();
    let mut used = 0;
    for (_, p) in scored {
        let len = p.text.chars().count().min(1200);
        if used + len > max_chars || out.len() >= max_n {
            continue;
        }
        used += len;
        out.push(Passage { text: p.text.chars().take(1200).collect(), ..p.clone() });
    }
    out
}

/// Transcript in stukken van ~6 zinnen, zodat een passage genoeg context heeft.
pub fn transcript_passages(item_id: &str, title: &str, segs: &[crate::notes::Segment]) -> Vec<Passage> {
    segs.chunks(6)
        .map(|c| Passage {
            item_id: item_id.into(),
            title: title.into(),
            kind: "transcript".into(),
            at_ms: c.first().map(|s| s.start_ms),
            text: c.iter().map(|s| s.text.trim()).collect::<Vec<_>>().join(" "),
        })
        .collect()
}

pub async fn ask<L: Llm>(llm: &L, question: &str, sources: Vec<Passage>, history: &[ChatTurn], opts: &NotesOptions) -> Result<Answer> {
    if sources.is_empty() {
        return Ok(Answer {
            text: if opts.language == "English" {
                "I couldn't find anything about this in your lessons. Try other words, or check whether the lesson has been transcribed.".into()
            } else {
                "Ik vond hier niets over in je lessen. Probeer andere woorden, of kijk of die les al getranscribeerd is.".into()
            },
            sources,
        });
    }
    let system = format!(
        "Je beantwoordt vragen over de eigen lessen en opnames van de gebruiker. Je krijgt genummerde fragmenten. \
         Antwoord ALLEEN met wat in de fragmenten staat. Staat het er niet in, zeg dat eerlijk. \
         Verwijs naar je bronnen met [1], [2] … achter de zin. Antwoord kort en duidelijk in het {}.",
        opts.language
    );
    let mut prompt = String::new();
    for t in history.iter().rev().take(3).rev() {
        prompt.push_str(&format!("Eerdere vraag: {}\nEerder antwoord: {}\n\n", t.question, t.answer.chars().take(600).collect::<String>()));
    }
    prompt.push_str("FRAGMENTEN:\n");
    for (i, p) in sources.iter().enumerate() {
        let when = p.at_ms.map(|ms| format!(" @ {}", crate::formats::clock(ms))).unwrap_or_default();
        prompt.push_str(&format!("[{}] ({}{}) {}\n\n", i + 1, p.title, when, p.text));
    }
    prompt.push_str(&format!("VRAAG: {question}"));
    let text = llm.chat(&system, &prompt, None).await?;
    Ok(Answer { text: text.trim().to_string(), sources })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(id: &str, text: &str) -> Passage {
        Passage { item_id: id.into(), title: format!("Les {id}"), kind: "transcript".into(), at_ms: Some(0), text: text.into() }
    }

    #[test]
    fn terms_drop_question_words() {
        assert_eq!(terms("Wat zei de docent over VLAN's en trunks?"), ["vlan", "trunk"]);
        assert!(terms("wat is het?").is_empty());
    }

    #[test]
    fn retrieval_ranks_and_limits() {
        let all = vec![
            p("a", "Vandaag gaan we eten."),
            p("b", "Een VLAN scheidt netwerken. Met een trunk gaan meerdere VLANs over één kabel."),
            p("c", "VLAN's worden later nog besproken."),
            p("d", &"VLAN trunk ".repeat(500)),
        ];
        let r = retrieve("Wat zei de docent over VLAN's en trunks?", &all, 3000, 5);
        assert_eq!(r[0].item_id, "d");
        assert_eq!(r[1].item_id, "b", "beide termen wint van één term");
        assert!(r.iter().all(|x| x.item_id != "a"));
        assert!(r[0].text.chars().count() <= 1200);
        let small = retrieve("vlan", &all, 1300, 5);
        assert_eq!(small.len(), 2, "budget wordt gerespecteerd");
    }

    struct Echo;
    impl Llm for Echo {
        async fn chat(&self, _s: &str, user: &str, _j: Option<serde_json::Value>) -> Result<String> {
            Ok(format!("ok {}", user.contains("[1] (Les b @ 00:00)")))
        }
    }

    #[tokio::test]
    async fn ask_numbers_sources_and_handles_nothing_found() {
        let a = ask(&Echo, "vlan?", vec![p("b", "VLAN")], &[], &NotesOptions::default()).await.unwrap();
        assert_eq!(a.text, "ok true");
        let none = ask(&Echo, "x", vec![], &[], &NotesOptions::default()).await.unwrap();
        assert!(none.text.contains("niets"));
    }
}
