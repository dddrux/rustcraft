//! Galinha com textura 16x: perambula, cisca, senta, olha em volta, apanha (foge e morre), pula degraus de 1 bloco, dá voos curtos (sai de buracos de até 3) e boia. Só nasce pelo ovo (sem spawn natural).
use crate::{mesh::shade, model::{quad, V3}};
use rc_gfx::{Batch, Pipeline};

/// Caixa de quinas chanfradas: 3 caixas cruzadas, cada uma recuada `r` em dois eixos.
macro_rules! round {
    ($part:ident, $r:expr, $min:expr, $max:expr, $($rest:expr),+) => {{
        let (r, a, z): (f32, V3, V3) = ($r, $min, $max);
        for k in 0..3usize {
            $part(std::array::from_fn(|i| if i == k { a[i] } else { a[i] + r }), std::array::from_fn(|i| if i == k { z[i] } else { z[i] - r }), $($rest),+);
        }
    }};
}

pub struct Chicken { pub kind: u8, pub corpse: u8, pub pos: [f32; 3], prev: [f32; 3], vy: f32, yaw: f32, prev_yaw: f32, turn: f32, ground: bool, moving: bool, timer: u32, rng: u32, step: f32, prev_step: f32, age: u32,
    speed: f32, peck: u32, look: f32, head_yaw: f32, prev_head: f32, hp: i32, hurt: u32, panic: u32, pub dead: u32, push: [f32; 2], pub voice: Option<bool>,
    fly: u32, sit: u32, land: u32, air: f32, prev_air: f32, sat: f32, prev_sat: f32, gait: f32, prev_gait: f32,
    /// Inclinação ao subir (+, focinho para cima) e descer (-) de blocos.
    tilt: f32, prev_tilt: f32,
    /// Sorteio fixo do animal (pelagem e compasso); vai para o save.
    pub coat: u32,
    /// Cão e gato: apelido do dono (vazio = segue quem estiver perto) e onde ele está agora.
    pub owner: String, owner_at: Option<[f32; 3]>,
    /// Pato nadando (0..1), para a pose.
    afloat: f32, prev_afloat: f32,
    /// Montaria: quem está em cada lugar (id + 1; 0 vazio), comando do condutor e se é a deste jogador.
    pub rider: [u32; 2], pub input: Option<(f32, f32)>, pub leap: bool, pub squash: f32, pub mine: bool,
    /// Noite: deita e dorme (o jogo atualiza antes do `tick`).
    pub night: bool,
    /// Reprodução (não vai para o save): ticks até crescer, apaixonado e descanso.
    pub baby: u32, pub love: u32, pub rest: u32, /// convidado: posição, yaw e cabeça vindos do anfitrião
    remote: Option<([f32; 3], f32, f32)>,
    /// De onde veio o último golpe (x, z): a fuga é para o lado oposto.
    threat: [f32; 2], mind: brain::Mind }

pub const GROW: u32 = 24000;
/// Limites: no mundo todo e perto de um jogador (raio `NEAR`); acima disso nada nasce.
pub const MAX: usize = 40;
pub const MAX_NEAR: usize = 18;
pub const NEAR: f32 = 64.0;

/// Rumo (yaw) que leva de `from` a `to`; a frente do bicho é (-sen, cos).
fn heading(from: [f32; 3], to: [f32; 3]) -> f32 { (from[0] - to[0]).atan2(to[2] - from[2]) }

/// Comida de cada espécie: sementes servem para todos; boi e ovelha aceitam trigo, porco raízes, porquinho cenoura.
pub fn likes(kind: u8, item: u16) -> bool {
    use rc_world::block::*;
    SEEDS.contains(&item) && kind < 8 || match kind { 10 => item == WHEAT || item == CARROT, 8 => [RAW_CHICKEN, MUTTON, DUCK_MEAT].contains(&item) || (MEAT0..MEAT0 + CUTS_N).contains(&item), 9 => item == RAW_CHICKEN || item == DUCK_MEAT, 3 | 5 => item == WHEAT, 4 => [CARROT, POTATO, BEETROOT].contains(&item), 6 => item == CARROT, _ => false }
}

const LOVE: u32 = 600;
const REST: u32 = 6000;

/// Junta os pares apaixonados da mesma espécie (galinha e galo contam juntos) e devolve os filhotes.
pub fn breed(list: &mut Vec<Chicken>, seed: u32) {
    let species = |k: u8| if k < 2 { 0 } else { k };
    for i in 0..list.len() {
        if list.len() >= MAX { return }
        for j in i + 1..list.len() {
            let (a, b) = (&list[i], &list[j]);
            if a.love == 0 || b.love == 0 || a.dead > 0 || b.dead > 0 || species(a.kind) != species(b.kind) || a.kind >= 3 && a.female() == b.female() { continue }   // fora galinha/galo: só macho com fêmea
            let (dx, dz, dy) = (b.pos[0] - a.pos[0], b.pos[2] - a.pos[2], b.pos[1] - a.pos[1]);
            let d = dx.hypot(dz);
            if d > 8.0 || dy.abs() > 1.5 { continue }
            if d > 1.6 { continue }   // ainda se aproximando (ver `think`)
            let kind = if a.kind < 2 { 2 } else { a.kind };
            let mut c = Chicken::of(kind, a.pos, seed.wrapping_add(i as u32));
            c.baby = GROW;
            for k in [i, j] { (list[k].love, list[k].rest) = (0, REST) }
            list.push(c);
            break
        }
    }
}

#[path = "brain.rs"]
mod brain;
pub use brain::think;
#[path = "pet.rs"]
mod pet;
#[path = "mount.rs"]
mod mount;
pub use mount::SADDLE_BIT;
pub use pet::{aim, SIT_BIT, TAMED_BIT};

