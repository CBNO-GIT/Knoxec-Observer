//! Herhalen over meerdere dagen (spaced repetition), vereenvoudigde versie van SM-2,
//! het algoritme achter Anki. Wat je goed kent, komt steeds later terug; wat je vergeet,
//! komt snel terug.
use crate::notes::Notes;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

pub const DAY_MS: u64 = 86_400_000;
const MIN: u64 = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Grade {
    /// Vergeten: komt over 10 minuten terug.
    Again,
    Hard,
    Good,
    Easy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CardState {
    /// Wanneer het kaartje weer aan de beurt is (ms sinds 1970).
    pub due_ms: u64,
    /// Huidige tussenpoos in dagen (0 = nog aan het leren).
    pub interval_days: f64,
    /// Hoe makkelijk het kaartje is (1.3 – 3.0).
    pub ease: f64,
    /// Aantal keer na elkaar goed.
    pub reps: u32,
    pub lapses: u32,
    pub last_ms: u64,
}

impl Default for CardState {
    fn default() -> Self {
        Self { due_ms: 0, interval_days: 0.0, ease: 2.5, reps: 0, lapses: 0, last_ms: 0 }
    }
}

/// Past de toestand van een kaartje aan na een antwoord.
pub fn review(s: &CardState, grade: Grade, now: u64) -> CardState {
    let mut n = s.clone();
    n.last_ms = now;
    match grade {
        Grade::Again => {
            if s.reps > 0 {
                n.lapses += 1;
            }
            n.reps = 0;
            n.interval_days = 0.0;
            n.ease = (s.ease - 0.2).max(1.3);
            n.due_ms = now + 10 * MIN;
            return n;
        }
        Grade::Hard => {
            n.ease = (s.ease - 0.15).max(1.3);
            n.interval_days = if s.reps == 0 { 1.0 } else { (s.interval_days * 1.2).max(s.interval_days + 1.0) };
        }
        Grade::Good => {
            n.interval_days = match s.reps {
                0 => 1.0,
                1 => 3.0,
                _ => (s.interval_days * s.ease).max(s.interval_days + 1.0),
            };
        }
        Grade::Easy => {
            n.ease = (s.ease + 0.15).min(3.0);
            n.interval_days = match s.reps {
                0 => 4.0,
                _ => (s.interval_days * s.ease * 1.3).max(s.interval_days + 2.0),
            };
        }
    }
    n.interval_days = n.interval_days.round().clamp(1.0, 365.0);
    n.reps = s.reps + 1;
    // Een paar uur speling, zodat een kaartje van "morgen" ook 's ochtends al klaarstaat.
    n.due_ms = now + (n.interval_days as u64) * DAY_MS - 4 * 3_600_000;
    n
}

/// Leesbaar label voor de knoppen: wanneer komt dit kaartje terug bij dit antwoord?
pub fn preview(s: &CardState, now: u64) -> HashMap<&'static str, u64> {
    [("again", Grade::Again), ("hard", Grade::Hard), ("good", Grade::Good), ("easy", Grade::Easy)]
        .into_iter()
        .map(|(k, g)| (k, review(s, g, now).due_ms.saturating_sub(now)))
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Card {
    pub id: String,
    pub item_id: String,
    pub item_title: String,
    pub subject: String,
    /// "term" of "question"
    pub kind: String,
    pub front: String,
    pub back: String,
}

/// Stabiel id: hetzelfde kaartje houdt zijn voortgang, ook na kleine wijzigingen elders in de les.
pub fn card_id(item_id: &str, kind: &str, front: &str) -> String {
    let norm: String = front.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ");
    let h = Sha256::digest(format!("{item_id}\u{1f}{kind}\u{1f}{norm}").as_bytes());
    hex::encode(&h[..8])
}

/// Kaartjes uit de leerstof van één les.
pub fn cards_from(item_id: &str, title: &str, subject: &str, n: &Notes) -> Vec<Card> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |kind: &str, front: &str, back: &str| {
        let (f, b) = (front.trim(), back.trim());
        if f.is_empty() || b.is_empty() {
            return;
        }
        let id = card_id(item_id, kind, f);
        if seen.insert(id.clone()) {
            out.push(Card { id, item_id: item_id.into(), item_title: title.into(), subject: subject.into(), kind: kind.into(), front: f.into(), back: b.into() });
        }
    };
    for t in &n.key_terms {
        push("term", &t.term, &t.explanation);
    }
    for q in &n.questions {
        push("question", &q.question, &q.answer);
    }
    out
}

