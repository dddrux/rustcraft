//! Clima (limpo, chuva, tempestade) e desastres naturais. Só o anfitrião/solo simula.
use crate::nuke::{batch, cube};
use crate::Game;
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline, Vertex};
use rc_world::block::*;
use rc_world::{Biome, World};
/// Nível do mar (o mesmo do gerador).
const SEA: i32 = 62;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Sky { #[default] Clear, Rain, Storm }

pub struct State {
    pub sky: Sky, /// desastres e mudanças de clima espontâneos
    pub natural: bool,
    left: u32, pub(crate) wet: f32, /// grama que a nevasca cobriu (derrete quando o tempo abre)
    frozen: Vec<BlockPos>, /// blocos girando no tornado: (cor, altura, ângulo)
    debris: Vec<(u32, f32, f32, u16)>, /// água posta pelo tsunami, a escoar depois
    flood: Vec<BlockPos>, /// raios e impactos a avisar aos convidados
    events: Vec<String>, /// tranco de impacto/trovão; `hot` = clarão de fogo
    jolt: u8, hot: bool, /// tiros da bazuca: (posição, velocidade, idade)
    rockets: Vec<([f32; 3], [f32; 3], u32)>, /// faixas da onda barradas por terreno alto (bit = faixa)
    blocked: u64, /// ogiva nuclear em voo: (posição, velocidade, idade)
    shell: Option<([f32; 3], [f32; 3], u32)>, /// cogumelo: (centro, idade)
    mega: Option<([f32; 3], u32)>, recoil: u8, reload: u8, rng: u32, flash: u8, thunder: Option<(u32, f32, f32)>, tops: Tops, bolt: Option<([f32; 3], u8)>,
    /// (posição, velocidade, ticks restantes)
    tornado: Option<([f32; 3], [f32; 2], u32)>,
    quake: u32, crack: [f32; 4],
    /// (início, direção, avanço, altura da base)
    wave: Option<([f32; 2], [f32; 2], f32, i32)>,
    showers: u32, meteors: Vec<([f32; 3], [f32; 3])>,
}
impl Default for State {
    fn default() -> Self {
        Self { sky: Sky::Clear, natural: true, left: 6000, wet: 0.0, frozen: vec![], debris: vec![], flood: vec![], events: vec![], jolt: 0, hot: false, rockets: vec![], blocked: 0, shell: None, mega: None, recoil: 0, reload: 0, rng: 0x9E37_79B9, flash: 0, thunder: None, tops: Default::default(), bolt: None, tornado: None, quake: 0, crack: [0.0; 4], wave: None, showers: 0, meteors: vec![] }
    }
}
/// Altura do chão por coluna, guardada por alguns ticks (poupa a varredura a cada quadro).
struct Tops(Vec<std::cell::Cell<(i32, i32, u32, i16)>>);
impl Default for Tops { fn default() -> Self { Self(vec![std::cell::Cell::new((i32::MAX, 0, 0, 0)); 4096]) } }
impl State {
    fn rand(&mut self) -> f32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; (self.rng & 0xFFFF) as f32 / 65536.0 }
    /// Multiplicador de luz do céu (1 = limpo).
    pub(crate) fn flash(&self) -> u8 { self.flash }
    pub fn dim(&self) -> f32 { 1.0 - self.wet * if self.sky == Sky::Storm { 0.75 } else { 0.3 } }
    /// Fração da distância de visão que sobra (a tempestade fecha o horizonte).
    /// Quanto a névoa de distância fecha (1 = tempo limpo).
    pub(crate) fn sight(&self) -> f32 { 1.0 - self.wet * if self.sky == Sky::Storm { 0.55 } else { 0.35 } }
    /// Céu e névoa em tempo fechado: puxa para o cinza-azulado e escurece (mesma conta nos dois, sem emenda no horizonte).
    pub(crate) fn tint(&self, c: [f32; 3]) -> [f32; 3] {
        let (k, dim) = (self.wet * if self.sky == Sky::Storm { 0.85 } else { 0.7 }, self.dim());
        let g = c[0] * 0.30 + c[1] * 0.59 + c[2] * 0.11;
        [0.95, 1.0, 1.08].map(|m| g * m).iter().zip(c).map(|(&g, c)| ((c + (g - c) * k) * dim).min(1.0)).collect::<Vec<_>>().try_into().unwrap_or(c)
    }
    pub(crate) fn tint_rgba(&self, v: u32) -> u32 {
        let c = self.tint([v >> 24, v >> 16, v >> 8].map(|x| (x & 255) as f32 / 255.0));
        c.iter().fold(0, |o, &x| o << 8 | (x * 255.0) as u32) << 8 | v & 255
    }
    pub(crate) fn shake(&self) -> f32 { self.mega.map_or(0.0, |(_, a)| (1.0 - a as f32 / 160.0).max(0.0) * 0.9) + (if self.quake > 0 { (self.quake as f32 / 40.0).min(1.0) * 0.55 } else { 0.0 }) + self.jolt as f32 * 0.025 }
    /// Luz das nuvens: o relâmpago as acende por dentro.
    pub(crate) fn cloud_light(&self) -> f32 { (self.dim().max(0.62) + self.flash as f32 * 0.07).min(1.0) }
    /// Teto encoberto: repinta os anéis do céu por cima, escondendo sol, lua e estrelas.
    pub(crate) fn overcast(&self, sky: &mut Batch, e: [f32; 3], t: f32) {
        const RINGS: usize = 6 * 16 * 4;
        if self.wet < 0.01 || sky.vertices.len() < RINGS { return }
        let first = sky.vertices.len() as u32;
        for i in 0..RINGS {
            let mut v = sky.vertices[i];
            let p: [f32; 3] = std::array::from_fn(|k| v.pos[k] - e[k]);
            // manchas largas e lentas, que somem no horizonte (sem emenda com a névoa)
            let m = 1.0 - (p[1] / 40.0).clamp(0.0, 1.0) * (0.14 + 0.14 * (p[0] * 0.045 + t * 0.002).sin() * (p[2] * 0.06 + p[1] * 0.05).sin());
            v.rgba = darken(v.rgba, m) & !255 | (self.wet * 245.0) as u32;
            sky.vertices.push(v);
        }
        for q in (0..RINGS as u32 / 4).map(|q| first + q * 4) { sky.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]) }
    }
}
pub(crate) fn darken(c: u32, k: f32) -> u32 { [24, 16, 8].iter().fold(c & 255, |o, &s| o | (((c >> s & 255) as f32 * k) as u32) << s) }
/// Bioma frio o bastante para nevar no lugar de chover.
fn cold(b: Biome) -> bool { matches!(b, Biome::Snow | Biome::Taiga | Biome::GiantTaiga) }
/// Célula da grade de frio (blocos). A faixa em que chove e neva junto mede ~3 células.
const CELL: i32 = 10;
/// Fração de neve (0 = só chuva, 1 = só neve) em volta do jogador: biomas amostrados numa grade e suavizados,
/// para a fronteira virar uma faixa larga com os dois ao mesmo tempo. Bem mais barato que um bioma por coluna.
struct Mix { x0: i32, z0: i32, side: usize, v: Vec<f32> }
impl Mix {
    fn new(seed: u32, cx: i32, cz: i32, r: i32) -> Self {
        let (x0, z0) = ((cx - r).div_euclid(CELL), (cz - r).div_euclid(CELL));
        let side = (2 * r / CELL + 3) as usize;
        let raw: Vec<bool> = (0..(side + 2) * (side + 2)).map(|i| {
            let (x, z) = (x0 - 1 + (i % (side + 2)) as i32, z0 - 1 + (i / (side + 2)) as i32);
            cold(World::biome(seed, x * CELL, z * CELL))
        }).collect();
        let v = (0..side * side).map(|i| {
            let (x, z) = (i % side, i / side);
            (0..9).filter(|k| raw[(z + k / 3) * (side + 2) + x + k % 3]).count() as f32 / 9.0
        }).collect();
        Self { x0, z0, side, v }
    }
    fn at(&self, x: f32, z: f32) -> f32 {
        let max = (self.side - 2) as f32;
        let (fx, fz) = ((x / CELL as f32 - self.x0 as f32).clamp(0.0, max), (z / CELL as f32 - self.z0 as f32).clamp(0.0, max));
        let (i, j) = ((fx as usize).min(self.side - 2), (fz as usize).min(self.side - 2));
        let (a, b, k) = (fx - i as f32, fz - j as f32, j * self.side + i);
        let top = self.v[k] + (self.v[k + 1] - self.v[k]) * a;
        let low = self.v[k + self.side] + (self.v[k + self.side + 1] - self.v[k + self.side]) * a;
        top + (low - top) * b
    }
}
/// Nos picos a neve entra aos poucos com a altura (só neve a partir de 104).
fn peak(y: f32) -> f32 { ((y - 92.0) / 12.0).clamp(0.0, 1.0) }
/// Faixa voltada para a câmera, de `a` (cauda) a `b` (cabeça), com meia largura `w`; a cauda some em degradê.
fn streak(out: &mut Batch, e: [f32; 3], a: [f32; 3], b: [f32; 3], w: f32, tail: u32, head: u32) {
    let (dx, dz) = (b[0] - e[0], b[2] - e[2]);
    let k = w / dx.hypot(dz).max(0.01);
    let (sx, sz) = (-dz * k, dx * k);
    let q = out.vertices.len() as u32;
    for (p, s, rgba) in [(a, -1.0, tail), (a, 1.0, tail), (b, 1.0, head), (b, -1.0, head)] {
        out.vertices.push(Vertex { pos: [p[0] + sx * s, p[1], p[2] + sz * s], uv: [0; 2], rgba, tile: 0 });
    }
    out.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
}
/// Fita virada para a câmera entre `a` e `b`, com meia largura `ra` -> `rb`.
fn beam(out: &mut Batch, e: [f32; 3], a: [f32; 3], b: [f32; 3], ra: f32, rb: f32, rgba: u32) {
    let d: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
    let v: [f32; 3] = std::array::from_fn(|i| a[i] - e[i]);
    let n = [d[1] * v[2] - d[2] * v[1], d[2] * v[0] - d[0] * v[2], d[0] * v[1] - d[1] * v[0]];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(0.001);
    let q = out.vertices.len() as u32;
    for (p, r) in [(a, -ra), (a, ra), (b, rb), (b, -rb)] {
        out.vertices.push(Vertex { pos: std::array::from_fn(|i| p[i] + n[i] / len * r), uv: [0; 2], rgba, tile: 0 });
    }
    out.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
}