impl Chicken {
    pub fn face(&mut self, yaw: f32) { (self.yaw, self.prev_yaw, self.turn) = (yaw, yaw, yaw) }
    pub fn female(&self) -> bool { self.coat & 1 == 1 }
    /// 1 tick: entra e sai suavemente da pose de nado.
    pub fn float(&mut self, water: bool) { self.prev_afloat = self.afloat; self.afloat += (water as u8 as f32 - self.afloat) * 0.25 }
    pub fn new(pos: [f32; 3], seed: u32) -> Self {
        let yaw = (seed % 628) as f32 / 100.0;
        Self { owner: String::new(), owner_at: None, afloat: 0.0, prev_afloat: 0.0, rider: [0, 0], input: None, leap: false, squash: 0.0, mine: false, tilt: 0.0, prev_tilt: 0.0, coat: seed % 10000, gait: 0.0, prev_gait: 0.0, baby: 0, love: 0, rest: 0, kind: 0, corpse: 0, pos, prev: pos, vy: 0.0, yaw, prev_yaw: yaw, turn: yaw, ground: false, moving: false, timer: 20, rng: seed | 1, step: 0.0, prev_step: 0.0, age: 0, speed: 0.0, peck: 0, look: 0.0, head_yaw: 0.0, prev_head: 0.0, hp: 4, hurt: 0, panic: 0, dead: 0, push: [0.0; 2], voice: None, fly: 0, sit: 0, land: 0, air: 0.0, prev_air: 0.0, sat: 0.0, prev_sat: 0.0, night: false, remote: None, threat: [0.0; 2], mind: Default::default() }
    }
    /// 0 galinha, 1 galo, 2 pintinho.
    /// Para onde está virado (rad), para a sombra da luz de tocha.
    /// Deitado de noite e sem susto: olhos fechados.
    fn asleep(&self) -> bool { self.night && !self.moving && self.panic == 0 }
    pub fn yaw(&self) -> f32 { self.yaw }
    pub fn of(kind: u8, pos: [f32; 3], seed: u32) -> Self { let mut c = Self::new(pos, seed); c.kind = kind; c.hp = [4, 6, 2, 10, 8, 8, 3, 4, 8, 6, 14, 4][kind as usize % 12]; c }
    /// Meia largura para colisão entre corpos.
    pub fn girth(&self) -> f32 { self.radius().0.max(0.2) }
    pub fn size(&self) -> f32 { [1.0, 1.15, 0.5, 1.5, 1.1, 1.25, 0.55, 1.0, 1.05, 0.9, 1.15, 1.0][self.kind as usize % 12] * if (7..11).contains(&self.kind) && self.female() { 0.88 } else { self.dimorph() } * self.young() }
    /// Mamíferos de fazenda: a fêmea é um pouco menor (a malha deles não usa `size`).
    fn dimorph(&self) -> f32 { if (3..7).contains(&self.kind) && self.female() { 0.92 } else { 1.0 } }
    fn young(&self) -> f32 { if self.baby > 0 && self.kind >= 3 { 0.55 } else { 1.0 } }
    /// Alimenta um adulto; `false` se não pode reproduzir agora.
    pub fn feed(&mut self) -> bool {
        if self.kind == 2 || self.kind == 11 || self.baby > 0 || self.love > 0 || self.rest > 0 || self.dead > 0 { return false }
        self.love = LOVE;
        true
    }
    /// Boi (3) e porco (4) em px do modelo (16 por bloco), pintados texel a texel; `near` = false usa cor lisa.
    fn cattle(&self, b: &mut Batch, t: f32, light: f32, near: bool) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let (s, c) = (self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t).sin_cos();
        let cow = self.kind == 3;
        let (hide, spot, nose, hoof, inner) = if cow { (0x3E2A20FF, 0xE8E4DCFF, 0xD8A8A0FF, 0x2A201AFF, 0xC89890FF) } else { (0xEEA2A8FF, 0xE08C96FF, 0xD07080FF, 0x8A4A50FF, 0xC86878FF) };
        let (leg, wide, long, high, hw): (f32, f32, f32, f32, f32) = if cow { (10.0, 6.0, 10.0, 10.0, 4.0) } else { (5.0, 5.0, 7.0, 8.0, 4.0) };
        let top = leg + high;
        let age = self.age as f32 + t + (self.coat % 97) as f32;   // cada bicho no seu compasso
        let go = l(self.prev_gait, self.gait);
        let run = ((self.speed - 0.055) / 0.06).clamp(0.0, 1.0);
        let cycle = l(self.prev_step, self.step) / if cow { 12.0 } else { 6.0 };   // 1 ciclo = 1 bloco (boi), meio (porco): o casco não patina
        let phase = cycle * std::f32::consts::TAU;
        let ease = |v: f32| v * v * (3.0 - 2.0 * v);
        let rest = ease(l(self.prev_sat, self.sat).clamp(0.0, 1.0));   // deitado
        let fall = ((self.dead as f32 + t - 1.0) / 9.0).clamp(0.0, 1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.5708).sin_cos();
        // subir (u) e descer (d) de blocos; `sq` = pernas amortecendo a chegada
        let tilt = l(self.prev_tilt, self.tilt);
        let (u_, d_) = ((tilt / 0.4).clamp(0.0, 1.0), (-tilt / 0.4).clamp(0.0, 1.0));
        let (ps_, pc_) = tilt.sin_cos();
        let sq = (self.land as f32 - t).max(0.0) / 5.0 * if self.dead > 0 { 0.0 } else { if cow { 1.6 } else { 1.1 } };
        let bob = (phase * 2.0).cos() * (0.25 + 0.45 * run) * go - (leg - 2.0) * rest - sq;
        let flinch = if self.hurt > 0 { (self.hurt as f32 - t).max(0.0) / 10.0 } else { 0.0 };
        // frente = +z, igual ao andar: (-sen, cos)
        let tf = |p: V3| { let (py, pz) = (p[1] - leg, p[2]); let p = [p[0], leg + py * pc_ + pz * ps_, pz * pc_ - py * ps_]; let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + wide * fall); [feet[0] + (x * c - p[2] * s) / 16.0, feet[1] + y / 16.0, feet[2] + (x * s + p[2] * c) / 16.0] };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); light * if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let (red, state) = (self.corpse == 0 && (self.hurt > 0 || self.dead > 0), self.corpse);
        let tone = |col: u32| {
            let col = match state { 2 => 0xC9786AFF, 3 => (col >> 1 & 0x6F7F_5F00) + 0x0A1E_0800 | 0xFF, _ => col };
            if red { 0xE05050FF } else { col }
        };
        let hash = |x: i32, y: i32, z: i32| (x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663) ^ z.wrapping_mul(83492791) ^ 0x5bd1) as u32 >> 8;
        let grain = |col: u32, p: V3| if !near { col } else { let h = hash(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32) % 4; shade(col, 1.0 - h.min(2) as f32 * 0.035) };
        // malhado do boi: ruído suave em 3D (bordas orgânicas), fixo por animal
        let corner = |x: i32, y: i32, z: i32| (hash(x + (self.coat % 31) as i32, y + (self.coat % 17) as i32, z) % 1000) as f32 / 1000.0;
        let noise = |p: V3| {
            let q = [p[0] / 5.0, p[1] / 5.0, p[2] / 6.0];
            let (i, k) = (q.map(|v| v.floor() as i32), q.map(|v| { let f = v - v.floor(); f * f * (3.0 - 2.0 * f) }));
            let h = |d: i32| corner(i[0] + (d & 1), i[1] + (d >> 1 & 1), i[2] + (d >> 2 & 1));
            let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
            let face = |d: i32| mix(mix(h(d), h(d + 1), k[0]), mix(h(d + 2), h(d + 3), k[0]), k[1]);
            mix(face(0), face(4), k[2])
        };
        // pele: boi malhado; porco com lombo mais escuro, barriga clara e um pouco de lama embaixo
        let coat = |p: V3| if cow { if noise(p) > 0.56 { spot } else { hide } }
            else if p[1] > top - 1.0 { 0xE4919AFF } else if p[1] < leg + 1.5 { if near && noise(p) > 0.62 { 0xB98478FF } else { 0xF4B4B8FF } } else { hide };
        type Joint<'a> = &'a dyn Fn(V3) -> V3;
        // cada peça cresce um tiquinho mais que a anterior: nunca há duas faces no mesmo plano (z-fighting)
        let mut grow = 0.0f32;
        let mut part = |min: V3, max: V3, joint: Joint, col: &dyn Fn(V3) -> u32| { grow += 0.005; crate::model::paint(b, min.map(|v| v - grow), max.map(|v| v + grow), &|p| tf(joint(p)), &lit, &|_, p| tone(grain(col(p), p))) };
        let still = |p: V3| p;
        // gestos de quem está parado: sacudir o corpo, mugir/grunhir e raspar o chão
        let still_k = (1.0 - go * 2.0).clamp(0.0, 1.0) * (self.dead == 0) as u8 as f32;
        let window = |period: f32, len: f32| { let u = age % period; if u < len { (u / len * std::f32::consts::PI).sin() * still_k } else { 0.0 } };
        let shake = window(430.0, 28.0) * (age * 2.1).sin() * (1.0 - rest);
        let call = window(310.0, 24.0);
        let paw = window(530.0, 60.0) * (1.0 - rest);
        // a coluna dobra: ancas e paleta gingam em sentidos opostos e o galope arqueia o lombo
        let breath = |p: V3| { let k = (p[2] / long).clamp(-1.2, 1.2); [
            p[0] * (1.0 + if p[1] < top - 2.0 { (age * 0.12).sin() * 0.015 } else { 0.0 }) + phase.sin() * 0.6 * go * k + shake * (p[1] - leg) * 0.12,
            p[1] + bob + if p[1] > leg + 1.0 { (age * 0.12).sin() * 0.25 } else { 0.0 } + (phase * 2.0).sin() * run * go * 0.9 * k,
            p[2]] };
        if cow {
            round!(part, 1.5, [-6.0, leg + 1.0, -9.0], [6.0, top, 8.0], &breath, &coat);   // barril
            part([-6.5, leg + 2.0, -11.0], [6.5, top + 1.0, -5.0], &breath, &coat);   // ancas
            part([-5.5, leg + 1.5, 5.0], [5.5, top + 0.5, 10.0], &breath, &coat);   // paleta
            part([-2.0, top, -9.0], [2.0, top + 1.5, 7.0], &breath, &coat);   // espinha
            part([-5.0, leg, -6.0], [5.0, leg + 1.0, 6.0], &breath, &coat);   // barriga
            part([-3.0, leg - 1.0, 6.0], [3.0, leg + 2.0, 10.5], &breath, &coat);   // peito
            if self.female() {
                part([-3.0, leg - 2.0, -7.0], [3.0, leg, -2.0], &breath, &|_| inner);   // úbere
                for x in [-2.0f32, 1.0] { for z in [-6.0f32, -4.0] { part([x, leg - 3.0, z], [x + 1.0, leg - 2.0, z + 1.0], &breath, &|_| nose) } }
            }
        } else {
            round!(part, 2.0, [-5.0, leg + 0.5, -6.0], [5.0, top, 6.0], &breath, &coat);
            part([-5.5, leg + 1.0, -8.0], [5.5, top + 0.5, -2.0], &breath, &coat);   // pernil
            part([-4.5, leg + 1.0, 4.0], [4.5, top - 0.5, 8.0], &breath, &coat);
            part([-3.0, top, -6.0], [3.0, top + 1.0, 4.0], &breath, &coat);   // lombo
            part([-4.0, leg - 0.5, -5.0], [4.0, leg + 0.5, 4.0], &breath, &coat);   // barriga
        }
        // cabeça: olha em volta, pasta e balança de leve ao andar
        let graze = ease(if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 9.0).min((36.0 - u) / 9.0).clamp(0.0, 1.0) } else { 0.0 });
        let (ps, pc) = (graze * 0.75 + (phase * 2.0 + 1.0).sin() * 0.07 * go * (1.0 - run) - flinch * 0.35 + run * 0.12 - call * 0.45 + paw * 0.3).sin_cos();
        let (hs, hc) = (l(self.prev_head, self.head_yaw) * 0.6 + (age * 0.035).sin().powi(5) * 0.25 * (1.0 - go)).sin_cos();
        let neck = if cow { top - 2.0 } else { top - 3.0 };
        let drop = graze * (top - 11.0).max(0.0);
        let (hy, hz) = if cow { (2.0, 3.0) } else { (2.0, 2.0) };   // cabeça destacada do tronco
        let head = |p: V3| { let (y, z) = (p[1] - neck, p[2] - long); let (y, z) = (y * pc - z * ps, y * ps + z * pc); [p[0] * hc - z * hs + shake * 1.6 + if cow { 0.0 } else { (age * 0.9).sin() * 0.7 * graze }, neck + y + bob - drop + hy, long + p[0] * hs + z * hc + hz] };
        let stretch = |p: V3| [p[0], p[1] + bob + (hy - drop) * ((p[2] - long + 3.0) / 4.0).clamp(0.0, 1.0), p[2]];
        if cow { part([-3.5, top - 7.0, long - 3.0], [3.5, top - 0.5, long + 4.0], &stretch, &coat) }
        else { part([-4.0, top - 7.5, long - 2.0], [4.0, top - 1.5, long + 3.0], &stretch, &coat) }
        let chew = if rest > 0.5 || graze > 0.9 { (age * 0.55).sin().abs() } else { 0.0 };
        let (y0, y1, z1) = if cow { (top - 5.0, top + 2.0, long + 4.0) } else { (top - 7.0, top, long + 4.0) };
        let jaw = |p: V3| head([p[0] + (age * 0.27).sin() * chew * 0.5, p[1] - (chew + call).min(0.9), p[2]]);
        let blink = self.dead > 0 || self.asleep() || (age as u32) % 90 < 3;
        let flick = if (age as u32) % 140 < 8 { (age * 1.6).sin() * 1.0 } else { 0.0 };
        // testa com listra branca (boi)
        let face = |p: V3| if cow { if p[2] > z1 - 0.5 && p[0].abs() < 1.0 + (y1 - p[1]) * 0.12 { spot } else { hide } } else { coat(p) };
        if cow {
            part([-4.0, y0, long - 1.0], [4.0, y1, z1], &head, &face);   // crânio
            part([-2.0, y0 + 2.0, z1], [2.0, y1 - 1.0, z1 + 1.0], &head, &face);   // chanfro
            part([-3.0, y0 - 1.0, z1], [3.0, y0 + 3.0, z1 + 3.0], &head, &|p| if p[2] > z1 + 2.0 && p[0].abs() > 1.0 && p[0].abs() < 2.0 && p[1] > y0 + 1.0 { hoof } else { nose });   // focinho
            part([-2.0, y0 - 2.0, z1 - 2.0], [2.0, y0 - 1.0, z1 + 2.0], &jaw, &|_| inner);   // queixo
        } else {
            part([-4.0, y0, long - 1.0], [4.0, y1, z1], &head, &face);
            part([-4.5, y0 - 0.5, long - 0.5], [4.5, y0 + 2.5, z1 - 1.0], &head, &coat);   // papada
            part([-2.5, y0 + 1.0, z1], [2.5, y0 + 4.5, z1 + 2.0], &head, &|p| if p[2] > z1 + 1.5 { if p[0].abs() > 0.5 && p[0].abs() < 1.5 && p[1] > y0 + 2.0 && p[1] < y0 + 4.0 { hoof } else { 0xF4B4B8FF } } else { nose });   // tromba achatada
            part([-2.0, y0 - 0.8, z1 - 2.0], [2.0, y0 + 1.2, z1 + 0.4], &jaw, &|p| if p[1] > y0 + 0.2 { 0x8A4A50FF } else { 0xF4B4B8FF });   // boca: linha escura e lábio de baixo, encaixados na cabeça
        }
        for x in [-1.0f32, 1.0] {
            // caixa espelhada: de x*a até x*b
            let span = |a: f32, b: f32| (f32::min(x * a, x * b), f32::max(x * a, x * b));
            let (e0, e1) = if cow { span(2.0, 4.0) } else { span(2.0, 3.0) };
            let ey = if cow { y0 + 4.0 } else { y0 + 4.5 };
            part([e0, ey, z1], [e1, ey + if cow { 2.0 } else { 1.5 }, z1 + 0.2], &head, &|p| if blink { shade(hide, 0.7) } else if cow && (p[0].abs() < 3.0) && p[1] > ey + 1.0 { 0xF4F4F4FF } else { 0x14100EFF });
            let ear = |p: V3| head([p[0], p[1] + flick * x.max(0.0) * ((p[0].abs() - 3.0) / 3.0).clamp(0.0, 1.0), p[2]]);
            if cow {
                let (a, b) = span(4.0, 7.0);
                part([a, y1 - 3.0, long], [b, y1 - 1.0, long + 1.5], &ear, &|p| if p[2] > long + 1.0 && p[0].abs() < 6.0 { inner } else { hide });
                let (a, b) = span(2.5, 5.0); part([a, y1, long + 1.0], [b, y1 + 1.0, long + 2.0], &head, &|_| 0xD8CCB0FF);   // chifre: base
                let (a, b) = span(4.0, 5.0); part([a, y1 + 1.0, long + 1.0], [b, y1 + if self.female() { 2.0 } else { 4.0 }, long + 2.0], &head, &|p| if p[1] > y1 + if self.female() { 1.5 } else { 3.0 } { 0x6A5C48FF } else { 0xD8CCB0FF });
                if self.female() && !blink { part([e0, ey + 2.0, z1], [e1, ey + 2.4, z1 + 0.3], &head, &|_| 0x14100EFF) }   // cílios
            } else {
                let (a, b) = span(1.5, 4.5);
                part([a, y1, long], [b, y1 + 2.0, long + 1.5], &ear, &|_| hide);
                let (a, b) = span(2.5, 4.5);
                part([a, y1, long + 1.5], [b, y1 + 1.0, long + 3.5], &ear, &|_| inner);   // ponta caída
                if !self.female() { let (a, b) = span(2.6, 3.4); part([a, y0 + 0.5, z1], [b, y0 + 3.0, z1 + 1.6], &head, &|_| 0xF2EAD8FF) }   // presas
                else if !blink { part([e0, ey + 1.5, z1], [e1, ey + 1.9, z1 + 0.3], &head, &|_| 0x14100EFF) }
            }
        }
        // rabo: balança; o do porco é curto e enrolado
        let swat = if (age as u32) % 170 < 24 { (age * 0.8).sin() * 0.7 } else { 0.0 };
        let sway = (age * 0.09).sin() * 0.15 + phase.sin() * 0.2 * go + swat;
        // onda que desce pelo rabo: a ponta chega atrasada e ele faz curva
        let tail = |p: V3| { let d = (top - p[1]).max(0.0); [p[0] + d * (sway + (age * 0.09 - d * 0.3).sin() * 0.12) - phase.sin() * 0.6 * go, p[1] + bob, p[2] - d * d * 0.012 * (1.0 + run)] };
        if cow {
            for i in 0..4 { let y = top - 1.0 - 2.0 * i as f32; part([-0.5, y - 2.0, -long - 2.0], [0.5, y, -long - 1.0], &tail, &|_| hide) }
            part([-1.0, top - 12.0, -long - 2.5], [1.0, top - 9.0, -long - 0.5], &tail, &|_| 0x241A14FF);
        } else {
            for (x, y, z) in [(0.0, 3.0, 1.0), (0.0, 2.0, 2.0), (1.0, 2.0, 2.0), (1.0, 3.0, 2.0)] { part([x - 0.5, top - y, -long - z], [x + 0.5, top - y + 1.0, -long - z + 1.0], &tail, &|_| spot) }
        }
        // pernas: caminhada (um casco por vez) que vira trote (diagonais); apoio para trás, voo dobrando o joelho
        let duty = 0.65 - 0.2 * run;
        let amp = if cow { 0.5 } else { 0.55 };
        // (x, z, fase andando, fase trotando)
        for (x, z, walk, trot) in [(-1.0f32, -1.0f32, 0.0f32, 0.0f32), (-1.0, 1.0, 0.25, 0.5), (1.0, -1.0, 0.5, 0.5), (1.0, 1.0, 0.75, 1.0)] {
            let u = (cycle + walk + (trot - walk) * run).rem_euclid(1.0);
            let (reach, lift) = if u < duty { (1.0 - 2.0 * u / duty, 0.0) } else { let v = (u - duty) / (1.0 - duty); (2.0 * ease(v) - 1.0, (v * std::f32::consts::PI).sin()) };
            let (x, z) = (x * (wide - 2.0), z * (long - 2.0));
            let dig = if x > 0.0 && z > 0.0 { paw } else { 0.0 };   // raspa o chão com a pata da frente
            let front = z > 0.0;   // da frente: recolhem ao subir e esticam ao descer; de trás: empurram e dobram
            let a = -reach * amp * go * (1.0 - rest) * (1.0 - u_.max(d_)) + if front { -0.8 * u_ - 0.5 * d_ } else { 0.55 * u_ + 0.3 * d_ } - 1.45 * rest - 0.3 * fall * z.signum() - dig * (0.35 + 0.3 * (age * 0.45).sin());
            let knee = lift * go * if z > 0.0 { 1.3 } else { 0.8 } * (1.0 - rest) + 2.9 * rest + sq * 0.2 + if front { 1.3 * u_ + 0.1 * d_ } else { 0.2 * u_ + 0.8 * d_ } + dig * (0.7 + 0.6 * (age * 0.45).cos());
            let half = leg * 0.5;
            let sink = leg * (1.0 - a.cos()) * (1.0 - rest) * (1.0 - knee.min(1.0)) * (1.0 - u_ - d_).max(0.0);
            let turn = |p: V3, y0: f32, z0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, w) = (p[1] - y0, p[2] - z0); [p[0], y0 + y * c - w * s, z0 + y * s + w * c] };
            let hy = leg - sink - (leg - 2.0) * rest - sq;
            let upper = |p: V3| { let q = turn(p, leg, z, a); [q[0], (q[1] - leg + hy).max(0.0), q[2]] };
            let joint = turn([x, half, z], leg, z, a);
            let lower = |p: V3| { let q = turn(p, half, z, a + knee); [q[0], (q[1] - half + joint[1] - leg + hy).max(0.0), q[2] + joint[2] - z] };
            let (t, k) = if cow { (2.0, 1.5) } else { (1.5, 1.5) };
            part([x - t, half - 0.5, z - t], [x + t, leg + 2.0, z + if z < 0.0 { t + 0.5 } else { t }], &upper, &coat);
            let sock = |p: V3| if cow && p[1] < half - 1.0 { spot } else if cow { coat([p[0] + x, p[1], p[2]]) } else { hide };
            part([x - k, 2.0, z - k], [x + k, half + 0.5, z + k], &lower, &sock);
            // quartela: o casco dobra para trás quando sai do chão
            let pastern = |p: V3| lower(turn(p, 2.0, z, lift * go * 0.9 * (1.0 - rest)));
            part([x - 1.5, 0.0, z - 1.5], [x + 1.5, 2.0, z + 2.0], &pastern, &|p| if p[2] > z + 1.0 && (p[0] - x).abs() < 0.5 { 0x100C0AFF } else { hoof });   // casco fendido
        }
    }
    /// Ovelha (5) e porquinho-da-índia (6): caixas em px (16 = 1 bloco), frente +z, com pernas, pescoço, cabeça e orelhas articulados.
    fn small(&self, b: &mut Batch, t: f32, light: f32) {
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let (s, c) = (self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t).sin_cos();
        let sheep = self.kind == 5;
        let (leg, go): (f32, f32) = (if sheep { 6.0 } else { 1.8 }, l(self.prev_gait, self.gait));
        let run = ((self.speed - 0.055) / 0.06).clamp(0.0, 1.0);
        let ease = |v: f32| v * v * (3.0 - 2.0 * v);
        let rest = ease(l(self.prev_sat, self.sat).clamp(0.0, 1.0));
        let cycle = l(self.prev_step, self.step) / if sheep { 7.0 } else { 2.5 };
        let phase = cycle * std::f32::consts::TAU;
        let age = self.age as f32 + t + (self.coat % 97) as f32;
        let fall = ((self.dead as f32 + t - 1.0) / 9.0).clamp(0.0, 1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.5708).sin_cos();
        // subir (u) e descer (d) de blocos; `sq` = pernas amortecendo a chegada
        let tilt = l(self.prev_tilt, self.tilt);
        let (u_, d_) = ((tilt / 0.4).clamp(0.0, 1.0), (-tilt / 0.4).clamp(0.0, 1.0));
        let (ps_, pc_) = tilt.sin_cos();
        let sq = (self.land as f32 - t).max(0.0) / 5.0 * if self.dead > 0 { 0.0 } else { if sheep { 1.2 } else { 0.5 } };
        // pulinho de alegria: o porquinho "pipoca" parado; o filhote de ovelha cabriola
        let hops = if self.dead > 0 || self.sit > 0 || self.sat > 0.05 || self.peck > 0 { 0.0 } else {
            let (period, len) = if sheep { (170.0, 14.0) } else { (260.0, 12.0) };
            let u = age % period - (period - len);
            if u > 0.0 && (!sheep || self.baby > 0) { (u / len * std::f32::consts::PI).sin() } else { 0.0 }
        };
        let pop = hops * if sheep { 4.0 } else { 3.0 };
        let tf = |p: V3| { let (py, pz) = (p[1] - leg, p[2]); let p = [p[0], pop + leg + py * pc_ + pz * ps_, pz * pc_ - py * ps_]; let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + 4.0 * fall); [feet[0] + (x * c - p[2] * s) / 16.0, feet[1] + y / 16.0, feet[2] + (x * s + p[2] * c) / 16.0] };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); light * if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        // grão da lã / do pelo, fixo no corpo
        let fur = |col: u32, p: V3| { let h = ((p[0].floor() as i32).wrapping_mul(73856093) ^ (p[1].floor() as i32).wrapping_mul(19349663) ^ (p[2].floor() as i32).wrapping_mul(83492791)) as u32 >> 8; shade(col, 1.0 - (h % 3) as f32 * if sheep { 0.045 } else { 0.035 }) };
        type Joint<'a> = &'a dyn Fn(V3) -> V3;
        let mut grow = 0.0f32;
        let mut part = |min: V3, max: V3, joint: Joint, col: u32| {
            grow += 0.005;
            crate::model::paint(b, min.map(|v| v - grow), max.map(|v| v + grow), &|p| tf(joint(p)), &lit, &|_, p| if red { 0xE05050FF } else { fur(col, p) });
        };
        let graze = ease(if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 9.0).min((36.0 - u) / 9.0).clamp(0.0, 1.0) } else { 0.0 });
        let blink = self.dead > 0 || self.asleep() || (age as u32) % 90 < 3;
        let flick = if (age as u32) % 130 < 10 { (age * 1.7).sin() * 0.5 } else { 0.0 };
        let breath = (age * 0.12).sin();
        // rotação no plano y-z em volta de (y0, z0): ângulo positivo baixa o que está à frente
        let turn = |p: V3, y0: f32, z0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, w) = (p[1] - y0, p[2] - z0); [p[0], y0 + y * c - w * s, z0 + y * s + w * c] };
        let down = rest * (leg - 1.0);
        let still_k = (1.0 - go * 2.0).clamp(0.0, 1.0) * (self.dead == 0) as u8 as f32 * (1.0 - rest);
        let window = |period: f32, len: f32| { let u = age % period; if u < len { (u / len * std::f32::consts::PI).sin() * still_k } else { 0.0 } };
        let shake = window(390.0, 30.0) * (age * 2.4).sin();
        let call = if sheep { window(280.0, 22.0) } else { 0.0 };
        // o porquinho fica em pé nas patas de trás para espiar
        let peek = if sheep { 0.0 } else { window(240.0, 60.0).min(0.6) / 0.6 };
        // a ovelha balança; o porquinho saltita (estica e encolhe)
        let bob = if sheep { (phase * 2.0).cos() * (0.25 + 0.4 * run) * go } else { (phase * 2.0).sin().abs() * 0.7 * go } - sq;
        let hop = if sheep { 0.0 } else { (phase * 2.0).sin() * 0.09 * go };
        let rear = |p: V3| turn(p, leg + 1.0, -3.5, -peek * 0.7);
        let body = |p: V3| rear([
            p[0] * (1.0 + breath * 0.015) + phase.sin() * 0.4 * go * p[2] / 7.0 + shake * (p[1] - leg) * 0.14,
            p[1] + bob - down + if p[1] > leg + 1.0 { breath * 0.15 } else { 0.0 } + hop * p[2],
            p[2] * (1.0 + hop * 0.5)]);
        // pescoço + cabeça: pasta, olha em volta e acompanha o passo
        let (ny, nz) = if sheep { (leg + 5.0, 5.0) } else { (leg + 2.0, 1.5) };
        let pitch = graze * if sheep { 1.15 } else { 0.35 } + (phase * 2.0 + 1.0).sin() * 0.08 * go + run * 0.12 - rest * 0.1 - call * 0.45 - peek * 0.25;
        let (hs, hc) = (l(self.prev_head, self.head_yaw) * 0.6 + (age * 0.035).sin().powi(5) * 0.3 * (1.0 - go)).sin_cos();
        let head = |p: V3| {
            let q = turn(p, ny, nz, pitch);
            let w = q[2] - nz;
            rear([q[0] * hc - w * hs + shake * 1.2, q[1] + bob - down - graze * if sheep { 2.5 } else { 0.3 } + hop * nz, nz + q[0] * hs + w * hc])
        };
        let chew = if graze > 0.9 || (rest > 0.5 && (age as u32) % 200 < 120) { (age * 0.6).sin().abs() } else { 0.0 };
        if sheep {
            let (wool, shadow, skin, dark) = (0xECE8DEFF, 0xD6D0C4FF, 0xC9A48CFF, 0x5A3A30FF);
            round!(part, 1.5, [-5.0, leg, -7.0], [5.0, leg + 8.0, 6.0], &body, wool);
            // tufos de lã espalhados: a silhueta fica fofa
            for side in [-1.0f32, 1.0] { for i in 0..4 { for j in 0..2 {
                let (y, z) = (leg + 1.3 + 3.2 * j as f32 + (i % 2) as f32 * 0.8, -6.3 + 3.0 * i as f32);
                part([side * 5.0 - 0.8, y, z], [side * 5.0 + 0.8, y + 2.4, z + 2.4], &body, if (i + j) % 2 == 0 { wool } else { shadow });
            } } }
            for i in 0..4 { for x in [-2.8f32, 0.6] { let z = -6.0 + 3.0 * i as f32 + if x > 0.0 { 0.8 } else { 0.0 }; part([x, leg + 7.6, z], [x + 2.2, leg + 9.4 + (i % 2) as f32 * 0.4, z + 2.2], &body, wool) } }
            part([-5.5, leg + 1.0, -5.5], [5.5, leg + 7.0, 4.5], &body, shadow);   // tufos
            part([-4.0, leg + 1.5, -8.0], [4.0, leg + 7.5, -6.5], &body, wool);   // garupa
            part([-4.0, leg + 0.5, 5.0], [4.0, leg + 6.5, 7.0], &body, wool);   // peito
            part([-3.5, leg + 8.0, -5.5], [3.5, leg + 9.0, 4.5], &body, wool);
            let wag = if (age as u32) % 110 < 30 { (age * 0.9).sin() * 1.2 } else { phase.sin() * 0.5 * go };
            let tail = |p: V3| body([p[0] + wag * (leg + 7.0 - p[1]) * 0.4, p[1], p[2]]);
            part([-1.5, leg + 3.0, -9.2], [1.5, leg + 7.0, -8.0], &tail, wool);
            part([-2.5, leg + 3.5, 4.0], [2.5, leg + 8.5, 7.5], &head, wool);   // pescoço
            part([-3.0, leg + 5.0, 6.5], [3.0, leg + 10.5, 10.5], &head, skin);
            part([-3.5, leg + 9.0, 5.5], [3.5, leg + 11.8, 9.5], &head, wool);   // topete
            part([-2.0, leg + 5.0, 10.5], [2.0, leg + 7.5, 11.8], &head, 0xB88E78FF);
            let jaw = |p: V3| head([p[0] + (age * 0.3).sin() * chew * 0.5, p[1] - (chew * 0.8 + call).min(0.8), p[2]]);
            part([-1.5, leg + 4.2, 9.0], [1.5, leg + 5.2, 11.4], &jaw, skin);
            part([-1.0, leg + 5.3, 11.8], [1.0, leg + 5.8, 12.0], &head, dark);
            for x in [-1.0f32, 1.0] {
                // orelha: cai de lado e abana
                let ear = |p: V3| { let (es, ec) = (x * (-0.35 + flick + bob * 0.2)).sin_cos(); let (ex, ey) = (p[0] - x * 3.0, p[1] - (leg + 9.0)); head([x * 3.0 + ex * ec - ey * es, leg + 9.0 + ex * es + ey * ec, p[2]]) };
                part([x * 4.3 - 1.3, leg + 8.4, 7.0], [x * 4.3 + 1.3, leg + 9.6, 8.5], &ear, skin);
                part([x * 1.8 - 0.6, leg + 8.0, 10.5], [x * 1.8 + 0.6, leg + if blink { 8.3 } else { 9.2 }, 10.7], &head, 0x1A1410FF);
                if !blink { part([x * 1.8 - 0.4, leg + 8.7, 10.65], [x * 1.8, leg + 9.05, 10.8], &head, 0xFFFFFFFF) }
                part([x * 0.9 - 0.3, leg + 6.5, 11.7], [x * 0.9 + 0.3, leg + 7.0, 11.95], &head, dark);
                part([x * 1.9 - 1.3, leg + 10.0, 9.0], [x * 1.9 + 1.3, leg + 12.2, 10.0], &head, wool);   // franja
                if self.female() { if !blink { part([x * 1.8 - 0.8, leg + 9.2, 10.5], [x * 1.8 + 0.8, leg + 9.5, 10.85], &head, 0x1A1410FF) } }   // cílios
                else {   // carneiro: chifre enrolado
                    for (y0, y1, z0, z1) in [(10.0, 11.6, 6.0, 8.6), (7.4, 10.0, 5.2, 6.6), (6.6, 7.8, 6.0, 8.8), (7.6, 8.8, 8.2, 9.4)] { part([x * 4.4 - 0.8, leg + y0, z0], [x * 4.4 + 0.8, leg + y1, z1], &head, 0xC8B48CFF) }
                }
            }
        } else {
            // pelagem sorteada: caramelo, preto, cinza ou canela, sempre com faixa branca
            let coat = [0xB8743AFFu32, 0x342824FF, 0x8C8278FF, 0xD49A62FF][(self.coat >> 1) as usize % 4];
            let (white, pink) = (0xF2EDE4FF, 0xE8B4A8FF);
            round!(part, 1.0, [-3.0, leg, -5.0], [3.0, leg + 5.0, -1.0], &body, coat);
            part([-2.5, leg + 0.5, -6.0], [2.5, leg + 4.0, -5.0], &body, coat);   // traseiro redondo
            part([-3.2, leg, -1.0], [3.2, leg + 5.2, 1.5], &body, white);
            part([-2.0, leg + 5.0, -4.0], [2.0, leg + 5.8, 0.5], &body, coat);
            part([-2.8, leg + 0.3, 1.5], [2.8, leg + 5.0, 5.0], &head, coat);
            part([-0.7, leg + 1.0, 5.0], [0.7, leg + 5.1, 5.2], &head, white);
            let sniff = if (age as u32) % 60 < 28 { (age * 1.8).sin() * 0.25 } else { 0.0 };
            let nose = |p: V3| head([p[0], p[1] + sniff, p[2]]);
            part([-1.5, leg + 1.4, 5.0], [1.5, leg + 2.8, 6.0], &nose, pink);
            part([-0.7, leg + 1.8, 6.0], [0.7, leg + 2.2, 6.2], &nose, 0x6A3A38FF);
            let jaw = |p: V3| head([p[0], p[1] - chew * 0.4, p[2]]);
            part([-1.0, leg + 0.5, 5.0], [1.0, leg + 1.3, 5.7], &jaw, white);
            for x in [-1.0f32, 1.0] {
                let ear = |p: V3| head(turn(p, leg + 4.6, 2.3, x.max(0.0) * flick - 0.3 * run * go));
                part([x * 3.0 - 0.9, leg + 4.2, 1.8], [x * 3.0 + 0.9, leg + 6.0, 2.8], &ear, 0xD89890FF);
                part([x * 1.9 - 0.5, leg + 3.2, 5.0], [x * 1.9 + 0.5, leg + if blink { 3.5 } else { 4.2 }, 5.2], &head, 0x14100EFF);
                if self.female() && !blink { part([x * 1.9 - 0.7, leg + 4.2, 5.0], [x * 1.9 + 0.7, leg + 4.45, 5.35], &head, 0x14100EFF) }
                if !blink { part([x * 1.9 - 0.3, leg + 3.8, 5.15], [x * 1.9 + 0.05, leg + 4.1, 5.3], &head, 0xFFFFFFFF) }
                for y in [1.7f32, 2.5] { part([x * 2.5 - 1.1, leg + y, 5.5], [x * 2.5 + 1.1, leg + y + 0.12, 5.65], &nose, 0xF8F8F8FF) }   // bigodes
                part([x * 2.9 - 0.3, leg + 1.0, 2.4], [x * 2.9 + 0.3, leg + 2.6, 4.2], &head, white);   // bochechas
            }
            if (self.coat >> 1) % 8 >= 4 {   // tricolor
                part([-3.15, leg + 2.0, -4.2], [-2.0, leg + 5.15, -2.0], &body, 0xD8823AFF);
                part([0.5, leg + 3.6, -5.15], [3.15, leg + 5.3, -3.2], &body, 0x2C2220FF);
            }
        }
        // pernas em 2 partes + pé: um por vez andando, em diagonal correndo; dobram para deitar
        let duty = 0.65 - 0.2 * run;
        let (amp, lx, lz, th, half) = if sheep { (0.55, 3.0, 4.5, 1.3, leg * 0.5) } else { (0.7, 2.1, 3.2, 0.8, leg * 0.55) };
        for (sx, sz, walk, trot) in [(-1.0f32, -1.0f32, 0.0f32, 0.0f32), (-1.0, 1.0, 0.25, 0.5), (1.0, -1.0, 0.5, 0.5), (1.0, 1.0, 0.75, 1.0)] {
            let u = (cycle + walk + (trot - walk) * run).rem_euclid(1.0);
            let (reach, lift) = if u < duty { (1.0 - 2.0 * u / duty, 0.0) } else { let v = (u - duty) / (1.0 - duty); (2.0 * ease(v) - 1.0, (v * std::f32::consts::PI).sin()) };
            let (x, z) = (sx * lx, sz * lz - 0.5);
            let up = if sz > 0.0 { peek } else { 0.0 };   // patas da frente saem do chão
            let a = -reach * amp * go * (1.0 - rest) * (1.0 - u_.max(d_)) + if sz > 0.0 { -0.8 * u_ - 0.5 * d_ } else { 0.55 * u_ + 0.3 * d_ } - 1.45 * rest - 0.3 * fall * sz;
            let knee = lift * go * if sz > 0.0 { 1.3 } else { 0.9 } * (1.0 - rest) + 2.9 * rest + sq * 0.2 + if sz > 0.0 { 1.3 * u_ + 0.1 * d_ } else { 0.2 * u_ + 0.8 * d_ };
            let sink = leg * (1.0 - a.cos()) * (1.0 - rest) * (1.0 - knee.min(1.0)) * (1.0 - u_ - d_).max(0.0);
            let hy = leg - sink - down - sq;
            let upper = |p: V3| { let q = turn(p, leg, z, a); [q[0], (q[1] - leg + hy).max(0.0), q[2]] };
            let joint = turn([x, half, z], leg, z, a);
            let lower = |p: V3| { let q = turn(p, half, z, a + knee); [q[0], (q[1] - half + joint[1] - leg + hy).max(0.0), q[2] + joint[2] - z] };
            let (hide, hoof) = if sheep { (0x8A7060FF, 0x3A2C24FF) } else { (0xE8B4A8FF, 0xC89088FF) };
            let upper = |p: V3| if up > 0.0 { rear(upper(p)) } else { upper(p) };
            let lower = |p: V3| if up > 0.0 { rear(lower(p)) } else { lower(p) };
            part([x - th, half - 0.3, z - th], [x + th, leg + 1.2, z + th], &upper, if sheep { 0xD6D0C4FF } else { hide });
            part([x - th * 0.7, 0.8, z - th * 0.7], [x + th * 0.7, half + 0.3, z + th * 0.7], &lower, hide);
            let paw = |p: V3| lower(turn(p, 0.8, z, lift * go * 0.8 * (1.0 - rest)));
            part([x - th * 0.85, 0.0, z - th * 0.8], [x + th * 0.85, 0.9, z + th * 1.2], &paw, hoof);
        }
    }
    /// Meia largura e alcance à frente (focinho), para não atravessar parede.
    pub fn radius(&self) -> (f32, f32) { let (r, h) = match self.kind { 3 => (0.36, 1.2), 4 => (0.32, 0.95), 5 => (0.32, 0.85), 8 => (0.28, 0.85), 9 => (0.22, 0.65), 10 => (0.42, 1.5), 11 => (0.55, 0.6), _ => (0.0, 0.25) }; (r * self.young(), h * self.young()) }
    /// Corpo deitado no chão. `state`: 1 fresco, 2 depenado, 3 podre.
    pub fn body(kind: u8, state: u8, pos: [f32; 3], yaw: f32) -> Self {
        let mut c = Self::new(pos, 1); (c.kind, c.corpse, c.dead, c.age) = (kind, state, 100, 100); (c.yaw, c.prev_yaw) = (yaw, yaw); c
    }
    fn rand(&mut self) -> u32 { self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng }
    /// Distância ao longo do raio (`dir` unitário) até a galinha viva, se ele a atravessa.
    pub fn ray(&self, eye: [f32; 3], dir: [f32; 3]) -> Option<f32> {
        if self.mine { return None }   // a própria montaria não fica na frente da mira
        if self.dead > 0 { return None }
        let (r, h) = match self.kind { 10 => (0.65, 1.9), 11 => (0.8, 0.7), _ => (0.3 * self.size(), 0.95 * self.size()) };
        ray_box(eye, dir, [self.pos[0] - r, self.pos[1], self.pos[2] - r], [self.pos[0] + r, self.pos[1] + h, self.pos[2] + r])
    }
    /// Golpe vindo na direção horizontal `dir`: empurra, assusta e tira vida. false = ainda invulnerável.
    pub fn hit(&mut self, dir: [f32; 2], damage: i32) -> bool {
        if self.hurt > 0 || self.dead > 0 { return false }
        let n = dir[0].hypot(dir[1]).max(0.001);
        (self.hp, self.hurt, self.panic, self.peck, self.timer) = (self.hp - damage, 10, 80, 0, 0);
        self.sit = 0;
        self.threat = [self.pos[0] - dir[0] / n * 3.0, self.pos[2] - dir[1] / n * 3.0];
        // foge para longe de quem bateu
        if n > 0.01 && (dir[0] != 0.0 || dir[1] != 0.0) { self.turn = (-dir[0]).atan2(dir[1]); self.timer = 30 }
        (self.push, self.vy, self.ground, self.voice) = ([dir[0] / n * 0.22, dir[1] / n * 0.22], 0.3, false, Some(true));
        if self.hp <= 0 { self.dead = 1 }
        true
    }
    pub fn shove(&mut self, v: [f32; 2]) { self.push = [self.push[0] + v[0], self.push[1] + v[1]] }
    /// 1 tick. `at(ponto)` = (sólido, água).
    pub fn tick(&mut self, at: &dyn Fn([f32; 3]) -> (bool, bool)) {
        if self.kind == 11 || self.ridden() { return self.drive(at) }
        (self.prev, self.prev_yaw, self.prev_step) = (self.pos, self.yaw, self.step);
        self.age += 1;
        (self.love, self.rest) = (self.love.saturating_sub(1), self.rest.saturating_sub(1));
        if self.baby > 0 {
            self.baby -= 1;
            if self.baby == 0 && self.kind == 2 { (self.kind, self.hp) = if self.coat & 1 == 0 { (0, 4) } else { (1, 6) } }
        }
        self.prev_head = self.head_yaw;
        (self.prev_air, self.prev_sat) = (self.air, self.sat);
        (self.fly, self.sit, self.land) = (self.fly.saturating_sub(1), self.sit.saturating_sub(1), self.land.saturating_sub(1));
        let cattle = self.kind >= 3 && self.kind != 7;   // pato anda como galinha
        let line = match self.kind { 3 => 0.8, 4 | 5 => 0.5, 6 => 0.15, 8 | 9 => 0.4, _ => 0.35 };   // linha de boiar pelo tamanho
        let water = at([self.pos[0], self.pos[1] + 0.2, self.pos[2]]).1;   // nadando
        let deep = at([self.pos[0], self.pos[1] + line, self.pos[2]]).1;   // abaixo da linha de boiar
        let firm = self.ground || water;   // no ar não muda de ideia
        (self.hurt, self.peck, self.panic) = (self.hurt.saturating_sub(1), self.peck.saturating_sub(1), self.panic.saturating_sub(1));
        if self.dead > 0 { self.dead += 1; self.moving = false; self.peck = 0 }
        else if self.panic > 0 {   // fuga: corre e muda de rumo toda hora
            if self.timer == 0 {   // para longe da ameaça, em zigue-zague
                self.timer = 8 + self.rand() % 10;
                let away = heading([self.threat[0], 0.0, self.threat[1]], self.pos);
                self.turn = away + (self.rand() % 140) as f32 / 100.0 - 0.7;
            }
            (self.moving, self.look) = (true, 0.0);
        } else if self.night && !self.mind.awake && firm && !water {   // dorme deitado, sem sons
            (self.moving, self.sit, self.peck, self.look) = (false, 40, 0, 0.0);
            self.timer = 20 + self.coat % 40;
        } else if self.timer == 0 && firm {
            let r = self.rand() % 10;
            (self.moving, self.sit) = (r < 5, 0);
            self.timer = 20 + self.rand() % 70;
            self.look = 0.0;
            if self.moving { self.turn = (self.rand() % 628) as f32 / 100.0 }
            else if r < 7 { self.peck = 36; self.timer = self.timer.max(40) }
            else if r == 9 { self.sit = 100 + self.rand() % 120; self.timer = self.sit }
            else { self.look = (self.rand() % 200) as f32 / 100.0 - 1.0 }
            if self.rand() % if cattle { 14 } else { 6 } == 0 { self.voice = Some(false) }
        }
        if water && self.dead == 0 { (self.moving, self.sit, self.peck) = (true, 0, 0) }   // na água não para: rema até a margem
        self.timer = self.timer.saturating_sub(1);
        self.head_yaw += (self.look - self.head_yaw).clamp(-0.3, 0.3);   // vira a cabeça em estalos curtos
        let d = (self.turn - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let spin = if cattle && self.panic == 0 { 0.1 } else { 0.25 };
        if self.dead == 0 { self.yaw += d.clamp(-spin, spin) }
        // cercada (buraco): vira para o lado de saída mais baixo
        if self.ground && self.dead == 0 && self.sit == 0 && self.fly == 0 {
            let [x, y, z] = self.pos;
            let side = |k: usize, h: f32| { let (dx, dz) = [(0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)][k % 4]; at([x + dx * 0.6, y + h, z + dz * 0.6]).0 };
            let walled = (0..4).all(|k| side(k, 0.1));
            let k0 = (self.rng % 4) as usize;
            let way = |k: usize| (k as f32) * std::f32::consts::FRAC_PI_2;
            if walled && !(self.moving && (0..4).any(|k| (self.turn - way(k)).abs() < 0.01)) {
                if let Some(k) = [1.1, 2.1, 3.1].iter().find_map(|&h| (k0..k0 + 4).find(|&k| !side(k, h))) {
                    (self.turn, self.moving, self.timer, self.mind.stuck) = (way(k % 4), true, 40, 40);
                }
            }
        }
        let goal = if !self.moving { 0.0 } else if !self.ground && !water { 0.11 } else if self.panic > 0 { 0.13 } else if water { 0.06 } else if self.mind.pace > 0.0 { 0.045 * self.mind.pace } else { 0.045 };
        self.speed += (goal - self.speed) * 0.3;
        // cai devagar (asas); na água sobe e boia meio submersa (salto para a margem não é freado)
        // nadando: boia firme na linha d'água, sem afundar nem quicar
        self.vy = if water {
            let mut top = 0.2;
            while top < line + 0.6 && at([self.pos[0], self.pos[1] + top + 0.05, self.pos[2]]).1 { top += 0.05 }
            ((top - line) * 0.3).clamp(-0.05, 0.08)
        } else if self.fly > 0 { (self.vy + 0.08).min(0.17) } else { (self.vy - 0.08) * if self.vy < 0.0 && !cattle { 0.6 } else { 0.98 } };
        let y = self.pos[1] + self.vy;
        let was = self.ground;
        self.ground = false;
        if self.vy <= 0.0 && at([self.pos[0], y, self.pos[2]]).0 { self.pos[1] = y.floor() + 1.0; self.vy = 0.0; self.ground = true; if !was { self.land = 5 } }
        else if self.vy > 0.0 && at([self.pos[0], y + 0.8, self.pos[2]]).0 { self.vy = 0.0 }
        else { self.pos[1] = y }
        // empurrão do golpe, parando na parede
        let p = [self.pos[0] + self.push[0], self.pos[1] + 0.1, self.pos[2] + self.push[1]];
        if !at(p).0 { (self.pos[0], self.pos[2]) = (p[0], p[2]) }
        self.push = self.push.map(|v| v * 0.6);
        let mut walked = 0.0;
        if self.speed > 0.005 && self.dead == 0 {
            let v = self.speed;
            let (dx, dz) = (-self.yaw.sin(), self.yaw.cos());
            let (half, reach) = self.radius();
            let ahead = [self.pos[0] + dx * (v + reach), self.pos[1] + 0.1, self.pos[2] + dz * (v + reach)];   // inclui o bico/focinho
            let blocked = [-half, 0.0, half].iter().any(|&o| at([ahead[0] + dz * o, ahead[1], ahead[2] - dx * o]).0);   // e os dois cantos
            // passeando: não se joga de barranco nem entra na água
            let drop = !blocked && self.ground && !water && self.panic == 0 && {
                let p = [ahead[0], self.pos[1], ahead[2]];
                at([p[0], p[1] - 0.5, p[2]]).1 || !(0..3).any(|k| { let q = at([p[0], p[1] - 0.5 - k as f32, p[2]]); q.0 || q.1 })
            };
            if drop {
                (self.speed, self.mind.stuck) = (0.0, 30);
                if d.abs() < 0.3 { (self.turn, self.timer) = ((self.yaw + 2.2 + (self.rand() % 190) as f32 / 100.0).rem_euclid(std::f32::consts::TAU), self.timer.max(20)) }
            }
            else if !blocked { self.pos[0] += dx * v; self.pos[2] += dz * v; walked = v }
            // na beira: escala o barranco nadando, sem pular
            else if (water || !self.ground && at([self.pos[0], self.pos[1] - 0.6, self.pos[2]]).1) && self.dead == 0 && d.abs() < 0.3 && !at([ahead[0], ahead[1] + 1.0, ahead[2]]).0 {
                self.pos[1] += 0.14;
                self.vy = 0.0;
            }
            else if (self.ground || water) && self.fly == 0 && d.abs() < 0.3 {
                // centro e quinas livres, e sem teto: senão pularia de cara na parede
                let free = |h: f32| !at([self.pos[0], self.pos[1] + h + 0.2, self.pos[2]]).0 && [-half, 0.0, half].iter().all(|&o| !at([ahead[0] + dz * o, ahead[1] + h, ahead[2] - dx * o]).0);
                if free(1.0) { self.vy = 0.5; self.ground = false; self.timer = self.timer.max(20) }   // pulo de 1 bloco
                else if !cattle && (free(2.0) || free(3.0)) { self.fly = if free(2.0) { 15 } else { 22 }; self.vy = 0.17; self.ground = false; self.timer = self.timer.max(40) }
                else {   // não dá para subir: vira para um lado livre
                    self.mind.stuck = 30;
                    let side = if self.rand() & 1 == 0 { 1.0 } else { -1.0 };
                    let open = [1.57 * side, -1.57 * side, 3.14].map(|a| self.yaw + a).into_iter().find(|a| !at([self.pos[0] - a.sin() * (reach + 0.6), self.pos[1] + 0.1, self.pos[2] + a.cos() * (reach + 0.6)]).0);
                    (self.turn, self.timer) = (open.unwrap_or(self.yaw + 3.14).rem_euclid(std::f32::consts::TAU), self.timer.max(30));
                }
            }
        }
        if self.ground || water { self.step += walked * 12.0 }
        self.prev_gait = self.gait;
        self.gait += ((walked / 0.04).min(1.0) - self.gait) * 0.3;   // começa e para de andar sem tranco
        let air = if self.ground || water || self.dead > 0 { 0.0 } else { 1.0 };
        self.air += (air - self.air) * 0.4;
        self.prev_tilt = self.tilt;
        let climbing = water && self.pos[1] - self.prev[1] > 0.1;   // saindo da água pelo barranco
        let tilt = if self.dead > 0 { 0.0 } else if climbing { 0.35 } else if air > 0.0 { (self.vy * 1.1).clamp(-0.4, 0.4) } else { 0.0 };
        self.tilt += (tilt - self.tilt) * 0.45;
        self.sat += (if self.sit > 0 { 1.0 } else { 0.0 } - self.sat) * 0.2;
    }
    /// Longe demais para simular: zera a interpolação (senão o bicho treme no lugar) e o empurrão acumulado.
    pub fn freeze(&mut self) {
        (self.prev, self.prev_yaw, self.prev_step, self.prev_head) = (self.pos, self.yaw, self.step, self.head_yaw);
        (self.prev_air, self.prev_sat, self.prev_gait, self.prev_tilt) = (self.air, self.sat, self.gait, self.tilt);
        self.push = [0.0; 2];
    }
    /// Convidado: vai suavemente até onde o anfitrião disse e anima (sem IA nem física).
    pub fn follow(&mut self) {
        (self.prev, self.prev_yaw, self.prev_step, self.prev_head) = (self.pos, self.yaw, self.step, self.head_yaw);
        (self.prev_air, self.prev_sat, self.prev_gait, self.prev_tilt) = (self.air, self.sat, self.gait, self.tilt);
        self.age += 1;
        if let Some((at, yaw, head)) = self.remote {
            let far = (0..3).any(|a| (at[a] - self.pos[a]).abs() > 8.0);
            self.pos = std::array::from_fn(|a| if far { at[a] } else { self.pos[a] + (at[a] - self.pos[a]) * 0.5 });
            self.yaw += ((yaw - self.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) * 0.5;
            self.head_yaw += (head - self.head_yaw) * 0.5;
        }
        let walked = if self.dead > 0 { 0.0 } else { (self.pos[0] - self.prev[0]).hypot(self.pos[2] - self.prev[2]) };
        self.moving = walked > 0.005;
        self.step += walked * 12.0;
        self.gait += ((walked / 0.04).min(1.0) - self.gait) * 0.3;
        self.air += (if (self.pos[1] - self.prev[1]).abs() > 0.05 { 1.0 } else { 0.0 } - self.air) * 0.4;
        self.sat += (if self.sit > 0 { 1.0 } else { 0.0 } - self.sat) * 0.2;
    }
    /// Malha interpolada (px do modelo: x lado, y cima, z frente).
    pub fn mesh(&self, b: &mut Batch, t: f32, light: f32, near: bool) {
        self.mesh_from(b, t, light, near, None)
    }
    /// `eye`: se dado, as faces da galinha viradas de costas para a câmera nem são geradas.
    fn mesh_from(&self, b: &mut Batch, t: f32, light: f32, near: bool, eye: Option<[f32; 3]>) {
        let from = b.vertices.len();
        // `paint` pula as faces de costas; com a câmera colada ou dentro do bicho, desenha tudo
        crate::model::set_cull(eye.filter(|e| (e[0] - self.pos[0]).hypot(e[2] - self.pos[2]) > 2.0));
        self.mesh_adult(b, t, light, near, eye);
        crate::model::set_cull(None);
        let k = self.young() * self.dimorph();
        if k < 1.0 {   // fêmea ou filhote de mamífero: encolhe em torno dos pés
            let feet: [f32; 3] = std::array::from_fn(|i| self.prev[i] + (self.pos[i] - self.prev[i]) * t);
            for v in &mut b.vertices[from..] { v.pos = std::array::from_fn(|i| feet[i] + (v.pos[i] - feet[i]) * k) }
        }
    }
    fn mesh_adult(&self, b: &mut Batch, t: f32, light: f32, near: bool, eye: Option<[f32; 3]>) {
        if self.kind >= 10 { return self.horse_or_boat(b, t, light) }
        if self.kind >= 8 { return self.pet(b, t, light) }
        if self.kind == 5 || self.kind == 6 { return self.small(b, t, light) }
        if self.kind == 3 || self.kind == 4 { return self.cattle(b, t, light, near) }
        let l = |a: f32, c: f32| a + (c - a) * t;
        let feet: V3 = std::array::from_fn(|i| l(self.prev[i], self.pos[i]));
        let yaw = self.prev_yaw + ((self.yaw - self.prev_yaw + 3.1416).rem_euclid(6.2832) - 3.1416) * t;
        let (s, c) = yaw.sin_cos();
        let age = self.age as f32 + t;
        let swim = if self.kind == 7 && self.dead == 0 { l(self.prev_afloat, self.afloat) } else { 0.0 };
        let go = ((self.step - self.prev_step) * 2.0).min(1.0) * (1.0 - swim);   // 0 parada .. 1 andando
        // mergulho de cabeça de vez em quando: rabo para cima e bico na água
        let u = (age + (self.coat % 211) as f32) % 260.0;
        let dive = if u < 44.0 { (u / 44.0 * std::f32::consts::PI).sin() * swim } else { 0.0 };
        let step = l(self.prev_step, self.step);
        let (air, sat) = (l(self.prev_air, self.air), l(self.prev_sat, self.sat));
        let squash = (self.land as f32 - t).max(0.0) * 0.3;
        // batida: fase lenta (~3 por segundo); a ponta da asa vem atrasada em relação ao ombro
        let (amp, base, w) = if self.dead > 0 { (0.0, if self.corpse > 0 { 0.1 } else { 0.3 }, 0.0) } else if air > 0.1 { (0.75 * air, 1.15 * air, 0.95) }
            else if self.panic > 0 { (0.35, 0.45, 0.85) } else if self.age % 230 < 24 { let e = (age % 230.0 / 24.0 * std::f32::consts::PI).sin().max(0.0); (0.3 * e, 0.4 * e, 0.7) } else { (0.0, 0.0, 0.0) };
        let ph_w = age * w;
        let (flap, bend) = (base + amp * ph_w.sin(), amp * 0.6 * (ph_w - 1.2).sin());
        // ciscada: desce rápido e dá 3 bicadas no chão
        let pk = if self.peck > 0 { let u = 36.0 - self.peck as f32 + t; (u / 6.0).min(1.0).min((36.0 - u).max(0.0) / 6.0) } else { 0.0 };
        let neck = pk * (1.75 + 0.3 * (age * 1.4).sin()) + air * 0.35 - sat * 0.15 - swim * 0.2 + dive * 1.6;
        // vai e vem do pescoço: senoide contínua, uma vez por passada
        let thrust = step.sin() * 0.55 * (1.0 - swim);
        let fall = ((self.dead as f32 + t - 1.0).max(0.0) / 9.0).min(1.0) * (self.dead > 0) as u8 as f32;
        let (rs, rc) = (fall * fall * 1.57 + step.sin() * 0.07 * go + (age * 0.17).sin() * 0.05 * swim).sin_cos();   // ginga e tombo ao morrer
        let tip = pk * 0.45 + air * 0.22 - swim * 0.08 + dive * 1.1;
        let (ts, tc) = tip.sin_cos();
        let breath = (age * 0.2).sin() * 0.12;
        let up = step.sin().abs() * 0.5 * go - sat * 4.5 - squash + (age * 0.13).sin() * 0.3 * swim;
        let wag = (age * 0.45).sin() * 0.09 + step.sin() * 0.2 * go;
        let tilt = l(self.prev_tilt, self.tilt);
        let (u_, d_) = ((tilt / 0.4).clamp(0.0, 1.0), (-tilt / 0.4).clamp(0.0, 1.0));
        let (ps_, pc_) = tilt.sin_cos();
        let size = self.size();
        let world = |p: V3| -> V3 {
            let (py, pz) = (p[1] - 6.0, p[2]);
            let p = [p[0], 6.0 + py * pc_ + pz * ps_, pz * pc_ - py * ps_];
            let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc + 3.0 * fall);
            let p = [(x + 8.0 * (self.corpse > 0) as u8 as f32) * size / 16.0, y * size / 16.0, p[2] * size / 16.0];
            [feet[0] + p[0] * c - p[2] * s, feet[1] + p[1], feet[2] + p[0] * s + p[2] * c]
        };
        let lit = |n: V3| { let y = n[1] / n[0].hypot(n[1]).hypot(n[2]).max(1e-6); if y > 0.5 { 1.0 } else if y < -0.5 { 0.6 } else { 0.82 } };
        let red = self.corpse == 0 && (self.hurt > 0 || self.dead > 0);
        let (chick, cock, bare, rot) = (self.kind == 2, self.kind == 1, self.corpse == 2, self.corpse == 3);
        // (corpo, peito, pescoço, asa, ponta, rabo)
        let [cb, cp, cn, cw, ct, cr]: [u32; 6] = if bare { [0xE9B59AFF, 0xF0C2A8FF, 0xE3AB90FF, 0xDDA387FF, 0xD29579FF, 0xC98C72FF] }
            else if self.kind == 7 && self.baby > 0 { [0xE8C83CFF, 0xF2DA66FF, 0xE8C83CFF, 0x7A6030FF, 0x6A5228FF, 0x7A6030FF] }
            else if self.kind == 7 && !self.female() { [0x9A9CA4FF, 0x6A3426FF, 0x1E6A48FF, 0x747680FF, 0x3050A0FF, 0x202024FF] }
            else if self.kind == 7 { [0x8A6A44FF, 0xA88A60FF, 0x9A7A52FF, 0x6E5434FF, 0x3050A0FF, 0x5A4228FF] }
            else if chick { [0xF7D84AFF, 0xFCE570FF, 0xF7D84AFF, 0xE8C23CFF, 0xDDB232FF, 0xE8C23CFF] }
            else if cock { [0x8A3A1EFF, 0x2A2420FF, 0xE08A28FF, 0x6E2A16FF, 0x1F4A3AFF, 0x14382CFF] }
            else { [0xF2F2F2FF, 0xF8F8F8FF, 0xEEEEEEFF, 0xDCDCDCFF, 0xC0C0C0FF, 0xE0E0E0FF] };
        // cada face é fatiada em texels de 1 px do modelo (16 por bloco), com tom próprio e fixo
        let mut id = 0u32;
        let mut part = |min: V3, max: V3, tf: &dyn Fn(V3) -> V3, col: u32, skin: Skin| {
            id += 1;
            let col = if rot { (col >> 1 & 0x6F7F_5F00) + 0x0A1E_0800 | 0xFF } else { col };
            let col = if red { col & 0xFF00_00FF | (col >> 1) & 0x007F_7F00 } else { col };
            let mid = world(tf([0, 1, 2].map(|i| (min[i] + max[i]) * 0.5)));
            // no mundo (com câmera) as penas são textura: um quad por face
            let tex = if eye.is_some() && matches!(skin, Skin::Feather) { feather_tex(col) } else { None };
            for a in 0..3usize { for s in [0u32, 1] {
                let (u, v) = ((a + 1) % 3, (a + 2) % 3);
                let n = [u, v].map(|i| if tex.is_none() { (max[i] - min[i] - 0.05).ceil().max(1.0) as u32 } else { 1 });
                // as transformações são afins: bastam 3 cantos por face, o resto sai por interpolação
                let corner = |cu: f32, cv: f32| { let mut p = [0.0; 3]; p[a] = if s == 1 { max[a] } else { min[a] }; p[u] = cu; p[v] = cv; world(tf(p)) };
                let o = corner(min[u], min[v]);
                let (eu, ev) = (corner(max[u], min[v]), corner(min[u], max[v]));
                let du: V3 = std::array::from_fn(|k| eu[k] - o[k]);
                let dv: V3 = std::array::from_fn(|k| ev[k] - o[k]);
                if let Some(eye) = eye {
                    let mut nm = [du[1] * dv[2] - du[2] * dv[1], du[2] * dv[0] - du[0] * dv[2], du[0] * dv[1] - du[1] * dv[0]];
                    let side: f32 = (0..3).map(|k| nm[k] * (o[k] + (du[k] + dv[k]) * 0.5 - mid[k])).sum();
                    if side < 0.0 { nm = nm.map(|x| -x) }
                    if (0..3).map(|k| nm[k] * (eye[k] - o[k])).sum::<f32>() <= 0.0 { continue }
                }
                if let Some(name) = tex {
                    let pts: [V3; 4] = [o, eu, std::array::from_fn(|k| eu[k] + dv[k]), ev];
                    let out: V3 = std::array::from_fn(|k| (pts[0][k] + pts[2][k]) * 0.5 - mid[k]);
                    let y = out[1] / out[0].hypot(out[1]).hypot(out[2]).max(1e-6);
                    let tile = rc_gfx::atlas::tile(name, if y > 0.5 { 0 } else if y < -0.5 { 2 } else { 1 });
                    // 2 texels por px do modelo (32 unidades de uv); a ponta das penas sempre para baixo/trás
                    let (su, sv) = ((max[u] - min[u]) * 32.0, (max[v] - min[v]) * 32.0);
                    let uv = [[0.0, 0.0], [su, 0.0], [su, sv], [0.0, sv]].map(|[p, q]: [f32; 2]| {
                        let (tx, ty) = match a { 0 => (q, su - p), 1 => (q, p), _ => (p, sv - q) };
                        [tx.round() as u16, ty.round() as u16]
                    });
                    let l = (light.clamp(0.0, 1.0) * 255.0) as u32;
                    quad(b, pts, uv, tile, l * 0x0101_0100 | 0xFF, out);
                    continue
                }
                for i in 0..n[0] { for j in 0..n[1] {
                    let at = |i: u32, j: u32| -> V3 { let (x, y) = (i as f32 / n[0] as f32, j as f32 / n[1] as f32); std::array::from_fn(|k| o[k] + du[k] * x + dv[k] * y) };
                    let pts = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    let out: V3 = std::array::from_fn(|k| (pts[0][k] + pts[2][k]) * 0.5 - mid[k]);
                    // z (ao longo do corpo) e y de cada texel, qualquer que seja a face
                    let (y, z) = match a { 0 => (i, j), 1 => (j, i), _ => (j, 0) };
                    let h = (id * 7919 + (a as u32 * 2 + s) * 631 + i * 157 + j * 37).wrapping_mul(2654435761) >> 24;
                    let k = match skin {
                        Skin::Flat => 1.0,
                        Skin::Skin => 1.0 - (h % 3) as f32 * 0.055,
                        Skin::Feather => 1.0 - (h % 3) as f32 * 0.03 - if (z + 2 * y) % 4 == 0 { 0.09 } else { 0.0 } - if a != 1 && y == 0 { 0.06 } else { 0.0 },
                    };
                    let uv = [[0, 0], [256, 0], [256, 256], [0, 256]];
                    quad(b, pts, uv, 0, shade(col, light * lit(out) * k), out);
                } }
            } }
        };
        // tronco: inclina para a frente em torno do quadril (ciscar)
        let body = |p: V3| { let (y, z) = (p[1] - 6.0, p[2]); [p[0], 6.0 + y * tc - z * ts + up, y * ts + z * tc] };
        part([-3.0, 5.0, -4.0], [3.0, 11.0 + breath, 4.0], &body, cb, Skin::Feather);
        part([-2.0, 6.0, 4.0], [2.0, 10.0, 5.0], &body, cp, Skin::Feather);   // peito
        let tail = |p: V3| body([p[0] - wag * (p[2] + 4.0) * 2.0, p[1], p[2]]);
        if !chick { part([-2.0, 8.0, -6.0], [2.0, 12.0, -4.0], &tail, if bare { cb } else { cr }, Skin::Feather) }   // rabo
        if !chick && !bare { part([-1.0, 11.0, -7.0], [1.0, 14.0, -5.0], &tail, cr, Skin::Feather) }
        if cock && !bare { for (min, max) in [([-0.8, 13.0, -9.0], [0.8, 16.0, -6.5]), ([-0.6, 11.0, -11.0], [0.6, 14.5, -9.0]), ([-0.5, 8.0, -12.0], [0.5, 11.5, -10.8])] { part(min, max, &tail, cr, Skin::Feather) } }
        // pescoço e cabeça
        let (ns, nc) = neck.sin_cos();
        let (hs, hc) = l(self.prev_head, self.head_yaw).sin_cos();
        let base = body([0.0, 9.5, 3.0]);
        let (qs, qc) = (l(self.prev_head, self.head_yaw) * 0.3).sin_cos();   // inclina a cabeça, curiosa
        let head = |p: V3| {
            let (px, py) = (p[0] * qc - (p[1] - 12.0) * qs, p[0] * qs + (p[1] - 12.0) * qc + 12.0);
            let (x, z) = (px * hc - (p[2] - 4.0) * hs, px * hs + (p[2] - 4.0) * hc + 4.0);
            let (y, z) = (py - 9.5, z - 3.0);
            [x, base[1] + y * nc - z * ns, base[2] + y * ns + z * nc + thrust * 1.6 * go]
        };
        part([-1.5, 8.5, 2.5], [1.5, 11.5, 4.5], &head, cn, Skin::Feather);
        part([-2.0, 11.0, 3.0], [2.0, 15.0, 6.0], &head, cn, Skin::Feather);
        let duck = self.kind == 7;
        if duck { part([-1.6, 11.8, 6.0], [1.6, 12.6, 9.0], &head, if self.female() { 0xD8802AFF } else { 0xF0C030FF }, Skin::Skin) }
        else { part([-1.5, 12.0, 6.0], [1.5, 13.0, 8.0], &head, 0xF0AC40FF, Skin::Skin);   // bico de cima
        part([-1.0, 11.4, 6.0], [1.0, 12.0, 7.4], &head, 0xC9862BFF, Skin::Skin) }
        if !chick && !duck { part([-1.0, if cock { 8.6 } else { 9.6 }, 5.8], [1.0, 11.4, 6.8], &head, 0xC8302AFF, Skin::Skin);   // barbela
        part([-0.5, 15.0, if cock { 2.5 } else { 3.5 }], [0.5, if cock { 17.0 } else { 16.0 }, 5.5], &head, 0xD23830FF, Skin::Skin);   // crista
        part([-0.5, if cock { 17.0 } else { 16.0 }, 3.5], [0.5, if cock { 18.5 } else { 17.0 }, 5.0], &head, 0xC8302AFF, Skin::Skin) }
        let eye = if self.dead > 0 || self.asleep() || self.age % 70 < 3 { 0xB8B8B8FF } else { 0x151515FF };   // pisca
        for side in [-1.0f32, 1.0] {
            part([side * 2.0 - 0.1, 13.0, 4.0], [side * 2.0 + 0.1, 14.0, 5.0], &head, eye, Skin::Flat);
            let (fs, fc) = (flap * side).sin_cos();
            let wing = |p: V3| { let (x, y) = (p[0] - side * 3.0, p[1] - 10.0); body([side * 3.0 + x * fc - y * fs, 10.0 + x * fs + y * fc, p[2]]) };
            let (bs, bc) = (bend * side).sin_cos();
            let outer = |p: V3| { let (x, y) = (p[0] - side * 3.5, p[1] - 8.2); wing([side * 3.5 + x * bc - y * bs, 8.2 + x * bs + y * bc, p[2]]) };
            part([side * 3.5 - 0.5, 8.2, -3.0], [side * 3.5 + 0.5, 10.0, 3.0], &wing, cw, Skin::Feather);
            part([side * 3.5 - 0.45, 6.2, -3.5], [side * 3.5 + 0.45, 8.3, 2.5], &outer, cw, Skin::Feather);
            if !bare { part([side * 3.5 - 0.4, 6.6, -5.5], [side * 3.5 + 0.4, 8.6, -3.5], &outer, ct, Skin::Feather) }
            if sat > 0.5 { continue }   // sentada: pernas recolhidas
            // perna em 2 partes: a coxa balança e, no ar, a canela dobra para trás e o pé sai do chão
            let ph = step + if side > 0.0 { std::f32::consts::PI } else { 0.0 };
            // nadando: pés para trás, remando alternados
            let row = age * 0.42 + if side > 0.0 { std::f32::consts::PI } else { 0.0 };
            let (a, lift) = (ph.sin() * 0.45 * go * (1.0 - air) - 0.8 * air - 0.2 * u_ + 1.3 * d_, ph.cos().max(0.0) * go * (1.0 - air) + 0.8 * air + 0.2 * u_ - 0.6 * d_);
            let (a, lift) = (a * (1.0 - swim) + (-0.7 + row.sin() * 0.7) * swim, lift * (1.0 - swim) + row.cos().max(0.0) * swim);
            let turn = |p: V3, y0: f32, a: f32| { let (s, c) = a.sin_cos(); let (y, z) = (p[1] - y0, p[2]); [p[0], y0 + y * c + z * s, z * c - y * s] };
            let drop = 5.5 * (1.0 - a.cos());   // o pé de apoio não sai do chão
            let thigh = |p: V3| { let q = turn(p, 5.5, a); [q[0], q[1] - drop, q[2]] };
            let knee = thigh([side * 1.5, 3.0, 0.0]);
            let shin = |p: V3| { let q = turn(p, 3.0, a - lift * 0.9); [q[0], q[1] - 3.0 + knee[1], q[2] + knee[2]] };
            part([side * 1.5 - 0.8, 3.0, -0.8], [side * 1.5 + 0.8, 6.0, 0.8], &thigh, cb, Skin::Feather);
            part([side * 1.5 - 0.4, 0.0, -0.4], [side * 1.5 + 0.4, 3.2, 0.4], &shin, 0xE8A33DFF, Skin::Skin);
            // pé sempre deitado, preso na ponta da canela
            let tip = shin([side * 1.5, 0.0, 0.0]);
            let foot = |p: V3| [p[0], p[1] + tip[1].max(0.0), p[2] + tip[2]];
            part([side * 1.5 - 1.1, 0.0, -0.4], [side * 1.5 + 1.1, 0.5, 0.6], &foot, 0xD8922FFF, Skin::Skin);
            for toe in [-0.8f32, 0.0, 0.8] { part([side * 1.5 + toe - 0.3, 0.0, 0.6], [side * 1.5 + toe + 0.3, 0.5, 2.0], &foot, 0xD8922FFF, Skin::Skin) }
        }
    }
}

