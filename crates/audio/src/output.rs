//! Saída de som: um thread mistura as vozes e manda PCM para o tocador do sistema (`aplay` ou `paplay`), sem libs.
use crate::synth::{Noise, RATE};
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub enum Material { Stone, Grass, Wood, Sand }

/// Ruído filtrado + um tom, com queda exponencial: cada material tem seu filtro, tom e duração.
pub fn material(m: Material, seed: u32) -> Vec<i16> {
    // (filtro passa-baixa 0..1, tom Hz, quanto é tom, queda s)
    let (cut, freq, tone, decay) = match m { Material::Stone => (0.55, 180.0, 0.15, 0.025), Material::Grass => (0.25, 90.0, 0.05, 0.045), Material::Wood => (0.18, 210.0, 0.55, 0.035), Material::Sand => (0.8, 60.0, 0.0, 0.05) };
    let (mut r, mut low) = (Noise::new(seed), 0.0f32);
    let gain = 14000.0 / (cut as f32).sqrt();
    (0..(RATE as f32 * decay * 5.0) as usize).map(|i| {
        let t = i as f32 / RATE as f32;
        low += cut * (r.next() - low);
        let v = low * (1.0 - tone) + (t * freq * std::f32::consts::TAU).sin() * tone * cut.sqrt();
        (v * gain * (-t / decay).exp() * (t * 400.0).min(1.0)).clamp(-32000.0, 32000.0) as i16
    }).collect()
}

pub struct Output(mpsc::Sender<(Arc<Vec<i16>>, f32)>);

impl Output {
    /// `None` se não houver `aplay` nem `paplay`.
    pub fn open() -> Option<Self> {
        let rate = RATE.to_string();
        let start = |cmd: &str, args: &[&str]| Command::new(cmd).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        let mut child = start("aplay", &["-q", "-t", "raw", "-f", "S16_LE", "-c", "1", "-r", &rate, "--buffer-time=60000"])
            .or_else(|| start("paplay", &["--raw", "--format=s16le", "--channels=1", &format!("--rate={rate}"), "--latency-msec=60"]))?;
        let mut pipe = child.stdin.take()?;
        let (tx, rx) = mpsc::channel::<(Arc<Vec<i16>>, f32)>();
        std::thread::spawn(move || {
            const N: usize = 441; // 20 ms
            let mut voices: Vec<(Arc<Vec<i16>>, usize, f32)> = vec![];
            let (mut t0, mut sent) = (Instant::now(), 0u64);
            'run: loop {
                loop {
                    match rx.try_recv() { Ok((s, v)) => if voices.len() < 16 { voices.push((s, 0, v)) }, Err(mpsc::TryRecvError::Empty) => break, Err(_) => break 'run }
                }
                let mut mix = [0.0f32; N];
                for (s, at, v) in &mut voices { for (m, x) in mix.iter_mut().zip(&s[*at..]) { *m += *x as f32 * *v } *at = (*at + N).min(s.len()) }
                voices.retain(|v| v.1 < v.0.len());
                let bytes: Vec<u8> = mix.iter().flat_map(|&x| (x.clamp(-32768.0, 32767.0) as i16).to_le_bytes()).collect();
                if pipe.write_all(&bytes).is_err() { break }
                sent += N as u64;
                // fica só 60 ms à frente do relógio (o cano cheio atrasaria o som em mais de 1 s)
                let ahead = Duration::from_secs_f64(sent as f64 / RATE as f64).saturating_sub(t0.elapsed());
                if let Some(d) = ahead.checked_sub(Duration::from_millis(60)) { std::thread::sleep(d) }
                if ahead.is_zero() { (t0, sent) = (Instant::now(), 0) }
            }
            drop(pipe);
            let _ = child.wait();
        });
        Some(Self(tx))
    }
    pub fn play(&self, sound: &Arc<Vec<i16>>, volume: f32) { let _ = self.0.send((sound.clone(), volume)); }
}
