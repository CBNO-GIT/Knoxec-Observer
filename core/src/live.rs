//! Live opnemen: microfoon → 16 kHz mono → stukjes knippen op stiltes → Whisper.
//! De audio wordt nergens op schijf bewaard: na het transcriberen van een stukje is die weg.
use crate::{
    error::*,
    notes::Segment,
    transcribe::{Resampler, TranscribeOptions, Transcriber, TARGET_RATE},
};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use serde::Serialize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

const SR: usize = TARGET_RATE as usize;

fn rms(x: &[f32]) -> f32 {
    if x.is_empty() {
        return 0.0;
    }
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

/// Volume van het luidste halve seconde in een stukje.
/// Het gemiddelde is niet bruikbaar: een stuk van 20 s met veel pauzes en een
/// zachte microfoon heeft een laag gemiddelde, ook al wordt er duidelijk gesproken.
fn loudest(x: &[f32]) -> f32 {
    let win = SR / 2;
    if x.len() <= win {
        return rms(x);
    }
    (0..=x.len() - win).step_by(SR / 4).map(|i| rms(&x[i..i + win])).fold(0.0, f32::max)
}

/// Is dit stukje (bijna) stil? Dan slaan we het over: Whisper verzint op stilte
/// graag zinnen als "Bedankt voor het kijken".
pub fn is_silent(chunk: &[f32]) -> bool {
    loudest(chunk) < 0.003
}

/// Maakt een zacht stukje luider (tot 10x), zodat Whisper ook zachte microfoons goed verstaat.
pub fn boost(chunk: &mut [f32]) {
    let peak = chunk.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    if peak <= 0.0 {
        return;
    }
    let gain = (0.9 / peak).min(10.0);
    if gain > 1.05 {
        for x in chunk.iter_mut() {
            *x *= gain;
        }
    }
}

/// Bekende verzinsels van Whisper bij ruis of stilte.
pub fn is_hallucination(text: &str) -> bool {
    let t = text.trim().to_lowercase();
    let only_brackets = (t.starts_with('[') && t.ends_with(']')) || (t.starts_with('(') && t.ends_with(')'));
    only_brackets
        || t.contains("amara.org")
        || t.contains("ondertitel")
        || t.contains("bedankt voor het kijken")
        || t.contains("thanks for watching")
        || t.contains("thank you for watching")
        || t.chars().all(|c| !c.is_alphanumeric())
}

fn normalize(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || c.is_whitespace()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Whisper herhaalt soms de context die we meegeven (vooral bij korte, stille stukjes).
/// Een zin die letterlijk in de vorige tekst staat, laten we vallen.
pub fn is_echo(text: &str, recent_normalized: &str) -> bool {
    let t = normalize(text);
    t.len() >= 12 && recent_normalized.contains(&t)
}

/// Knipt een doorlopende stroom audio in stukjes van `min`..`max` seconden,
/// bij voorkeur op een stilte zodat er geen woorden doormidden gaan.
pub struct Chunker {
    buf: Vec<f32>,
    start: u64,
    min: usize,
    max: usize,
    tail: usize,
}

impl Chunker {
    pub fn new(min_secs: f32, max_secs: f32) -> Self {
        Self {
            buf: Vec::new(),
            start: 0,
            min: (min_secs * SR as f32) as usize,
            max: (max_secs * SR as f32) as usize,
            tail: SR * 4 / 10,
        }
    }

    pub fn push(&mut self, samples: &[f32]) {
        self.buf.extend_from_slice(samples);
    }

    pub fn pending(&self) -> usize {
        self.buf.len()
    }

    /// Volgend stukje als (startsample, audio), of `None` als we beter nog wachten.
    /// Met `flush` komt ook een onvolledig stukje mee (bij pauze of stoppen).
    pub fn next(&mut self, flush: bool) -> Option<(u64, Vec<f32>)> {
        let n = self.buf.len();
        let cut = if n >= self.max {
            // Zoek de stilste plek tussen min en max en knip daar.
            let step = SR / 10;
            let mut best = self.max;
            let mut best_rms = f32::MAX;
            let mut i = self.min;
            while i + self.tail <= self.max {
                let r = rms(&self.buf[i..i + self.tail]);
                if r < best_rms {
                    best_rms = r;
                    best = i + self.tail / 2;
                }
                i += step;
            }
            best
        } else if n >= self.min {
            let total = rms(&self.buf);
            let tail = rms(&self.buf[n - self.tail..]);
            if tail < total * 0.35 || tail < 0.0008 || flush {
                n
            } else {
                return None;
            }
        } else if flush && n >= SR {
            n
        } else {
            if flush && n > 0 {
                // Te kort om iets te herkennen: weggooien.
                self.buf.clear();
                self.start += n as u64;
            }
            return None;
        };
        let chunk: Vec<f32> = self.buf.drain(..cut).collect();
        let start = self.start;
        self.start += cut as u64;
        Some((start, chunk))
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct InputDevice {
    pub id: String,
    pub name: String,
    pub default: bool,
}

/// "14.6.1" is minstens 14.6?
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn version_at_least(version: &str, major: u32, minor: u32) -> bool {
    let mut it = version.trim().split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0)) >= (major, minor)
}

/// Kan deze computer systeemgeluid opnemen? Windows altijd. macOS vanaf 14.6: daar werkt
/// opnemen via Core Audio taps (cpal), zonder BlackHole. Oudere Macs gebruiken BlackHole als microfoon.
#[cfg(any(target_os = "windows", target_os = "macos"))]
fn system_audio_supported() -> bool {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/sw_vers").arg("-productVersion").output();
        return out.map(|o| version_at_least(&String::from_utf8_lossy(&o.stdout), 14, 6)).unwrap_or(false);
    }
    #[cfg(not(target_os = "macos"))]
    true
}

pub fn list_inputs() -> Result<Vec<InputDevice>> {
    let host = cpal::default_host();
    let default_id = host.default_input_device().and_then(|d| d.id().ok()).map(|i| i.to_string());
    let devices = host
        .input_devices()
        .map_err(|e| Error::Msg(format!("Microfoons opvragen mislukt: {e}")))?;
    let mut out = Vec::new();
    for d in devices {
        let Ok(id) = d.id() else { continue };
        let id = id.to_string();
        let name = d.description().map(|x| x.to_string()).unwrap_or_else(|_| id.clone());
        out.push(InputDevice { default: default_id.as_deref() == Some(id.as_str()), id, name });
    }
    out.sort_by_key(|d| !d.default);
    // Systeemgeluid (wat je hoort, bv. Teams of Zoom). Windows: WASAPI-loopback. macOS: Core Audio taps,
    // zonder extra driver (cpal maakt zelf een tijdelijk aggregaatapparaat). De naam is die van het
    // uitvoerapparaat; de app zet er "Systeemgeluid" voor in de taal van de gebruiker.
    #[cfg(any(target_os = "windows", target_os = "macos"))]
    if system_audio_supported() {
        let default_out = host.default_output_device().and_then(|d| d.id().ok()).map(|i| i.to_string());
        if let Ok(outs) = host.output_devices() {
            let mic = out.iter().find(|d| d.default).or(out.first()).map(|d| d.id.clone());
            let mut sys = Vec::new();
            for d in outs {
                let Ok(id) = d.id() else { continue };
                let id = id.to_string();
                let name = d.description().map(|x| x.to_string()).unwrap_or_else(|_| id.clone());
                let is_default = default_out.as_deref() == Some(id.as_str());
                sys.push(InputDevice { id: format!("loopback:{id}"), name: name.clone(), default: false });
                if is_default {
                    if let Some(m) = &mic {
                        sys.insert(0, InputDevice { id: format!("mix:{m}|loopback:{id}"), name, default: false });
                    }
                }
            }
            out.extend(sys);
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LiveEvent {
    /// Ongeveer 5x per seconde: volume (0..1) en opgenomen tijd.
    Level { level: f32, elapsed_ms: u64 },
    /// Nieuwe zinnen, met tijden vanaf het begin van de opname.
    Segments { segments: Vec<Segment> },
    /// Whisper is een stukje aan het verwerken.
    Busy { busy: bool },
    /// Een stukje werd overgeslagen omdat het (bijna) stil was. `level` = luidste moment.
    Quiet { level: f32 },
    Error { message: String },
}

pub struct LiveSession {
    stop: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    segments: Arc<Mutex<Vec<Segment>>>,
    elapsed_ms: Arc<AtomicU64>,
    marks: Mutex<Vec<u64>>,
    /// Opgenomen audio (µ-law), alleen als "audio bewaren" aan staat.
    audio: Option<Arc<Mutex<Vec<u8>>>>,
    /// Stemafdruk per zin (zelfde volgorde als de zinnen), alleen bij sprekerherkenning.
    voices: Option<Arc<Mutex<Vec<Option<Vec<f32>>>>>>,
    thread: Option<JoinHandle<Result<Vec<Segment>>>>,
}

impl LiveSession {
    pub fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }
    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }
    pub fn segments(&self) -> Vec<Segment> {
        self.segments.lock().map(|s| s.clone()).unwrap_or_default()
    }
    pub fn elapsed_ms(&self) -> u64 {
        self.elapsed_ms.load(Ordering::SeqCst)
    }
    /// Markeert het huidige moment als belangrijk. Geeft het tijdstip (ms) terug.
    pub fn mark(&self) -> u64 {
        let at = self.elapsed_ms();
        if let Ok(mut m) = self.marks.lock() {
            // Twee keer snel na elkaar klikken telt als één markering.
            if m.last().is_none_or(|last| at.saturating_sub(*last) > 3000) {
                m.push(at);
            }
        }
        at
    }
    /// De bewaarde audio (leeg als bewaren uit stond). Roep aan na `stop`-voorbereiding.
    pub fn audio_handle(&self) -> Option<Arc<Mutex<Vec<u8>>>> {
        self.audio.clone()
    }
    pub fn voices_handle(&self) -> Option<Arc<Mutex<Vec<Option<Vec<f32>>>>>> {
        self.voices.clone()
    }
    pub fn marks(&self) -> Vec<u64> {
        self.marks.lock().map(|m| m.clone()).unwrap_or_default()
    }
    /// Stopt, verwerkt de laatste seconden en geeft het volledige transcript. Blokkerend.
    pub fn stop(mut self) -> Result<Vec<Segment>> {
        self.stop.store(true, Ordering::SeqCst);
        match self.thread.take() {
            Some(t) => t.join().map_err(|_| Error::Msg("De opname is onverwacht gestopt.".into()))?,
            None => Ok(self.segments()),
        }
    }
}

impl Drop for LiveSession {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn mic_error(e: impl std::fmt::Display) -> Error {
    Error::Msg(format!(
        "De microfoon kan niet geopend worden ({e}). Windows: Instellingen → Privacy en beveiliging → Microfoon → zet 'Bureaublad-apps toegang geven' aan. Mac: Systeeminstellingen → Privacy en beveiliging → Microfoon."
    ))
}

struct Capture {
    inbox: Arc<Mutex<Vec<f32>>>,
    paused: Arc<AtomicBool>,
    level: Arc<AtomicU32>,
    frames: Arc<AtomicU64>,
    error: Arc<Mutex<Option<String>>>,
}

fn build_stream<T>(device: &cpal::Device, config: cpal::StreamConfig, cap: &Capture) -> Result<cpal::Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = (config.channels as usize).max(1);
    let mut resampler = Resampler::new(config.sample_rate);
    let (inbox, paused, level, frames) = (cap.inbox.clone(), cap.paused.clone(), cap.level.clone(), cap.frames.clone());
    let error = cap.error.clone();
    device
        .build_input_stream(
            config,
            move |data: &[T], _: &_| {
                if paused.load(Ordering::Relaxed) {
                    level.store(0f32.to_bits(), Ordering::Relaxed);
                    return;
                }
                let mut sum = 0.0f32;
                let mut n = 0u64;
                for frame in data.chunks_exact(channels) {
                    let m = frame.iter().map(|s| s.to_sample::<f32>()).sum::<f32>() / channels as f32;
                    sum += m * m;
                    n += 1;
                    resampler.push(m);
                }
                level.store((sum / n.max(1) as f32).sqrt().to_bits(), Ordering::Relaxed);
                frames.fetch_add(n, Ordering::Relaxed);
                let out = resampler.take();
                if let Ok(mut g) = inbox.lock() {
                    g.extend_from_slice(&out);
                }
            },
            move |e: cpal::Error| {
                use cpal::ErrorKind::*;
                if !matches!(e.kind(), Xrun | RealtimeDenied | DeviceChanged) {
                    if let Ok(mut g) = error.lock() {
                        g.get_or_insert_with(|| format!("Microfoonfout: {e}"));
                    }
                }
            },
            None,
        )
        .map_err(mic_error)
}

fn open_stream(device_id: Option<&str>, cap: &Capture) -> Result<(cpal::Stream, u32)> {
    let host = cpal::default_host();
    if let Some(id) = device_id.and_then(|d| d.strip_prefix("loopback:")) {
        // Opnemen van een uitvoerapparaat = loopback: WASAPI op Windows, een Core Audio tap op macOS.
        let id: cpal::DeviceId = id.parse().map_err(|_| Error::Msg("Onbekend geluidsapparaat".into()))?;
        let device = host.device_by_id(&id).ok_or_else(|| Error::Msg("Dit geluidsapparaat is niet meer beschikbaar.".into()))?;
        let supported = device.default_output_config().map_err(mic_error)?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let rate = config.sample_rate;
        let stream = match format {
            SampleFormat::F32 => build_stream::<f32>(&device, config, cap)?,
            SampleFormat::I16 => build_stream::<i16>(&device, config, cap)?,
            SampleFormat::I32 => build_stream::<i32>(&device, config, cap)?,
            other => return Err(Error::Msg(format!("Dit geluidsformaat ({other}) wordt niet ondersteund."))),
        };
        stream.play().map_err(mic_error)?;
        return Ok((stream, rate));
    }
    let device = match device_id {
        Some(id) => {
            let id: cpal::DeviceId = id.parse().map_err(|_| Error::Msg("Onbekende microfoon".into()))?;
            host.device_by_id(&id)
        }
        None => host.default_input_device(),
    }
    .ok_or_else(|| Error::Msg("Geen microfoon gevonden. Sluit er een aan of kies een andere.".into()))?;
    let supported = device.default_input_config().map_err(mic_error)?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let rate = config.sample_rate;
    let stream = match format {
        SampleFormat::F32 => build_stream::<f32>(&device, config, cap)?,
        SampleFormat::I16 => build_stream::<i16>(&device, config, cap)?,
        SampleFormat::I32 => build_stream::<i32>(&device, config, cap)?,
        SampleFormat::U16 => build_stream::<u16>(&device, config, cap)?,
        SampleFormat::U8 => build_stream::<u8>(&device, config, cap)?,
        SampleFormat::I8 => build_stream::<i8>(&device, config, cap)?,
        SampleFormat::F64 => build_stream::<f64>(&device, config, cap)?,
        other => return Err(Error::Msg(format!("Dit microfoonformaat ({other}) wordt niet ondersteund."))),
    };
    stream.play().map_err(mic_error)?;
    Ok((stream, rate))
}

/// Zet een stukje om naar zinnen. Geeft de nieuwe zinnen terug.
///
/// `hint` is een korte, vaste woordenhint (bv. het vak: "cybersecurity"). We geven bewust
/// géén vorige tekst mee: daardoor raakt Whisper bij live opnemen in de war en geeft het
/// soms helemaal niets terug, of herhaalt het eerdere zinnen.
/// `recent` houdt de laatste tekst bij, alleen om herhalingen bij korte stukjes te filteren.
pub fn process_chunk(
    transcriber: &Transcriber,
    opts: &TranscribeOptions,
    start_sample: u64,
    chunk: &[f32],
    recent: &mut String,
    hint: Option<&str>,
) -> Result<Vec<Segment>> {
    if is_silent(chunk) {
        return Ok(vec![]);
    }
    let mut boosted = if opts.denoise { crate::denoise::denoise_16k(chunk) } else { chunk.to_vec() };
    if opts.denoise && is_silent(&boosted) {
        // Alleen ruis: na het filteren blijft er niets over.
        return Ok(vec![]);
    }
    boost(&mut boosted);
    let chunk = &boosted[..];
    let offset = start_sample * 1000 / SR as u64;
    // Korte stukjes (vaak het staartje bij pauze of stop) zijn gevoelig voor verzinsels:
    // daar geen hint en wel een herhalingsfilter.
    let short = chunk.len() < 3 * SR;
    let recent_norm = if short { normalize(recent) } else { String::new() };
    let context = if short { None } else { hint.map(str::trim).filter(|h| !h.is_empty()) };
    let segs: Vec<Segment> = transcriber
        .run(chunk, opts, context, None::<fn(i32)>)?
        .into_iter()
        .filter(|s| !is_hallucination(&s.text) && !(short && is_echo(&s.text, &recent_norm)))
        .filter(|s| !context.is_some_and(|h| normalize(&s.text) == normalize(h)))
        .map(|s| Segment { start_ms: s.start_ms + offset, end_ms: s.end_ms + offset, text: s.text })
        .collect();
    for s in &segs {
        recent.push(' ');
        recent.push_str(&s.text);
    }
    if recent.len() > 600 {
        let cut = recent.char_indices().rev().nth(300).map(|(i, _)| i).unwrap_or(0);
        *recent = recent[cut..].to_string();
    }
    Ok(segs)
}

/// Start een live-opname. Wacht tot het model geladen is en de microfoon draait,
/// zodat fouten meteen terugkomen. `emit` wordt vanuit een achtergrondthread aangeroepen.
pub fn start(
    model: PathBuf,
    device_id: Option<String>,
    opts: TranscribeOptions,
    hint: Option<String>,
    keep_audio: bool,
    diarize: bool,
    emit: impl Fn(LiveEvent) + Send + 'static,
) -> Result<LiveSession> {
    let voices = diarize.then(|| Arc::new(Mutex::new(Vec::<Option<Vec<f32>>>::new())));
    let voices2 = voices.clone();
    let audio = keep_audio.then(|| Arc::new(Mutex::new(Vec::<u8>::new())));
    let audio2 = audio.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let paused = Arc::new(AtomicBool::new(false));
    let segments = Arc::new(Mutex::new(Vec::<Segment>::new()));
    let elapsed_ms = Arc::new(AtomicU64::new(0));
    let (ready_tx, ready_rx) = mpsc::channel::<Result<()>>();

    let (stop2, paused2, segments2, elapsed2) = (stop.clone(), paused.clone(), segments.clone(), elapsed_ms.clone());
    let thread = std::thread::Builder::new()
        .name("observer-live".into())
        .spawn(move || -> Result<Vec<Segment>> {
            let transcriber = match Transcriber::load_best(&model) {
                Ok(t) => t,
                Err(e) => {
                    let _ = ready_tx.send(Err(Error::Msg(e.to_string())));
                    return Err(e);
                }
            };
            let new_cap = || Capture {
                inbox: Arc::new(Mutex::new(Vec::new())),
                paused: paused2.clone(),
                level: Arc::new(AtomicU32::new(0)),
                frames: Arc::new(AtomicU64::new(0)),
                error: Arc::new(Mutex::new(None)),
            };
            // "mix:mic|loopback:x" = microfoon (klok) + systeemgeluid erbij gemengd.
            let (primary_id, second_id) = match device_id.as_deref().and_then(|d| d.strip_prefix("mix:")) {
                Some(rest) => {
                    let (a, b) = rest.split_once('|').unwrap_or((rest, ""));
                    (Some(a.to_string()), Some(b.to_string()).filter(|b| !b.is_empty()))
                }
                None => (device_id.clone(), None),
            };
            let cap = new_cap();
            let (stream, rate) = match open_stream(primary_id.as_deref(), &cap) {
                Ok(s) => s,
                Err(e) => {
                    let _ = ready_tx.send(Err(Error::Msg(e.to_string())));
                    return Err(e);
                }
            };
            let second = match second_id {
                Some(id) => {
                    let c2 = new_cap();
                    match open_stream(Some(&id), &c2) {
                        Ok((s2, _)) => Some((c2, s2)),
                        Err(e) => {
                            let _ = ready_tx.send(Err(Error::Msg(e.to_string())));
                            return Err(e);
                        }
                    }
                }
                None => None,
            };
            let mut pending_sys: Vec<f32> = Vec::new();
            let _ = ready_tx.send(Ok(()));

            let mut chunker = Chunker::new(6.0, 20.0);
            let mut prompt = String::new();
            let hint: Option<String> = hint.map(|h| h.chars().take(120).collect());
            let mfcc = voices2.as_ref().map(|_| crate::diarize::Mfcc::new());
            let handle = |start: u64, chunk: Vec<f32>, prompt: &mut String| {
                if is_silent(&chunk) {
                    emit(LiveEvent::Quiet { level: loudest(&chunk) });
                    return;
                }
                emit(LiveEvent::Busy { busy: true });
                match process_chunk(&transcriber, &opts, start, &chunk, prompt, hint.as_deref()) {
                    Ok(new) if !new.is_empty() => {
                        if let (Some(v), Some(m)) = (&voices2, &mfcc) {
                            let base = start * 1000 / SR as u64;
                            let emb: Vec<Option<Vec<f32>>> = new
                                .iter()
                                .map(|s| {
                                    let a = ((s.start_ms.saturating_sub(base)) as usize * SR / 1000).min(chunk.len());
                                    let b = ((s.end_ms.saturating_sub(base)) as usize * SR / 1000).min(chunk.len());
                                    if b > a { m.embed(&chunk[a..b]) } else { None }
                                })
                                .collect();
                            if let Ok(mut g) = v.lock() {
                                g.extend(emb);
                            }
                        }
                        if let Ok(mut g) = segments2.lock() {
                            g.extend(new.iter().cloned());
                        }
                        emit(LiveEvent::Segments { segments: new });
                    }
                    Ok(_) => {}
                    Err(e) => emit(LiveEvent::Error { message: e.to_string() }),
                }
                emit(LiveEvent::Busy { busy: false });
            };

            let fatal = loop {
                std::thread::sleep(Duration::from_millis(200));
                let fatal = cap.error.lock().ok().and_then(|g| g.clone());
                if let Some((c2, _)) = &second {
                    // Systeemgeluid levert niets tijdens stilte: wat er is, mengen we bij de microfoon.
                    if let Ok(mut g2) = c2.inbox.lock() {
                        pending_sys.extend(g2.drain(..));
                    }
                    if pending_sys.len() > SR * 2 {
                        let drop = pending_sys.len() - SR * 2;
                        pending_sys.drain(..drop);
                    }
                    if let Ok(mut g) = cap.inbox.lock() {
                        let n = g.len().min(pending_sys.len());
                        for (x, y) in g.iter_mut().zip(pending_sys.drain(..n)) {
                            *x = (*x * 0.8 + y * 0.8).clamp(-1.0, 1.0);
                        }
                    }
                    let l2 = f32::from_bits(c2.level.load(Ordering::Relaxed));
                    if l2 > f32::from_bits(cap.level.load(Ordering::Relaxed)) {
                        cap.level.store(l2.to_bits(), Ordering::Relaxed);
                    }
                }
                if let Ok(mut g) = cap.inbox.lock() {
                    if let Some(a) = &audio2 {
                        if let Ok(mut a) = a.lock() {
                            a.extend(crate::audio::encode(&g));
                        }
                    }
                    chunker.push(&g);
                    g.clear();
                }
                let ms = cap.frames.load(Ordering::Relaxed) * 1000 / rate.max(1) as u64;
                elapsed2.store(ms, Ordering::SeqCst);
                emit(LiveEvent::Level { level: f32::from_bits(cap.level.load(Ordering::Relaxed)), elapsed_ms: ms });
                if stop2.load(Ordering::SeqCst) || fatal.is_some() {
                    break fatal;
                }
                let flush = paused2.load(Ordering::SeqCst);
                while let Some((start, chunk)) = chunker.next(flush) {
                    handle(start, chunk, &mut prompt);
                }
            };

            drop(stream);
            drop(second);
            if let Ok(mut g) = cap.inbox.lock() {
                if let Some(a) = &audio2 {
                    if let Ok(mut a) = a.lock() {
                        a.extend(crate::audio::encode(&g));
                    }
                }
                chunker.push(&g);
                g.clear();
            }
            while let Some((start, chunk)) = chunker.next(true) {
                handle(start, chunk, &mut prompt);
            }
            if let Some(message) = fatal {
                emit(LiveEvent::Error { message });
            }
            Ok(segments2.lock().map(|s| s.clone()).unwrap_or_default())
        })
        .map_err(|e| Error::Msg(format!("Opname starten mislukt: {e}")))?;

    match ready_rx.recv_timeout(Duration::from_secs(120)) {
        Ok(Ok(())) => Ok(LiveSession { stop, paused, segments, elapsed_ms, marks: Mutex::new(Vec::new()), audio, voices, thread: Some(thread) }),
        Ok(Err(e)) => {
            let _ = thread.join();
            Err(e)
        }
        Err(_) => {
            stop.store(true, Ordering::SeqCst);
            Err(Error::Msg("Het starten van de opname duurde te lang.".into()))
        }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn macos_version_check() {
        assert!(version_at_least("14.6", 14, 6));
        assert!(version_at_least("14.6.1\n", 14, 6));
        assert!(version_at_least("15.0", 14, 6));
        assert!(version_at_least("26.1", 14, 6));
        assert!(!version_at_least("14.5", 14, 6));
        assert!(!version_at_least("13.6.9", 14, 6));
        assert!(!version_at_least("", 14, 6));
    }

    use super::*;

    fn tone(secs: f32, amp: f32) -> Vec<f32> {
        (0..(secs * SR as f32) as usize).map(|i| (i as f32 * 0.07).sin() * amp).collect()
    }

    #[test]
    fn waits_for_enough_audio() {
        let mut c = Chunker::new(6.0, 20.0);
        c.push(&tone(3.0, 0.3));
        assert!(c.next(false).is_none());
    }

    #[test]
    fn cuts_on_pause_after_min_length() {
        let mut c = Chunker::new(6.0, 20.0);
        c.push(&tone(7.0, 0.3));
        assert!(c.next(false).is_none(), "nog aan het praten: wachten");
        c.push(&tone(0.6, 0.0));
        let (start, chunk) = c.next(false).expect("stilte na 7s: knippen");
        assert_eq!(start, 0);
        assert_eq!(chunk.len(), (7.6 * SR as f32) as usize);
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn long_speech_is_cut_at_quietest_point_and_timestamps_continue() {
        let mut c = Chunker::new(6.0, 20.0);
        c.push(&tone(10.0, 0.3));
        c.push(&tone(0.5, 0.001)); // korte adempauze op 10s
        c.push(&tone(12.0, 0.3));
        let (s1, a) = c.next(false).expect("boven max: knippen");
        assert_eq!(s1, 0);
        let secs = a.len() as f32 / SR as f32;
        assert!((10.0..10.6).contains(&secs), "geknipt op {secs}s");
        let rest = c.pending();
        c.push(&tone(0.6, 0.0));
        let (s2, b) = c.next(false).expect("rest + stilte");
        assert_eq!(s2, a.len() as u64);
        assert_eq!(b.len(), rest + (0.6 * SR as f32) as usize);
    }

    #[test]
    fn flush_returns_partial_and_drops_tiny_bits() {
        let mut c = Chunker::new(6.0, 20.0);
        c.push(&tone(2.0, 0.3));
        let (_, a) = c.next(true).expect("flush");
        assert_eq!(a.len(), 2 * SR);
        c.push(&tone(0.6, 0.3));
        assert!(c.next(true).is_none(), "korter dan 1 s: weggooien");
        assert_eq!(c.pending(), 0);
        c.push(&tone(1.5, 0.3));
        let (s, _) = c.next(true).unwrap();
        assert_eq!(s, (2.6 * SR as f32) as u64, "tijd loopt door na weggegooid stukje");
    }

    #[test]
    fn quiet_speech_is_boosted_but_capped() {
        let mut a = tone(1.0, 0.02);
        boost(&mut a);
        let peak = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!((0.15..0.21).contains(&peak), "max 10x: {peak}");
        let mut b = tone(1.0, 0.5);
        boost(&mut b);
        let peak = b.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!((0.85..0.91).contains(&peak), "{peak}");
    }

    #[test]
    fn quiet_mic_still_cuts_on_pauses() {
        let mut c = Chunker::new(6.0, 20.0);
        c.push(&tone(7.0, 0.01)); // zachte spraak
        assert!(c.next(false).is_none(), "nog aan het praten");
        c.push(&tone(0.6, 0.0003)); // pauze met wat ruis
        assert!(c.next(false).is_some());
    }

    #[test]
    fn silence_and_hallucinations() {
        assert!(is_silent(&tone(1.0, 0.001)));
        assert!(!is_silent(&tone(1.0, 0.05)));
        // Zachte microfoon: 20 s met maar 2 s zachte spraak is géén stilte.
        let mut quiet = tone(9.0, 0.0002);
        quiet.extend(tone(2.0, 0.01));
        quiet.extend(tone(9.0, 0.0002));
        assert!(rms(&quiet) < 0.0025, "het oude gemiddelde zou dit als stilte zien");
        assert!(!is_silent(&quiet));
        for t in ["[Muziek]", "(applaus)", "Ondertiteling door de Amara.org gemeenschap", "Bedankt voor het kijken!", "...", "Thanks for watching"] {
            assert!(is_hallucination(t), "{t}");
        }
        assert!(!is_hallucination("Een subnet splitst een netwerk op."));
        let recent = normalize("En dus, mijn vrienden: vraag niet wat je land voor jou kan doen.");
        assert!(is_echo("vraag niet wat je land voor jou kan doen", &recent));
        assert!(!is_echo("Vraag wat jij voor je land kan doen.", &recent));
        assert!(!is_echo("Ja.", &recent), "korte woorden zijn geen echo");
    }
}
