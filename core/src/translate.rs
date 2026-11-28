//! Een gedeelde les vertalen naar de taal van de ontvanger.
//!
//! Alleen wat het taalmodel zelf schreef, wordt vertaald: titel, samenvatting, begrippen, secties,
//! vragen, onduidelijkheden, beslissingen en actiepunten. Citaten, gemarkeerde momenten, eigen
//! notities en het transcript blijven zoals ze zijn, want dat zijn letterlijke woorden.
use crate::error::*;
use crate::notes::Notes;
use crate::ollama::Llm;
use serde::Deserialize;
use serde_json::json;

/// Herkent de taal van een tekst aan veelgebruikte woordjes: "nl", "en", "fr", "de" of "ar".
/// Bij twijfel (te weinig tekst, geen duidelijke winnaar) `None`: dan vertalen we niet.
pub fn detect_lang(text: &str) -> Option<&'static str> {
    let letters = text.chars().filter(|c| c.is_alphabetic()).count();
    let arabic = text.chars().filter(|c| ('\u{0600}'..='\u{06FF}').contains(c)).count();
    if letters >= 20 && arabic * 3 > letters {
        return Some("ar");
    }
    const WORDS: [(&str, &[&str]); 4] = [
        ("nl", &["de", "het", "een", "en", "van", "dat", "niet", "zijn", "wordt", "met", "voor", "ook", "bij", "naar", "worden", "deze", "wat", "hoe"]),
        ("en", &["the", "and", "of", "to", "that", "with", "for", "are", "this", "it", "be", "on", "was", "which", "an", "how", "can", "from"]),
        ("fr", &["le", "la", "les", "et", "des", "est", "une", "du", "que", "pour", "dans", "pas", "sur", "qui", "au", "avec", "sont", "ce"]),
        ("de", &["der", "die", "das", "und", "ist", "nicht", "mit", "ein", "eine", "zu", "den", "von", "auf", "für", "sich", "wird", "auch", "dem"]),
    ];
    let words: Vec<String> = text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).map(|w| w.to_lowercase()).collect();
    let mut scores: Vec<(&str, usize)> = WORDS.iter().map(|(code, list)| (*code, words.iter().filter(|w| list.contains(&w.as_str())).count())).collect();
    scores.sort_by(|a, b| b.1.cmp(&a.1));
    let (best, hits) = scores[0];
    let second = scores[1].1;
    (hits >= 5 && hits * 2 >= second * 3).then_some(best)
}

/// Een stuk tekst uit de notities om de taal te herkennen.
pub fn sample(notes: &Notes) -> String {
    let mut s = format!("{}. {}", notes.title, notes.summary);
    for sec in &notes.sections {
        if s.len() > 4000 {
            break;
        }
        s.push(' ');
        s.push_str(&sec.content);
    }
    s
}

/// Uitkomst van `translate_notes`.
pub struct Translated {
    pub notes: Notes,
    pub title: String,
    /// `false` als een deel niet vertaald kon worden (dat deel staat er dan in de originele taal).
    pub complete: bool,
}

/// Vertaalt de notities en de titel naar `language` (zoals "Nederlands" of "English").
pub async fn translate_notes<L: Llm>(llm: &L, notes: &Notes, title: &str, language: &str) -> Result<Translated> {
    let mut texts = vec![title.to_string(), notes.title.clone(), notes.summary.clone()];
    for k in &notes.key_terms {
        texts.push(k.term.clone());
        texts.push(k.explanation.clone());
    }
    for s in &notes.sections {
        texts.push(s.heading.clone());
        texts.push(s.content.clone());
    }
    for q in &notes.questions {
        texts.push(q.question.clone());
        texts.push(q.answer.clone());
    }
    texts.extend(notes.unclear.iter().cloned());
    texts.extend(notes.decisions.iter().cloned());
    for a in &notes.action_items {
        texts.push(a.task.clone());
        texts.push(a.deadline.clone());
    }

    let (out, complete) = translate_texts(llm, &texts, language).await?;

    // Terugzetten in dezelfde volgorde als hierboven.
    let mut it = out.into_iter();
    let mut next = || it.next().unwrap_or_default();
    let new_title = next();
    let mut n = notes.clone();
    n.title = next();
    n.summary = next();
    for k in &mut n.key_terms {
        k.term = next();
        k.explanation = next();
    }
    for s in &mut n.sections {
        s.heading = next();
        s.content = next();
    }
    for q in &mut n.questions {
        q.question = next();
        q.answer = next();
    }
    for u in &mut n.unclear {
        *u = next();
    }
    for d in &mut n.decisions {
        *d = next();
    }
    for a in &mut n.action_items {
        a.task = next();
        a.deadline = next();
    }
    Ok(Translated { notes: n, title: new_title, complete })
}