/// Textura de penas para cada cor do corpo; pelada, podre ou machucada continua em cor lisa.
fn feather_tex(col: u32) -> Option<&'static str> {
    Some(match col {
        0xF2F2F2FF | 0xF8F8F8FF | 0xEEEEEEFF | 0xE0E0E0FF => "pena_branca",
        0xDCDCDCFF | 0xC0C0C0FF => "pena_cinza",
        0xF7D84AFF | 0xFCE570FF | 0xE8C23CFF | 0xDDB232FF => "pena_amarela",
        0x8A3A1EFF | 0x6E2A16FF => "pena_marrom",
        0x2A2420FF => "pena_escura",
        0xE08A28FF => "pena_laranja",
        0x1F4A3AFF | 0x14382CFF => "pena_verde",
        _ => return None,
    })
}

#[derive(Clone, Copy)]
enum Skin { Feather, Skin, Flat }

/// Entrada do raio na caixa (método das fatias).
/// Linhas do anfitrião: `KN total` e uma `K` por bicho (o índice é o mesmo nos dois lados).
pub fn net_lines(list: &[Chicken]) -> Vec<String> {
    let mut v = vec![format!("KN {}", list.len().min(NET_MAX))];
    v.extend(list.iter().take(NET_MAX).enumerate().map(|(i, c)| format!("K {i} {} {} {:.2} {:.2} {:.2} {:.2} {:.2} {} {} {} {} {} {} {} {:.2} {} {}",
        c.kind, c.coat, c.pos[0], c.pos[1], c.pos[2], c.yaw, c.head_yaw, c.peck, c.sit, c.fly, c.hurt, c.dead, c.baby, c.night as u8, c.tilt, c.rider[0], c.rider[1])));
    v
}
const NET_MAX: usize = 256;