/// Número em -1..1 (xorshift): a forma do raio depende só de onde ele cai, igual para anfitrião e convidados.
fn jitter(s: &mut u32) -> f32 {
    *s ^= *s << 13; *s ^= *s >> 17; *s ^= *s << 5;
    (*s & 0xFFFF) as f32 / 32767.5 - 1.0
}

/// Caminho quebrado de `a` até `b` por deslocamento do ponto médio (2^niveis trechos).
fn jagged(a: [f32; 3], b: [f32; 3], niveis: u32, amp: f32, s: &mut u32) -> Vec<[f32; 3]> {
    let (mut pts, mut amp) = (vec![a, b], amp);
    for _ in 0..niveis {
        let mut next = Vec::with_capacity(pts.len() * 2);
        for w in pts.windows(2) {
            let m = [(w[0][0] + w[1][0]) * 0.5 + jitter(s) * amp, (w[0][1] + w[1][1]) * 0.5 + jitter(s) * amp * 0.3, (w[0][2] + w[1][2]) * 0.5 + jitter(s) * amp];
            next.extend([w[0], m]);
        }
        next.push(b);
        (pts, amp) = (next, amp * 0.55);
    }
    pts
}

/// Raio: tronco quebrado com galhos, em três camadas (halo, brilho, núcleo), piscando em `left` = 9..1.
fn bolt(out: &mut Batch, e: [f32; 3], p: [f32; 3], left: u8) {
    // dois clarões (descarga e retorno) e o esvanecer
    let k = [0.0, 0.12, 0.25, 0.45, 0.7, 1.0, 0.9, 0.2, 0.75, 1.0][left.min(9) as usize];
    let mut s = (p[0].to_bits() ^ p[2].to_bits().rotate_left(16) ^ p[1].to_bits()) | 1;
    let top = [p[0] + jitter(&mut s) * 14.0, p[1] + 75.0, p[2] + jitter(&mut s) * 14.0];
    let trunk = jagged(top, p, 6, 9.0, &mut s);
    let mut paths = vec![(trunk.clone(), 1.0f32)];
    for i in (8..56).step_by(7) {
        let a = trunk[i];
        let fall = 9.0 + (jitter(&mut s) + 1.0) * 6.0;
        let end = [a[0] + jitter(&mut s) * 16.0, (a[1] - fall).max(p[1] + 2.0), a[2] + jitter(&mut s) * 16.0];
        paths.push((jagged(a, end, 4, 3.5, &mut s), 0.45));
    }
    // (meia largura, cor RGB, alfa): do halo para o núcleo
    for (r, rgb, alpha) in [(1.3f32, 0x6A5CFF00u32, 34.0f32), (0.45, 0x9CB4FF00, 110.0), (0.13, 0xFFFFFF00, 255.0)] {
        for (path, width) in &paths {
            let n = (path.len() - 1) as f32;
            for (i, w) in path.windows(2).enumerate() {
                // galhos afinam até a ponta; o tronco quase não
                let thin = |j: f32| r * width * (1.0 - j / n * if *width < 1.0 { 0.85 } else { 0.25 });
                beam(out, e, w[0], w[1], thin(i as f32), thin(i as f32 + 1.0), rgb | (alpha * k) as u32);
            }
        }
    }
    // clarão no ponto de impacto
    for (r, a) in [(3.5f32, 40.0f32), (1.8, 90.0), (0.7, 220.0)] {
        flake(out, e, [p[0], p[1] + 0.3, p[2]], r, 0xD8E0FF00 | (a * k) as u32);
    }
}

/// Floco: losango de frente para a câmera (4 vértices; o cubo gastava 24).
fn flake(out: &mut Batch, e: [f32; 3], c: [f32; 3], r: f32, rgba: u32) {
    let d: [f32; 3] = std::array::from_fn(|i| c[i] - e[i]);
    let h = d[0].hypot(d[2]).max(0.01);
    let len = h.hypot(d[1]).max(0.01);
    let right = [-d[2] / h * r, 0.0, d[0] / h * r];
    let up = [-d[0] * d[1] / (h * len) * r, h / len * r, -d[2] * d[1] / (h * len) * r];
    let q = out.vertices.len() as u32;
    for (a, b) in [(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0), (0.0, 1.0)] {
        out.vertices.push(Vertex { pos: std::array::from_fn(|i| c[i] + right[i] * a + up[i] * b), uv: [0; 2], rgba, tile: 0 });
    }
    out.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
}
/// Meia largura do tsunami, em blocos.
const LANES: i32 = 30;
/// O que tornado e tsunami arrancam (baús e fornalhas nunca).
fn loose(id: u16) -> bool { is_leaves(id) || is_log(id) || is_plant(id) || is_torch(id) || id == PLANKS }
/// O que terremoto e meteoro podem destruir.
fn breakable(id: u16) -> bool { !matches!(id, AIR | WATER | BEDROCK | CHEST | FURNACE | FURNACE_LIT) }

impl Game {
    /// `/weather x` e `/desastre x`; `false` = argumento desconhecido.
    pub fn weather_command(&mut self, cmd: &str, arg: &str) -> bool {
        let w = &mut self.weather;
        match (cmd, arg) {
            ("weather", "clear") => (w.sky, w.left) = (Sky::Clear, 12000),
            ("weather", "rain") => (w.sky, w.left) = (Sky::Rain, 3600),
            ("weather", "thunder") => (w.sky, w.left) = (Sky::Storm, 2400),
            ("desastre", "tornado") => self.start_tornado(),
            ("desastre", "terremoto") => self.start_quake(),
            ("desastre", "tsunami") => self.start_tsunami(),
            ("desastre", "meteoros") => w.showers = 200,
            ("desastre", "raio") => self.strike(),
            ("desastre", "on") => w.natural = true,
            ("desastre", "off") => {
                (w.natural, w.quake, w.wave, w.showers) = (false, 0, None, 0);
                if let Some((p, ..)) = w.tornado.take() { self.drop_debris(p) }
                self.drain(usize::MAX);
            }
            _ => return false,
        }
        true
    }
    /// Altura do bloco mais alto (não ar) da coluna, a partir de `from`.
    fn surface(&self, x: i32, z: i32, from: i32) -> Option<i32> { (1..=from.min(255)).rev().find(|&y| self.world.get(BlockPos::new(x, y, z)) != AIR) }
    fn around(&mut self, min: f32, max: f32) -> [f32; 2] {
        let (a, d) = (self.weather.rand() * std::f32::consts::TAU, min + self.weather.rand() * (max - min));
        [self.player.pos[0] + a.cos() * d, self.player.pos[2] + a.sin() * d]
    }
    fn start_tornado(&mut self) {
        let p = self.around(20.0, 30.0);
        let (dx, dz) = (self.player.pos[0] - p[0], self.player.pos[2] - p[1]);
        let n = dx.hypot(dz).max(1.0);
        self.weather.tornado = Some(([p[0], self.player.pos[1], p[1]], [dx / n * 0.12, dz / n * 0.12], 600));
        (self.weather.sky, self.weather.left) = (Sky::Storm, 1200);
    }
    fn start_quake(&mut self) {
        let [x, z] = self.around(5.0, 12.0);
        let a = self.weather.rand() * std::f32::consts::TAU;
        self.weather.crack = [x - a.cos() * 16.0, z - a.sin() * 16.0, a.cos(), a.sin()];
        self.weather.quake = 200;
    }
    fn start_tsunami(&mut self) {
        let p = self.player.pos;
        let dirs = [[1.0f32, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]];
        let first = (self.weather.rand() * 4.0) as usize % 4;
        // `d` é o sentido em que a onda anda: o mar fica em `-d`
        let sea = |d: [f32; 2]| (2..=12).filter(|&k| World::height(self.seed, (p[0] - d[0] * k as f32 * 8.0) as i32, (p[2] - d[1] * k as f32 * 8.0) as i32) < SEA).count();
        let d = (0..4).map(|i| dirs[(first + i) % 4]).rev().max_by_key(|&d| sea(d)).unwrap_or(dirs[first]);
        self.weather.wave = Some(([p[0] - d[0] * 64.0, p[2] - d[1] * 64.0], d, -48.0, (p[1].floor() as i32 - 1).min(SEA + 12)));   // a água não sobe serra: nasce perto do nível do mar
        self.weather.blocked = 0;
        self.print(0xFFE040FF, "ALERTA DE TSUNAMI! Suba para um lugar alto!".into());
        if let Some(s) = &self.sounds { s.wind(1.0, 7) }
    }
    fn strike(&mut self) {
        let [x, z] = self.around(4.0, 40.0);
        let Some(y) = self.surface(x.floor() as i32, z.floor() as i32, 200) else { return };
        let at = [x.floor() + 0.5, y as f32 + 1.0, z.floor() + 0.5];
        let p = BlockPos::new(x.floor() as i32, y, z.floor() as i32);
        if self.world.get(p) == GRASS { self.world.set(p, DIRT) }
        self.light_fire(BlockPos::new(p.x, p.y + 1, p.z));   // o raio incendeia onde cai
        self.event('b', at);
        self.bolt_fx(at);
    }
    fn event(&mut self, kind: char, a: [f32; 3]) { if self.net.is_some() { self.weather.events.push(format!("W{kind} {} {} {}", a[0], a[1], a[2])) } }
    fn bolt_fx(&mut self, at: [f32; 3]) {
        let d = (at[0] - self.player.pos[0]).hypot(at[2] - self.player.pos[2]);
        if d < 3.0 && (at[1] - self.player.pos[1]).abs() < 4.0 { self.player.damage(5) }
        (self.weather.bolt, self.weather.flash, self.weather.thunder) = (Some((at, 9)), 9, Some(((d / 6.0) as u32 + 2, d, self.pan_to(at))));
        (self.weather.hot, self.weather.jolt) = (false, self.weather.jolt.max(if d < 24.0 { 8 } else { 0 }));
        self.sparks(at, true);
    }

