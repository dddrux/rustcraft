//! Saída de som: um thread mistura as vozes e manda PCM para o tocador do sistema (`aplay` ou `paplay`), sem libs.
use crate::synth::{Noise, RATE};
#[cfg(not(any(target_os = "android", target_os = "ios", windows)))] use std::io::Write;
#[cfg(not(any(target_os = "android", target_os = "ios", windows)))] use std::process::{Command, Stdio};
use std::sync::{mpsc, Arc};
#[cfg(not(any(target_os = "android", target_os = "ios", windows)))] use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub enum Material { Stone, Grass, Wood, Sand, Gravel }

/// Som de bloco por síntese granular: vários estalos curtos de ruído filtrado (o "crunch") + ressonância do material.
/// `long` = quebrar/colocar (mais grãos e mais cauda); senão, passo/golpe. Cada `seed` é uma variação (tom incluso).
pub fn material(m: Material, long: bool, seed: u32) -> Vec<i16> {
    // (passa-baixa 0..1, passa-alta 0..1, grãos, queda do grão s, espalhamento s, tom Hz, peso do tom, queda do tom s)
    let (lp, hp, grains, gd, spread, freq, tone, td): (f32, f32, u32, f32, f32, f32, f32, f32) = match m {
        Material::Stone => (0.50, 0.08, 7, 0.009, 0.060, 150.0, 0.35, 0.022),
        Material::Grass => (0.30, 0.12, 14, 0.008, 0.095, 90.0, 0.05, 0.030),
        Material::Wood => (0.22, 0.03, 4, 0.010, 0.035, 185.0, 1.10, 0.038),
        Material::Sand => (0.65, 0.30, 26, 0.006, 0.110, 70.0, 0.0, 0.020),
        Material::Gravel => (0.42, 0.06, 13, 0.011, 0.115, 110.0, 0.12, 0.018),
    };
    let mut r = Noise::new(seed.wrapping_mul(2654435761));
    let mut unit = Noise::new(seed.wrapping_add(977).wrapping_mul(40503));
    let mut rnd = move || unit.next() * 0.5 + 0.5;   // 0..1
    let pitch = 0.85 + rnd() * 0.3;
    let (count, spread, gd) = if long { (grains * 2 + 4, spread * 1.9, gd * 1.5) } else { (grains, spread, gd) };
    let rate = RATE as f32;
    let mut out = vec![0.0f32; (rate * (spread + gd * 6.0 + td * 3.0)) as usize];
    for g in 0..count {
        // o primeiro grão é o ataque; os demais se concentram no começo e enfraquecem
        let at = if g == 0 { 0.0 } else { rnd().powf(1.4) * spread };
        let amp = if g == 0 { 1.0 } else { (0.25 + rnd() * 0.65) * (1.0 - at / spread * 0.6) };
        let cut = (lp * pitch * (0.7 + rnd() * 0.6)).min(0.95);
        let (mut low, mut slow) = (0.0f32, 0.0f32);
        let start = (at * rate) as usize;
        for (i, o) in out.iter_mut().skip(start).take((gd * 6.0 * rate) as usize).enumerate() {
            let t = i as f32 / rate;
            low += cut * (r.next() - low);
            slow += hp * (low - slow);
            *o += (low - slow) * amp * (-t / gd).exp() * (t * 900.0).min(1.0);
        }
    }
    let peak = out.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
    let mut phase = 0.0f32;
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / rate;
        phase += std::f32::consts::TAU * freq * pitch * (1.0 - (t * 4.0).min(0.3)) / rate;   // tom cai um pouco: "toc"
        *o = *o / peak + (phase.sin() + 0.35 * (phase * 2.7).sin()) * tone * (-t / td).exp() * (t * 600.0).min(1.0);
    }
    let peak = out.iter().fold(1e-6f32, |a, x| a.max(x.abs()));
    let n = out.len();
    out.iter().enumerate().map(|(i, x)| (x / peak * 14000.0 * ((n - i) as f32 / (n as f32 * 0.15)).min(1.0)) as i16).collect()
}

#[cfg(target_os = "android")] use crate::android::{paused, Stream};
#[cfg(target_os = "ios")] use crate::ios::{paused, Stream};
#[cfg(windows)] use crate::windows::{paused, Stream};