/// Aplica `KN`/`K` no convidado: cria, troca ou descarta os bichos.
pub fn apply_net(list: &mut Vec<Chicken>, w: &[&str]) {
    if let ["KN", n] = w { if let Ok(n) = n.parse() { list.truncate(n) } return }
    let ["K", i, kind, coat, x, y, z, yaw, head, peck, sit, fly, hurt, dead, baby, night, tilt, r0, r1] = w else { return };
    let (Ok(i), Ok(kind), Ok(coat)) = (i.parse::<usize>(), kind.parse::<u8>(), coat.parse::<u32>()) else { return };
    let f: Vec<f32> = [x, y, z, yaw, head, tilt].iter().filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect();
    let u: Vec<u32> = [peck, sit, fly, hurt, dead, baby].iter().filter_map(|v| v.parse().ok()).collect();
    if f.len() != 6 || u.len() != 6 || kind > 11 || i >= NET_MAX || i > list.len() { return }
    let at = [f[0], f[1], f[2]];
    let new = || { let mut c = Chicken::of(kind, at, coat); c.coat = coat; (c.yaw, c.prev_yaw) = (f[3], f[3]); c };
    if i == list.len() { list.push(new()) } else if list[i].coat != coat { list[i] = new() }
    let c = &mut list[i];
    c.rider = [r0.parse().unwrap_or(0), r1.parse().unwrap_or(0)];
    if u[3] > c.hurt { c.voice = Some(true) }
    (c.kind, c.remote, c.tilt, c.night) = (kind, Some((at, f[3], f[4])), f[5], *night == "1");
    (c.peck, c.sit, c.fly, c.hurt, c.dead, c.baby) = (u[0], u[1], u[2], u[3], u[4], u[5]);
}

