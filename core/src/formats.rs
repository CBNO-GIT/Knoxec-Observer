//! Kleine exportformaten: ondertitels (SRT), platte tekst en Anki-kaartjes.
use crate::notes::{Notes, Segment};

/// "01:02:03,450" zoals SRT het wil.
fn srt_time(ms: u64) -> String {
    format!("{:02}:{:02}:{:02},{:03}", ms / 3_600_000, (ms / 60_000) % 60, (ms / 1000) % 60, ms % 1000)
}

/// "12:05" of "1:02:03" voor in tekst.
pub fn clock(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60)
    } else {
        format!("{:02}:{:02}", s / 60, s % 60)
    }
}

/// Ondertitels. Lege regels worden overgeslagen; een ondertitel staat minstens 1 s in beeld
/// en overlapt nooit met de volgende.
pub fn to_srt(segments: &[Segment]) -> String {
    let segs: Vec<&Segment> = segments.iter().filter(|s| !s.text.trim().is_empty()).collect();
    let mut out = String::new();
    for (i, s) in segs.iter().enumerate() {
        let mut end = s.end_ms.max(s.start_ms + 1000);
        if let Some(next) = segs.get(i + 1) {
            if next.start_ms > s.start_ms {
                end = end.min(next.start_ms);
            }
        }
        let text = s.text.split_whitespace().collect::<Vec<_>>().join(" ");
        out.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, srt_time(s.start_ms), srt_time(end), text));
    }
    out
}

/// Transcript als leesbare tekst met tijden.
pub fn to_txt(title: &str, segments: &[Segment]) -> String {
    let mut out = format!("{}\n\n", title.trim());
    for s in segments.iter().filter(|s| !s.text.trim().is_empty()) {
        out.push_str(&format!("[{}] {}\n", clock(s.start_ms), s.text.trim()));
    }
    out
}

fn anki_field(s: &str) -> String {
    // Tabs en regeleinden zouden kolommen en kaartjes breken.
    s.replace(['\t', '\r'], " ").replace('\n', "<br>").trim().to_string()
}

/// Kaartjes voor Anki (Bestand → Importeren): begrippen en oefenvragen, tab-gescheiden.
/// `tag` komt als label op elk kaartje, zodat je ze in Anki terugvindt.
pub fn to_anki(n: &Notes, tag: &str) -> (String, usize) {
    let tag: String = tag
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("_")
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ':'))
        .take(60)
        .collect();
    let mut out = String::from("#separator:tab\n#html:true\n#tags column:3\n");
    let mut count = 0;
    let mut card = |front: &str, back: &str| {
        if front.trim().is_empty() || back.trim().is_empty() {
            return;
        }
        out.push_str(&format!("{}\t{}\t{}\n", anki_field(front), anki_field(back), tag));
        count += 1;
    };
    for t in &n.key_terms {
        card(&t.term, &t.explanation);
    }
    for q in &n.questions {
        card(&q.question, &q.answer);
    }
    (out, count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::*;

    fn seg(s: u64, e: u64, t: &str) -> Segment {
        Segment { start_ms: s, end_ms: e, text: t.into() }
    }

    #[test]
    fn srt_is_numbered_and_never_overlaps() {
        let srt = to_srt(&[seg(0, 2500, "Hallo  allemaal"), seg(2000, 2100, "kort"), seg(2100, 2200, " "), seg(3_725_450, 3_727_000, "laat")]);
        assert!(srt.starts_with("1\n00:00:00,000 --> 00:00:02,000\nHallo allemaal\n\n"), "{srt}");
        assert!(srt.contains("2\n00:00:02,000 --> 00:00:03,000\nkort"), "minstens 1 s: {srt}");
        assert!(srt.contains("3\n01:02:05,450 --> 01:02:07,000\nlaat"), "{srt}");
        assert!(!srt.contains("4\n"));
    }

    #[test]
    fn txt_has_clock_times() {
        let t = to_txt("Les 1", &[seg(65_000, 66_000, "Een zin.")]);
        assert_eq!(t, "Les 1\n\n[01:05] Een zin.\n");
        assert_eq!(clock(3_725_000), "1:02:05");
    }

    #[test]
    fn anki_cards_from_terms_and_questions() {
        let n = Notes {
            key_terms: vec![KeyTerm { term: "SIEM".into(), explanation: "Verzamelt\tlogs\nuit systemen".into() }, KeyTerm { term: "Leeg".into(), explanation: "".into() }],
            questions: vec![Question { question: "Wat is een VLAN?".into(), answer: "Een virtueel netwerk.".into() }],
            ..Default::default()
        };
        let (tsv, count) = to_anki(&n, "Cyber security: les 3!");
        assert_eq!(count, 2);
        assert!(tsv.starts_with("#separator:tab\n"));
        assert!(tsv.contains("SIEM\tVerzamelt logs<br>uit systemen\tCyber_security:_les_3\n"), "{tsv}");
        assert!(tsv.contains("Wat is een VLAN?\tEen virtueel netwerk.\t"));
    }
}