enum Msg { Play(Arc<Vec<i16>>, [f32; 2]), Loop(usize, Arc<Vec<i16>>, f32, f32), Stream(Vec<i16>, f32) }

/// Som ambiente em laço: ganho e abafamento deslizam até o alvo; sem renovação, some sozinho.
struct Amb { data: Arc<Vec<i16>>, at: usize, gain: f32, goal: f32, cut: f32, cut_goal: f32, low: [f32; 2], ttl: u32 }
#[derive(Default)]
struct Mixer { voices: Vec<(Arc<Vec<i16>>, usize, [f32; 2])>, amb: [Option<Amb>; 4], tv: std::collections::VecDeque<i16>, tv_vol: f32, tv_on: bool }
impl Mixer {
    fn take(&mut self, m: Msg) {
        match m {
            Msg::Stream(pcm, _) if pcm.is_empty() => self.tv.clear(),   // pause/avanço do telão
            Msg::Stream(pcm, vol) => {
                self.tv.extend(pcm);
                self.tv_vol = vol;
                let max = RATE as usize / 2;   // atraso máximo de 0,5 s: descarta o mais velho
                if self.tv.len() > max { self.tv.drain(..self.tv.len() - max); }
            }
            Msg::Play(s, v) => if self.voices.len() < 16 { self.voices.push((s, 0, v)) },
            Msg::Loop(i, data, goal, cut) => {
                if i >= self.amb.len() || data.is_empty() { return }
                let a = self.amb[i].get_or_insert_with(|| Amb { data, at: 0, gain: 0.0, goal, cut, cut_goal: cut, low: [0.0; 2], ttl: 0 });
                (a.goal, a.cut_goal, a.ttl) = (goal, cut, RATE as u32 / 2);
            }
        }
    }
    /// Soma as vozes e os laços em `mix` (estéreo intercalado).
    fn render(&mut self, mix: &mut [f32]) {
        let n = mix.len() / 2;
        for (s, at, v) in &mut self.voices { for (m, x) in mix.chunks_exact_mut(2).zip(&s[*at..]) { m[0] += *x as f32 * v[0]; m[1] += *x as f32 * v[1] } *at = (*at + n).min(s.len()) }
        self.voices.retain(|v| v.1 < v.0.len());
        // som do telão: junta ~150 ms antes de tocar, para a rede não picotar
        self.tv_on = !self.tv.is_empty() && (self.tv_on || self.tv.len() >= RATE as usize * 3 / 20);
        if self.tv_on { for m in mix.chunks_exact_mut(2) { let x = self.tv.pop_front().unwrap_or(0) as f32 * self.tv_vol; m[0] += x; m[1] += x } }
        for a in self.amb.iter_mut().flatten() {
            if a.ttl == 0 { a.goal = 0.0 }
            a.ttl = a.ttl.saturating_sub(n as u32);
            if a.goal == 0.0 && a.gain < 0.001 { a.gain = 0.0; continue }
            let len = a.data.len();
            for m in mix.chunks_exact_mut(2) {
                a.gain += (a.goal - a.gain) * 0.0002;
                a.cut += (a.cut_goal - a.cut) * 0.0004;
                // o ouvido direito lê meia volta adiante: a chuva fica larga, não no meio da cabeça
                for (ear, off) in [0, len / 2].into_iter().enumerate() {
                    a.low[ear] += a.cut * (a.data[(a.at + off) % len] as f32 - a.low[ear]);
                    m[ear] += a.low[ear] * a.gain;
                }
                a.at = (a.at + 1) % len;
            }
        }
    }
}

pub struct Output(mpsc::Sender<Msg>);