pub fn ray_box(o: [f32; 3], d: [f32; 3], lo: [f32; 3], hi: [f32; 3]) -> Option<f32> {
    let (mut a, mut b) = (0f32, f32::MAX);
    for i in 0..3 {
        let inv = 1.0 / if d[i].abs() < 1e-6 { 1e-6 } else { d[i] };
        let (x, y) = ((lo[i] - o[i]) * inv, (hi[i] - o[i]) * inv);
        (a, b) = (a.max(x.min(y)), b.min(x.max(y)));
    }
    (a <= b).then_some(a)
}

pub fn batch<'a>(list: impl IntoIterator<Item = &'a Chicken>, t: f32, light: &dyn Fn([f32; 3]) -> f32, eye: [f32; 3]) -> Batch {
    let list: Vec<(&Chicken, f32)> = list.into_iter().map(|c| (c, light(c.pos))).collect();   // a luz lê o mundo: aqui, numa thread só
    #[cfg(not(target_arch = "wasm32"))]
    let n = workers().min(list.len() / PER_THREAD);
    #[cfg(target_arch = "wasm32")]
    let n = 1;
    if n < 2 { return build(&list, t, eye) }
    // muitos bichos: cada núcleo monta um pedaço; juntando na ordem, a malha sai idêntica
    let lod = crate::model::lod();
    let parts: Vec<Batch> = std::thread::scope(|s| {
        let jobs: Vec<_> = list.chunks(list.len().div_ceil(n)).map(|part| s.spawn(move || { crate::model::set_lod(lod.0, lod.1); build(part, t, eye) })).collect();
        jobs.into_iter().map(|j| j.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    });
    let mut parts = parts.into_iter();
    let mut out = parts.next().unwrap_or_else(|| build(&[], t, eye));
    for p in parts {
        let base = out.vertices.len() as u32;
        out.vertices.extend(p.vertices);
        out.indices.extend(p.indices.iter().map(|i| i + base));
    }
    out
}

/// Abaixo disto por núcleo, criar a thread custa mais do que ajuda.
#[cfg(not(target_arch = "wasm32"))]
const PER_THREAD: usize = 8;
#[cfg(not(target_arch = "wasm32"))]
fn workers() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(6))
}

