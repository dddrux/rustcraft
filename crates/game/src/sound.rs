//! Sons do jogo: passos, cavar, quebrar, colocar e clique de menu.
use rc_audio::{output::{material, Material, Output}, synth};
use rc_world::block::*;
use std::sync::Arc;

pub struct Sounds { out: Output, mats: Vec<Vec<Arc<Vec<i16>>>>, turn: std::cell::Cell<u32>, last: std::cell::Cell<u32>, click: Arc<Vec<i16>>, hen: [Vec<Arc<Vec<i16>>>; 2] }

fn find_dir() -> Option<std::path::PathBuf> {
    let exe = std::env::current_exe().ok();
    let near = exe.iter().flat_map(|e| e.ancestors().skip(1));
    std::iter::once(std::path::Path::new(".")).chain(near).map(|d| d.join("assets/sounds/blocks")).find(|d| d.is_dir())
}

/// Amostras de um WAV PCM16 mono 22050 Hz (outro formato = `None`).
fn pcm(b: &[u8]) -> Option<Vec<i16>> {
    if b.len() < 12 || &b[..4] != b"RIFF" || &b[8..12] != b"WAVE" { return None }
    let (mut at, mut ok) = (12, false);
    while at + 8 <= b.len() {
        let len = u32::from_le_bytes(b[at + 4..at + 8].try_into().ok()?) as usize;
        let body = b.get(at + 8..(at + 8).checked_add(len)?)?;
        match &b[at..at + 4] {
            b"fmt " => ok = body.len() >= 16 && body[..8] == [1, 0, 1, 0, 0x22, 0x56, 0, 0] && body[14] == 16,
            b"data" if ok => return Some(body.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]])).collect()),
            _ => {}
        }
        at += 8 + len + (len & 1);
    }
    None
}

#[derive(Clone, Copy)]
pub enum Kind { Step, Dig, Break, Place, Jump, Land }

