//! Sons do jogo: passos, cavar, quebrar, colocar e clique de menu.
use rc_audio::output::Output;
use rc_world::block::*;
use std::sync::Arc;

pub struct Sounds { out: Output, mats: Vec<Vec<Arc<Vec<i16>>>>, turn: std::cell::Cell<u32>, last: std::cell::Cell<u32>, click: Arc<Vec<i16>>, hen: [Vec<Arc<Vec<i16>>>; 2], herd: [[Vec<Arc<Vec<i16>>>; 2]; 2], rain: [Arc<Vec<i16>>; 3], drips: [Arc<Vec<i16>>; 3], thunder: [Arc<Vec<i16>>; 3], pets: [Arc<Vec<i16>>; 10], water: Arc<Vec<i16>>, zombie: Arc<Vec<i16>>, bell: Arc<Vec<i16>>, lament: Arc<Vec<i16>> }

/// Gravações reais embutidas no executável (créditos em assets/sounds/weather/CREDITOS.txt).
macro_rules! rec { ($n:literal) => { Arc::new(pcm(include_bytes!(concat!("../../../assets/sounds/weather/", $n, ".wav"))).unwrap_or_default()) } }

/// Gravações reais de `assets/sounds/extra` (créditos em CREDITOS.txt).
macro_rules! extra { ($n:literal) => { Arc::new(pcm(include_bytes!(concat!("../../../assets/sounds/extra/", $n, ".wav"))).unwrap_or_default()) } }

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
        // 7 materiais × (passo, golpe, quebrar, colocar): gravações de `assets/sounds/blocks`
        let dir = find_dir();
        let load = |name: String| -> Vec<Arc<Vec<i16>>> { let n = name.as_str(); dir.iter().flat_map(|d| (1..10).map_while(move |i| std::fs::read(d.join(format!("{n}.{i}.wav"))).ok())).filter_map(|b| pcm(&b)).map(Arc::new).collect() };
        let mut mats = vec![];
        for name in ["stone", "grass", "wood", "sand", "gravel", "dirt", "leaves"] {
            for kind in ["step", "dig", "break", "place"] { mats.push(load(format!("{name}_{kind}"))) }
        }
        // clique de menu: estalo curto e amadeirado
        let click = load("click".into()).pop().unwrap_or_default();
        // galinha: gravações reais (cacarejo, grito)
        let hen = ["say", "hurt"].map(|k| load(format!("../mobs/chicken_{k}")));
        let herd = ["cow", "pig"].map(|a| ["say", "hurt"].map(|k| load(format!("../mobs/{a}_{k}"))));
        let rain = [rec!("chuva_leve"), rec!("chuva_forte"), rec!("vento")];
        let drips = [rec!("pingo1"), rec!("pingo2"), rec!("pingo3")];
        let thunder = [rec!("trovao1"), rec!("trovao2"), rec!("trovao3")];
        let pets = [extra!("sheep_say"), extra!("sheep_hurt"), extra!("cavy_say"), extra!("cavy_hurt"), extra!("dog_say"), extra!("dog_hurt"), extra!("cat_say"), extra!("cat_hurt"), extra!("horse_say"), extra!("horse_hurt")];
        Some(Self { pets, water: extra!("splash"), zombie: extra!("zombie"), bell: extra!("bell"), lament: extra!("lament"), rain, drips, thunder, herd, hen, out: Output::open()?, mats, turn: Default::default(), last: Default::default(), click })
    }
    /// `from` = (centro do bloco, olhos do jogador, yaw); `None` = som do próprio jogador (passos), no centro.
    pub fn block(&self, id: u16, kind: Kind, from: Option<([f32; 3], [f32; 3], f32)>) { self.mix(id, kind, from, 1.0, 0.0) }
    fn mix(&self, id: u16, kind: Kind, from: Option<([f32; 3], [f32; 3], f32)>, scale: f32, side: f32) {
        if id == AIR { return }
        let m = match like(id) { PLANKS | LOG | rc_world::block::CRAFT_TABLE => 2, SAND | SNOW => 3, GRAVEL => 4, DIRT => 5, LEAVES => 6, GRASS => 1, i if is_plant(i) => 1, _ => 0 };
        let (k, v) = match kind { Kind::Step => (0, 0.15), Kind::Dig => (1, 0.25), Kind::Break => (2, 0.8), Kind::Place => (3, 0.7), Kind::Jump => (0, 0.12), Kind::Land => (0, 0.28) };
        let set = &self.mats[m * 4 + k];
        let n = set.len() as u32;
        if n == 0 { return }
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
    }
    /// Palha roçando nas pernas: folhas e capim juntos, alternando o lado.
    pub fn rustle(&self, gain: f32, right: bool) {
        let side = if right { 0.2 } else { -0.2 };
        self.mix(rc_world::block::LEAVES, Kind::Step, None, gain * 1.8, side);
        self.mix(rc_world::block::TALL_GRASS, Kind::Step, None, gain * 0.7, -side);
    }
    /// Impulso ou aterrissagem: toca na hora.
    pub fn hop(&mut self, under: u16, landed: bool) {
        self.block(under, if landed { Kind::Land } else { Kind::Jump }, None);
    }
    /// Aterrissagem amortecida: baque surdo, mais forte quanto maior a queda.
    pub fn land(&self, under: u16, speed: f32) {
        self.mix(under, Kind::Dig, None, 1.0 + speed.min(1.5), 0.0);
    }
    /// Cacarejo (ou grito ao apanhar) gravado, com tom levemente sorteado; some até 16 blocos.
    pub fn cluck(&self, hurt: bool, dist: f32) {
        self.voice(&self.hen[hurt as usize], dist, 16.0, if hurt { 0.7 } else { 0.4 })
    }
    fn voice(&self, set: &[Arc<Vec<i16>>], dist: f32, range: f32, gain: f32) {
        if set.is_empty() || dist >= range { return }
        let t = self.turn.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.turn.set(t);
        let src = &set[(t >> 16) as usize % set.len()];
        let rate = 0.93 + (t >> 8 & 255) as f32 / 255.0 * 0.14;
        let v: Vec<i16> = (0..(src.len() as f32 / rate) as usize).map(|i| { let p = i as f32 * rate; let (j, k) = (p as usize, p.fract()); let a = src[j.min(src.len() - 1)] as f32; (a + (src[(j + 1).min(src.len() - 1)] as f32 - a) * k) as i16 }).collect();
        self.play(&Arc::new(v), (1.0 - dist / range) * gain)
    }
    /// Boi ou porco gravado; some até 20 blocos.
    pub fn cattle(&self, cow: bool, hurt: bool, dist: f32) {
        self.voice(&self.herd[!cow as usize][hurt as usize], dist, 20.0, if hurt { 0.7 } else { 0.45 })
    }
    /// Cachorro, gato, cavalo, ovelha e porquinho gravados (pato: sem gravação, fica mudo).
    pub fn call(&self, kind: u8, hurt: bool, dist: f32) {
        let i = match kind { 5 => 0, 6 => 2, 8 => 4, 9 => 6, 10 => 8, _ => return } + hurt as usize;
        self.voice(&self.pets[i..=i], dist, 16.0, if hurt { 0.6 } else { 0.35 })
    }
    /// Uma badalada: o sino do Eco.
    pub fn bell(&self, dist: f32) { if dist < 64.0 { self.play(&self.bell, (1.0 - dist / 80.0) * 0.5) } }
    /// Gemido de zumbi: grave e arrastado; some até 20 blocos.
    pub fn groan(&self, dist: f32) {
        if dist < 20.0 { self.play(&self.zombie, (1.0 - dist / 20.0) * 0.7) }
    }
    /// Braçada: chapinhar baixo enquanto nada.
    pub fn swim(&self) { self.play(&self.water, 0.15) }
    fn vol() -> f32 { rc_core::settings::get().sfx as f32 / 100.0 }
    fn play(&self, s: &Arc<Vec<i16>>, gain: f32) { self.out.play(s, gain * Self::vol()) }
    /// Som sintetizado, com volume de cada lado.
    pub fn clip(&self, s: &Arc<Vec<i16>>, l: f32, r: f32) { self.out.play_lr(s, l * Self::vol(), r * Self::vol()) }
    pub(crate) fn stream(&self, pcm: Vec<i16>, gain: f32) { self.out.stream(pcm, gain * Self::vol()) }
    pub fn splash(&self) { self.play(&self.water, 0.6) }
    /// Chuva gravada em laço (leve + temporal). Chamar a cada poucos ticks; `cut` < 1 abafa.
    pub fn rain(&self, light: f32, heavy: f32, wind: f32, cut: f32) {
        for (i, g) in [light, heavy, wind].into_iter().enumerate() {
            let g = g * Self::vol();
            #[cfg(not(target_arch = "wasm32"))] self.out.ambient(i, &self.rain[i], g, cut);
            // navegador: sem mixer próprio, toca trechos de 1,2 s com as pontas cruzadas
            #[cfg(target_arch = "wasm32")] {
                let _ = cut;
                let s = &self.rain[i];
                let t = self.turn.get().wrapping_add(26_460) % (s.len() - 26_460).max(1) as u32;
                if i == 1 { self.turn.set(t) }
                let v: Vec<i16> = s.iter().skip(t as usize).take(26_460).enumerate().map(|(k, &x)| (x as f32 * (k.min(26_459 - k) as f32 / 4410.0).min(1.0)) as i16).collect();
                if g > 0.0 { self.out.play(&Arc::new(v), g) }
            }
        }
    }
    /// Pingo gravado isolado, com tom e lado sorteados por `seed`.
    pub fn drip(&self, gain: f32, seed: u32) {
        let src = &self.drips[(seed >> 8) as usize % 3];
        let rate = 0.8 + (seed >> 16 & 255) as f32 / 255.0 * 0.6;
        let v: Arc<Vec<i16>> = Arc::new((0..(src.len() as f32 / rate) as usize).filter_map(|i| src.get((i as f32 * rate) as usize).copied()).collect());
        let (g, pan) = (gain * Self::vol(), (seed >> 24) as f32 / 255.0 * 1.6 - 0.8);
        self.out.play_lr(&v, g * (1.0 - pan.max(0.0)), g * (1.0 + pan.min(0.0)));
    }
    /// Trovão gravado: longe chega mais baixo e grave; `pan` -1..1 = lado do raio; `muffle` = debaixo de teto.
    pub fn thunder(&self, dist: f32, pan: f32, muffle: bool, seed: u32) {
        // perto: o estalo seco; longe: os roncos longos
        let src = &self.thunder[if dist < 14.0 { 0 } else { 1 + seed as usize % 2 }];
        let cut = (1.0 - dist / 55.0).clamp(0.08, 1.0) * if muffle { 0.3 } else { 1.0 };
        let mut low = 0.0f32;
        let v: Arc<Vec<i16>> = Arc::new(src.iter().map(|&x| { low += cut * (x as f32 - low); low as i16 }).collect());
        let g = (1.2 - dist / 60.0).clamp(0.3, 1.0) * Self::vol();
        self.out.play_lr(&v, g * (1.0 - pan.max(0.0)), g * (1.0 + pan.min(0.0)));
    }
    /// Rajada grave: vento do tornado e rugido da onda.
    pub fn wind(&self, gain: f32, _seed: u32) { self.play(&self.rain[2], gain) }
    /// Explosão nuclear: estrondo grave longo + estalo.
    pub fn boom(&self, gain: f32) { self.meteor_hit(gain) }
    /// Meteoro rasgando o céu (gravação real; créditos em assets/sounds/explosion/CREDITOS.txt).
    pub fn meteor_fall(&self, gain: f32) { if let Some(v) = pcm(include_bytes!("../../../assets/sounds/explosion/meteoro_queda.wav")) { self.play(&Arc::new(v), gain) } }
    /// Impacto do meteoro (gravação real de explosão).
    pub fn meteor_hit(&self, gain: f32) { if let Some(v) = pcm(include_bytes!("../../../assets/sounds/explosion/meteoro_impacto.wav")) { self.play(&Arc::new(v), gain) } }
    /// Lamento longe no escuro (rosnado gravado, desacelerado).
    pub fn lament(&self, _seed: u32) { self.play(&self.lament, 0.35) }
    /// Lua se partindo: gravação real de explosão (créditos em assets/sounds/explosion/CREDITOS.txt).
    pub fn moon_break(&self) { if let Some(v) = pcm(include_bytes!("../../../assets/sounds/explosion/lua.wav")) { self.play(&Arc::new(v), 1.0) } }
    pub fn click(&self) { self.play(&self.click, 0.5) }
}