fn build(list: &[(&Chicken, f32)], t: f32, eye: [f32; 3]) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 };
    for &(c, light) in list { c.mesh_from(&mut b, t, light, (c.pos[0] - eye[0]).hypot(c.pos[2] - eye[2]) < 24.0, Some(eye)) }   // longe: cor lisa, bem menos triângulos
    b
}

#[cfg(test)]
mod paralelo {
    use super::*;
    #[test] fn malha_dividida_entre_nucleos_sai_igual() {
        let l: Vec<_> = (0..64).map(|i| Chicken::of((i % 12) as u8, [(i % 8) as f32 * 3.0, 4.0, (i / 8) as f32 * 3.0 + 3.0], i * 7)).collect();
        let eye = [5.0, 6.0, 0.0];
        crate::model::set_lod(eye, 10.0);
        let a = batch(&l, 0.5, &|_| 1.0, eye);
        let refs: Vec<_> = l.iter().map(|c| (c, 1.0)).collect();
        let b = build(&refs, 0.5, eye);
        crate::model::set_lod(eye, f32::MAX);
        assert_eq!(a.indices, b.indices);
        assert!(a.vertices.iter().map(|v| (v.pos, v.rgba)).eq(b.vertices.iter().map(|v| (v.pos, v.rgba))));
    }
}

