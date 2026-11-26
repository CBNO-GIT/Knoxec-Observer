//! Sprekerherkenning (experimenteel), volledig lokaal en zonder extra model.
//! Per zin maken we een "stemafdruk" (MFCC: hoe het klankspectrum eruitziet) en groeperen we
//! zinnen die op elkaar lijken. Werkt het best met duidelijke wissels tussen 2 à 3 sprekers
//! (docent en student); bij overlap of veel ruis kan het mislukken.
use realfft::RealFftPlanner;

const SR: usize = 16_000;
const FRAME: usize = 400; // 25 ms
const HOP: usize = 160; // 10 ms
const NFFT: usize = 512;
const MELS: usize = 26;
const CEPS: usize = 13;

fn hz_to_mel(f: f32) -> f32 {
    2595.0 * (1.0 + f / 700.0).log10()
}
fn mel_to_hz(m: f32) -> f32 {
    700.0 * (10f32.powf(m / 2595.0) - 1.0)
}

/// Rekent MFCC's uit. Hergebruikt de FFT tussen aanroepen.
pub struct Mfcc {
    fft: std::sync::Arc<dyn realfft::RealToComplex<f32>>,
    filters: Vec<Vec<(usize, f32)>>,
    window: Vec<f32>,
}

impl Default for Mfcc {
    fn default() -> Self {
        Self::new()
    }
}

impl Mfcc {
    pub fn new() -> Self {
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(NFFT);
        let (lo, hi) = (hz_to_mel(80.0), hz_to_mel(7600.0));
        let pts: Vec<usize> = (0..MELS + 2)
            .map(|i| ((NFFT + 1) as f32 * mel_to_hz(lo + (hi - lo) * i as f32 / (MELS + 1) as f32) / SR as f32) as usize)
            .collect();
        let filters = (1..=MELS)
            .map(|m| {
                let (a, b, c) = (pts[m - 1], pts[m], pts[m + 1]);
                let mut f = Vec::new();
                for k in a..c.max(a + 1) {
                    let w = if k < b { (k - a) as f32 / (b - a).max(1) as f32 } else { (c - k) as f32 / (c - b).max(1) as f32 };
                    if w > 0.0 {
                        f.push((k, w));
                    }
                }
                f
            })
            .collect();
        let window = (0..FRAME).map(|i| 0.54 - 0.46 * (std::f32::consts::TAU * i as f32 / (FRAME - 1) as f32).cos()).collect();
        Self { fft, filters, window }
    }

    /// (MFCC c1..c12, energie) per frame.
    fn frames(&self, x: &[f32]) -> Vec<([f32; CEPS - 1], f32)> {
        let mut out = Vec::new();
        let mut input = self.fft.make_input_vec();
        let mut spec = self.fft.make_output_vec();
        let mut i = 0;
        while i + FRAME <= x.len() {
            input.iter_mut().for_each(|v| *v = 0.0);
            let mut energy = 0.0;
            for j in 0..FRAME {
                let v = x[i + j] * self.window[j];
                input[j] = v;
                energy += v * v;
            }
            if self.fft.process(&mut input, &mut spec).is_ok() {
                let power: Vec<f32> = spec.iter().map(|c| c.norm_sqr()).collect();
                let logmel: Vec<f32> = self.filters.iter().map(|f| (f.iter().map(|(k, w)| power[*k] * w).sum::<f32>() + 1e-10).ln()).collect();
                let mut c = [0f32; CEPS - 1];
                for (n, slot) in c.iter_mut().enumerate() {
                    let n = n + 1; // c0 (luidheid) overslaan
                    *slot = logmel.iter().enumerate().map(|(m, v)| v * ((std::f32::consts::PI * n as f32 * (m as f32 + 0.5)) / MELS as f32).cos()).sum();
                }
                out.push((c, energy));
            }
            i += HOP;
        }
        out
    }

    /// Stemafdruk van een stuk audio: gemiddelde en spreiding van de MFCC's over de luidste frames.
    pub fn embed(&self, x: &[f32]) -> Option<Vec<f32>> {
        let fr = self.frames(x);
        if fr.len() < 20 {
            return None; // korter dan ~0,2 s: te weinig om iets over te zeggen
        }
        let mut energies: Vec<f32> = fr.iter().map(|f| f.1).collect();
        energies.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let thr = energies[energies.len() / 2];
        let voiced: Vec<&[f32; CEPS - 1]> = fr.iter().filter(|f| f.1 >= thr && f.1 > 1e-7).map(|f| &f.0).collect();
        if voiced.len() < 10 {
            return None;
        }
        let n = voiced.len() as f32;
        let mut mean = vec![0f32; CEPS - 1];
        for v in &voiced {
            for (m, x) in mean.iter_mut().zip(v.iter()) {
                *m += x / n;
            }
        }
        let mut std = vec![0f32; CEPS - 1];
        for v in &voiced {
            for ((s, x), m) in std.iter_mut().zip(v.iter()).zip(mean.iter()) {
                *s += (x - m).powi(2) / n;
            }
        }
        Some(mean.into_iter().chain(std.into_iter().map(f32::sqrt)).collect())
    }
}

fn cosine_dist(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    if na == 0.0 || nb == 0.0 {
        return 1.0;
    }
    1.0 - dot / (na * nb)
}

