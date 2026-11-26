//! cargo run -p scribe_core --example sample_pdf -- uit.pdf
use scribe_core::{notes::*, pdf::*};
fn main() {
    let n = Notes {
        title: "Netwerken: van IP-adres tot DNS".into(),
        summary: "In deze les kwam aan bod hoe apparaten elkaar vinden op een netwerk. Eerst werd het IP-adres uitgelegd, daarna subnetten en tot slot DNS.".into(),
        key_terms: vec![
            KeyTerm { term: "IP-adres".into(), explanation: "Een uniek nummer dat een apparaat op een netwerk identificeert.".into() },
            KeyTerm { term: "Subnetmasker".into(), explanation: "Bepaalt welk deel van het IP-adres het netwerk is en welk deel het apparaat.".into() },
        ],
        sections: vec![
            Section { heading: "IP-adressen".into(), content: "Een IPv4-adres bestaat uit vier getallen van 0 tot 255.\n- Voorbeeld: 192.168.1.10\n- Privéadressen beginnen vaak met 192.168\nIPv6 lost het tekort aan adressen op.".into() },
            Section { heading: "DNS".into(), content: "DNS vertaalt namen naar IP-adressen, zodat je geen nummers hoeft te onthouden.".into() },
        ],
        questions: vec![
            Question { question: "Wat doet een subnetmasker?".into(), answer: "Het scheidt het netwerkdeel van het apparaatdeel in een IP-adres.".into() },
            Question { question: "Waarvoor dient DNS?".into(), answer: "Het vertaalt domeinnamen naar IP-adressen.".into() },
        ],
        unclear: vec!["Het woord 'gateway' werd mogelijk verkeerd herkend.".into()],
        ..Default::default()
    };
    let o = PdfOptions {
        credit: Some("Gemaakt door een student".into()),
        date: "25 november 2026".into(),
        logo: Some(Logo { ext: "png".into(), bytes: include_bytes!("../../assets/logo.png").to_vec() }),
        ..Default::default()
    };
    let pdf = render_pdf(&n, &o).unwrap();
    std::fs::write(std::env::args().nth(1).unwrap_or("sample.pdf".into()), pdf).unwrap();
}
