pub const RATE: u32 = 22050;

/// Ruído branco determinístico (xorshift) — base de passos, quebra de bloco, vento.
pub struct Noise(u32);
impl Noise {
    pub fn new(seed: u32) -> Self { Self(seed | 1) }
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Som genérico: mistura tom + ruído com envelope exponencial. Parâmetros definem o "material".
/// `freq` Hz, `noise` 0..1 (quanto é ruído), `decay` seg. Ex.: pedra = freq 90, noise .8, decay .12.
pub fn hit(freq: f32, noise: f32, decay: f32, seed: u32) -> Vec<i16> {
    let n = (RATE as f32 * decay * 4.0) as usize;
    let mut r = Noise::new(seed);
    (0..n).map(|i| {
        let t = i as f32 / RATE as f32;
        let env = (-t / decay).exp();
        let tone = (t * freq * std::f32::consts::TAU).sin();
        ((tone * (1.0 - noise) + r.next() * noise) * env * 12000.0) as i16
    }).collect()
}

/// WAV PCM16 mono em memória (formato universal, sem libs).
pub fn wav(pcm: &[i16]) -> Vec<u8> {
    let d = pcm.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + d as usize);
    o.extend(b"RIFF"); o.extend((36 + d).to_le_bytes()); o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(1u16.to_le_bytes());
    o.extend(RATE.to_le_bytes()); o.extend((RATE * 2).to_le_bytes());
    o.extend(2u16.to_le_bytes()); o.extend(16u16.to_le_bytes());
    o.extend(b"data"); o.extend(d.to_le_bytes());
    for s in pcm { o.extend(s.to_le_bytes()) }
    o
}

#[cfg(test)] mod t { use super::*; #[test] fn wav_ok() { let w = wav(&hit(90., 0.8, 0.1, 1)); assert_eq!(&w[..4], b"RIFF"); } }