#[cfg(test)]
mod tests {
    /// Faces no mesmo plano, viradas p/ o mesmo lado e de cores diferentes disputam o z-buffer (pixel piscando).
    #[test]
    fn bicho_sem_faces_coplanares() {
        for kind in [3, 4, 5, 6, 8, 9, 10] {
            let mut c = super::Chicken::of(kind, [0.0; 3], 1);
            (c.yaw, c.prev_yaw, c.coat, c.peck) = (0.0, 0.0, 0, 0);   // pose reta
            let mut b = rc_gfx::Batch { pipeline: rc_gfx::Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0, secs: vec![], hide: 0, skip: 0, links: vec![] };
            c.mesh(&mut b, 0.0, 1.0, true);
            // (eixo, lado, plano, mín, máx, cor) de cada quad alinhado aos eixos
            let q: Vec<_> = b.indices.chunks(6).filter_map(|i| {
                let p: Vec<[f32; 3]> = i.iter().map(|&i| b.vertices[i as usize].pos).collect();
                let lo: [f32; 3] = std::array::from_fn(|a| p.iter().fold(f32::MAX, |m, v| m.min(v[a])));
                let hi: [f32; 3] = std::array::from_fn(|a| p.iter().fold(f32::MIN, |m, v| m.max(v[a])));
                let a = (0..3).find(|&a| hi[a] - lo[a] < 1e-5)?;
                if p.iter().any(|v| (0..3).any(|k| v[k] - lo[k] > 1e-4 && hi[k] - v[k] > 1e-4)) { return None }   // inclinada (pescoço)
                let (e, f): ([f32; 3], [f32; 3]) = (std::array::from_fn(|k| p[1][k] - p[0][k]), std::array::from_fn(|k| p[2][k] - p[0][k]));
                let n = e[(a + 1) % 3] * f[(a + 2) % 3] - e[(a + 2) % 3] * f[(a + 1) % 3];
                Some((a, n > 0.0, lo[a], lo, hi, b.vertices[i[0] as usize].rgba))
            }).collect();
            let mut bad = 0;
            for (i, x) in q.iter().enumerate() { for y in &q[i + 1..] {
                if x.0 == y.0 && x.1 == y.1 && (x.2 - y.2).abs() < 1e-5 && x.5 != y.5 && [1, 2].iter().all(|k| { let a = (x.0 + k) % 3; x.4[a].min(y.4[a]) - x.3[a].max(y.3[a]) > 2e-3 }) { bad += 1 }
            } }
            assert_eq!(bad, 0, "bicho {kind}");
        }
    }
    #[test]
    fn pelagem_nao_muda_com_o_tempo() {
        use super::*;
        let mut c = Chicken::of(3, [0.5, 1.0, 0.5], 7);
        let colors = |c: &Chicken| { let mut v: Vec<u32> = batch([c], 1.0, &|_| 1.0, c.pos).vertices.iter().map(|v| v.rgba).collect(); v.sort_unstable(); v.iter().filter(|&&x| x == 0xE8E4DCFF).count() > 0 };
        let (first, coat) = (colors(&c), c.coat);
        for _ in 0..300 { c.tick(&|p| (p[1] < 1.0, false)); }
        assert!(c.coat == coat && colors(&c) == first);
    }
    #[test]
    fn bicho_nao_afunda_no_chao_andando_nem_deitado() {
        use super::*;
        let floor = |p: [f32; 3]| (p[1] < 1.0, false);
        for kind in [3, 4, 8, 9, 10] {
            let mut c = Chicken::of(kind, [0.5, 1.0, 0.5], 7);
            for i in 0..120 {
                if i < 60 { (c.moving, c.timer, c.sit) = (true, 9, 0) } else { (c.moving, c.timer, c.sit) = (false, 9, 9) }
                c.tick(&floor);
                let low = batch([&c], 0.5, &|_| 1.0, c.pos).vertices.iter().map(|v| v.pos[1]).fold(9.0f32, f32::min);
                assert!(low > 0.93 && low < 1.12, "{kind} {i} {low}");
            }
        }
    }
    #[test]
    fn boi_olha_para_onde_anda_e_para_antes_da_parede() {
        use super::*;
        let mut c = Chicken::of(3, [0.5, 1.0, 0.5], 7);
        (c.yaw, c.prev_yaw, c.turn) = (1.5708, 1.5708, 1.5708);   // anda para -x
        let b = batch([&c], 1.0, &|_| 1.0, c.pos);
        let (lo, hi) = b.vertices.iter().fold((9.0f32, -9.0f32), |(a, z), v| (a.min(v.pos[0]), z.max(v.pos[0])));
        assert!(0.5 - lo > hi - 0.5, "focinho tem de ficar do lado -x");
        let wall = |p: [f32; 3]| (p[1] < 1.0 || p[0] < -2.0, false);
        for _ in 0..200 { (c.turn, c.moving, c.timer) = (1.5708, true, 9); c.tick(&wall); }
        assert!(c.pos[0] - 0.95 >= -2.05 && c.pos[1] < 1.1, "{:?}", c.pos);
    }
    #[test]
    fn galinha_cai_e_fica_no_chao() {
        let mut c = super::Chicken::new([0.5, 6.0, 0.5], 7);
        for _ in 0..400 { c.tick(&|p| (p[1] < 4.0, false)) }
        assert_eq!(c.pos[1], 4.0);
        assert!(c.pos[0] != 0.5 || c.pos[2] != 0.5, "não andou");
    }
    #[test]
    fn galinha_sai_de_buracos_e_sobe_degrau() {
        // buraco 1×1 com 1, 2 e 3 blocos de fundo (chão em y=4)
        for depth in 1..=3 { for seed in [3, 7, 99, 1234] {
            let floor = 4.0 - depth as f32;
            let mut c = super::Chicken::new([0.5, floor, 0.5], seed);
            let at = |p: [f32; 3]| (p[1] < floor || (p[1] < 4.0 && !(p[0].floor() == 0.0 && p[2].floor() == 0.0)), false);
            assert!((0..600).any(|_| { c.tick(&at); c.pos[1] >= 4.0 && (c.pos[0].floor() != 0.0 || c.pos[2].floor() != 0.0) }), "presa: fundo {depth}, semente {seed}");
        } }
    }
    #[test]
    fn par_alimentado_gera_filhote_que_cresce() {
        for kind in [0u8, 3, 4, 5, 6] {
            let mut l: Vec<_> = (0..2).map(|i| super::Chicken::of(kind, [0.5 + i as f32, 4.0, 0.5], 7 + i)).collect();
            assert!(l[0].feed() && !l[0].feed() && l[1].feed());
            super::breed(&mut l, 9);
            assert_eq!(l.len(), 3, "bicho {kind}");
            assert!(!l[0].feed() && !l[2].feed());
            assert!(kind == 0 || l[2].size() < l[0].size());
            l[2].baby = 1;
            l[2].tick(&|p| (p[1] < 4.0, false));
            assert!(l[2].baby == 0 && l[2].kind != 2);
        }
    }
    #[test]
    fn galinha_apanha_e_morre() {
        let mut c = super::Chicken::new([0.5, 4.0, 0.5], 7);
        assert!(c.ray([0.5, 5.6, -1.5], [0.0, -0.6, 0.8]).is_some());
        let mut e = super::Chicken::new([0.5, 4.0, 0.5], 7);
        e.hit([0.0, 1.0], 1); e.tick(&|p| (p[1] < 4.0, false));
        assert!(e.pos[2] > 0.6, "sem empurrão");
        for _ in 0..4 { assert!(c.hit([0.0, 1.0], 1)); assert!(!c.hit([0.0, 1.0], 1)); for _ in 0..12 { c.tick(&|p| (p[1] < 4.0, false)) } }
        assert!(c.dead > 0, "não morreu");
    }
}