    /// Lado (-0,8..0,8) de onde vem um som do mundo.
    fn pan_to(&self, at: [f32; 3]) -> f32 {
        let (x, z, yaw) = (at[0] - self.player.pos[0], at[2] - self.player.pos[2], self.player.yaw);
        0.8 * (-yaw.cos() * x - yaw.sin() * z) / x.hypot(z).max(1.0)
    }
    /// Altura do bloco sólido sobre a cabeça, se houver.
    fn roof(&self) -> Option<f32> {
        let p = self.player.pos;
        self.surface(p[0].floor() as i32, p[2].floor() as i32, 255).map(|y| y as f32 - p[1]).filter(|&h| h > 1.5)
    }
    fn fade(&mut self) {
        let w = &mut self.weather;
        let goal = if w.sky == Sky::Clear { 0.0 } else { 1.0 };
        w.wet += (goal - w.wet).clamp(-0.01, 0.01);
        w.flash = w.flash.saturating_sub(1);
        w.jolt = w.jolt.saturating_sub(1);
        w.bolt = w.bolt.and_then(|(p, t)| (t > 1).then(|| (p, t - 1)));
        if let Some((t, d, pan)) = w.thunder.take() {
            if t > 1 { w.thunder = Some((t - 1, d, pan)) } else {
                let muffle = self.roof().is_some();
                if let Some(s) = &self.sounds { s.thunder(d, pan, muffle, self.ticks as u32) }
            }
        }
    }
    /// Convidado: só anima o que o anfitrião mandou e sente os efeitos em si.
    fn guest_weather(&mut self) {
        self.fade();
        self.weather.quake = self.weather.quake.saturating_sub(1);
        if let Some((mut p, v, t)) = self.weather.tornado {
            (p[0], p[2]) = (p[0] + v[0], p[2] + v[1]);
            self.pull(p);
            self.weather.tornado = Some((p, v, t));
        }
        if let Some((o, d, run, base)) = self.weather.wave {
            let front = [o[0] + d[0] * run, o[1] + d[1] * run];
            if run >= 0.0 { self.block_lanes(front, d, base); self.push_wave(front, d, base) }
            self.weather.wave = Some((o, d, run + 0.6, base));
        }
        for (p, v) in &mut self.weather.meteors { for i in 0..3 { p[i] += v[i] } }
        let mut shots = std::mem::take(&mut self.weather.rockets);
        for (p, v, age) in &mut shots {
            for i in 0..3 { p[i] += v[i] }
            *age += 1;
            self.particle(*p, [0.0, 0.02, 0.0], 10, if *age % 2 == 0 { 0xFFA020FF } else { 0x605048FF }, 0.18, 0.0);
        }
        self.weather.rockets = shots;
        self.weather_sounds();
    }
    /// Linhas que o anfitrião manda; `W` zera o que estava ativo e as seguintes repõem.
    pub(crate) fn weather_lines(&mut self) -> Vec<String> {
        let w = &mut self.weather;
        let mut out = vec![format!("W {} {}", w.sky as u8, w.quake)];
        if let Some((p, v, _)) = w.tornado { out.push(format!("Wt {} {} {} {} {}", p[0], p[1], p[2], v[0], v[1])) }
        if let Some((o, d, run, base)) = w.wave { out.push(format!("Ww {} {} {} {} {run} {base}", o[0], o[1], d[0], d[1])) }
        for (p, v) in &w.meteors { out.push(format!("Wm {} {} {} {} {} {}", p[0], p[1], p[2], v[0], v[1], v[2])) }
        for (p, v, _) in &w.rockets { out.push(format!("Wr {} {} {} {} {} {}", p[0], p[1], p[2], v[0], v[1], v[2])) }
        out.append(&mut w.events);
        out
    }
    pub(crate) fn weather_net(&mut self, msg: &[&str]) {
        let Some((&tag, rest)) = msg.split_first() else { return };
        let n: Vec<f32> = rest.iter().filter_map(|x| x.parse().ok()).filter(|x: &f32| x.is_finite()).collect();
        if n.len() != rest.len() { return }
        let w = &mut self.weather;
        match (tag, &n[..]) {
            ("W", &[sky, quake]) => {
                w.sky = [Sky::Clear, Sky::Rain, Sky::Storm][(sky as usize).min(2)];
                (w.quake, w.tornado, w.wave) = ((quake as u32).min(200), None, None);
                w.meteors.clear();
                w.rockets.clear();
            }
            ("Ww", &[_, _, _, _, run, _]) if run < -30.0 => { w.blocked = 0; let n = &n; w.wave = Some(([n[0], n[1]], [n[2], n[3]], run, n[5] as i32)) }
            ("Wt", &[x, y, z, vx, vz]) => w.tornado = Some(([x, y, z], [vx, vz], 1)),
            ("Ww", &[x, z, dx, dz, run, base]) => w.wave = Some(([x, z], [dx, dz], run, base as i32)),
            ("Wm", &[x, y, z, vx, vy, vz]) if w.meteors.len() < 32 => w.meteors.push(([x, y, z], [vx, vy, vz])),
            ("Wr", &[x, y, z, vx, vy, vz]) if w.rockets.len() < 32 => w.rockets.push(([x, y, z], [vx, vy, vz], 0)),
            ("Wb", &[x, y, z]) => self.bolt_fx([x, y, z]),
            ("Wi", &[x, y, z]) => self.impact_fx([x, y, z]),
            _ => {}
        }
    }
    pub(crate) fn tick_weather(&mut self) {
        if self.title { return }
        if crate::eco::tick(self) { self.story.seen = true }
        if self.guest() { return self.guest_weather() }
        let w = &mut self.weather;
        w.left = w.left.saturating_sub(1);
        if w.left == 0 && w.natural {
            let r = w.rand();
            (w.sky, w.left) = match w.sky {
                Sky::Clear if r < 0.75 => (Sky::Rain, 1200 + (r * 3000.0) as u32),
                Sky::Clear | Sky::Rain if r < 0.3 || w.sky == Sky::Clear => (Sky::Storm, 1200 + (r * 1200.0) as u32),
                _ => (Sky::Clear, 6000 + (r * 8000.0) as u32),
            };
        }
        self.fade();
        if self.weather.sky == Sky::Storm && self.weather.rand() < if self.weather.tornado.is_some() { 0.06 } else { 0.022 } { self.strike() }
        // desastres espontâneos: a cada minuto, chance pequena (em média 1 a cada ~20 min)
        if self.weather.natural && self.ticks % 1200 == 0 && self.weather.rand() < 0.05 {
            match (self.weather.rand() * 4.0) as u32 {
                0 if self.weather.sky == Sky::Storm => self.start_tornado(),
                1 => self.start_quake(),
                2 => self.start_tsunami(),
                _ => self.weather.showers = 200,
            }
        }
        self.weather_sounds();
        self.tick_snow();
        self.tick_tornado();
        self.tick_quake();
        self.tick_wave();
        self.tick_meteors();
    }

