//! Ruisonderdrukking met RNNoise (via `nnnoiseless`, puur Rust, geen extra installatie).
//! RNNoise werkt op 48 kHz; onze audio is 16 kHz. We zetten tijdelijk om (x3), filteren
//! en zetten terug. Kost weinig: ruim sneller dan realtime, ook op een oude laptop.
use nnnoiseless::DenoiseState;

const UP: usize = 3; // 16 kHz → 48 kHz
const FRAME: usize = DenoiseState::FRAME_SIZE; // 480 samples = 10 ms op 48 kHz
/// Een beetje van het origineel erbij houden: zachte spraak verdwijnt dan nooit helemaal.
const DRY: f32 = 0.1;

/// Geeft een ontruiste kopie van 16 kHz mono audio terug (zelfde lengte).
pub fn denoise_16k(audio: &[f32]) -> Vec<f32> {
    if audio.is_empty() {
        return Vec::new();
    }
    // Lineair opschalen naar 48 kHz, in het bereik van 16-bit audio zoals RNNoise verwacht.
    let n48 = audio.len() * UP;
    let mut up = Vec::with_capacity(n48 + FRAME);
    for i in 0..audio.len() {
        let a = audio[i];
        let b = audio.get(i + 1).copied().unwrap_or(a);
        for k in 0..UP {
            up.push((a + (b - a) * k as f32 / UP as f32) * 32767.0);
        }
    }
    up.resize(n48.div_ceil(FRAME) * FRAME, 0.0);

    let mut state = DenoiseState::new();
    let mut out48 = vec![0.0f32; up.len()];
    for (inp, out) in up.chunks_exact(FRAME).zip(out48.chunks_exact_mut(FRAME)) {
        state.process_frame(out, inp);
    }

    // Terug naar 16 kHz (gemiddelde van 3 werkt als eenvoudig anti-aliasfilter).
    (0..audio.len())
        .map(|i| {
            let wet = out48[i * UP..i * UP + UP].iter().sum::<f32>() / (UP as f32 * 32767.0);
            (wet * (1.0 - DRY) + audio[i] * DRY).clamp(-1.0, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// Eenvoudige pseudo-ruis, zonder extra bibliotheek.
    fn noise(n: usize, amp: f32) -> Vec<f32> {
        let mut s: u32 = 12345;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(1_103_515_245).wrapping_add(12345);
                ((s >> 9) as f32 / (1u32 << 23) as f32 * 2.0 - 1.0) * amp
            })
            .collect()
    }

    #[test]
    fn keeps_length_and_reduces_steady_noise() {
        let input = noise(16_000 * 2, 0.05);
        let out = denoise_16k(&input);
        assert_eq!(out.len(), input.len());
        // Na de eerste halve seconde (opwarmen) moet de ruis duidelijk zachter zijn.
        let before = rms(&input[8000..]);
        let after = rms(&out[8000..]);
        assert!(after < before * 0.6, "ruis van {before} naar {after}");
    }

    #[test]
    fn empty_and_tiny_inputs() {
        assert!(denoise_16k(&[]).is_empty());
        assert_eq!(denoise_16k(&[0.1, -0.1, 0.2]).len(), 3);
    }
}