#[cfg(test)]
mod ai_tests {
    use super::*;
    fn floor(p: [f32; 3]) -> (bool, bool) { (p[1] < 4.0, false) }
    fn run(l: &mut [Chicken], players: &[([f32; 3], u16)], n: u32, at: &dyn Fn([f32; 3]) -> (bool, bool)) { for _ in 0..n { think(l, players, &[]); for c in l.iter_mut() { c.tick(at) } } }
    fn dist(c: &Chicken, x: f32, z: f32) -> f32 { (c.pos[0] - x).hypot(c.pos[2] - z) }

    #[test]
    fn vive_sozinho_varios_comportamentos() {
        let mut l: Vec<_> = (0..6).map(|i| Chicken::of(5, [i as f32 * 2.0, 4.0, 0.0], 100 + i * 37)).collect();
        let (mut moved, mut ate, mut lay) = (false, false, false);
        for _ in 0..6000 {
            run(&mut l, &[], 1, &floor);
            moved |= l[0].moving; ate |= l.iter().any(|c| c.peck > 0); lay |= l.iter().any(|c| c.sit > 0);
        }
        assert!(moved && ate && lay, "{moved} {ate} {lay}");
    }
    #[test]
    fn foge_de_zumbi_e_de_quem_bateu() {
        let mut l = [Chicken::of(5, [0.0, 4.0, 0.0], 7)];
        for _ in 0..30 { think(&mut l, &[], &[[-3.0, 4.0, 0.0]]); l[0].tick(&floor) }
        assert!(l[0].pos[0] > 1.0, "{:?}", l[0].pos);
        let mut l = [Chicken::of(5, [0.0, 4.0, 0.0], 7)];
        l[0].hit([1.0, 0.0], 1);
        run(&mut l, &[], 120, &floor);
        let here = l[0].pos;
        run(&mut l, &[([here[0] - 3.0, 4.0, here[2]], 0)], 40, &floor);
        assert!(dist(&l[0], here[0] - 3.0, here[2]) > 4.0, "{:?} {:?}", here, l[0].pos);
    }
    #[test]
    fn segue_quem_tem_comida() {
        let mut l = [Chicken::of(3, [0.0, 4.0, 0.0], 7)];
        run(&mut l, &[([6.0, 4.0, 3.0], rc_world::block::WHEAT)], 300, &floor);
        assert!(dist(&l[0], 6.0, 3.0) < 2.5, "{:?}", l[0].pos);
    }
    #[test]
    fn cada_especie_tem_sua_comida() {
        use rc_world::block::*;
        assert!(likes(3, WHEAT) && likes(4, CARROT) && likes(0, SEEDS[0]) && !likes(0, WHEAT) && !likes(3, CARROT));
    }
    #[test]
    fn bando_foge_para_longe_do_golpe() {
        let mut l = [Chicken::of(5, [0.0, 4.0, 0.0], 7), Chicken::of(5, [0.0, 4.0, 2.0], 9)];
        l[0].hit([1.0, 0.0], 1);
        run(&mut l, &[], 45, &floor);
        assert!(l.iter().all(|c| c.pos[0] > 1.0), "{:?} {:?}", l[0].pos, l[1].pos);
    }
    #[test]
    fn filhote_vai_atras_do_adulto() {
        let mut l = [Chicken::of(3, [8.0, 4.0, 0.0], 7), Chicken::of(3, [0.0, 4.0, 0.0], 9)];
        l[1].baby = GROW;
        run(&mut l, &[], 250, &floor);
        assert!(dist(&l[1], l[0].pos[0], l[0].pos[2]) < 4.0);
    }
    #[test]
    fn nao_cai_de_barranco_nem_entra_na_agua_passeando() {
        for water in [false, true] {
            // ilha 6x6; em volta, abismo ou água no nível do chão
            let at = move |p: [f32; 3]| { let land = p[0].abs() < 3.0 && p[2].abs() < 3.0; (land && p[1] < 4.0, water && !land && p[1] < 4.0) };
            for seed in [1, 7, 99, 1234] {
                let mut l = [Chicken::of(4, [0.0, 4.0, 0.0], seed)];
                for _ in 0..3000 { run(&mut l, &[], 1, &at); assert!(l[0].pos[1] > 3.9, "semente {seed}, água {water}: {:?}", l[0].pos) }
            }
        }
    }
}

#[cfg(test)]
mod swim_tests {
    use super::Chicken;
    #[test]
    fn boia_e_sai_da_agua() {
        // piscina x,z em -2..2 (fundo y=0, superfície y=4); margem de pedra em volta, no nível da água
        let at = |p: [f32; 3]| { let pool = p[0].abs() < 2.0 && p[2].abs() < 2.0; (p[1] < 0.0 || (!pool && p[1] < 4.0), pool && p[1] >= 0.0 && p[1] < 4.0) };
        let mut c = Chicken::new([0.0, 1.0, 0.0], 7);
        for _ in 0..80 { c.tick(&at); if c.pos[1] > 3.5 { break } }
        assert!(c.pos[1] > 3.5 && c.pos[1] < 4.0, "nao boiou: {}", c.pos[1]);
        let out = (0..2000).any(|_| { c.tick(&at); c.pos[1] >= 4.0 && c.pos[0].abs().max(c.pos[2].abs()) > 2.0 });
        assert!(out, "nao saiu: {:?}", c.pos);
    }
}

#[cfg(test)]
mod net_test {
    use super::*;
    #[test] fn longe_nao_treme_e_cria_respeita_limite() {
        let mut c = Chicken::new([0.5, 1.0, 0.5], 1);
        c.pos[0] += 1.0; c.shove([0.5, 0.0]); c.freeze();
        assert_eq!((c.prev, c.push), (c.pos, [0.0; 2]));
        let mut l: Vec<Chicken> = (0..MAX as u32).map(|i| Chicken::of(3, [0.0; 3], i)).collect();
        for c in &mut l { c.love = 100 }
        breed(&mut l, 7);
        assert_eq!(l.len(), MAX);
    }
    #[test] fn bichos_chegam_ao_convidado() {
        let host = vec![Chicken::of(0, [1.0, 5.0, 2.0], 7), Chicken::of(3, [4.0, 5.0, 6.0], 8)];
        let mut guest = vec![];
        for l in net_lines(&host) { assert!(l.len() < 256); apply_net(&mut guest, &l.split(' ').collect::<Vec<_>>()) }
        assert_eq!(guest.len(), 2);
        assert_eq!((guest[1].kind, guest[1].coat, guest[1].pos), (3, host[1].coat, host[1].pos));
        apply_net(&mut guest, &["KN", "1"]);
        assert_eq!(guest.len(), 1);
    }
}

#[cfg(test)]
mod pets_test {
    #[test] fn macho_e_femea_de_fazenda_tem_malhas_diferentes() {
        for kind in 3..7 {
            let mesh = |coat: u32| { let mut c = super::Chicken::of(kind, [0.5, 4.0, 0.5], 1); c.coat = coat; let mut b = super::Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: super::Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 }; c.mesh(&mut b, 0.0, 1.0, true); b.vertices.len() };
            assert_ne!(mesh(100), mesh(101), "bicho {kind}");
        }
    }
    #[test] fn mamiferos_pato_cao_e_gato_so_cruzam_macho_com_femea() {
        for kind in 3..10 {
            let pair = |a: u32, b: u32| { let mut l: Vec<_> = [a, b].iter().enumerate().map(|(i, &s)| super::Chicken::of(kind, [0.5 + i as f32, 4.0, 0.5], s)).collect(); for c in &mut l { assert!(c.feed()) } super::breed(&mut l, 1); l.len() };
            assert_eq!((pair(2, 4), pair(2, 3)), (2, 3));
        }
    }
}