/// Groepeert stemafdrukken. `speakers` = vast aantal (bv. 2), of `None` = automatisch (max 6).
/// Geeft per afdruk een sprekernummer 0.., op volgorde van eerste keer spreken. `None`-afdrukken
/// (te kort) krijgen de spreker van de vorige zin.
pub fn cluster(embeddings: &[Option<Vec<f32>>], speakers: Option<usize>) -> Vec<u8> {
    let idx: Vec<usize> = (0..embeddings.len()).filter(|i| embeddings[*i].is_some()).collect();
    if idx.is_empty() {
        return vec![0; embeddings.len()];
    }
    // Normaliseren per kenmerk (zoals CMVN), zodat elk kenmerk even zwaar telt.
    let dim = embeddings[idx[0]].as_ref().unwrap().len();
    let mut mean = vec![0f32; dim];
    let mut sd = vec![0f32; dim];
    for &i in &idx {
        for (m, x) in mean.iter_mut().zip(embeddings[i].as_ref().unwrap()) {
            *m += x / idx.len() as f32;
        }
    }
    for &i in &idx {
        for ((s, x), m) in sd.iter_mut().zip(embeddings[i].as_ref().unwrap()).zip(&mean) {
            *s += (x - m).powi(2) / idx.len() as f32;
        }
    }
    let norm: Vec<Vec<f32>> = idx
        .iter()
        .map(|&i| embeddings[i].as_ref().unwrap().iter().zip(&mean).zip(&sd).map(|((x, m), s)| (x - m) / (s.sqrt() + 1e-6)).collect())
        .collect();

    // Agglomeratief (average linkage).
    let mut clusters: Vec<Vec<usize>> = (0..norm.len()).map(|i| vec![i]).collect();
    let target = speakers.unwrap_or(1).max(1);
    let threshold = 0.9; // alleen bij automatisch
    let dist = |a: &Vec<usize>, b: &Vec<usize>| -> f32 {
        let mut s = 0.0;
        for &i in a {
            for &j in b {
                s += cosine_dist(&norm[i], &norm[j]);
            }
        }
        s / (a.len() * b.len()) as f32
    };
    while clusters.len() > target {
        let mut best = (0, 1, f32::MAX);
        for a in 0..clusters.len() {
            for b in a + 1..clusters.len() {
                let d = dist(&clusters[a], &clusters[b]);
                if d < best.2 {
                    best = (a, b, d);
                }
            }
        }
        if speakers.is_none() && (best.2 > threshold && clusters.len() <= 6) {
            break;
        }
        let merged = clusters.remove(best.1);
        clusters[best.0].extend(merged);
    }

    let mut label = vec![u8::MAX; embeddings.len()];
    for (c, members) in clusters.iter().enumerate() {
        for &m in members {
            label[idx[m]] = c as u8;
        }
    }
    // Te korte zinnen: spreker van de vorige (of volgende) zin.
    for i in 0..label.len() {
        if label[i] == u8::MAX {
            label[i] = if i > 0 { label[i - 1] } else { label.iter().copied().find(|l| *l != u8::MAX).unwrap_or(0) };
        }
    }
    // Hernummeren in volgorde van eerste keer spreken.
    let mut map = std::collections::HashMap::new();
    label.iter().map(|l| { let n = map.len() as u8; *map.entry(*l).or_insert(n) }).collect()
}

/// Sprekers voor een transcript, uit de volledige audio (16 kHz).
pub fn speakers_for(audio: &[f32], segments: &[crate::notes::Segment], speakers: Option<usize>) -> Vec<u8> {
    let m = Mfcc::new();
    let emb: Vec<Option<Vec<f32>>> = segments
        .iter()
        .map(|s| {
            let a = (s.start_ms as usize * SR / 1000).min(audio.len());
            let b = (s.end_ms as usize * SR / 1000).min(audio.len());
            if b > a { m.embed(&audio[a..b]) } else { None }
        })
        .collect();
    cluster(&emb, speakers)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::Segment;

    /// "Stem": een paar harmonischen met een eigen klankkleur, plus wat ruis.
    fn voice(secs: f32, f0: f32, bright: f32, seed: u32) -> Vec<f32> {
        let mut s = seed;
        (0..(secs * SR as f32) as usize)
            .map(|i| {
                let t = i as f32 / SR as f32;
                let mut v = 0.0;
                for h in 1..12 {
                    v += (std::f32::consts::TAU * f0 * h as f32 * t).sin() * bright.powi(h) ;
                }
                s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                v * 0.2 + ((s >> 9) as f32 / (1u32 << 23) as f32 - 0.5) * 0.01
            })
            .collect()
    }

    #[test]
    fn two_clear_voices_are_separated() {
        // A B A A B: lage, donkere stem tegen hoge, heldere stem.
        let parts = [(120.0, 0.5), (260.0, 0.9), (125.0, 0.5), (118.0, 0.5), (255.0, 0.9)];
        let mut audio = Vec::new();
        let mut segs = Vec::new();
        for (i, (f0, br)) in parts.iter().enumerate() {
            let start = audio.len() as u64 * 1000 / SR as u64;
            audio.extend(voice(1.5, *f0, *br, i as u32 + 1));
            let end = audio.len() as u64 * 1000 / SR as u64;
            segs.push(Segment { start_ms: start, end_ms: end, text: format!("zin {i}") });
        }
        assert_eq!(speakers_for(&audio, &segs, Some(2)), [0, 1, 0, 0, 1]);
    }

    #[test]
    fn short_segments_inherit_and_empty_is_safe() {
        assert_eq!(cluster(&[], Some(2)), Vec::<u8>::new());
        let e = vec![Some(vec![1.0, 0.0]), None, Some(vec![0.0, 1.0]), None];
        let l = cluster(&e, Some(2));
        assert_eq!(l, [0, 0, 1, 1]);
        assert_eq!(cluster(&[None, None], Some(2)), [0, 0]);
    }
}