/// Alles wat bewaard wordt: toestand per kaartje en hoeveel nieuwe kaartjes er vandaag al waren.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SrsData {
    #[serde(default)]
    pub cards: HashMap<String, CardState>,
    /// Dagnummer (ms / DAY_MS, lokale tijd) van `new_today`.
    #[serde(default)]
    pub day: u64,
    #[serde(default)]
    pub new_today: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct QueueCard {
    #[serde(flatten)]
    pub card: Card,
    pub is_new: bool,
    pub state: CardState,
    /// Over hoeveel ms het kaartje terugkomt per antwoord.
    pub next: HashMap<&'static str, u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Queue {
    pub cards: Vec<QueueCard>,
    pub due: usize,
    pub new_available: usize,
    pub new_left_today: u32,
    pub total: usize,
    pub learned: usize,
    /// Wanneer het volgende kaartje aan de beurt is als er nu niets meer is.
    pub next_due_ms: Option<u64>,
}

/// Stelt de herhaling van vandaag samen: eerst wat aan de beurt is (oudste eerst),
/// dan nieuwe kaartjes tot de daglimiet. `subject` filtert op vak (leeg = alles).
pub fn queue(all: &[Card], data: &SrsData, now: u64, today: u64, new_per_day: u32, subject: &str) -> Queue {
    let cards: Vec<&Card> = all.iter().filter(|c| subject.is_empty() || c.subject.eq_ignore_ascii_case(subject)).collect();
    let new_used = if data.day == today { data.new_today } else { 0 };
    let new_left = new_per_day.saturating_sub(new_used);
    let mut due: Vec<(&Card, &CardState)> = cards.iter().filter_map(|c| data.cards.get(&c.id).map(|s| (*c, s))).filter(|(_, s)| s.due_ms <= now).collect();
    due.sort_by_key(|(_, s)| s.due_ms);
    let fresh: Vec<&Card> = cards.iter().filter(|c| !data.cards.contains_key(&c.id)).copied().collect();
    let next_due_ms = cards.iter().filter_map(|c| data.cards.get(&c.id)).map(|s| s.due_ms).filter(|d| *d > now).min();
    let learned = cards.iter().filter(|c| data.cards.get(&c.id).is_some_and(|s| s.interval_days >= 21.0)).count();

    let mut out: Vec<QueueCard> = due
        .iter()
        .map(|(c, s)| QueueCard { card: (*c).clone(), is_new: false, state: (*s).clone(), next: preview(s, now) })
        .collect();
    let fresh_count = fresh.len();
    for c in fresh.into_iter().take(new_left as usize) {
        let s = CardState::default();
        out.push(QueueCard { card: c.clone(), is_new: true, next: preview(&s, now), state: s });
    }
    Queue { due: due.len(), new_available: fresh_count, new_left_today: new_left, total: cards.len(), learned, next_due_ms, cards: out }
}

/// Verwerkt een antwoord en houdt de teller voor nieuwe kaartjes bij.
pub fn answer(data: &mut SrsData, card_id: &str, grade: Grade, now: u64, today: u64) -> CardState {
    if data.day != today {
        data.day = today;
        data.new_today = 0;
    }
    let prev = data.cards.get(card_id).cloned();
    if prev.is_none() {
        data.new_today += 1;
    }
    let next = review(&prev.unwrap_or_default(), grade, now);
    data.cards.insert(card_id.to_string(), next.clone());
    next
}