/// Vertaalt in kleine porties, zodat het ook met een klein taalmodel past. Lege teksten blijven leeg.
async fn translate_texts<L: Llm>(llm: &L, texts: &[String], language: &str) -> Result<(Vec<String>, bool)> {
    let mut out = texts.to_vec();
    let mut complete = true;
    let todo: Vec<usize> = (0..texts.len()).filter(|&i| !texts[i].trim().is_empty()).collect();
    let mut start = 0;
    while start < todo.len() {
        let mut end = start;
        let mut chars = 0;
        while end < todo.len() && (end == start || (chars + texts[todo[end]].len() <= 1500 && end - start < 25)) {
            chars += texts[todo[end]].len();
            end += 1;
        }
        let batch: Vec<&str> = todo[start..end].iter().map(|&i| texts[i].as_str()).collect();
        match translate_batch(llm, &batch, language).await? {
            Some(done) => {
                for (k, &i) in todo[start..end].iter().enumerate() {
                    out[i] = done[k].clone();
                }
            }
            None => complete = false,
        }
        start = end;
    }
    Ok((out, complete))
}

#[derive(Deserialize)]
struct Batch {
    texts: Vec<String>,
}

async fn translate_batch<L: Llm>(llm: &L, batch: &[&str], language: &str) -> Result<Option<Vec<String>>> {
    let n = batch.len();
    let system = format!(
        "Je bent een vertaler. Vertaal elke tekst naar het {language}. Behoud de betekenis en de opmaak \
         (opsommingstekens, nieuwe regels). Laat namen en vaktermen zonder vertaling staan. Voeg niets toe en laat niets weg."
    );
    let input = serde_json::to_string(&json!({ "texts": batch }))?;
    let prompt = format!("Vertaal deze {n} teksten. Geef JSON terug als {{\"texts\": [...]}} met precies {n} teksten, in dezelfde volgorde.\n\n{input}");
    let schema = json!({
        "type": "object",
        "properties": { "texts": { "type": "array", "items": { "type": "string" }, "minItems": n, "maxItems": n } },
        "required": ["texts"]
    });
    for _ in 0..2 {
        let raw = llm.chat(&system, &prompt, Some(schema.clone())).await?;
        let cleaned = raw.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
        let start = cleaned.find('{').unwrap_or(0);
        let end = cleaned.rfind('}').map(|e| e + 1).unwrap_or(cleaned.len());
        if let Ok(b) = serde_json::from_str::<Batch>(&cleaned[start..end]) {
            if b.texts.len() == n {
                return Ok(Some(b.texts));
            }
        }
    }
    // Lukt het niet, dan blijft dit stuk in de originele taal staan.
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{ActionItem, KeyTerm, Quote, Section};
    use std::sync::Mutex;

    #[test]
    fn detects_languages() {
        assert_eq!(detect_lang("De les ging over netwerken en hoe een VLAN werkt. Het is een manier om het netwerk op te delen voor de klas."), Some("nl"));
        assert_eq!(detect_lang("The lesson was about networks and how a VLAN works. It is a way to split the network for the class."), Some("en"));
        assert_eq!(detect_lang("Le cours portait sur les réseaux et sur la façon dont un VLAN fonctionne. C'est une manière de diviser le réseau pour la classe."), Some("fr"));
        assert_eq!(detect_lang("Die Vorlesung ging um Netzwerke und wie ein VLAN funktioniert. Es ist eine Art, das Netzwerk für die Klasse aufzuteilen, und das ist nicht schwer."), Some("de"));
        assert_eq!(detect_lang("كان الدرس عن الشبكات وكيف تعمل الشبكة الافتراضية المحلية وكيف نقسم الشبكة للفصل."), Some("ar"));
        assert_eq!(detect_lang("VLAN, ARP"), None, "te weinig tekst");
    }

    /// Doet alsof het vertaalt: zet elke tekst in hoofdletters en telt de aanroepen.
    struct Upper(Mutex<usize>);
    impl Llm for Upper {
        async fn chat(&self, _s: &str, user: &str, _schema: Option<serde_json::Value>) -> Result<String> {
            *self.0.lock().unwrap() += 1;
            let json_part = &user[user.rfind("\n\n").unwrap() + 2..];
            let b: Batch = serde_json::from_str(json_part).unwrap();
            let up: Vec<String> = b.texts.iter().map(|t| t.to_uppercase()).collect();
            Ok(format!("```json\n{}\n```", json!({ "texts": up })))
        }
    }

    #[tokio::test]
    async fn translates_model_text_but_keeps_quotes_and_names() {
        let notes = Notes {
            title: "Netwerken".into(),
            summary: "Over VLAN's.".into(),
            key_terms: vec![KeyTerm { term: "VLAN".into(), explanation: "virtueel netwerk".into() }],
            sections: vec![Section { heading: "Kop".into(), content: "inhoud".into() }],
            action_items: vec![ActionItem { task: "lezen".into(), owner: "Sarah".into(), deadline: "".into() }],
            quotes: vec![Quote { quote: "letterlijk".into(), context: "".into() }],
            ..Default::default()
        };
        let llm = Upper(Mutex::new(0));
        let t = translate_notes(&llm, &notes, "Les 1", "English").await.unwrap();
        assert!(t.complete);
        assert_eq!(t.title, "LES 1");
        assert_eq!(t.notes.summary, "OVER VLAN'S.");
        assert_eq!(t.notes.key_terms[0].explanation, "VIRTUEEL NETWERK");
        assert_eq!(t.notes.sections[0].content, "INHOUD");
        assert_eq!(t.notes.action_items[0].task, "LEZEN");
        assert_eq!(t.notes.action_items[0].owner, "Sarah", "namen blijven");
        assert_eq!(t.notes.action_items[0].deadline, "", "lege tekst blijft leeg");
        assert_eq!(t.notes.quotes[0].quote, "letterlijk", "citaten blijven letterlijk");
        assert_eq!(*llm.0.lock().unwrap(), 1, "alles past in één portie");
    }

    /// Geeft altijd te weinig teksten terug: dan blijft het origineel staan.
    struct Short;
    impl Llm for Short {
        async fn chat(&self, _s: &str, _u: &str, _schema: Option<serde_json::Value>) -> Result<String> {
            Ok(r#"{"texts":["x"]}"#.into())
        }
    }

    #[tokio::test]
    async fn keeps_original_when_the_model_fails() {
        let notes = Notes { title: "Titel".into(), summary: "Samenvatting".into(), ..Default::default() };
        let t = translate_notes(&Short, &notes, "Les", "English").await.unwrap();
        assert!(!t.complete);
        assert_eq!(t.notes.summary, "Samenvatting");
        assert_eq!(t.title, "Les");
    }

    #[tokio::test]
    async fn splits_long_notes_into_batches() {
        let sections: Vec<Section> = (0..10).map(|i| Section { heading: format!("Kop {i}"), content: "woord ".repeat(60) }).collect();
        let notes = Notes { title: "T".into(), summary: "S".into(), sections, ..Default::default() };
        let llm = Upper(Mutex::new(0));
        let t = translate_notes(&llm, &notes, "Les", "English").await.unwrap();
        assert!(t.complete);
        assert!(*llm.0.lock().unwrap() > 1, "meerdere porties");
        assert!(t.notes.sections.iter().all(|s| s.content.starts_with("WOORD")));
    }
}
