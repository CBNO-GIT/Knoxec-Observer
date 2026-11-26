//! Test van de Ollama-client tegen een nepserver: cargo run -p scribe_core --example ollama_smoke
use scribe_core::{notes::*, ollama::*};

#[tokio::main]
async fn main() {
    let base = "http://127.0.0.1:11555";
    let c = client().unwrap();
    let st = status(&c, base).await;
    println!("status: running={} versie={:?} modellen={:?}", st.running, st.version, st.models);
    assert!(st.running && has_model(&st.models, "qwen3:8b"));

    let mut events = vec![];
    pull(&c, base, "qwen3:8b", |p| events.push((p.status.clone(), p.completed, p.total))).await.unwrap();
    println!("pull events: {events:?}");
    assert!(events.iter().any(|e| e.1 == 1000 && e.2 == 1000));

    let llm = OllamaLlm { client: c, base: base.into(), model: "qwen3:8b".into(), num_ctx: 8192 };
    let segs: Vec<Segment> = (0..30).map(|i| Segment { start_ms: i * 1000, end_ms: i * 1000 + 900, text: format!("Zin {i} over netwerken en IP-adressen.") }).collect();
    let mut stages = vec![];
    let notes = generate_notes(&llm, &segs, 8192, &NotesOptions::default(), |p| stages.push(format!("{} {}/{}", p.stage, p.done, p.total))).await.unwrap();
    println!("stages: {stages:?}\ntitel={} secties={} vragen={}", notes.title, notes.sections.len(), notes.questions.len());
    assert_eq!(notes.title, "Netwerken");

    let down = client().unwrap();
    let st = status(&down, "http://127.0.0.1:9").await;
    assert!(!st.running);
    println!("Ollama-uit gedetecteerd: ok");
}
