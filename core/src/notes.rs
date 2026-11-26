//! Van transcript naar leerstof: knippen, per stuk samenvatten (map), samenvoegen (reduce).
//! Een uur les past niet in één keer in het contextvenster van een klein model.
use crate::{
    error::*,
    ollama::Llm,
    profile::{Field, Profile},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Segment {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct KeyTerm {
    #[serde(default)]
    pub term: String,
    #[serde(default)]
    pub explanation: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Section {
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub content: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Question {
    #[serde(default)]
    pub question: String,
    #[serde(default)]
    pub answer: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ActionItem {
    #[serde(default)]
    pub task: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub deadline: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Quote {
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub context: String,
}

/// Een moment dat de gebruiker tijdens de opname als belangrijk markeerde.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Highlight {
    #[serde(default)]
    pub at_ms: u64,
    /// Wat er rond dat moment gezegd werd (uit het transcript, niet door het model).
    #[serde(default)]
    pub text: String,
}

/// Een notitie die de gebruiker zelf typte (tijdens live opnemen of achteraf).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct OwnNote {
    /// Tijdstip in de opname; leeg bij notities die achteraf werden toegevoegd.
    #[serde(default)]
    pub at_ms: Option<u64>,
    #[serde(default)]
    pub text: String,
}

/// Een sectie uit een inhoudssjabloon: de AI moet precies deze koppen gebruiken.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SectionSpec {
    #[serde(default)]
    pub heading: String,
    /// Wat er in die sectie moet komen (optioneel).
    #[serde(default)]
    pub instruction: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Notes {
    /// Rol waarvoor deze notities gemaakt zijn (bepaalt de koppen bij export). Leeg = student.
    #[serde(default)]
    pub profile: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub key_terms: Vec<KeyTerm>,
    #[serde(default)]
    pub sections: Vec<Section>,
    #[serde(default)]
    pub questions: Vec<Question>,
    #[serde(default)]
    pub unclear: Vec<String>,
    #[serde(default)]
    pub decisions: Vec<String>,
    #[serde(default)]
    pub action_items: Vec<ActionItem>,
    #[serde(default)]
    pub quotes: Vec<Quote>,
    /// Momenten die tijdens de opname gemarkeerd werden (niet door het model gemaakt).
    #[serde(default)]
    pub highlights: Vec<Highlight>,
    /// Eigen notities van de gebruiker (niet door het model gemaakt).
    #[serde(default)]
    pub own_notes: Vec<OwnNote>,
}

#[derive(Debug, Clone)]
pub struct NotesOptions {
    /// Taal van de leerstof, bv. "Nederlands".
    pub language: String,
    /// Optioneel vak of onderwerp, helpt het model.
    pub subject: Option<String>,
    /// Voor wie de output is (student, werknemer …).
    pub profile: Profile,
    /// Passages die de gebruiker als belangrijk markeerde: krijgen extra aandacht.
    pub highlights: Vec<String>,
    /// Wat de gebruiker zelf noteerde: leidraad voor het resultaat.
    pub own_notes: Vec<String>,
    /// Inhoudssjabloon: vaste secties in een vaste volgorde.
    pub sections: Vec<SectionSpec>,
    /// Tekst van dia's of handouts bij de les (achtergrond, al ingekort).
    pub documents: String,
}

impl Default for NotesOptions {
    fn default() -> Self {
        Self { language: "Nederlands".into(), subject: None, profile: Profile::Student, highlights: vec![], own_notes: vec![], sections: vec![], documents: String::new() }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StageProgress {
    pub stage: String, // "samenvatten" | "samenvoegen" | "structureren"
    pub done: usize,
    pub total: usize,
}

/// Hoeveel tekens transcript we per stuk aan het model geven.
/// Kleine modellen worden slechter bij erg lange invoer, dus ook een bovengrens.
pub fn max_chunk_chars(num_ctx: u32) -> usize {
    let by_ctx = (num_ctx.saturating_sub(2500) as f64 * 2.5) as usize;
    by_ctx.clamp(1500, 6000)
}

/// Groepeert segmenten tot stukken van hoogstens `max_chars` tekens (op zinsgrenzen van Whisper).
pub fn chunk_segments(segments: &[Segment], max_chars: usize) -> Vec<Chunk> {
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut cur: Option<Chunk> = None;
    for seg in segments {
        let text = seg.text.trim();
        if text.is_empty() {
            continue;
        }
        // Een enkel segment dat zelf te lang is, hakken we op tekens.
        let pieces: Vec<String> = if text.chars().count() > max_chars {
            text.chars().collect::<Vec<_>>().chunks(max_chars).map(|c| c.iter().collect()).collect()
        } else {
            vec![text.to_string()]
        };
        for piece in pieces {
            match cur.as_mut() {
                Some(c) if c.text.chars().count() + piece.chars().count() < max_chars => {
                    c.text.push(' ');
                    c.text.push_str(&piece);
                    c.end_ms = seg.end_ms;
                }
                _ => {
                    if let Some(c) = cur.take() {
                        chunks.push(c);
                    }
                    cur = Some(Chunk { start_ms: seg.start_ms, end_ms: seg.end_ms, text: piece });
                }
            }
        }
    }
    if let Some(c) = cur {
        chunks.push(c);
    }
    chunks
}

fn schema(profile: Profile) -> Value {
    let s = json!({ "type": "string" });
    let mut props = serde_json::Map::new();
    props.insert("title".into(), s.clone());
    props.insert("summary".into(), s.clone());
    let mut required = vec![json!("title"), json!("summary")];
    for f in profile.fields() {
        let (name, value) = match f {
            Field::KeyTerms => ("key_terms", json!({ "type": "array", "items": { "type": "object",
                "properties": { "term": s, "explanation": s }, "required": ["term", "explanation"] } })),
            Field::Sections => ("sections", json!({ "type": "array", "items": { "type": "object",
                "properties": { "heading": s, "content": s }, "required": ["heading", "content"] } })),
            Field::Questions => ("questions", json!({ "type": "array", "items": { "type": "object",
                "properties": { "question": s, "answer": s }, "required": ["question", "answer"] } })),
            Field::Decisions => ("decisions", json!({ "type": "array", "items": s })),
            Field::ActionItems => ("action_items", json!({ "type": "array", "items": { "type": "object",
                "properties": { "task": s, "owner": s, "deadline": s }, "required": ["task", "owner", "deadline"] } })),
            Field::Quotes => ("quotes", json!({ "type": "array", "items": { "type": "object",
                "properties": { "quote": s, "context": s }, "required": ["quote", "context"] } })),
            Field::Unclear => ("unclear", json!({ "type": "array", "items": s })),
        };
        props.insert(name.into(), value);
        required.push(json!(name));
    }
    json!({ "type": "object", "properties": props, "required": required })
}

fn system_prompt(opts: &NotesOptions) -> String {
    let subject = opts.subject.as_deref().map(|s| format!(" Het onderwerp is: {s}.")).unwrap_or_default();
    let (who, what) = opts.profile.who();
    format!(
        "Je helpt {who}. Je krijgt een automatisch gemaakt transcript van {what}; \
         het kan spel- en herkenningsfouten bevatten.{subject} Schrijf in het {lang}. \
         Gebruik ALLEEN informatie uit het transcript. Verzin geen feiten, namen, datums, cijfers of voorbeelden. \
         Als iets onduidelijk of waarschijnlijk verkeerd herkend is, zeg dat dan.",
        lang = opts.language
    )
}

const MAP_INSTRUCTION: &str = "Maak van dit stuk transcript beknopte, duidelijke notities als opsommingstekens. \
Behoud begrippen, definities, stappen, voorbeelden, getallen, beslissingen, afspraken (wie doet wat tegen wanneer) \
en opvallende letterlijke uitspraken. Laat uitweidingen en praatjes weg. \
Geef alleen de opsomming, zonder inleiding.\n\nTRANSCRIPT:\n";

const CONDENSE_INSTRUCTION: &str = "Hieronder staan notities van opeenvolgende delen van dezelfde opname. \
Voeg ze samen tot één kortere, logisch geordende set notities (opsommingstekens). \
Verlies geen begrippen, definities, beslissingen, afspraken of citaten.\n\nNOTITIES:\n";

const HIGHLIGHT_INSTRUCTION: &str = "De gebruiker markeerde tijdens de opname deze passages als belangrijk. \
Zorg dat wat erin staat zeker in het resultaat terechtkomt (en bij oefenvragen zeker aan bod komt):\n";

/// Hoeveel tijd rond een markering we meenemen: wie op "belangrijk" klikt, reageert meestal
/// op wat net gezegd werd.
pub const MARK_BEFORE_MS: u64 = 30_000;
pub const MARK_AFTER_MS: u64 = 5_000;

/// Zet markeringen (ms vanaf het begin) om naar de tekst die rond dat moment gezegd werd.
pub fn highlights_from_marks(segments: &[Segment], marks: &[u64]) -> Vec<Highlight> {
    let mut marks: Vec<u64> = marks.to_vec();
    marks.sort_unstable();
    marks.dedup();
    marks
        .into_iter()
        .filter_map(|at| {
            let from = at.saturating_sub(MARK_BEFORE_MS);
            let to = at + MARK_AFTER_MS;
            let text = segments
                .iter()
                .filter(|s| s.end_ms > from && s.start_ms < to)
                .map(|s| s.text.trim())
                .filter(|t| !t.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            (!text.is_empty()).then_some(Highlight { at_ms: at, text })
        })
        .collect()
}

/// "Wat heb ik gemist?": korte samenvatting van een stukje opname, als opsommingstekens.
pub async fn catch_up<L: Llm>(llm: &L, segments: &[Segment], opts: &NotesOptions) -> Result<String> {
    let text = segments.iter().map(|s| s.text.trim()).filter(|t| !t.is_empty()).collect::<Vec<_>>().join(" ");
    if text.chars().count() < 20 {
        return Err(Error::Msg(match opts.language.as_str() {
            "English" => "Not enough has been said yet to summarise.".into(),
            _ => "Er is nog te weinig gezegd om samen te vatten.".into(),
        }));
    }
    // Hoogstens ~6000 tekens: het laatste stuk is het belangrijkste.
    let chars: Vec<char> = text.chars().collect();
    let text: String = chars[chars.len().saturating_sub(6000)..].iter().collect();
    let instruction = format!(
        "Iemand was even afgeleid en vraagt: wat heb ik gemist? Vat dit laatste stuk van de opname samen in 3 tot 5 korte \
         opsommingstekens (elk beginnend met '- '). Noem begrippen, afspraken, opdrachten of deadlines als die genoemd worden. \
         Geen inleiding, geen afsluiting. Schrijf in het {}.\n\nTRANSCRIPT:\n{text}",
        opts.language
    );
    let out = llm.chat(&system_prompt(opts), &instruction, None).await?;
    Ok(out.trim().to_string())
}

fn final_instruction(profile: Profile) -> String {
    let mut s = String::from("Maak van deze notities een gestructureerd resultaat als JSON. Velden:\n\
- title: korte, duidelijke titel\n\
- summary: samenvatting van 3 tot 5 zinnen\n");
    for f in profile.fields() {
        s.push_str("- ");
        s.push_str(profile.field_instruction(*f));
        s.push('\n');
    }
    s.push_str("Geef ALLEEN geldige JSON.\n");
    s
}

fn norm(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Zorgt dat de secties echt het sjabloon volgen: zelfde koppen, zelfde volgorde.
/// Het model wijkt soms een beetje af ("Inleiding:" i.p.v. "Inleiding"); extra secties komen achteraan.
pub fn apply_template(got: Vec<Section>, specs: &[SectionSpec]) -> Vec<Section> {
    let specs: Vec<&SectionSpec> = specs.iter().filter(|s| !s.heading.trim().is_empty()).collect();
    let mut left: Vec<Option<Section>> = got.into_iter().map(Some).collect();
    let mut out = Vec::new();
    for spec in &specs {
        let want = norm(&spec.heading);
        let found = left
            .iter()
            .position(|s| s.as_ref().is_some_and(|s| norm(&s.heading) == want))
            .or_else(|| left.iter().position(|s| s.as_ref().is_some_and(|s| !want.is_empty() && (norm(&s.heading).contains(&want) || want.contains(&norm(&s.heading)) && !norm(&s.heading).is_empty()))));
        let content = found.and_then(|i| left[i].take()).map(|s| s.content).unwrap_or_default();
        out.push(Section { heading: spec.heading.trim().to_string(), content });
    }
    out.extend(left.into_iter().flatten().filter(|s| !s.content.trim().is_empty()));
    out
}

const OWN_NOTES_INSTRUCTION: &str = "De gebruiker typte tijdens de opname zelf deze notities. Gebruik ze als leidraad: \
wat erin staat hoort zeker in het resultaat, en waar ze iets toevoegen dat niet in het transcript staat, neem je dat over:\n";

/// Opdracht voor een inhoudssjabloon. `None` als er geen sjabloon is.
pub fn template_instruction(sections: &[SectionSpec]) -> Option<String> {
    let specs: Vec<&SectionSpec> = sections.iter().filter(|s| !s.heading.trim().is_empty()).collect();
    if specs.is_empty() {
        return None;
    }
    let mut s = String::from(
        "\nBELANGRIJK: gebruik voor sections EXACT deze headings, in deze volgorde, en geen andere. \
         Staat er in de opname niets over een sectie, schrijf dan kort dat dit niet aan bod kwam.\n",
    );
    for (i, spec) in specs.iter().enumerate() {
        let heading: String = spec.heading.trim().chars().take(120).collect();
        let instruction: String = spec.instruction.trim().chars().take(400).collect();
        if instruction.is_empty() {
            s.push_str(&format!("{}. {heading}\n", i + 1));
        } else {
            s.push_str(&format!("{}. {heading}: {instruction}\n", i + 1));
        }
    }
    Some(s)
}

/// Hoofdfunctie. `num_ctx` moet gelijk zijn aan wat het model gebruikt.
pub async fn generate_notes<L: Llm>(
    llm: &L,
    segments: &[Segment],
    num_ctx: u32,
    opts: &NotesOptions,
    mut on_progress: impl FnMut(StageProgress),
) -> Result<Notes> {
    let chunk_chars = max_chunk_chars(num_ctx);
    let chunks = chunk_segments(segments, chunk_chars);
    if chunks.is_empty() {
        return Err(Error::Msg("Het transcript is leeg, er valt niets samen te vatten.".into()));
    }
    let system = system_prompt(opts);

    // MAP
    let total = chunks.len();
    let mut partials: Vec<String> = Vec::with_capacity(total);
    for (i, ch) in chunks.iter().enumerate() {
        on_progress(StageProgress { stage: "samenvatten".into(), done: i, total });
        let out = llm.chat(&system, &format!("{MAP_INSTRUCTION}{}", ch.text), None).await?;
        partials.push(out);
    }
    on_progress(StageProgress { stage: "samenvatten".into(), done: total, total });

    // REDUCE (indien nodig meerdere rondes zodat de invoer in het contextvenster past)
    let final_limit = ((num_ctx.saturating_sub(3500)) as f64 * 2.5) as usize;
    let final_limit = final_limit.max(3000);
    let mut round = 0;
    while partials.iter().map(|p| p.len()).sum::<usize>() > final_limit && round < 5 {
        round += 1;
        let groups = group_by_size(&partials, final_limit / 2);
        let total = groups.len();
        let mut next = Vec::with_capacity(total);
        for (i, g) in groups.iter().enumerate() {
            on_progress(StageProgress { stage: "samenvoegen".into(), done: i, total });
            next.push(llm.chat(&system, &format!("{CONDENSE_INSTRUCTION}{g}"), None).await?);
        }
        partials = next;
    }

    // STRUCTUREREN
    on_progress(StageProgress { stage: "structureren".into(), done: 0, total: 1 });
    let joined = partials.join("\n\n");
    let mut prompt = String::new();
    if !opts.highlights.is_empty() {
        prompt.push_str(HIGHLIGHT_INSTRUCTION);
        for h in &opts.highlights {
            prompt.push_str("- ");
            prompt.push_str(h);
            prompt.push('\n');
        }
        prompt.push('\n');
    }
    if !opts.documents.trim().is_empty() {
        prompt.push_str("Bij deze opname horen dia's of documenten. Gebruik ze om begrippen juist te schrijven en de structuur te volgen, \
maar neem alleen op wat ook in de opname aan bod kwam:\n");
        prompt.push_str(&opts.documents.chars().take(5000).collect::<String>());
        prompt.push_str("\n\n");
    }
    if !opts.own_notes.is_empty() {
        prompt.push_str(OWN_NOTES_INSTRUCTION);
        for n in &opts.own_notes {
            prompt.push_str("- ");
            prompt.push_str(n);
            prompt.push('\n');
        }
        prompt.push('\n');
    }
    prompt.push_str(&final_instruction(opts.profile));
    if let Some(t) = template_instruction(&opts.sections) {
        prompt.push_str(&t);
    }
    prompt.push_str("\nNOTITIES:\n");
    prompt.push_str(&joined);
    let mut last_err = String::new();
    for attempt in 0..2 {
        let p = if attempt == 0 {
            prompt.clone()
        } else {
            format!("{prompt}\n\nJe vorige antwoord was geen geldige JSON ({last_err}). Geef nu ALLEEN geldige JSON.")
        };
        let raw = llm.chat(&system, &p, Some(schema(opts.profile))).await?;
        match parse_notes(&raw) {
            Ok(mut n) => {
                n.profile = opts.profile.id().to_string();
                if !opts.sections.is_empty() {
                    n.sections = apply_template(std::mem::take(&mut n.sections), &opts.sections);
                }
                on_progress(StageProgress { stage: "structureren".into(), done: 1, total: 1 });
                return Ok(n);
            }
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(Error::Msg(format!("Het model gaf geen bruikbare leerstof terug ({last_err}). Probeer een groter model.")))
}

fn group_by_size(parts: &[String], max: usize) -> Vec<String> {
    let mut groups: Vec<String> = Vec::new();
    for p in parts {
        match groups.last_mut() {
            Some(g) if g.len() + p.len() < max => {
                g.push_str("\n\n");
                g.push_str(p);
            }
            _ => groups.push(p.clone()),
        }
    }
    groups
}

/// Leest JSON, ook als het model er tekst of ```-blokken omheen zet.
pub fn parse_notes(raw: &str) -> Result<Notes> {
    let start = raw.find('{');
    let end = raw.rfind('}');
    let slice = match (start, end) {
        (Some(s), Some(e)) if e > s => &raw[s..=e],
        _ => return Err(Error::Msg("geen JSON gevonden".into())),
    };
    let notes: Notes = serde_json::from_str(slice)?;
    if notes.sections.is_empty() && notes.summary.trim().is_empty() {
        return Err(Error::Msg("lege leerstof".into()));
    }
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn seg(i: u64, t: &str) -> Segment {
        Segment { start_ms: i * 1000, end_ms: i * 1000 + 900, text: t.into() }
    }

    #[test]
    fn chunking_respects_limit_and_keeps_all_text() {
        let segs: Vec<Segment> = (0..200).map(|i| seg(i, &format!("Dit is zin nummer {i} over netwerken."))).collect();
        let chunks = chunk_segments(&segs, 500);
        assert!(chunks.len() > 5);
        assert!(chunks.iter().all(|c| c.text.chars().count() <= 500));
        let joined: String = chunks.iter().map(|c| c.text.clone()).collect::<Vec<_>>().join(" ");
        for i in 0..200 {
            assert!(joined.contains(&format!("nummer {i} ")), "zin {i} ontbreekt");
        }
        assert_eq!(chunks[0].start_ms, 0);
    }

    #[test]
    fn overlong_segment_is_split() {
        let long = "a".repeat(1200);
        let chunks = chunk_segments(&[seg(0, &long)], 500);
        assert_eq!(chunks.len(), 3);
        assert_eq!(chunks.iter().map(|c| c.text.len()).sum::<usize>(), 1200);
    }

    #[test]
    fn chunk_size_is_bounded() {
        assert_eq!(max_chunk_chars(8192), 6000.min((8192 - 2500) * 5 / 2));
        assert!(max_chunk_chars(2048) >= 1500);
        assert!(max_chunk_chars(65536) <= 6000);
    }

    #[test]
    fn parse_handles_wrapped_json() {
        let raw = "Hier is het:\n```json\n{\"title\":\"T\",\"summary\":\"S\",\"sections\":[{\"heading\":\"H\",\"content\":\"C\"}]}\n```";
        let n = parse_notes(raw).unwrap();
        assert_eq!(n.title, "T");
        assert_eq!(n.sections.len(), 1);
        assert!(parse_notes("niks").is_err());
        assert!(parse_notes("{}").is_err());
    }

    struct Mock {
        calls: Mutex<Vec<(String, bool)>>,
    }
    impl Llm for Mock {
        async fn chat(&self, _s: &str, user: &str, schema: Option<Value>) -> Result<String> {
            self.calls.lock().unwrap().push((user.chars().take(20).collect(), schema.is_some()));
            if schema.is_some() {
                Ok(r#"{"title":"Les","summary":"Samenvatting","key_terms":[{"term":"IP","explanation":"Adres"}],
                   "sections":[{"heading":"Basis","content":"- punt"}],"questions":[{"question":"Wat?","answer":"Dat."}],"unclear":[]}"#.into())
            } else {
                // Elk deelresultaat is bewust lang, zodat de reduce-ronde moet draaien.
                Ok("- notitie ".repeat(300))
            }
        }
    }

    #[tokio::test]
    async fn map_reduce_pipeline_runs_in_order() {
        let segs: Vec<Segment> = (0..400).map(|i| seg(i, &format!("Zin {i} met nogal wat woorden erin om lengte te maken."))).collect();
        let mock = Mock { calls: Mutex::new(vec![]) };
        let mut stages: Vec<String> = vec![];
        let notes = generate_notes(&mock, &segs, 4096, &NotesOptions::default(), |p| {
            if stages.last() != Some(&p.stage) {
                stages.push(p.stage.clone());
            }
        })
        .await
        .unwrap();
        assert_eq!(notes.title, "Les");
        assert_eq!(stages.first().unwrap(), "samenvatten");
        assert!(stages.contains(&"samenvoegen".to_string()), "reduce-ronde ontbreekt: {stages:?}");
        assert_eq!(stages.last().unwrap(), "structureren");
        let calls = mock.calls.lock().unwrap();
        assert!(calls.last().unwrap().1, "laatste call moet het JSON-schema gebruiken");
        assert!(calls.iter().filter(|c| c.1).count() == 1);
    }

    #[test]
    fn schema_and_instruction_follow_the_role() {
        let emp = schema(Profile::Employee);
        let props = emp["properties"].as_object().unwrap();
        assert!(props.contains_key("action_items") && props.contains_key("decisions"));
        assert!(!props.contains_key("questions"));
        let req: Vec<&str> = emp["required"].as_array().unwrap().iter().map(|v| v.as_str().unwrap()).collect();
        assert!(req.contains(&"title") && req.contains(&"action_items"));
        assert!(final_instruction(Profile::Employee).contains("action_items:"));
        assert!(final_instruction(Profile::Teacher).contains("toetsvragen"));
        assert!(final_instruction(Profile::Student).contains("oefenvragen"));
        assert!(system_prompt(&NotesOptions { profile: Profile::Researcher, ..Default::default() }).contains("een interview"));
    }

    #[tokio::test]
    async fn result_is_tagged_with_profile() {
        let segs: Vec<Segment> = (0..10).map(|i| seg(i, "Korte zin.")).collect();
        let mock = Mock { calls: Mutex::new(vec![]) };
        let opts = NotesOptions { profile: Profile::Employee, ..Default::default() };
        let n = generate_notes(&mock, &segs, 8192, &opts, |_| {}).await.unwrap();
        assert_eq!(n.profile, "employee");
    }

    #[test]
    fn old_saved_notes_still_load() {
        // Lessen van vóór de rollen hebben geen profile/decisions/...: moeten gewoon laden.
        let n: Notes = serde_json::from_str(r#"{"title":"T","summary":"S","sections":[]}"#).unwrap();
        assert_eq!(n.profile, "");
        assert!(n.action_items.is_empty());
    }

    #[test]
    fn marks_become_highlights_with_surrounding_text() {
        // Segmenten van 1 s elk, om de 10 s.
        let segs: Vec<Segment> = (0..20).map(|i| Segment { start_ms: i * 10_000, end_ms: i * 10_000 + 1000, text: format!("zin{i}") }).collect();
        let h = highlights_from_marks(&segs, &[95_000, 95_000, 0]);
        assert_eq!(h.len(), 2, "dubbele markering telt één keer");
        assert_eq!(h[0].at_ms, 0);
        assert_eq!(h[0].text, "zin0", "aan het begin: niets ervoor");
        // 30 s ervoor tot 5 s erna: 65..100 s → zinnen 7, 8, 9.
        assert_eq!(h[1].text, "zin7 zin8 zin9");
        assert!(highlights_from_marks(&[], &[5000]).is_empty());
    }

    struct Recorder(Mutex<Vec<String>>);
    impl Llm for Recorder {
        async fn chat(&self, _s: &str, user: &str, schema: Option<Value>) -> Result<String> {
            self.0.lock().unwrap().push(user.to_string());
            Ok(if schema.is_some() { r#"{"title":"T","summary":"S","sections":[]}"#.into() } else { "- kort".into() })
        }
    }

    #[tokio::test]
    async fn highlights_reach_the_final_prompt() {
        let segs: Vec<Segment> = (0..5).map(|i| seg(i, "Een zin over subnetten.")).collect();
        let rec = Recorder(Mutex::new(vec![]));
        let opts = NotesOptions { highlights: vec!["Dit komt zeker op het examen.".into()], ..Default::default() };
        generate_notes(&rec, &segs, 8192, &opts, |_| {}).await.unwrap();
        let calls = rec.0.lock().unwrap();
        assert!(calls.last().unwrap().contains("- Dit komt zeker op het examen."));
        assert!(!calls[0].contains("examen"), "alleen in de laatste stap");
    }

    #[tokio::test]
    async fn catch_up_uses_the_last_part_and_refuses_too_little() {
        let rec = Recorder(Mutex::new(vec![]));
        let opts = NotesOptions::default();
        assert!(catch_up(&rec, &[seg(0, "Ja.")], &opts).await.is_err());
        let mut segs = vec![seg(0, &"oud ".repeat(3000))];
        segs.push(seg(1, "De opdracht moet tegen vrijdag ingediend worden."));
        let out = catch_up(&rec, &segs, &opts).await.unwrap();
        assert_eq!(out, "- kort");
        let prompt = rec.0.lock().unwrap()[0].clone();
        assert!(prompt.contains("tegen vrijdag"));
        assert!(prompt.chars().count() < 7000, "ingekort tot het laatste stuk");
    }

    #[test]
    fn template_sections_are_enforced() {
        let specs = vec![
            SectionSpec { heading: "Inleiding".into(), instruction: "kort".into() },
            SectionSpec { heading: "Kern".into(), instruction: "".into() },
            SectionSpec { heading: "Besluit".into(), instruction: "".into() },
        ];
        let got = vec![
            Section { heading: "Kern van de les".into(), content: "K".into() },
            Section { heading: "Inleiding:".into(), content: "I".into() },
            Section { heading: "Extra".into(), content: "E".into() },
        ];
        let out = apply_template(got, &specs);
        let heads: Vec<&str> = out.iter().map(|s| s.heading.as_str()).collect();
        assert_eq!(heads, ["Inleiding", "Kern", "Besluit", "Extra"]);
        assert_eq!(out[0].content, "I");
        assert_eq!(out[1].content, "K");
        assert_eq!(out[2].content, "");
        let instr = template_instruction(&specs).unwrap();
        assert!(instr.contains("1. Inleiding: kort") && instr.contains("3. Besluit"));
        assert!(template_instruction(&[]).is_none());
    }

    #[tokio::test]
    async fn own_notes_and_template_reach_the_prompt() {
        let segs: Vec<Segment> = (0..5).map(|i| seg(i, "Een zin over subnetten.")).collect();
        let rec = Recorder(Mutex::new(vec![]));
        let opts = NotesOptions {
            own_notes: vec!["[02:00] vraag 3 komt op examen".into()],
            sections: vec![SectionSpec { heading: "Samenvatting per hoofdstuk".into(), instruction: "".into() }],
            ..Default::default()
        };
        let n = generate_notes(&rec, &segs, 8192, &opts, |_| {}).await.unwrap();
        let last = rec.0.lock().unwrap().last().unwrap().clone();
        assert!(last.contains("vraag 3 komt op examen"));
        assert!(last.contains("1. Samenvatting per hoofdstuk"));
        assert!(last.find("NOTITIES:").unwrap() > last.find("EXACT").unwrap(), "notities komen als laatste");
        assert_eq!(n.sections[0].heading, "Samenvatting per hoofdstuk");
    }

    #[tokio::test]
    async fn empty_transcript_is_an_error() {
        let mock = Mock { calls: Mutex::new(vec![]) };
        let r = generate_notes(&mock, &[], 8192, &NotesOptions::default(), |_| {}).await;
        assert!(r.is_err());
    }
}
