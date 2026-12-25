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
    blocked: u64, reload: u8, rng: u32, flash: u8, thunder: Option<(u32, f32)>, bolt: Option<([f32; 3], u8)>,
    /// (posição, velocidade, ticks restantes)
    tornado: Option<([f32; 3], [f32; 2], u32)>,
    quake: u32, crack: [f32; 4],
    /// (início, direção, avanço, altura da base)
    wave: Option<([f32; 2], [f32; 2], f32, i32)>,
    showers: u32, meteors: Vec<([f32; 3], [f32; 3])>,
}
impl Default for State {
    fn default() -> Self {
        Self { sky: Sky::Clear, natural: true, left: 6000, wet: 0.0, frozen: vec![], debris: vec![], flood: vec![], events: vec![], jolt: 0, hot: false, rockets: vec![], blocked: 0, reload: 0, rng: 0x9E37_79B9, flash: 0, thunder: None, bolt: None, tornado: None, quake: 0, crack: [0.0; 4], wave: None, showers: 0, meteors: vec![] }
    }
}
impl State {
    fn rand(&mut self) -> f32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; (self.rng & 0xFFFF) as f32 / 65536.0 }
    /// Multiplicador de luz do céu (1 = limpo).
    pub fn dim(&self) -> f32 { 1.0 - self.wet * if self.sky == Sky::Storm { 0.75 } else { 0.3 } }
    /// Fração da distância de visão que sobra (a tempestade fecha o horizonte).
    pub(crate) fn sight(&self) -> f32 { if self.sky == Sky::Storm { 1.0 - 0.5 * self.wet } else { 1.0 } }
    pub(crate) fn shake(&self) -> f32 { (if self.quake > 0 { (self.quake as f32 / 40.0).min(1.0) * 0.55 } else { 0.0 }) + self.jolt as f32 * 0.025 }
}
pub(crate) fn darken(c: u32, k: f32) -> u32 { [24, 16, 8].iter().fold(c & 255, |o, &s| o | (((c >> s & 255) as f32 * k) as u32) << s) }
/// Frio o bastante para nevar no lugar de chover.
fn cold(b: Biome, y: f32) -> bool { matches!(b, Biome::Snow | Biome::Taiga) || y >= 100.0 }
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
        self.weather.wave = Some(([p[0] - d[0] * 48.0, p[2] - d[1] * 48.0], d, -36.0, (p[1].floor() as i32 - 1).min(SEA + 12)));   // a água não sobe serra: nasce perto do nível do mar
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
        self.event('b', at);
        self.bolt_fx(at);
    }
    fn event(&mut self, kind: char, a: [f32; 3]) { if self.net.is_some() { self.weather.events.push(format!("W{kind} {} {} {}", a[0], a[1], a[2])) } }
    fn bolt_fx(&mut self, at: [f32; 3]) {
        let d = (at[0] - self.player.pos[0]).hypot(at[2] - self.player.pos[2]);
        if d < 3.0 && (at[1] - self.player.pos[1]).abs() < 4.0 { self.player.damage(5) }
        (self.weather.bolt, self.weather.flash, self.weather.thunder) = (Some((at, 9)), 9, Some(((d / 6.0) as u32 + 2, d)));
        (self.weather.hot, self.weather.jolt) = (false, self.weather.jolt.max(if d < 24.0 { 8 } else { 0 }));
        self.sparks(at, true);
    }

    fn fade(&mut self) {
        let w = &mut self.weather;
        let goal = if w.sky == Sky::Clear { 0.0 } else { 1.0 };
        w.wet += (goal - w.wet).clamp(-0.01, 0.01);
        w.flash = w.flash.saturating_sub(1);
        w.jolt = w.jolt.saturating_sub(1);
        w.bolt = w.bolt.and_then(|(p, t)| (t > 1).then(|| (p, t - 1)));
        if let Some((t, d)) = w.thunder.take() {
            if t > 1 { w.thunder = Some((t - 1, d)) } else if let Some(s) = &self.sounds { s.boom((1.3 - d / 60.0).clamp(0.35, 1.0)) }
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
        self.weather_sounds();
    }
    /// Linhas que o anfitrião manda; `W` zera o que estava ativo e as seguintes repõem.
    pub(crate) fn weather_lines(&mut self) -> Vec<String> {
        let w = &mut self.weather;
        let mut out = vec![format!("W {} {}", w.sky as u8, w.quake)];
        if let Some((p, v, _)) = w.tornado { out.push(format!("Wt {} {} {} {} {}", p[0], p[1], p[2], v[0], v[1])) }
        if let Some((o, d, run, base)) = w.wave { out.push(format!("Ww {} {} {} {} {run} {base}", o[0], o[1], d[0], d[1])) }
        for (p, v) in &w.meteors { out.push(format!("Wm {} {} {} {} {} {}", p[0], p[1], p[2], v[0], v[1], v[2])) }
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
            }
            ("Ww", &[_, _, _, _, run, _]) if run < -30.0 => { w.blocked = 0; let n = &n; w.wave = Some(([n[0], n[1]], [n[2], n[3]], run, n[5] as i32)) }
            ("Wt", &[x, y, z, vx, vz]) => w.tornado = Some(([x, y, z], [vx, vz], 1)),
            ("Ww", &[x, z, dx, dz, run, base]) => w.wave = Some(([x, z], [dx, dz], run, base as i32)),
            ("Wm", &[x, y, z, vx, vy, vz]) if w.meteors.len() < 32 => w.meteors.push(([x, y, z], [vx, vy, vz])),
            ("Wb", &[x, y, z]) => self.bolt_fx([x, y, z]),
            ("Wi", &[x, y, z]) => self.impact_fx([x, y, z]),
            _ => {}
        }
    }
    pub(crate) fn tick_weather(&mut self) {
        if self.title { return }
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

    fn snowing(&self) -> bool {
        let p = self.player.pos;
        cold(World::biome(self.seed, p[0].floor() as i32, p[2].floor() as i32), p[1])
    }
    fn tick_snow(&mut self) {
        if self.weather.wet > 0.5 && self.snowing() {
            for _ in 0..3 {
                let [x, z] = self.around(0.0, 32.0);
                let (x, z) = (x.floor() as i32, z.floor() as i32);
                let Some(y) = self.surface(x, z, 200) else { continue };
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
        if w.wet > 0.05 && t % 3 == 0 && !self.snowing() {
            // abafado debaixo de teto
            let roof = self.surface(p[0].floor() as i32, p[2].floor() as i32, 255).is_some_and(|y| y as f32 > p[1] + 1.5);
            s.rain(w.wet * if w.sky == Sky::Storm { 0.14 } else { 0.08 } * if roof { 0.35 } else { 1.0 }, t);
        }
        if t % 8 != 0 { return }
        if w.sky == Sky::Storm { s.wind(0.35 * w.wet, t) }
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
        let w = &self.weather;
        if let Err(e) = std::fs::write(dir.join("clima.txt"), format!("{} {} {}", w.sky as u8, w.left, w.natural as u8)) { eprintln!("falha ao salvar o clima: {e}") }
    }
    pub(crate) fn load_weather(&mut self, dir: &std::path::Path) {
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

    fn lane(front: [f32; 2], d: [f32; 2], s: i32) -> (i32, i32) { ((front[0] - d[1] * s as f32).floor() as i32, (front[1] + d[0] * s as f32).floor() as i32) }
    /// Terreno alto segura a água: a faixa que bate nele morre ali.
    fn block_lanes(&mut self, front: [f32; 2], d: [f32; 2], base: i32) {
        for s in -LANES..=LANES {
            let (x, z) = Self::lane(front, d, s);
            if self.surface(x, z, base + 24).is_some_and(|y| y >= base + 6 && !loose(self.world.get(BlockPos::new(x, y, z)))) { self.weather.blocked |= 1 << (s + LANES) }
        }
    }
    fn open_lane(&self, s: i32) -> bool { s.abs() <= LANES && self.weather.blocked & 1 << (s + LANES) == 0 }
    /// A frente derruba e carrega; atrás dela a correnteza arrasta quem está na água.
    fn push_wave(&mut self, front: [f32; 2], d: [f32; 2], base: i32) {
        let rel = [self.player.pos[0] - front[0], self.player.pos[2] - front[1]];
        let (ahead, side) = (rel[0] * d[0] + rel[1] * d[1], rel[1] * d[0] - rel[0] * d[1]);
        if !self.open_lane(side.round() as i32) || self.player.pos[1] >= (base + 8) as f32 || self.player.flying { return }
        if (-3.0..1.5).contains(&ahead) {
            self.player.vel[0] += d[0] * 0.3; self.player.vel[2] += d[1] * 0.3; self.player.vel[1] = 0.22;
            if self.ticks % 10 == 0 { self.player.damage(3) }
        } else if (-22.0..-3.0).contains(&ahead) && self.player.wet {
            self.player.vel[0] += d[0] * 0.07; self.player.vel[2] += d[1] * 0.07;
        }
    }
    fn tick_wave(&mut self) {
        let Some((o, d, mut run, base)) = self.weather.wave else { return self.drain(80) };
        run += 0.6;
        self.weather.wave = (run < 112.0).then_some((o, d, run, base));
        // aviso: o chão treme e o rugido cresce antes de a onda aparecer
        if run < 0.0 { if self.ticks % 6 == 0 { self.weather.jolt = self.weather.jolt.max(3) } return }
        let front = [o[0] + d[0] * run, o[1] + d[1] * run];
        for s in -LANES..=LANES {
            if !self.open_lane(s) { continue }
            let (x, z) = Self::lane(front, d, s);
            for y in base..base + 12 { let q = BlockPos::new(x, y, z); if loose(self.world.get(q)) { self.world.set(q, AIR) } }
            // inunda do chão para cima, até 3 blocos acima da altura do jogador
            for y in base - 3..=base + 3 {
                let q = BlockPos::new(x, y, z);
                if self.world.get(q) == AIR && self.world.get(BlockPos::new(x, y - 1, z)) != AIR { self.world.set(q, WATER); self.weather.flood.push(q) }
            }
        }
        self.block_lanes(front, d, base);
        self.push_wave(front, d, base);
        if self.ticks % 10 == 0 {
            let near = |a: [f32; 3]| { let r = [a[0] - front[0], a[2] - front[1]]; (r[0] * d[0] + r[1] * d[1]).abs() < 3.0 && (r[1] * d[0] - r[0] * d[1]).abs() < LANES as f32 && a[1] < (base + 8) as f32 };
            self.knock(near, [front[0] - d[0] * 4.0, base as f32, front[1] - d[1] * 4.0], 4);
        }
        // borrifos ao longo de toda a crista
        for _ in 0..6 {
            let k = self.weather.rand() * 2.0 - 1.0;
            let s = (k * LANES as f32) as i32;
            if !self.open_lane(s) { continue }
            let p = [front[0] - d[1] * s as f32, base as f32 + 7.0 + self.weather.rand() * 2.0, front[1] + d[0] * s as f32];
            let up = 0.1 + self.weather.rand() * 0.3;
            self.particle(p, [d[0] * 0.7, up, d[1] * 0.7], 22, 0xE8F6FFFF, 0.3, 0.05);
        }
    }

    /// Superfície contínua: face íngreme, lábio que quebra, crista com espuma e dorso longo.
    fn wave_mesh(&self, e: [f32; 3], glass: &mut Batch, solid: &mut Batch) {
        let Some((o, d, run, base)) = self.weather.wave else { return };
        let run = run + self.alpha * 0.6;
        if run < -20.0 { return }
        // (distância à frente, altura 0..1, cor) do perfil da onda
        const P: [(f32, f32, u32); 9] = [(1.0, 0.0, 0xC8E4ECE0), (0.2, 0.35, 0x0A3448F0), (0.3, 0.7, 0x12586AE8), (1.8, 0.92, 0xF0FAFFF0), (0.2, 1.08, 0xD8F0F8F0),
            (-2.5, 0.95, 0x2A8090E0), (-7.0, 0.7, 0x17586EDC), (-14.0, 0.52, 0x104660D8), (-24.0, 0.4, 0x0C3850C0)];
        let t = self.ticks as f32 + self.alpha;
        let rise = ((run + 20.0) / 30.0).clamp(0.0, 1.0) * ((112.0 - run) / 20.0).clamp(0.0, 1.0);
        let dim = self.weather.dim().max(0.45);
        let vert = |s: i32, i: usize| -> Vertex {
            let (u, h, color) = P[i];
            let k = s as f32;
            let chop = (k * 0.31 + t * 0.21).sin() * 0.6 + (k * 0.87 - t * 0.33 + u).sin() * 0.3;
            let (at, y) = (run + u + (k * 0.17 + t * 0.05).sin() * 1.6, base as f32 + (h * (8.0 + chop) + if i > 0 { chop * 0.4 } else { 0.0 }) * rise);
            // manchas de espuma que correm pela água
            let foam = i > 4 && (s * 7 + i as i32 * 13 + (t / 5.0) as i32).rem_euclid(11) == 0;
            Vertex { pos: [o[0] + d[0] * at - d[1] * k, y, o[1] + d[1] * at + d[0] * k], uv: [0, 0], rgba: darken(if foam { 0xBCD8E0E0 } else { color }, dim), tile: 0 }
        };
        let mut quads: Vec<(f32, [Vertex; 4])> = vec![];
        for s in (-LANES..LANES).step_by(2) {
            let next = (s + 2).min(LANES);
            if !self.open_lane(s) || !self.open_lane(next) { continue }
            for i in 0..P.len() - 1 {
                let q = [vert(s, i), vert(next, i), vert(next, i + 1), vert(s, i + 1)];
                let far = (q[0].pos[0] - e[0]).powi(2) + (q[0].pos[2] - e[2]).powi(2);
                quads.push((far, q));
            }
        }
        quads.sort_by(|a, b| b.0.total_cmp(&a.0));   // de trás para frente
        for (_, q) in quads {
            let n = glass.vertices.len() as u32;
            glass.vertices.extend(q);
            glass.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        }
        // troncos e tábuas levados pela frente
        for i in 0..14 {
            let s = (i * 37 % (2 * LANES)) - LANES;
            if !self.open_lane(s) { continue }
            let at = run + 0.5 - (i * 11 % 9) as f32;
            let y = base as f32 + (3.0 + (i % 4) as f32 + (t * 0.2 + i as f32).sin()) * rise;
            cube(solid, [o[0] + d[0] * at - d[1] * s as f32, y, o[1] + d[1] * at + d[0] * s as f32], if i % 2 == 0 { [0.9, 0.25, 0.25] } else { [0.25, 0.25, 0.9] }, 0x6A4A28FF);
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
        if let Some(s) = &self.sounds { s.boom((1.4 - d / 90.0).clamp(0.4, 1.0)) }
    }

    fn holding_bazooka(&self) -> bool { self.player.hotbar.held() == BAZOOKA }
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
        let dist = |a: [f32; 3]| (0..3).map(|i| (a[i] - o[i]).powi(2)).sum::<f32>().sqrt();
        let d = dist(self.player.pos);
        if d < 4.0 { self.player.damage(((4.0 - d) * 2.0) as i32) }
        for a in &mut self.chickens { if dist(a.pos) < 5.0 { a.hit([a.pos[0] - o[0], a.pos[2] - o[2]], 20); } }
        self.knock(|a| dist(a) < 5.0, o, 10);
        for i in 0..40 {
            let (a, v, up) = (i as f32 * 2.4, 0.15 + self.weather.rand() * 0.4, self.weather.rand() * 0.6);
            self.particle(o, [a.cos() * v, up, a.sin() * v], 30, [0xFFD040FF, 0xFF5008FF, 0x302828FF][i % 3], 0.35, 0.04);
        }
        if let Some(s) = &self.sounds { s.boom((1.0 - d / 80.0).clamp(0.2, 0.8)) }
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
        let w = &self.weather;
        let t = self.ticks as f32 + self.alpha;
        let (mut glass, mut solid) = (batch(Pipeline::Translucent), batch(Pipeline::Cutout));
        if w.wet > 0.05 {
            let (cx, cz) = (e[0].floor() as i32, e[2].floor() as i32);
            let storm = w.sky == Sky::Storm;
            let n = if storm { 12 } else { 7 };
            let snow = self.snowing();
            let (speed, size, rgb) = if snow { (0.12, [0.045; 3], 0xF4F8FF00) } else { (if w.sky == Sky::Storm { 1.4 } else { 0.9 }, [0.014, if w.sky == Sky::Storm { 0.65 } else { 0.35 }, 0.014], 0x9AB8E800) };
            for x in cx - n..=cx + n { for z in cz - n..=cz + n {
                let h = (x.wrapping_mul(73_856_093) ^ z.wrapping_mul(19_349_663)) as u32;
                let y = e[1] + 12.0 - (t * speed + (h % 240) as f32 * 0.1) % 20.0;
                // debaixo de teto não chove
                if self.surface(x, z, e[1] as i32 + 16).is_some_and(|top| y < top as f32 + 1.4) { continue }
                let sway = if snow { (t * 0.08 + (h % 63) as f32 * 0.1).sin() * 0.3 } else { 0.0 };
                let slant = if storm { (y - e[1]) * -0.35 } else { 0.0 };
                let p = [x as f32 + (h >> 8 & 15) as f32 / 16.0 + sway + slant, y, z as f32 + (h >> 12 & 15) as f32 / 16.0];
                cube(&mut glass, p, size, rgb | (w.wet * if snow { 230.0 } else { 150.0 }) as u32);
            } }
        }
        if let Some((p, _)) = w.bolt {
            let mut off = [0.0f32; 2];
            for i in 0..24 {
                let q = [p[0] + off[0], p[1] + i as f32 * 3.0 + 1.5, p[2] + off[1]];
                cube(&mut glass, q, [0.35, 1.6, 0.35], 0xF4F8FFFF);
                cube(&mut glass, q, [0.9, 1.6, 0.9], 0x8090FF50);
                // galhos
                if i % 5 == 2 { for k in 1..6 { let k = k as f32; cube(&mut glass, [q[0] + k * if i % 2 == 0 { 1.1 } else { -1.1 }, q[1] - k * 1.2, q[2] + k * 0.5], [0.18, 0.7, 0.18], 0xD8E0FFE0) } }
                off[0] += ((i * 7 % 5) as f32 - 2.0) * 0.35; off[1] += ((i * 11 % 5) as f32 - 2.0) * 0.35;
            }
        }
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
        self.wave_mesh(e, &mut glass, &mut solid);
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
        for b in [solid, glass] { if !b.vertices.is_empty() { out.push(b) } }
        if w.flash > 0 {
            let mut f = batch(Pipeline::Ui);
            crate::hud::quad(&mut f, 0.0, 0.0, self.size.0 as f32, self.size.1 as f32, if w.hot { 0xFF801000 } else { 0xF0F4FF00 } | w.flash as u32 * 20);
            out.push(f);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn snow_where_cold() { assert!(cold(Biome::Snow, 70.0) && cold(Biome::Plains, 120.0) && !cold(Biome::Desert, 70.0)) }
    #[test] fn protected_blocks_survive() {
        for id in [AIR, BEDROCK, CHEST, FURNACE] { assert!(!breakable(id) && !loose(id)) }
        assert!(breakable(STONE) && loose(LOG) && !loose(STONE));
    }
}
