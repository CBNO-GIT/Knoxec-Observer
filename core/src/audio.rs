//! Audio bewaren (optioneel) om terug te spelen bij het transcript.
//! G.711 µ-law op 16 kHz: 1 byte per sample, ongeveer 58 MB per uur, goed verstaanbaar voor spraak.
//! Het bestand wordt versleuteld bewaard zoals de lessen (zie vault).

pub const RATE: u32 = 16_000;

fn encode_sample(x: f32) -> u8 {
    const BIAS: i32 = 0x84;
    const CLIP: i32 = 32_635;
    let mut s = (x.clamp(-1.0, 1.0) * 32_767.0) as i32;
    let sign = if s < 0 { 0x80 } else { 0 };
    if s < 0 {
        s = -s;
    }
    s = s.min(CLIP) + BIAS;
    let mut exp = 7;
    let mut mask = 0x4000;
    while exp > 0 && s & mask == 0 {
        exp -= 1;
        mask >>= 1;
    }
    let mantissa = (s >> (exp + 3)) & 0x0F;
    !(sign | (exp << 4) | mantissa) as u8
}

fn decode_sample(u: u8) -> i16 {
    let u = !u;
    let sign = u & 0x80;
    let exp = ((u >> 4) & 0x07) as i32;
    let mantissa = (u & 0x0F) as i32;
    let s = (((mantissa << 3) + 0x84) << exp) - 0x84;
    (if sign != 0 { -s } else { s }) as i16
}

pub fn encode(samples: &[f32]) -> Vec<u8> {
    samples.iter().map(|&x| encode_sample(x)).collect()
}

/// µ-law naar een gewone 16-bit WAV die elke speler (en de webview) afspeelt.
pub fn to_wav(mulaw: &[u8]) -> Vec<u8> {
    let data_len = (mulaw.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &u in mulaw {
        out.extend_from_slice(&decode_sample(u).to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_is_close_and_wav_is_valid() {
        let x: Vec<f32> = (0..1600).map(|i| (i as f32 * 0.05).sin() * 0.6).collect();
        let enc = encode(&x);
        assert_eq!(enc.len(), x.len());
        let wav = to_wav(&enc);
        assert_eq!(&wav[..4], b"RIFF");
        assert_eq!(wav.len(), 44 + x.len() * 2);
        for (i, orig) in x.iter().enumerate() {
            let s = i16::from_le_bytes([wav[44 + i * 2], wav[45 + i * 2]]) as f32 / 32_767.0;
            assert!((s - orig).abs() < 0.03, "sample {i}: {s} vs {orig}");
        }
        assert_eq!(decode_sample(encode_sample(0.0)).abs() < 10, true);
    }
}
