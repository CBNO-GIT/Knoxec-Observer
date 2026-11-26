//! Audio decoderen (mp3, m4a, wav, flac, ogg, mp4, mkv...) en transcriberen met whisper.cpp.
use crate::{error::*, notes::Segment};
use std::path::Path;
use symphonia::core::audio::sample::Sample;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub(crate) const TARGET_RATE: u32 = 16_000;

/// Streaming verkleiner naar 16 kHz mono: gemiddelde per "bak" werkt als simpel anti-aliasfilter
/// en gebruikt vrijwel geen geheugen, ook niet bij een les van uren.
pub(crate) struct Resampler {
    ratio: f64, // invoer-samples per uitvoer-sample
    index: u64, // globale invoer-index
    bin: u64,
    sum: f64,
    n: u32,
    out: Vec<f32>,
}

impl Resampler {
    pub(crate) fn new(rate: u32) -> Self {
        Self { ratio: rate as f64 / TARGET_RATE as f64, index: 0, bin: 0, sum: 0.0, n: 0, out: Vec::new() }
    }
    pub(crate) fn push(&mut self, x: f32) {
        if self.ratio <= 1.0 {
            // Lagere of gelijke samplerate (zeldzaam, bv. 8 kHz): herhaal samples.
            let target = ((self.index + 1) as f64 / self.ratio).floor() as u64 - (self.index as f64 / self.ratio).floor() as u64;
            for _ in 0..target.max(1) {
                self.out.push(x);
            }
            self.index += 1;
            return;
        }
        let bin = (self.index as f64 / self.ratio) as u64;
        if bin != self.bin && self.n > 0 {
            self.out.push((self.sum / self.n as f64) as f32);
            self.sum = 0.0;
            self.n = 0;
        }
        self.bin = bin;
        self.sum += x as f64;
        self.n += 1;
        self.index += 1;
    }
    /// Haalt de tot nu toe omgezette samples op (voor live opnemen).
    pub(crate) fn take(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.out)
    }
    fn finish(mut self) -> Vec<f32> {
        if self.ratio > 1.0 && self.n > 0 {
            self.out.push((self.sum / self.n as f64) as f32);
        }
        self.out
    }
}

/// Leest een audio- of videobestand en geeft 16 kHz mono f32 terug.
pub fn decode_to_16k_mono(path: &Path) -> Result<Vec<f32>> {
    let file = std::fs::File::open(path)?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())
        .map_err(|_| Error::Msg("Dit bestandsformaat wordt niet herkend. Probeer mp3, m4a, wav, flac, ogg of mp4.".into()))?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| Error::Msg("Geen audiospoor gevonden in dit bestand.".into()))?;
    let track_id = track.id;
    let params = track
        .codec_params
        .as_ref()
        .and_then(|p| p.audio())
        .ok_or_else(|| Error::Msg("Het audiospoor kon niet gelezen worden.".into()))?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(params, &AudioDecoderOptions::default())
        .map_err(|_| Error::Msg("Deze audiocodec wordt niet ondersteund.".into()))?;

    let mut resampler: Option<Resampler> = None;
    let mut buf: Vec<f32> = Vec::new();
    loop {
        let packet = match format.next_packet() {
            Ok(Some(p)) => p,
            Ok(None) => break,
            Err(SymError::IoError(_)) | Err(SymError::ResetRequired) => break,
            Err(e) => return Err(Error::Msg(format!("Fout bij lezen van audio: {e}"))),
        };
        if packet.track_id != track_id {
            continue;
        }
        match decoder.decode(&packet) {
            Ok(audio) => {
                let channels = audio.spec().channels().count().max(1);
                let rate = audio.spec().rate();
                buf.resize(audio.samples_interleaved(), f32::MID);
                audio.copy_to_slice_interleaved(&mut buf);
                let rs = resampler.get_or_insert_with(|| Resampler::new(rate));
                for frame in buf.chunks_exact(channels) {
                    rs.push(frame.iter().sum::<f32>() / channels as f32);
                }
            }
            Err(SymError::DecodeError(_)) => continue, // beschadigd pakketje overslaan
            Err(_) => break,
        }
    }
    let out = resampler.map(|r| r.finish()).unwrap_or_default();
    if out.is_empty() {
        return Err(Error::Msg("Er is geen geluid gevonden in dit bestand.".into()));
    }
    Ok(out)
}

pub struct TranscribeOptions {
    /// "nl", "en", ... of None voor automatisch herkennen.
    pub language: Option<String>,
    pub threads: i32,
    pub use_gpu: bool,
    /// Ruisonderdrukking (RNNoise) vóór het transcriberen.
    pub denoise: bool,
}

impl Default for TranscribeOptions {
    fn default() -> Self {
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        Self { language: Some("nl".into()), threads: cores.min(8) as i32, use_gpu: true, denoise: false }
    }
}

/// Een geladen Whisper-model. Laden kost een paar seconden, dus bij live opnemen
/// laden we het één keer en gebruiken we het voor elk stukje audio.
pub struct Transcriber {
    ctx: WhisperContext,
}

