//! Echte test: model downloaden (met controlesom) en een bestand transcriberen.
//! cargo run --release -p scribe_core --features whisper --example e2e -- audio.wav [taal]
use scribe_core::{download, manifest, transcribe};
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let audio_path = PathBuf::from(std::env::args().nth(1).expect("audiobestand"));
    let lang = std::env::args().nth(2).unwrap_or("en".into());
    let m = manifest::load();
    let model = m.whisper("base").unwrap();
    let dest = PathBuf::from("/tmp/models").join(&model.file);
    let client = download::http_client().unwrap();
    let mut last_pct = 0;
    download::download_file(&client, &model.url, &dest, Some(&model.sha256), &m.allowed_hosts, |p| {
        let pct = if p.total > 0 { p.downloaded * 100 / p.total } else { 0 };
        if pct >= last_pct + 20 {
            last_pct = pct;
            println!("download {pct}%");
        }
    })
    .await
    .expect("download");
    println!("model ok, sha geverifieerd");

    let audio = transcribe::decode_to_16k_mono(&audio_path).expect("decode");
    println!("audio: {:.1}s", audio.len() as f32 / 16000.0);
    let opts = transcribe::TranscribeOptions { language: Some(lang), use_gpu: false, ..Default::default() };
    let t = std::time::Instant::now();
    let segs = tokio::task::spawn_blocking(move || transcribe::transcribe(&dest, &audio, &opts, |_| {}))
        .await
        .unwrap()
        .expect("transcribe");
    println!("klaar in {:.1}s", t.elapsed().as_secs_f32());
    for s in segs {
        println!("[{:>6}-{:>6} ms] {}", s.start_ms, s.end_ms, s.text);
    }
}