    /// Fração de neve onde o jogador está: som, pingos e chão molhado passam de um ao outro aos poucos.
    pub(crate) fn snow_mix(&self) -> f32 {
        let p = self.player.pos;
        Mix::new(self.seed, p[0].floor() as i32, p[2].floor() as i32, CELL).at(p[0], p[2]).max(peak(p[1]))
    }
    fn tick_snow(&mut self) {
        if self.weather.wet > 0.5 {
            for _ in 0..3 {
                let [x, z] = self.around(0.0, 32.0);
                let (x, z) = (x.floor() as i32, z.floor() as i32);
                let Some(y) = self.surface(x, z, 200) else { continue };
                if !cold(World::biome(self.seed, x, z)) && peak(y as f32) < 0.5 { continue }
                let p = BlockPos::new(x, y, z);
                if self.world.get(p) == GRASS && self.weather.frozen.len() < 4000 { self.world.set(p, SNOW); self.weather.frozen.push(p) }
            }
        } else if self.weather.sky == Sky::Clear {
            for _ in 0..2 { if let Some(p) = self.weather.frozen.pop() { if self.world.get(p) == SNOW { self.world.set(p, GRASS) } } }
        }
    }
    fn weather_sounds(&self) {
        let Some(s) = &self.sounds else { return };
        let (w, p, t) = (&self.weather, self.player.pos, self.ticks as u32);
        let rainy = 1.0 - self.snow_mix();
        if t % 3 == 0 {
            // abafado debaixo de teto, quase mudo no fundo de cavernas
            let (cut, k) = match self.roof() { None => (1.0, 1.0), Some(h) if h < 8.0 => (0.14, 0.7), Some(_) => (0.06, 0.25) };
            let wet = w.wet * k * rainy;
            let (light, heavy) = if w.sky == Sky::Storm { (0.35, 0.9) } else { (0.75, 0.12) };
            let gale = if w.sky == Sky::Storm { w.wet * k * 0.55 } else { 0.0 };
            if !cfg!(target_arch = "wasm32") || t % 21 == 0 { s.rain(wet * light, wet * heavy, gale, cut) }
        }
        // pingos soltos por perto: muitos a céu aberto, poucos sob um teto baixo, nenhum no fundo
        if w.wet * rainy > 0.2 {
            let gap = match self.roof() { None if w.sky == Sky::Storm => 2, None => 3, Some(h) if h < 8.0 => 9, _ => 0 };
            let r = (t.wrapping_mul(2_654_435_761) ^ t >> 3).wrapping_mul(0x9E37_79B9);
            if gap != 0 && t % gap == 0 { s.drip(w.wet * rainy * (0.12 + (r & 255) as f32 / 255.0 * 0.3), r) }
        }
        // trovoada distante, sem raio à vista
        if w.sky == Sky::Storm && t % 440 == 220 { s.thunder(75.0, ((t / 440 % 5) as f32 - 2.0) * 0.3, self.roof().is_some(), t / 440) }
        if t % 8 != 0 { return }
        // de noite, de vez em quando, algo lamenta ao longe
        if t % 900 < 8 && crate::sky::light((self.world.time % 24000) as f32) < 0.3 { s.lament(t / 900) }
        // só o meteoro mais próximo assobia (evita somar vários tons)
        let near = w.meteors.iter().map(|(m, _)| ((m[0] - p[0]).hypot(m[2] - p[2]), m[1] - p[1])).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, _)) = near.filter(|_| t % 24 == 0) { s.meteor_fall((1.0 - d / 90.0).max(0.0)) }
        if let Some((q, ..)) = w.tornado { s.wind((1.0 - (q[0] - p[0]).hypot(q[2] - p[2]) / 60.0).max(0.0) * 0.8, t) }
        if let Some((o, d, run, _)) = w.wave {
            let ahead = (p[0] - o[0]) * d[0] + (p[2] - o[1]) * d[1] - run;
            s.wind((1.0 - ahead.abs() / 60.0).max(0.0) * 0.8, t);
        }
    }
    /// Zumbis e pessoas no alcance são arremessados; `damage` só fere zumbis.
    fn knock(&mut self, hit: impl Fn([f32; 3]) -> bool, from: [f32; 3], damage: i32) {
        for z in &mut self.zombies { if hit(z.body.pos) { z.hit(from); z.hp -= damage - 1; } }
        self.zombies.retain(|z| z.hp > 0);
        for h in &mut self.people { if hit(h.body.pos) { h.hit(from) } }
    }
    /// Grava clima e a opção de desastres na pasta do mundo.
    pub(crate) fn save_weather(&self, dir: &std::path::Path) {
        self.story.save(dir);
        let w = &self.weather;
        if let Err(e) = std::fs::write(dir.join("clima.txt"), format!("{} {} {}", w.sky as u8, w.left, w.natural as u8)) { eprintln!("falha ao salvar o clima: {e}") }
    }
    pub(crate) fn load_weather(&mut self, dir: &std::path::Path) {
        self.story.load(dir);
        let Ok(t) = std::fs::read_to_string(dir.join("clima.txt")) else { return };
        let v: Vec<u32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let [sky, left, natural] = v[..] else { return };
        let w = &mut self.weather;
        (w.sky, w.left, w.natural) = ([Sky::Clear, Sky::Rain, Sky::Storm][sky.min(2) as usize], left, natural != 0);
        w.wet = if w.sky == Sky::Clear { 0.0 } else { 1.0 };
    }

    /// Os blocos sólidos que o tornado carregava caem espalhados (folhas e plantas se perdem).
    fn drop_debris(&mut self, at: [f32; 3]) {
        for (.., id) in std::mem::take(&mut self.weather.debris) {
            if !(is_log(id) || matches!(id, PLANKS | GRASS | DIRT)) { continue }
            let (x, z) = ((at[0] + self.weather.rand() * 14.0 - 7.0).floor() as i32, (at[2] + self.weather.rand() * 14.0 - 7.0).floor() as i32);
            let Some(y) = self.surface(x, z, at[1] as i32 + 24) else { continue };
            self.world.set(BlockPos::new(x, y + 1, z), if id == GRASS { DIRT } else { id });
        }
    }
    /// Retira até `n` blocos da água do tsunami.
    pub(crate) fn drain(&mut self, n: usize) {
        for _ in 0..n {
            let Some(p) = self.weather.flood.pop() else { return };
            if self.world.get(p) == WATER { self.world.set(p, AIR) }
        }
    }
    /// Blocos de água do tsunami ainda no mundo.
    pub fn flood_len(&self) -> usize { self.weather.flood.len() }
    fn pull(&mut self, p: [f32; 3]) {
        let (dx, dz) = (p[0] - self.player.pos[0], p[2] - self.player.pos[2]);
        let d = dx.hypot(dz).max(0.5);
        if d < 16.0 && !self.player.flying {
            let k = (1.0 - d / 16.0) * 0.3;
            self.player.vel[0] += (dx - dz) / d * k; self.player.vel[2] += (dz + dx) / d * k; self.player.vel[1] += k * 0.6;
            if d < 2.5 && self.ticks % 20 == 0 { self.player.damage(2) }
        }
    }
    fn tick_tornado(&mut self) {
        if let Some((q, ..)) = self.weather.tornado { if self.ticks % 10 == 0 { self.knock(|a| (a[0] - q[0]).hypot(a[2] - q[2]) < 5.0, q, 1) } }
        let Some((mut p, v, t)) = self.weather.tornado else { return };
        p[0] += v[0] + (self.weather.rand() - 0.5) * 0.3;
        p[2] += v[1] + (self.weather.rand() - 0.5) * 0.3;
        let (x, z) = (p[0].floor() as i32, p[2].floor() as i32);
        if let Some(y) = self.surface(x, z, p[1] as i32 + 24) { p[1] = y as f32 + 1.0 }
        for _ in 0..6 {
            let q = BlockPos::new(x + (self.weather.rand() * 7.0) as i32 - 3, p[1] as i32 + (self.weather.rand() * 10.0) as i32 - 2, z + (self.weather.rand() * 7.0) as i32 - 3);
            let id = self.world.get(q);
            if loose(id) || id == GRASS {
                self.world.set(q, if id == GRASS { DIRT } else { AIR }); self.burst(id, q);
                if self.weather.debris.len() < 32 {
                    let (color, h, a) = (self.texel(id, q.x as u32).unwrap_or(0x6A5A48FF), self.weather.rand() * 18.0, self.weather.rand() * std::f32::consts::TAU);
                    self.weather.debris.push((color | 255, h, a, id));
                }
            }
        }
        self.pull(p);
        for a in &mut self.chickens { let c = [a.pos[0] - p[0], a.pos[2] - p[2]]; if c[0].hypot(c[1]) < 4.0 { a.hit(c, 1); } }
        self.weather.tornado = (t > 1).then_some((p, v, t - 1));
        if t <= 1 { self.drop_debris(p) }
    }

    fn tick_quake(&mut self) {
        if self.weather.quake == 0 { return }
        let t = 200 - self.weather.quake;
        self.weather.quake -= 1;
        if t % 30 == 0 { if let Some(s) = &self.sounds { s.boom(0.5) } }
        if t % 3 != 0 { return }
        // a fenda avança em ziguezague
        let [x0, z0, dx, dz] = self.weather.crack;
        let (k, j) = (t as f32 / 6.0, self.weather.rand() * 2.0 - 1.0);
        let (x, z) = ((x0 + dx * k - dz * j).floor() as i32, (z0 + dz * k + dx * j).floor() as i32);
        let Some(y) = self.surface(x, z, self.player.pos[1] as i32 + 12) else { return };
        let deep = 7 + (self.weather.rand() * 8.0) as i32;
        for (ox, oz) in [(0, 0), (1, 0), (0, 1)] {
            for h in 0..deep {
                let q = BlockPos::new(x + ox, y - h, z + oz);
                let id = self.world.get(q);
                if y - h > 1 && breakable(id) { self.world.set(q, if h == deep - 1 { MAGMA } else { AIR }); if h == 0 { self.burst(id, q) } }
            }
        }
    }

    fn lane(front: [f32; 2], d: [f32; 2], s: i32) -> (i32, i32) { ((front[0] - d[1] * (s * 2) as f32).floor() as i32, (front[1] + d[0] * (s * 2) as f32).floor() as i32) }
    /// Terreno alto segura a água: a faixa que bate nele morre ali.
    fn block_lanes(&mut self, front: [f32; 2], d: [f32; 2], base: i32) {
        for s in -LANES..=LANES {
            let (x, z) = Self::lane(front, d, s);
            if self.surface(x, z, base + 24).is_some_and(|y| y >= base + 12 && !loose(self.world.get(BlockPos::new(x, y, z)))) { self.weather.blocked |= 1 << (s + LANES) }
        }
    }
    fn open_lane(&self, s: i32) -> bool { s.abs() <= LANES && self.weather.blocked & 1 << (s + LANES) == 0 }
    /// A frente derruba e carrega; atrás dela a correnteza arrasta quem está na água.
    fn push_wave(&mut self, front: [f32; 2], d: [f32; 2], base: i32) {
        let rel = [self.player.pos[0] - front[0], self.player.pos[2] - front[1]];
        let (ahead, side) = (rel[0] * d[0] + rel[1] * d[1], rel[1] * d[0] - rel[0] * d[1]);
        if !self.open_lane((side / 2.0).round() as i32) || self.player.pos[1] >= (base + 16) as f32 || self.player.flying { return }
        if (-3.0..1.5).contains(&ahead) {
            self.player.vel[0] += d[0] * 0.3; self.player.vel[2] += d[1] * 0.3; self.player.vel[1] = 0.22;
            if self.ticks % 10 == 0 { self.player.damage(3) }
        } else if (-22.0..-3.0).contains(&ahead) && self.player.wet {
            self.player.vel[0] += d[0] * 0.07; self.player.vel[2] += d[1] * 0.07;
        }
    }
    fn tick_wave(&mut self) {
        let Some((o, d, mut run, base)) = self.weather.wave else { return self.drain(150) };
        run += 0.6;
        self.weather.wave = (run < 140.0).then_some((o, d, run, base));
        // aviso: o chão treme e o rugido cresce antes de a onda aparecer
        if run < 0.0 { if self.ticks % 6 == 0 { self.weather.jolt = self.weather.jolt.max(3) } return }
        let front = [o[0] + d[0] * run, o[1] + d[1] * run];
        for s in -LANES..=LANES {
            if !self.open_lane(s) { continue }
            for w in 0..2 {
            let (x, z) = Self::lane(front, d, s);
            let (x, z) = (x - (d[1] as i32) * w, z + (d[0] as i32) * w);
            for y in base..base + 18 { let q = BlockPos::new(x, y, z); if loose(self.world.get(q)) { self.world.set(q, AIR) } }
            // inunda do chão para cima, até 3 blocos acima da altura do jogador
            for y in base - 3..=base + 5 {
                let q = BlockPos::new(x, y, z);
                if self.world.get(q) == AIR && self.weather.flood.len() < 30_000 && self.world.get(BlockPos::new(x, y - 1, z)) != AIR { self.world.set(q, WATER); self.weather.flood.push(q) }
            }
            }
        }
        self.block_lanes(front, d, base);
        self.push_wave(front, d, base);
        if self.ticks % 10 == 0 {
            let near = |a: [f32; 3]| { let r = [a[0] - front[0], a[2] - front[1]]; (r[0] * d[0] + r[1] * d[1]).abs() < 3.0 && (r[1] * d[0] - r[0] * d[1]).abs() < (LANES * 2) as f32 && a[1] < (base + 16) as f32 };
            self.knock(near, [front[0] - d[0] * 4.0, base as f32, front[1] - d[1] * 4.0], 4);
        }
        // borrifos ao longo de toda a crista
        for _ in 0..6 {
            let k = self.weather.rand() * 2.0 - 1.0;
            let s = (k * LANES as f32) as i32;
            if !self.open_lane(s) { continue }
            let p = [front[0] - d[1] * (s * 2) as f32, base as f32 + 14.0 + self.weather.rand() * 2.0, front[1] + d[0] * s as f32];
            let up = 0.1 + self.weather.rand() * 0.3;
            self.particle(p, [d[0] * 0.7, up, d[1] * 0.7], 22, 0xE8F6FFFF, 0.3, 0.05);
        }
    }

    /// Muralha de voxels (cubos de 2 blocos): só a casca; cresce ao chegar perto.
    fn wave_mesh(&self, solid: &mut Batch) {
        let Some((o, d, run, base)) = self.weather.wave else { return };
        let run = run + self.alpha * 0.6;
        let t = self.ticks as f32 + self.alpha;
        let rise = (0.25 + (run + 48.0) / 64.0).clamp(0.0, 1.0) * ((140.0 - run) / 30.0).clamp(0.0, 1.0);
        let dim = self.weather.dim().max(0.45);
        // altura (em cubos) de cada fatia, da frente para o dorso
        const BACK: [f32; 11] = [6.0, 8.0, 8.0, 7.0, 6.0, 5.0, 4.5, 4.0, 3.5, 3.0, 2.0];
        for s in -LANES..=LANES {
            if !self.open_lane(s) { continue }
            let k = s as f32;
            let swell = (k * 0.19 + t * 0.09).sin() + (k * 0.53 - t * 0.17).sin() * 0.5;
            let lag = ((k * 0.11 + t * 0.03).sin() * 1.5).round() * 2.0;
            let mut put = |at: f32, level: i32, color: u32| {
                let at = run + at + lag;
                let p = [o[0] + d[0] * at - d[1] * k * 2.0, base as f32 + level as f32 * 2.0 + 1.0, o[1] + d[1] * at + d[0] * k * 2.0];
                cube(solid, p, [1.0; 3], darken(color, dim));
            };
            let top = |i: usize| (((BACK[i] + swell) * rise).round() as i32).max(1);
            for i in 0..BACK.len() {
                let h = top(i);
                // a face da frente é uma coluna; atrás bastam o topo e os degraus
                let from = if i == 0 { 0 } else { (if i + 1 < BACK.len() { top(i + 1) } else { 0 }).min(top(i - 1)).min(h - 1) };
                for y in from..h {
                    let foam = (s * 7 + y * 5 + i as i32 * 3 + (t / 4.0) as i32).rem_euclid(9);
                    let color = if y == h - 1 && (i < 4 || foam == 0) { if foam % 2 == 0 { 0xF4FCFFFF } else { 0xBEE2ECFF } }
                        else if y * 4 > h * 3 { 0x2C8C9CFF } else if foam < 3 { 0x14607CFF } else if y * 2 > h { 0x105070FF } else { 0x0A3452FF };
                    put(-(i as f32) * 2.0, y, color);
                }
            }
            // lábio quebrando e espuma revolta no pé
            let h = top(1);
            if rise > 0.6 { put(2.0, h - 1, 0xF4FCFFFF); if (s + (t / 3.0) as i32).rem_euclid(3) == 0 { put(4.0, h - 2, 0xD8F0F8FF) } }
            put(2.0, 0, if (s + (t / 2.0) as i32) % 2 == 0 { 0xE8F6FAFF } else { 0x9CCCD8FF });
        }
        // troncos levados pela frente
        for i in 0..18 {
            let s = (i * 37 % (2 * LANES)) - LANES;
            if !self.open_lane(s) { continue }
            let at = run + 3.0 - (i * 11 % 7) as f32;
            let y = base as f32 + (4.0 + (i % 6) as f32 * 1.5 + (t * 0.2 + i as f32).sin()) * rise;
            cube(solid, [o[0] + d[0] * at - d[1] * (s * 2) as f32, y, o[1] + d[1] * at + d[0] * (s * 2) as f32], if i % 2 == 0 { [1.4, 0.4, 0.4] } else { [0.4, 0.4, 1.4] }, 0x6A4A28FF);
        }
    }

    fn tick_meteors(&mut self) {
        if self.weather.showers > 0 {
            self.weather.showers -= 1;
            if self.weather.showers % 32 == 0 {
                let [x, z] = self.around(14.0, 46.0);
                self.weather.meteors.push(([x - 35.0, self.player.pos[1] + 72.0, z], [0.45, -0.9, 0.0]));
            }
        }
        let mut list = std::mem::take(&mut self.weather.meteors);
        list.retain_mut(|(p, v)| {
            for i in 0..3 { p[i] += v[i] }
            for k in 0..4 {
                let (a, b) = (self.weather.rand() * 6.0 - 3.0, self.weather.rand() * 6.0 - 3.0);
                let color = [0xFFD040FF, 0xFF6010FF, 0xC02008FF, 0x282020FF][k];
                self.particle([p[0] + a - 2.0, p[1] + 4.0 + k as f32, p[2] + b], [-0.05, 0.12, 0.0], 26, color, 0.9, 0.0);
            }
            // bate quando a base da bola toca em algo
            let c = BlockPos::new(p[0].floor() as i32, (p[1] - 4.0).floor() as i32, p[2].floor() as i32);
            if self.world.get(c) == AIR { return p[1] > 0.0 }
            self.impact(c);
            false
        });
        self.weather.meteors = list;
    }
    fn impact(&mut self, c: BlockPos) {
        self.world.blast(c, 0.0, 9.0, |p, id, d| breakable(id).then_some(if d > 7.5 && (p.x + p.z) & 1 == 0 { MAGMA } else { AIR }));
        let o = [c.x as f32 + 0.5, c.y as f32 + 1.0, c.z as f32 + 0.5];
        self.event('i', o);
        self.impact_fx(o);
        self.kaboom(o, 9.0);
        for a in &mut self.chickens { let r = [a.pos[0] - o[0], a.pos[2] - o[2]]; if r[0].hypot(r[1]) < 13.0 { a.hit(r, 20); } }
        self.knock(|a| (0..3).map(|i| (a[i] - o[i]).powi(2)).sum::<f32>() < 196.0, o, 20);
    }
    fn impact_fx(&mut self, o: [f32; 3]) {
        let d = (0..3).map(|i| (o[i] - self.player.pos[i]).powi(2)).sum::<f32>().sqrt();
        if d < 14.0 { self.player.damage((14.0 - d) as i32) }
        if d < 90.0 { (self.weather.flash, self.weather.hot, self.weather.jolt) = (9, true, 24) }
        for i in 0..90 {
            let (a, v) = (i as f32 * 2.4, 0.3 + self.weather.rand() * 0.9);
            let up = 0.3 + self.weather.rand() * 1.1;
            self.particle(o, [a.cos() * v, up, a.sin() * v], 50, [0xFFB020FF, 0xE03808FF, 0x302828FF][i % 3], 0.6, 0.05);
        }
        self.sparks(o, true);
        if let Some(s) = &self.sounds { s.meteor_hit((1.4 - d / 90.0).clamp(0.4, 1.0)) }
    }

    fn holding_bazooka(&self) -> bool { matches!(self.player.hotbar.held(), BAZOOKA | MEGA_BAZOOKA) }
    /// Agachar com a bazuca na mão aproxima a mira.
    pub(crate) fn zoom(&self) -> f32 { if self.holding_bazooka() && self.sneaking() { 0.4 } else { 1.0 } }
    /// Dispara um mini meteoro na direção da mira.
    pub fn fire_bazooka(&mut self) {
        if self.guest() || self.weather.reload > 0 { return }
        let (e, d) = (self.player.eye(), self.player.dir());
        self.weather.rockets.push((e, d.map(|v| v * 1.6), 0));
        (self.weather.reload, self.weather.jolt) = (12, self.weather.jolt.max(5));
        self.anim.punch();
        if let Some(s) = &self.sounds { s.boom(0.35) }
    }
    pub fn rockets_len(&self) -> usize { self.weather.rockets.len() }
    pub(crate) fn tick_rockets(&mut self) {
        if self.guest() { return }   // no convidado os projéteis são só visuais (guest_weather)
        self.weather.reload = self.weather.reload.saturating_sub(1);
        let mut list = std::mem::take(&mut self.weather.rockets);
        list.retain_mut(|(p, v, age)| {
            *age += 1;
            // passos curtos: não atravessa paredes nem bichos
            for _ in 0..4 {
                for i in 0..3 { p[i] += v[i] / 4.0 }
                let q = *p;
                let near = |a: [f32; 3]| (a[0] - q[0]).hypot(a[2] - q[2]) < 0.8 && (q[1] - a[1] - 0.9).abs() < 1.2;
                let mob = self.zombies.iter().any(|z| near(z.body.pos)) || self.people.iter().any(|h| near(h.body.pos)) || self.chickens.iter().any(|c| near(c.pos));
                let id = self.world.get(BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32));
                if mob || id != AIR && !is_plant(id) { self.explode(*p); return false }
            }
            self.particle(*p, [0.0, 0.02, 0.0], 10, if *age % 2 == 0 { 0xFFA020FF } else { 0x605048FF }, 0.18, 0.0);
            *age < 80
        });
        self.weather.rockets = list;
    }
    fn explode(&mut self, o: [f32; 3]) {
        let c = BlockPos::new(o[0].floor() as i32, o[1].floor() as i32, o[2].floor() as i32);
        self.world.blast(c, 0.0, 3.2, |_, id, _| breakable(id).then_some(AIR));
        self.scatter_fire(c, 3.2, 3);
        let dist = |a: [f32; 3]| (0..3).map(|i| (a[i] - o[i]).powi(2)).sum::<f32>().sqrt();
        let d = dist(self.player.pos);
        if d < 4.0 { self.player.damage(((4.0 - d) * 2.0) as i32) }
        for a in &mut self.chickens { if dist(a.pos) < 5.0 { a.hit([a.pos[0] - o[0], a.pos[2] - o[2]], 20); } }
        self.knock(|a| dist(a) < 5.0, o, 10);
        self.kaboom(o, 3.2);
        if let Some(s) = &self.sounds { s.boom((1.0 - d / 80.0).clamp(0.2, 0.8)) }
    }
    /// Dispara a ogiva nuclear (só sem convidados: milhões de blocos não passam pela rede).
    pub fn fire_mega(&mut self) {
        if self.guest() || self.weather.shell.is_some() || self.weather.mega.is_some() { return }
        if self.net.as_ref().is_some_and(|n| !n.peers.is_empty()) { self.print(0xFFE040FF, "Bazuca Nuclear desativada no multijogador".into()); return }
        let (e, d) = (self.player.eye(), self.player.dir());
        self.weather.shell = Some((e, d.map(|v| v * 2.0), 0));
        (self.weather.recoil, self.weather.jolt) = (20, 20);
        self.anim.punch();
        for i in 0..3 { self.player.vel[i] -= d[i] * 0.25 }
        // sopro de fumaça para trás e fogo na boca
        for i in 0..70 {
            let back = if i < 45 { -1.0 } else { 0.6 };
            let v: [f32; 3] = std::array::from_fn(|k| d[k] * back * (0.2 + self.weather.rand() * 0.5) + (self.weather.rand() - 0.5) * 0.2);
            let at = std::array::from_fn(|k| e[k] + d[k] * back);
            self.particle(at, v, 30, if i < 45 { 0xA8A8A8FF } else { 0xFFB020FF }, 0.25, -0.002);
        }
        if let Some(s) = &self.sounds { s.boom(1.0); s.wind(1.0, 3) }
    }
    pub fn mega_active(&self) -> bool { self.weather.shell.is_some() || self.weather.mega.is_some() }
    pub(crate) fn tick_mega(&mut self) {
        self.weather.recoil = self.weather.recoil.saturating_sub(1);
        if let Some((mut p, v, age)) = self.weather.shell {
            let mut hit = age > 100;
            for _ in 0..4 {
                if hit { break }
                for i in 0..3 { p[i] += v[i] / 4.0 }
                let id = self.world.get(BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32));
                hit = id != AIR && !is_plant(id);
            }
            self.particle(p, [0.0, 0.03, 0.0], 30, 0xD0D0D0FF, 0.4, 0.0);
            self.weather.shell = (!hit).then_some((p, v, age + 1));
            if hit { self.mega_hit(p) }
        }
        let Some((o, age)) = self.weather.mega else { return };
        let c = BlockPos::new(o[0].floor() as i32, o[1].floor() as i32, o[2].floor() as i32);
        // a cratera abre em cascas, uma a cada 3 ticks
        if age % 3 == 0 && age < 27 {
            let i = (age / 3) as f32;
            self.world.blast(c, i * 5.0, (i + 1.0) * 5.0, |p, id, d| breakable(id).then_some(if d > 42.0 && (p.x * 7 + p.z * 3) % 5 == 0 { MAGMA } else { AIR }));
        }
        // onda de choque além da cratera
        if age == 30 { self.world.blast(c, 45.0, 70.0, |_, id, _| if loose(id) { Some(AIR) } else if id == GRASS { Some(DIRT) } else { None }); }
        if age % 30 == 0 && age < 100 { if let Some(s) = &self.sounds { s.boom(1.0); s.wind(1.0, age) } }
        self.weather.mega = (age < 260).then_some((o, age + 1));
    }
    fn mega_hit(&mut self, o: [f32; 3]) {
        self.weather.mega = Some((o, 0));
        (self.weather.flash, self.weather.hot, self.weather.jolt) = (12, false, 40);
        let dist = |a: [f32; 3]| (0..3).map(|i| (a[i] - o[i]).powi(2)).sum::<f32>().sqrt();
        let d = dist(self.player.pos);
        let k = (1.0 - d / 90.0).max(0.0);
        if k > 0.0 {
            self.player.damage((k * 60.0) as i32);
            for i in [0, 2] { self.player.vel[i] += (self.player.pos[i] - o[i]) / d.max(1.0) * k * 2.5 }
            self.player.vel[1] += k;
        }
        for a in &mut self.chickens { if dist(a.pos) < 70.0 { a.hit([a.pos[0] - o[0], a.pos[2] - o[2]], 1000); } }
        self.knock(|a| dist(a) < 70.0, o, 1000);
        self.people.retain(|h| dist(h.body.pos) > 45.0);
        for i in 0..200 {
            let (a, v, up) = (i as f32 * 2.4, 0.5 + self.weather.rand() * 1.6, self.weather.rand() * 2.0);
            self.particle(o, [a.cos() * v, up, a.sin() * v], 90, [0xFFE060FF, 0xFF6010FF, 0x302828FF, 0x6A5A48FF][i % 4], 1.2, 0.04);
        }
    }
    /// Clarão da bazuca, ogiva em voo e bola de fogo/cogumelo em voxels.
    fn mega_batches(&self, solid: &mut Batch, glow: &mut Batch) {
        let t = self.ticks as f32 + self.alpha;
        // a arma em si é desenhada em `hand`; aqui fica só o clarão na boca
        if self.holding_bazooka() && self.view == 0 && self.weather.recoil > 15 {
            let [r, u, f] = crate::player::Player::basis(self.player.yaw, self.player.pitch);
            let e = self.player.eye();
            cube(glow, std::array::from_fn(|i| e[i] + r[i] * 0.3 - u[i] * 0.34 + f[i] * 1.5), [0.12; 3], 0xFFC040FF);
        }
        if let Some((p, v, _)) = self.weather.shell {
            for k in 0..5 { let k = k as f32; cube(if k > 3.0 { &mut *glow } else { &mut *solid }, std::array::from_fn(|i| p[i] + v[i] * (self.alpha - k * 0.18)), [0.35 - k * 0.03; 3], if k == 0.0 { 0xFFD820FF } else if k > 3.0 { 0xFF8020FF } else { 0x505860FF }) }
        }
        let Some((o, age)) = self.weather.mega else { return };
        let a = age as f32 + self.alpha;
        // bola de fogo que vira o chapéu do cogumelo e sobe
        let grow = (a / 40.0).min(1.0);
        let (radius, height) = (6.0 + 18.0 * grow, ((a - 20.0).max(0.0) * 0.28).min(48.0));
        let size = radius / 7.0;
        for x in -7i32..=7 { for y in -5i32..=5 { for z in -7i32..=7 {
            let q = (x * x + z * z) as f32 / 49.0 + (y * y) as f32 / (25.0 + 24.0 * (1.0 - grow));
            if !(0.7..=1.0).contains(&q) { continue }
            let n = (x * 7 + y * 13 + z * 29 + (a / 4.0) as i32).rem_euclid(9);
            let hot = a < 70.0 || n < 3 && a < 200.0;
            let color = if hot { [0xFFFFE0FF, 0xFFD030FF, 0xFF7008FF, 0xD02808FF][n as usize % 4] } else if n % 2 == 0 { 0x4A3A34FF } else { 0x6A5850FF };
            cube(if hot { &mut *glow } else { &mut *solid }, [o[0] + x as f32 * size, o[1] + height + y as f32 * size, o[2] + z as f32 * size], [size * 0.55; 3], color);
        } } }
        // haste
        for i in 0..(height / 2.5) as i32 {
            for k in 0..10 {
                let ang = k as f32 * 0.628 + i as f32 * 0.4 + t * 0.05;
                let rr = 4.0 + (i as f32 * 0.7).sin();
                cube(if (i + k) % 6 == 0 && a < 160.0 { &mut *glow } else { &mut *solid }, [o[0] + ang.cos() * rr, o[1] + i as f32 * 2.5, o[2] + ang.sin() * rr], [1.6; 3], if (i + k) % 6 == 0 && a < 160.0 { 0xFF7010FF } else { 0x5A4A40FF });
            }
        }
        // anel da onda de choque
        if a < 60.0 {
            for k in 0..96 { let ang = k as f32 * std::f32::consts::TAU / 96.0; cube(glow, [o[0] + ang.cos() * a * 1.5, o[1] + 1.5, o[2] + ang.sin() * a * 1.5], [1.4, 0.8 + (k % 3) as f32 * 0.5, 1.4], 0xF8F0E0FF) }
        }
    }
    /// Mira da bazuca: anel com marcas; fica cinza enquanto recarrega.
    pub(crate) fn reticle(&self) -> Option<Batch> {
        if !self.holding_bazooka() || self.view != 0 || self.inv_open || self.menu != 0 || self.title { return None }
        let mut b = batch(Pipeline::Ui);
        let (cx, cy, s) = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0, (self.size.1 as f32 / 240.0).max(1.0));
        let color = if self.weather.reload > 0 { 0x909090C0 } else { 0xFF3020F0 };
        let mut dot = |x: f32, y: f32, w: f32, h: f32| crate::hud::quad(&mut b, cx + (x - w) * s, cy + (y - h) * s, cx + (x + w) * s, cy + (y + h) * s, color);
        for i in 0..32 { let a = i as f32 * std::f32::consts::TAU / 32.0; dot(a.cos() * 16.0, a.sin() * 16.0, 1.0, 1.0) }
        for k in [-1.0f32, 1.0] { dot(k * 21.0, 0.0, 6.0, 0.7); dot(0.0, k * 21.0, 0.7, 6.0) }
        for k in 1..4 { dot(0.0, 4.0 + k as f32 * 3.0, 2.0, 0.5) }
        Some(b)
    }
    pub(crate) fn weather_batches(&self, e: [f32; 3], out: &mut Vec<Batch>) {
        crate::eco::draw(e, out);
        let w = &self.weather;
        let t = self.ticks as f32 + self.alpha;
        let (mut glass, mut solid) = (batch(Pipeline::Translucent), batch(Pipeline::Cutout));
        if w.wet > 0.05 {
            let (cx, cz) = (e[0].floor() as i32, e[2].floor() as i32);
            let storm = w.sky == Sky::Storm;
            let n: i32 = if storm { 30 } else { 26 };
            let mix = Mix::new(self.seed, cx, cz, n);
            let look = self.player.dir();
            // chuva e neve pegam a luz da hora: escuras à noite e na tempestade, alaranjadas no entardecer
            let day = (self.world.time % 24000) as f32 + self.alpha;
            let lum = if w.flash > 0 { 1.0 } else { (crate::sky::light(day) * (0.4 + 0.6 * w.dim())).max(0.14) };
            let sky = crate::sky::fog_color(day, self.player.yaw);
            let top_sky = sky.iter().fold(0.01f32, |m, &v| m.max(v));
            let tint: [f32; 3] = std::array::from_fn(|i| lum * (0.6 + 0.4 * sky[i] / top_sky));
            let lit = |c: u32| (0..3).fold(c & 255, |o, i| { let sh = 24 - i as u32 * 8; o | (((c >> sh & 255) as f32 * tint[i]) as u32) << sh });
            let (tail, head, splash, white) = (lit(0x6A88B800), lit(0xC4D8F800), lit(0x9CB8E000), lit(0xFAFCFF00));
            // inclinação: o vento oscila em rajadas (duas ondas somadas, para não parecer um pêndulo)
            let gust = (t * 0.031).sin() * 0.6 + (t * 0.0127 + 1.7).sin() * 0.4;
            let wind = if storm { 0.32 + gust * 0.14 } else { 0.08 + gust * 0.05 };
            for x in cx - n..=cx + n { for z in cz - n..=cz + n {
                let (ox, oz) = (x as f32 + 0.5 - e[0], z as f32 + 0.5 - e[2]);
                let away = ox.hypot(oz);
                let near = (1.25 - away / n as f32).clamp(0.0, 1.0);
                // fora do alcance ou, em 1ª pessoa, atrás da câmera
                if near <= 0.0 || (self.view == 0 && ox * look[0] + oz * look[2] < -3.0) { continue }
                let far = away > 12.0;
                if away > 18.0 && (x + z) & 1 != 0 { continue }
                let slot = &w.tops.0[((x & 63) << 6 | (z & 63)) as usize];
                let (tx, tz, at, mut y) = slot.get();
                if (tx, tz) != (x, z) || (self.ticks as u32).wrapping_sub(at) > 5 {
                    y = (1..=(e[1] as i32 + 16).min(255)).rev().find(|&y| { let id = self.world.get(BlockPos::new(x, y, z)); id != AIR && !is_plant(id) }).map_or(-1, |y| y as i16);
                    slot.set((x, z, self.ticks as u32, y));
                }
                let top = (y >= 0).then(|| y as f32 + 1.0);
                let h = (x.wrapping_mul(73_856_093) ^ z.wrapping_mul(19_349_663)) as u32;
                let cold = mix.at(x as f32 + 0.5, z as f32 + 0.5).max(peak(top.unwrap_or(0.0)));
                let drops: u32 = if far { 2 } else if storm { 6 } else { 4 };
                // cortinas: faixas mais densas que atravessam o terreno com o vento
                let sheet = 0.62 + 0.38 * (x as f32 * 0.19 + z as f32 * 0.11 - t * if storm { 0.11 } else { 0.05 }).sin() * (z as f32 * 0.07 - t * 0.023).cos();
                let mut rained = false;
                for k in 0..drops {
                    let h = h.wrapping_add(k.wrapping_mul(0x9E37_79B9)).wrapping_mul(2_654_435_761);
                    // cada gota escolhe o que é: na faixa de mistura as duas caem lado a lado
                    let snow = ((h >> 4 & 1023) as f32) < cold * 1024.0;
                    let speed = if snow { 0.11 + (h >> 24 & 7) as f32 * 0.008 } else { (if storm { 1.45 } else { 1.05 }) * (0.7 + (h >> 24 & 31) as f32 * 0.02) };
                    let y = e[1] + 12.0 - (t * speed + (h % 2000) as f32 * 0.01) % 20.0;
                    rained |= !snow;
                    // debaixo de teto não cai nada
                    if top.is_some_and(|top| y < top) { continue }
                    let (mut px, mut pz) = (x as f32 + (h >> 8 & 15) as f32 / 16.0, z as f32 + (h >> 12 & 15) as f32 / 16.0);
                    px -= (y - e[1]) * wind * if snow { 0.6 } else { 1.0 };
                    let dist = (px - e[0]).hypot(pz - e[2]);
                    if snow {
                        let sway = t * 0.07 + (h % 63) as f32 * 0.1;
                        px += sway.sin() * 0.35;
                        pz += (sway * 0.8).cos() * 0.25;
                        if dist < 1.5 { continue }
                        let a = (w.wet * near.max(0.35) * 245.0) as u32;
                        // de longe o floco cresce um pouco para não sumir
                        flake(&mut glass, e, [px, y, pz], 0.055 + (h >> 20 & 7) as f32 * 0.006 + dist * 0.0022, white | a);
                    } else if dist > 1.3 {   // rente à câmera o risco vira um borrão
                        let close = (dist / 3.0).clamp(0.1, 1.0);
                        let a = ((w.wet * near * close * sheet * (150 + (h >> 17 & 105)) as f32) as u32).min(255);
                        let len = speed * 0.55;
                        streak(&mut glass, e, [px - wind * len, y + len, pz], [px, y, pz], if far { 0.022 } else { 0.014 }, tail, head | a);
                    }
                }
                // respingo: onde a gota bate, anel baixo e cubinhos que saltam em arco
                if !rained || far { continue }
                let Some(top) = top.filter(|&y| y < e[1] + 8.0) else { continue };
                let phase = (t + (h % 97) as f32) / 9.0;
                let (age, s) = (phase.fract(), h.wrapping_add((phase as u32).wrapping_mul(0x2545_F491)).wrapping_mul(2_654_435_761));
                if age >= 0.6 || ((s >> 3 & 255) as f32) < cold * 256.0 { continue }
                let (px, pz) = (x as f32 + 0.15 + (s >> 8 & 15) as f32 / 22.0, z as f32 + 0.15 + (s >> 16 & 15) as f32 / 22.0);
                let k = age / 0.6;
                let a = (w.wet * (1.0 - k * k) * 210.0) as u32;
                if k < 0.3 { flake(&mut glass, e, [px, top + 0.02, pz], 0.07, splash | a / 2) }
                for j in 0..3u32 {
                    let ang = (s >> (j * 5) & 31) as f32 * 0.196 + j as f32 * 2.1;
                    let reach = k * (0.18 + (s >> (j * 3) & 7) as f32 * 0.02);
                    flake(&mut glass, e, [px + ang.cos() * reach, top + 0.04 + k * (1.0 - k) * 0.7, pz + ang.sin() * reach], 0.03, splash | a);
                }
            } }
        }
        if let Some((p, left)) = w.bolt { bolt(&mut glass, e, p, left) }
        if let Some((p, ..)) = w.tornado {
            for &(color, h, a, _) in &w.debris {
                let (r, a) = (1.2 + h * 0.25, a + t * 0.3);
                cube(&mut solid, [p[0] + a.cos() * r, p[1] + h, p[2] + a.sin() * r], [0.4; 3], color);
            }
            for i in 0..360 {
                let h = (i % 60) as f32 * 0.8;
                let (r, a) = (1.0 + h * h * 0.006 + h * 0.12, t * 0.75 + i as f32 * 2.4);
                cube(&mut glass, [p[0] + a.cos() * r, p[1] + h, p[2] + a.sin() * r], [0.45 + h * 0.035, 0.45, 0.45 + h * 0.035], if i % 3 == 0 { 0x1E1C20E0 } else { 0x3A3438C8 });
            }
        }
        self.wave_mesh(&mut solid);
        for &(p, v) in &w.meteors {
            let c: [f32; 3] = std::array::from_fn(|i| p[i] + v[i] * self.alpha);
            for x in -4i32..=4 { for y in -4i32..=4 { for z in -4i32..=4 {
                let r = x * x + y * y + z * z;
                if !(10..=20).contains(&r) { continue }
                let n = (x * 7 + y * 13 + z * 29).rem_euclid(11);
                let (b, color) = match n { 0 | 1 => (&mut glass, 0xFF7010FF), 2 => (&mut glass, 0xFFC830FF), 3..=6 => (&mut solid, 0x3A241CFF), _ => (&mut solid, 0x241818FF) };
                cube(b, [c[0] + x as f32, c[1] + y as f32, c[2] + z as f32], [0.5; 3], color);
            } } }
        }
        for &(p, v, _) in &w.rockets {
            let c: [f32; 3] = std::array::from_fn(|i| p[i] + v[i] * self.alpha);
            for x in -1i32..=1 { for y in -1i32..=1 { for z in -1i32..=1 {
                if x.abs() + y.abs() + z.abs() > 2 { continue }
                let (b, color) = if (x + y * 2 + z * 3).rem_euclid(3) == 0 { (&mut glass, 0xFF7010FF) } else { (&mut solid, 0x3A241CFF) };
                cube(b, [c[0] + x as f32 * 0.14, c[1] + y as f32 * 0.14, c[2] + z as f32 * 0.14], [0.07; 3], color);
            } } }
        }
        self.mega_batches(&mut solid, &mut glass);
        for b in [solid, glass] { if !b.vertices.is_empty() { out.push(b) } }
        if w.flash > 0 {
            let mut f = batch(Pipeline::Ui);
            crate::hud::quad(&mut f, 0.0, 0.0, self.size.0 as f32, self.size.1 as f32, if w.hot { 0xFF801000 } else { 0xF0F4FF00 } | w.flash as u32 * if w.bolt.is_some() { 7 } else { 20 });   // com raio à vista, clarão fraco para não lavar o desenho
            out.push(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn snow_where_cold() { assert!(cold(Biome::Snow) && !cold(Biome::Desert) && peak(120.0) == 1.0 && peak(70.0) == 0.0) }
    #[test] fn mix_is_smooth() {
        let m = Mix::new(7, 0, 0, 200);
        let v: Vec<f32> = (-200..200).map(|x| m.at(x as f32, 0.0)).collect();
        assert!(v.iter().all(|f| (0.0..=1.0).contains(f)) && v.windows(2).all(|w| (w[0] - w[1]).abs() < 0.12));
    }
    #[test] fn protected_blocks_survive() {
        for id in [AIR, BEDROCK, CHEST, FURNACE] { assert!(!breakable(id) && !loose(id)) }
        assert!(breakable(STONE) && loose(LOG) && !loose(STONE));
    }
}

#[cfg(test)]
mod fog_tests {
    use super::*;
    #[test] fn rain_thickens_and_grays_fog() {
        let mut w = State::default();
        assert_eq!(w.sight(), 1.0);
        (w.sky, w.wet) = (Sky::Rain, 1.0);
        assert!(w.sight() < 0.7);
        let c = w.tint([0.2, 0.4, 0.9]);
        assert!(c[2] - c[0] < 0.3, "{c:?}");
    }
}