#[cfg(target_arch = "wasm32")] #[link(wasm_import_module = "env")] extern "C" { fn js_sound(p: *const i16, n: usize, rate: u32, l: f32, r: f32); }
impl Output {
    #[cfg(target_arch = "wasm32")]
    pub fn open() -> Option<Self> { Some(Self(mpsc::channel().0)) }
    /// Android, iOS e Windows: mixa direto no AAudio / AudioQueue / waveOut.
    #[cfg(any(target_os = "android", target_os = "ios", windows))]
    pub fn open() -> Option<Self> {
        let mut out = Stream::open(RATE as i32, 2, true)?;
        let (tx, rx) = mpsc::channel::<Msg>();
        std::thread::spawn(move || {
            const N: usize = 220; // 10 ms
            let mut mixer = Mixer::default();
            'run: loop {
                loop {
                    match rx.try_recv() { Ok(m) => mixer.take(m), Err(mpsc::TryRecvError::Empty) => break, Err(_) => break 'run }
                }
                if paused() { mixer = Mixer::default(); std::thread::sleep(std::time::Duration::from_millis(50)); continue }
                let mut mix = [0.0f32; N * 2];
                mixer.render(&mut mix);
                out.write(&mix.map(|x| x.clamp(-32768.0, 32767.0) as i16));
            }
        });
        Some(Self(tx))
    }
    /// `None` se não houver `aplay` nem `paplay`.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_arch = "wasm32", windows)))]
    pub fn open() -> Option<Self> {
        let rate = RATE.to_string();
        let start = |cmd: &str, args: &[&str]| Command::new(cmd).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
        let mut child = start("aplay", &["-q", "-t", "raw", "-f", "S16_LE", "-c", "2", "-r", &rate, "--buffer-time=40000", "--period-time=10000"])
            .or_else(|| start("paplay", &["--raw", "--format=s16le", "--channels=2", &format!("--rate={rate}"), "--latency-msec=30"]))?;
        let mut pipe = child.stdin.take()?;
        // cano mínimo (4 KiB ≈ 46 ms): o padrão de 64 KiB acumulava quase 1 s de atraso
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            extern "C" { fn fcntl(fd: i32, cmd: i32, ...) -> i32; }
            unsafe { fcntl(pipe.as_raw_fd(), 1031 /* F_SETPIPE_SZ */, 4096i32) };
        }
        let (tx, rx) = mpsc::channel::<Msg>();
        std::thread::spawn(move || {
            const N: usize = 220; // 10 ms
            let mut mixer = Mixer::default();
            let (mut t0, mut sent) = (Instant::now(), 0u64);
            'run: loop {
                loop {
                    match rx.try_recv() { Ok(m) => mixer.take(m), Err(mpsc::TryRecvError::Empty) => break, Err(_) => break 'run }
                }
                let mut mix = [0.0f32; N * 2];
                mixer.render(&mut mix);
                let bytes: Vec<u8> = mix.iter().flat_map(|&x| (x.clamp(-32768.0, 32767.0) as i16).to_le_bytes()).collect();
                if pipe.write_all(&bytes).is_err() { break }
                sent += N as u64;
                // fica só 60 ms à frente do relógio (o cano cheio atrasaria o som em mais de 1 s)
                let ahead = Duration::from_secs_f64(sent as f64 / RATE as f64).saturating_sub(t0.elapsed());
                if let Some(d) = ahead.checked_sub(Duration::from_millis(20)) { std::thread::sleep(d) }
                if ahead.is_zero() { (t0, sent) = (Instant::now(), 0) }
            }
            drop(pipe);
            let _ = child.wait();
        });
        Some(Self(tx))
    }
    pub fn play(&self, sound: &Arc<Vec<i16>>, volume: f32) { self.play_lr(sound, volume, volume) }
    /// Volume separado por ouvido (som posicionado no mundo).
    pub fn play_lr(&self, sound: &Arc<Vec<i16>>, left: f32, right: f32) {
        #[cfg(target_arch = "wasm32")] unsafe { let _ = &self.0; js_sound(sound.as_ptr(), sound.len(), RATE as u32, left, right) }
        #[cfg(not(target_arch = "wasm32"))] let _ = self.0.send(Msg::Play(sound.clone(), [left, right])); }
    /// Som contínuo (telão): pedaços mono em sequência.
    pub fn stream(&self, pcm: Vec<i16>, volume: f32) { let _ = self.0.send(Msg::Stream(pcm, volume)); }
    /// Renova o laço `slot` (0..4). `cut`: 1 = aberto, perto de 0 = abafado.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ambient(&self, slot: usize, sound: &Arc<Vec<i16>>, gain: f32, cut: f32) { let _ = self.0.send(Msg::Loop(slot, sound.clone(), gain, cut)); }
}
