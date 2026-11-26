//! Simuleert live opnemen met een audiobestand (zonder microfoon):
//! cargo run --release -p scribe_core --features whisper --example live_sim -- model.bin audio.wav [taal]
use scribe_core::{live::*, transcribe::*};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let model = PathBuf::from(&args[1]);
    let audio = decode_to_16k_mono(&PathBuf::from(&args[2])).unwrap();
    let opts = TranscribeOptions { language: Some(args.get(3).cloned().unwrap_or("en".into())), use_gpu: false, ..Default::default() };
    let t = Transcriber::load_best(&model).unwrap();
    // Plak er stilte achter zodat het einde netjes geknipt wordt, zoals bij een pauze.
    let mut stream = audio.clone();
    stream.extend(std::iter::repeat(0.0).take(16000));
    stream.extend(&audio);
    let mut chunker = Chunker::new(6.0, 20.0);
    let mut prompt = String::new();
    let mut all = vec![];
    for block in stream.chunks(3200) {
        chunker.push(block); // 200 ms per keer, zoals de microfoon
        while let Some((start, chunk)) = chunker.next(false) {
            let segs = process_chunk(&t, &opts, start, &chunk, &mut prompt, None).unwrap();
            for s in &segs { println!("live [{:>6}-{:>6} ms] {}", s.start_ms, s.end_ms, s.text); }
            all.extend(segs);
        }
    }
    while let Some((start, chunk)) = chunker.next(true) {
        let segs = process_chunk(&t, &opts, start, &chunk, &mut prompt, None).unwrap();
        for s in &segs { println!("stop [{:>6}-{:>6} ms] {}", s.start_ms, s.end_ms, s.text); }
        all.extend(segs);
    }
    assert!(all.len() >= 2, "beide herhalingen moeten herkend zijn");
    assert!(all.last().unwrap().start_ms >= 11000, "tijden lopen door");
    println!("ok: {} zinnen", all.len());
}