impl Sounds {
    pub fn open() -> Option<Self> {
        // 7 materiais × (passo, golpe, quebrar, colocar): gravações de `assets/sounds/blocks`, ou síntese se faltarem
        let dir = find_dir();
        let load = |name: String| -> Vec<Arc<Vec<i16>>> { let n = name.as_str(); dir.iter().flat_map(|d| (1..10).map_while(move |i| std::fs::read(d.join(format!("{n}.{i}.wav"))).ok())).filter_map(|b| pcm(&b)).map(Arc::new).collect() };
        let mut mats = vec![];
        for (name, m) in [("stone", Material::Stone), ("grass", Material::Grass), ("wood", Material::Wood), ("sand", Material::Sand), ("gravel", Material::Gravel), ("dirt", Material::Gravel), ("leaves", Material::Grass)] {
            for (k, kind) in ["step", "dig", "break", "place"].into_iter().enumerate() {
                let mut v = load(format!("{name}_{kind}"));
                if v.is_empty() { v = (0..4).map(|i| Arc::new(material(m, k >= 2, 7 + i + m as u32 * 31))).collect() }
                mats.push(v);
            }
        }
        // clique de menu: estalo curto e amadeirado
        let click = load("click".into()).pop().unwrap_or_else(|| Arc::new(synth::hit(1150.0, 0.12, 0.007, 3)));
        // galinha: gravações reais (cacarejo, grito)
        let hen = ["say", "hurt"].map(|k| load(format!("../mobs/chicken_{k}")));
        Some(Self { hen, out: Output::open()?, mats, turn: Default::default(), last: Default::default(), click })
    }
    /// `from` = (centro do bloco, olhos do jogador, yaw); `None` = som do próprio jogador (passos), no centro.
    pub fn block(&self, id: u16, kind: Kind, from: Option<([f32; 3], [f32; 3], f32)>) { self.mix(id, kind, from, 1.0, 0.0) }
    fn mix(&self, id: u16, kind: Kind, from: Option<([f32; 3], [f32; 3], f32)>, scale: f32, side: f32) {
        if id == AIR { return }
        let m = match like(id) { PLANKS | LOG | rc_world::block::CRAFT_TABLE => 2, SAND | SNOW => 3, GRAVEL => 4, DIRT => 5, LEAVES => 6, GRASS => 1, i if is_plant(i) => 1, _ => 0 };
        let (k, v) = match kind { Kind::Step => (0, 0.15), Kind::Dig => (1, 0.25), Kind::Break => (2, 0.8), Kind::Place => (3, 0.7), Kind::Jump => (0, 0.12), Kind::Land => (0, 0.28) };
        let set = &self.mats[m * 4 + k];
        let n = set.len() as u32;
        // variação sorteada (nunca a mesma duas vezes seguidas)
        let t = self.turn.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.turn.set(t);
        let pick = if n > 1 { (self.last.get() + 1 + (t >> 16) % (n - 1)) % n } else { 0 };
        self.last.set(pick);
        // como no vanilla: some linearmente até 16 blocos e puxa para o lado de onde vem
        let (mut gain, mut pan) = (v * scale, side);
        if let Some((at, ear, yaw)) = from {
            let d: [f32; 3] = std::array::from_fn(|i| at[i] - ear[i]);
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.001);
            gain *= (1.0 - len / 16.0).max(0.0);
            pan = 0.6 * (-yaw.cos() * d[0] - yaw.sin() * d[2]) / len;
        }
        let gain = gain * Self::vol();
        self.out.play_lr(&set[pick as usize], gain * (1.0 - pan.max(0.0)), gain * (1.0 + pan.min(0.0)));
    }
    /// Pisada no instante em que o pé toca o chão. `weight`: agachado < andando < correndo; `right` alterna os pés.
    pub fn step(&self, under: u16, weight: f32, right: bool) {
        if under == AIR { return }
        self.mix(under, Kind::Step, None, weight, if right { 0.12 } else { -0.12 });
        if weight > 1.0 { self.play(&Arc::new(synth::hit(if right { 92.0 } else { 80.0 }, 0.45, 0.025, 5)), (weight - 1.0) * 0.22) }   // baque do peso
    }
    /// Impulso ou aterrissagem: toca na hora.
    pub fn hop(&mut self, under: u16, landed: bool) {
        self.block(under, if landed { Kind::Land } else { Kind::Jump }, None);
    }
    /// Aterrissagem amortecida: baque surdo, mais forte quanto maior a queda.
    pub fn land(&self, under: u16, speed: f32) {
        self.block(under, Kind::Dig, None);
        self.play(&Arc::new(synth::hit(85.0, 0.5, 0.05, 5)), (speed * 0.8).min(0.9));
    }
    /// Cacarejo (ou grito ao apanhar) gravado, com tom levemente sorteado; some até 16 blocos.
    pub fn cluck(&self, hurt: bool, dist: f32) {
        let set = &self.hen[hurt as usize];
        if set.is_empty() || dist >= 16.0 { return }
        let t = self.turn.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.turn.set(t);
        let src = &set[(t >> 16) as usize % set.len()];
        let rate = 0.93 + (t >> 8 & 255) as f32 / 255.0 * 0.14;
        let v: Vec<i16> = (0..(src.len() as f32 / rate) as usize).map(|i| { let p = i as f32 * rate; let (j, k) = (p as usize, p.fract()); let a = src[j.min(src.len() - 1)] as f32; (a + (src[(j + 1).min(src.len() - 1)] as f32 - a) * k) as i16 }).collect();
        self.play(&Arc::new(v), (1.0 - dist / 16.0) * if hurt { 0.7 } else { 0.4 })
    }
    /// Mugido (boi) ou grunhido (porco), sintetizados com tom sorteado; some até 20 blocos.
    pub fn cattle(&self, cow: bool, hurt: bool, dist: f32) {
        if dist >= 20.0 { return }
        let t = self.turn.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.turn.set(t);
        let pitch = (0.92 + (t >> 8 & 255) as f32 / 255.0 * 0.16) * if hurt { 1.35 } else { 1.0 };
        let (len, base) = match (cow, hurt) { (true, false) => (1.1, 115.0), (true, true) => (0.5, 130.0), (false, false) => (0.38, 95.0), (false, true) => (0.5, 420.0) };
        let (mut ph, mut low) = (0.0f32, 0.0f32);
        let v: Vec<i16> = (0..(len * 22050.0) as usize).map(|i| {
            let u = i as f32 / (len * 22050.0);
            // boi: sobe e cai devagar; porco: dois roncos curtos
            let env = if cow || hurt { (u * 6.0).min(1.0) * ((1.0 - u) * 3.0).min(1.0) } else { (u * std::f32::consts::TAU).sin().abs().powf(0.6) };
            let bend = if cow { 1.0 + 0.22 * (u * std::f32::consts::PI).sin() - 0.1 * u } else { 1.0 - 0.25 * u };
            ph += base * pitch * bend / 22050.0;
            let wave: f32 = (1..9).map(|h| (ph * h as f32 * std::f32::consts::TAU).sin() / h as f32).sum();
            low += (wave - low) * if cow { 0.12 } else { 0.35 };
            let rough = if cow { 1.0 } else { 0.65 + 0.35 * (i as f32 * 0.0125).sin() };
            (low * env * rough * 11000.0).clamp(-32000.0, 32000.0) as i16
        }).collect();
        self.play(&Arc::new(v), (1.0 - dist / 20.0) * if hurt { 0.6 } else { 0.35 })
    }
    /// Braçada: chapinhar baixo enquanto nada.
    pub fn swim(&self) { self.play(&Arc::new(synth::hit(380.0, 0.9, 0.09, 11)), 0.22) }
    fn vol() -> f32 { rc_core::settings::get().sfx as f32 / 100.0 }
    fn play(&self, s: &Arc<Vec<i16>>, gain: f32) { self.out.play(s, gain * Self::vol()) }
    pub fn splash(&self) { self.play(&Arc::new(synth::hit(500.0, 0.95, 0.12, 9)), 0.6) }
    pub fn click(&self) { self.play(&self.click, 0.5) }
}