impl Transcriber {
    pub fn load(model: &Path, use_gpu: bool) -> Result<Self> {
        if !model.exists() {
            return Err(Error::Msg("Het Whisper-model ontbreekt. Draai de installatiewizard opnieuw.".into()));
        }
        let mut cp = WhisperContextParameters::default();
        cp.use_gpu(use_gpu);
        let ctx = WhisperContext::new_with_params(model, cp)
            .map_err(|e| Error::Msg(format!("Whisper-model laden mislukt: {e}")))?;
        Ok(Self { ctx })
    }

    /// Probeert de GPU en valt terug op de processor.
    pub fn load_best(model: &Path) -> Result<Self> {
        Self::load(model, true).or_else(|_| Self::load(model, false))
    }

    /// Blokkerend en zwaar. `prompt` is voorafgaande tekst, zodat namen en vaktermen
    /// consistent blijven tussen live-stukjes.
    pub fn run<F: FnMut(i32) + 'static>(
        &self,
        audio: &[f32],
        opts: &TranscribeOptions,
        prompt: Option<&str>,
        on_progress: Option<F>,
    ) -> Result<Vec<Segment>> {
        let mut state = self.ctx.create_state().map_err(|e| Error::Msg(format!("Whisper starten mislukt: {e}")))?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(opts.threads);
        params.set_translate(false);
        match &opts.language {
            Some(l) => params.set_language(Some(l.as_str())),
            None => params.set_detect_language(true),
        }
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        if let Some(p) = prompt.filter(|p| !p.trim().is_empty()) {
            params.set_initial_prompt(p);
        }
        if let Some(cb) = on_progress {
            params.set_progress_callback_safe(cb);
        }
        state.full(params, audio).map_err(|e| Error::Msg(format!("Transcriberen mislukt: {e}")))?;

        let mut out = Vec::new();
        for seg in state.as_iter() {
            let text = seg.to_str_lossy().map(|t| t.trim().to_string()).unwrap_or_default();
            if text.is_empty() {
                continue;
            }
            // Whisper telt in eenheden van 10 ms.
            out.push(Segment {
                start_ms: (seg.start_timestamp().max(0) as u64) * 10,
                end_ms: (seg.end_timestamp().max(0) as u64) * 10,
                text,
            });
        }
        Ok(out)
    }
}

/// Blokkerend en zwaar: roep aan vanuit `spawn_blocking`.
/// `on_progress` krijgt 0..=100.
pub fn transcribe(
    model: &Path,
    audio: &[f32],
    opts: &TranscribeOptions,
    on_progress: impl FnMut(i32) + 'static,
) -> Result<Vec<Segment>> {
    Transcriber::load(model, opts.use_gpu)?.run(audio, opts, None, Some(on_progress))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &Path, rate: u32, channels: u16, secs: f32) {
        let frames = (rate as f32 * secs) as usize;
        let mut data: Vec<u8> = Vec::new();
        for i in 0..frames {
            let v = ((i as f32 / rate as f32 * 440.0 * std::f32::consts::TAU).sin() * 12000.0) as i16;
            for _ in 0..channels {
                data.extend_from_slice(&v.to_le_bytes());
            }
        }
        let mut f = Vec::new();
        f.extend_from_slice(b"RIFF");
        f.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        f.extend_from_slice(b"WAVEfmt ");
        f.extend_from_slice(&16u32.to_le_bytes());
        f.extend_from_slice(&1u16.to_le_bytes());
        f.extend_from_slice(&channels.to_le_bytes());
        f.extend_from_slice(&rate.to_le_bytes());
        f.extend_from_slice(&(rate * channels as u32 * 2).to_le_bytes());
        f.extend_from_slice(&(channels * 2).to_le_bytes());
        f.extend_from_slice(&16u16.to_le_bytes());
        f.extend_from_slice(b"data");
        f.extend_from_slice(&(data.len() as u32).to_le_bytes());
        f.extend_from_slice(&data);
        std::fs::write(path, f).unwrap();
    }

    #[test]
    fn decodes_and_resamples_44k_stereo() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.wav");
        write_wav(&p, 44_100, 2, 2.0);
        let a = decode_to_16k_mono(&p).unwrap();
        assert!((a.len() as i64 - 32_000).abs() < 50, "lengte {}", a.len());
        let peak = a.iter().cloned().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.3 && peak < 0.5, "piek {peak}");
    }

    #[test]
    fn decodes_48k_mono_and_8k() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("b.wav");
        write_wav(&p, 48_000, 1, 1.0);
        assert!((decode_to_16k_mono(&p).unwrap().len() as i64 - 16_000).abs() < 50);
        write_wav(&p, 8_000, 1, 1.0);
        assert!((decode_to_16k_mono(&p).unwrap().len() as i64 - 16_000).abs() < 50);
    }

    #[test]
    fn garbage_file_gives_friendly_error() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("x.mp3");
        std::fs::write(&p, vec![7u8; 4096]).unwrap();
        assert!(decode_to_16k_mono(&p).is_err());
    }
}