/// Kaartjes die niet meer bestaan (les verwijderd of begrip aangepast) opruimen.
pub fn prune(data: &mut SrsData, existing: &[Card]) {
    let ids: std::collections::HashSet<&str> = existing.iter().map(|c| c.id.as_str()).collect();
    data.cards.retain(|k, _| ids.contains(k.as_str()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::*;

    const NOW: u64 = 1_795_608_000_000;

    #[test]
    fn intervals_grow_and_lapses_reset() {
        let mut s = CardState::default();
        s = review(&s, Grade::Good, NOW);
        assert_eq!((s.reps, s.interval_days), (1, 1.0));
        s = review(&s, Grade::Good, NOW);
        assert_eq!(s.interval_days, 3.0);
        s = review(&s, Grade::Good, NOW);
        assert_eq!(s.interval_days, 8.0, "3 x 2.5 = 7.5 → 8");
        let before = s.ease;
        s = review(&s, Grade::Again, NOW);
        assert_eq!((s.reps, s.lapses, s.interval_days), (0, 1, 0.0));
        assert!(s.ease < before);
        assert_eq!(s.due_ms, NOW + 10 * MIN);
        let easy = review(&CardState::default(), Grade::Easy, NOW);
        assert_eq!(easy.interval_days, 4.0);
        assert!(review(&CardState::default(), Grade::Hard, NOW).interval_days >= 1.0);
    }

    #[test]
    fn ease_and_interval_stay_bounded() {
        let mut s = CardState::default();
        for _ in 0..30 {
            s = review(&s, Grade::Easy, NOW);
        }
        assert!(s.ease <= 3.0 && s.interval_days <= 365.0);
        for _ in 0..30 {
            s = review(&s, Grade::Again, NOW);
        }
        assert!(s.ease >= 1.3);
    }

    fn notes() -> Notes {
        Notes {
            key_terms: vec![KeyTerm { term: "SIEM".into(), explanation: "Logs".into() }, KeyTerm { term: " siem ".into(), explanation: "dubbel".into() }],
            questions: vec![Question { question: "Wat is een VLAN?".into(), answer: "Virtueel netwerk".into() }, Question { question: "Leeg".into(), answer: "".into() }],
            ..Default::default()
        }
    }

    #[test]
    fn cards_have_stable_ids_and_no_duplicates() {
        let c = cards_from("abc", "Les 1", "Cyber", &notes());
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].id, card_id("abc", "term", "SIEM"));
        assert_eq!(card_id("abc", "term", "SIEM"), card_id("abc", "term", "  siem "));
        assert_ne!(card_id("abc", "term", "SIEM"), card_id("xyz", "term", "SIEM"));
    }

    #[test]
    fn queue_respects_due_and_daily_new_limit() {
        let mut cards = cards_from("a", "Les 1", "Cyber", &notes());
        cards.extend(cards_from("b", "Les 2", "Netwerken", &notes()));
        let today = NOW / DAY_MS;
        let mut data = SrsData::default();
        let q = queue(&cards, &data, NOW, today, 3, "");
        assert_eq!((q.total, q.due, q.cards.len(), q.new_left_today), (4, 0, 3, 3));

        // Twee nieuwe kaartjes beantwoorden: één goed (morgen terug), één vergeten (10 min).
        answer(&mut data, &cards[0].id, Grade::Good, NOW, today);
        answer(&mut data, &cards[1].id, Grade::Again, NOW, today);
        let q = queue(&cards, &data, NOW + 11 * MIN, today, 3, "");
        assert_eq!(q.due, 1, "het vergeten kaartje is weer aan de beurt");
        assert_eq!(q.new_left_today, 1);
        assert_eq!(q.cards.len(), 2);
        assert!(!q.cards[0].is_new && q.cards[1].is_new, "eerst herhalen, dan nieuw");

        // Morgen: daglimiet opnieuw, kaartje van gisteren aan de beurt.
        let q = queue(&cards, &data, NOW + DAY_MS, today + 1, 3, "");
        assert_eq!(q.due, 2);
        assert_eq!(q.new_left_today, 3);

        // Filter op vak.
        assert_eq!(queue(&cards, &data, NOW, today, 3, "netwerken").total, 2);
    }

    #[test]
    fn prune_drops_unknown_cards() {
        let cards = cards_from("a", "Les", "", &notes());
        let mut data = SrsData::default();
        answer(&mut data, &cards[0].id, Grade::Good, NOW, 1);
        answer(&mut data, "weg", Grade::Good, NOW, 1);
        prune(&mut data, &cards);
        assert_eq!(data.cards.len(), 1);
    }
}
