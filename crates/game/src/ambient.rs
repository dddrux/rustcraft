//! Vida do ambiente em voxel: borboletas, vagalumes e pássaros. Só visual (sem estado, sem rede):
//! cada bicho é função do tempo e da célula do mundo, então todos os jogadores veem o mesmo.
use crate::{mesh::shade, model::cuboid};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::{block::*, World};

const CELL: i32 = 8;
const BIRD_CELL: i32 = 48;

fn hash(x: i32, z: i32, k: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B9) ^ (z as u32).wrapping_mul(0x85EB_CA6B) ^ k;
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 13)
}

/// Caixa em volta de `at`, girada por `yaw`; medidas em 1/16 de bloco.
fn part(b: &mut Batch, at: [f32; 3], yaw: (f32, f32), min: [f32; 3], max: [f32; 3], col: u32) {
    let (s, c) = yaw;
    cuboid(b, min, max, &|p| [at[0] + (p[0] * c - p[2] * s) / 16.0, at[1] + p[1] / 16.0, at[2] + (p[0] * s + p[2] * c) / 16.0], &|_, _| Some((col, 0)));
}

type Tf<'a> = &'a dyn Fn([f32; 3]) -> [f32; 3];

/// Caixa com sombra por face (volume) num referencial qualquer.
fn solid(b: &mut Batch, tf: Tf, min: [f32; 3], max: [f32; 3], col: u32) {
    cuboid(b, min, max, tf, &|i, _| Some((shade(col, [0.86, 0.86, 0.68, 1.0, 0.78, 0.78][i]), 0)));
}

/// Referencial do bicho: inclina (`roll`, na curva), gira (`yaw`) e leva até `at`; medidas em 1/16 de bloco.
fn frame(at: [f32; 3], (s, c): (f32, f32), roll: f32) -> impl Fn([f32; 3]) -> [f32; 3] {
    let (rs, rc) = roll.sin_cos();
    move |p| { let (x, y) = (p[0] * rc - p[1] * rs, p[0] * rs + p[1] * rc); [at[0] + (x * c - p[2] * s) / 16.0, at[1] + y / 16.0, at[2] + (x * s + p[2] * c) / 16.0] }
}

/// Borboleta: corpo segmentado, asas recortadas com desenho; `flap` = ângulo das asas.
fn butterfly(b: &mut Batch, f: Tf, flap: f32, col: u32) {
    let dark = 0x2A2018FF;
    let pale = mix(col, 0xFFFFFFFF);
    for k in 0..3 { let z = -0.7 * k as f32; let w = 0.34 - 0.06 * k as f32; solid(b, f, [-w, -0.3 + 0.03 * k as f32, z - 0.7], [w, 0.3, z], if k == 1 { 0x4A3828FF } else { dark }) }
    solid(b, f, [-0.45, -0.3, 0.0], [0.45, 0.55, 1.1], dark);
    solid(b, f, [-0.55, -0.1, 1.1], [0.55, 0.8, 1.9], dark);
    for side in [-1.0f32, 1.0] {
        solid(b, f, [side * 0.45 - 0.2, 0.25, 1.55], [side * 0.45 + 0.2, 0.65, 2.0], 0x101014FF);
        for k in 0..3 { let (x, y, z) = (side * (0.35 + 0.3 * k as f32), 0.8 + 0.45 * k as f32, 1.7 + 0.35 * k as f32); solid(b, f, [x - 0.09, y, z], [x + 0.09, y + 0.5, z + 0.18], if k == 2 { col } else { dark }) }
        // asa: faixa de x0 a x1 (envergadura) e z0 a z1; a de trás bate um pouco atrasada
        let mut pane = |x0: f32, x1: f32, z0: f32, z1: f32, lift: f32, a: f32, c: u32| {
            let (s, co) = a.sin_cos();
            solid(b, &|p| f([side * (0.35 + p[0] * co - p[1] * s), 0.2 + p[0] * s + p[1] * co, p[2]]), [x0, lift, z0], [x1, lift + 0.16, z1], c);
        };
        let back = flap * 0.88;
        pane(0.0, 1.4, 0.1, 1.6, 0.0, flap, mix(col, dark));
        pane(1.4, 2.7, 0.0, 2.4, 0.0, flap, col);
        pane(2.7, 3.6, 0.6, 2.8, 0.0, flap, col);
        pane(3.6, 4.1, 1.0, 2.8, 0.0, flap, dark);
        pane(1.4, 3.6, 2.4, 2.8, 0.17, flap, dark);
        pane(2.6, 3.2, 1.3, 1.9, 0.17, flap, 0xFFFFFFFF);
        pane(0.0, 1.2, -1.5, 0.1, -0.05, back, mix(col, dark));
        pane(1.2, 2.7, -2.2, 0.0, -0.05, back, col);
        pane(1.3, 2.7, -2.6, -2.2, -0.05, back, dark);
        pane(1.6, 2.2, -1.5, -0.9, 0.12, back, pale);
        pane(1.4, 1.8, -3.5, -2.6, -0.05, back, dark);   // cauda de andorinha
    }
}

/// Pássaro: asa em três partes (braço, meio e penas abertas), cauda em leque; `beat` = fase da batida, `power` = 0 planando.
fn bird(b: &mut Batch, f: Tf, beat: f32, power: f32, [col, breast, tip, beak]: [u32; 4]) {
    let dim = mix(col, 0x101014FF);
    solid(b, f, [-1.2, -0.8, -2.4], [1.2, 1.0, 2.0], col);
    solid(b, f, [-0.95, -1.3, -1.6], [0.95, -0.7, 2.5], breast);
    solid(b, f, [-0.8, -0.5, -3.6], [0.8, 0.6, -2.4], col);
    solid(b, f, [-0.9, -0.2, 2.0], [0.9, 1.7, 3.9], col);
    solid(b, f, [-0.35, 0.45, 3.9], [0.35, 0.95, 5.0], beak);
    solid(b, f, [-0.25, 0.15, 3.9], [0.25, 0.45, 4.6], mix(beak, 0x101014FF));
    for k in -2i32..=2 { let x = k as f32 * 0.55; let y = 0.05 - 0.04 * k.abs() as f32; solid(b, f, [x * 1.7 - 0.4, y, -6.0 + k.abs() as f32 * 0.4], [x * 1.7 + 0.4, y + 0.22, -3.4], if k % 2 == 0 { dim } else { col }) }
    for side in [-1.0f32, 1.0] {
        solid(b, f, [side * 0.92 - 0.1, 0.8, 2.9], [side * 0.92 + 0.1, 1.35, 3.45], 0x08080AFF);
        solid(b, f, [side * 0.6 - 0.15, -1.75, -1.0], [side * 0.6 + 0.15, -1.25, 0.4], 0xC87828FF);
        let a1 = beat.sin() * 0.75 * power + 0.12;
        let a2 = a1 + (beat - 0.9).sin() * 0.55 * power - 0.05;
        let a3 = a2 + (beat - 1.6).sin() * 0.45 * power + 0.1;
        let (s1, c1) = a1.sin_cos(); let (s2, c2) = a2.sin_cos(); let (s3, c3) = a3.sin_cos();
        let j1 = [0.9 + 3.0 * c1, 3.0 * s1];
        let j2 = [j1[0] + 3.0 * c2, j1[1] + 3.0 * s2];
        let mut seg = |o: [f32; 2], s: f32, c: f32, min: [f32; 3], max: [f32; 3], col: u32| solid(b, &|p| f([side * (o[0] + p[0] * c - p[1] * s), o[1] + p[0] * s + p[1] * c, p[2]]), min, max, col);
        seg([0.9, 0.0], s1, c1, [0.0, 0.0, -1.5], [3.0, 0.4, 1.7], col);
        seg(j1, s2, c2, [0.0, 0.02, -1.7], [3.0, 0.34, 1.3], col);
        seg(j1, s2, c2, [0.0, 0.34, 0.5], [3.0, 0.5, 1.3], dim);
        for k in 0..4 { let k = k as f32; seg(j2, s3, c3, [0.0, 0.05 + k * 0.01, 0.6 - k * 0.75], [3.2 - k * 0.45, 0.25 + k * 0.01, 1.2 - k * 0.75], tip) }
    }
}

/// Meio-tom entre duas cores 0xRRGGBBAA.
fn mix(a: u32, b: u32) -> u32 { ((a >> 1 & 0x7F7F_7F7F) + (b >> 1 & 0x7F7F_7F7F)) | 0xFF }

/// Chão (primeiro bloco não vazio) perto da altura `y`.
fn ground(w: &World, x: i32, y: i32, z: i32) -> Option<(i32, u16)> {
    (y - 10..=y + 6).rev().map(|h| (h, w.get(BlockPos::new(x, h, z)))).find(|g| g.1 != AIR)
}

/// `t` em ticks (com fração), `day` = hora do mundo (0..24000).
pub fn batch(w: &World, eye: [f32; 3], t: f32, day: u64, rain: bool, light: &dyn Fn([f32; 3]) -> f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 };
    water_life(w, eye, t, &mut b, light);
    if rain { return b }
    let night = (13000..23000).contains(&day);
    let [ex, ey, ez] = eye;
    let (cx, cz) = ((ex.floor() as i32).div_euclid(CELL), (ez.floor() as i32).div_euclid(CELL));
    for gx in cx - 3..=cx + 3 { for gz in cz - 3..=cz + 3 {
        let h = hash(gx, gz, if night { 7 } else { 3 });
        if h % if night { 2 } else { 3 } != 0 { continue }
        let (x, z) = (gx * CELL + (h >> 4 & 7) as i32, gz * CELL + (h >> 8 & 7) as i32);
        let Some((gy, id)) = ground(w, x, ey.floor() as i32, z) else { continue };
        // só em campo: grama ou planta (nunca sobre água, telhado ou dentro de caverna)
        if !(id == GRASS || is_plant(id)) { continue }
        let ph = (h >> 12 & 255) as f32 * 0.1;
        let base = [x as f32 + 0.5, gy as f32 + 1.6, z as f32 + 0.5];
        if night {
            for k in 0..3 {
                let q = ph + k as f32 * 2.1;
                let at = [base[0] + (t * 0.017 + q).sin() * 2.5, base[1] + (t * 0.041 + q * 2.0).sin() * 0.6, base[2] + (t * 0.023 + q * 1.3).cos() * 2.5];
                if (t * 0.11 + q * 3.0).sin() > -0.2 { part(&mut b, at, (0.0, 1.0), [-0.8; 3], [0.8; 3], 0xE8FF6AFF) }
            }
        } else {
            let col = [0xF2A33AFF, 0x4FA8F0FF, 0xF4E04DFF, 0xE868A8FF, 0xF2F2F2FF, 0xE05038FF, 0x9A68E0FF][(h >> 20) as usize % 7];
            // um terço das células tem um par brincando
            for k in 0..1 + (h >> 27) % 3 / 2 {
                let ph = ph + k as f32 * 2.6;
                let fly = |t: f32| [base[0] + (t * 0.021 + ph).sin() * 2.0 + (t * 0.057 + ph).sin() * 0.4, base[1] - 0.3 + (t * 0.09 + ph).sin() * 0.3 + (t * 0.31 + ph).sin() * 0.08, base[2] + (t * 0.016 + ph).cos() * 2.0 + (t * 0.047).cos() * 0.3];
                // de tempos em tempos pousa na flor e abre e fecha as asas devagar
                let r = if is_plant(id) { (((t * 0.011 + ph * 3.0).sin() - 0.45) * 3.0).clamp(0.0, 1.0) } else { 0.0 };
                let (p, n) = (fly(t), fly(t + 2.0));
                let seat = [x as f32 + 0.5, gy as f32 + 0.85, z as f32 + 0.5];
                let p: [f32; 3] = std::array::from_fn(|i| p[i] + (seat[i] - p[i]) * r);
                let yaw = if r >= 1.0 { ph.sin_cos() } else { (fly(t)[0] - n[0]).atan2(n[2] - fly(t)[2]).sin_cos() };
                let flap = if r > 0.9 { 0.75 + (t * 0.12 + ph).sin() * 0.65 } else { (t * 1.3 + ph).sin() * 1.1 + 0.2 };
                butterfly(&mut b, &frame(p, yaw, 0.0), flap, if k == 0 { col } else { mix(col, 0xFFFFFFFF) });
            }
        }
    } }
    if night { return b }
    // bandos de pássaros voando em círculos, alto
    let (bx, bz) = ((ex.floor() as i32).div_euclid(BIRD_CELL), (ez.floor() as i32).div_euclid(BIRD_CELL));
    for gx in bx - 1..=bx + 1 { for gz in bz - 1..=bz + 1 {
        let h = hash(gx, gz, 11);
        if h % 2 != 0 { continue }
        let r = 8.0 + (h >> 4 & 7) as f32;
        let alt = 96.0 + (h >> 8 & 15) as f32;
        // (corpo, peito, pontas, bico): corvo, gaivota, gavião, andorinha, cardeal
        let kind = [[0x2E2E34FF, 0x44444CFF, 0x16161AFF, 0x55555CFF], [0xE8E8E8FF, 0xFFFFFFFF, 0x3A3A42FF, 0xF0C030FF], [0x8A5A38FF, 0xE0C49AFF, 0x4A2E1CFF, 0xE8B830FF],
                    [0x2E5C98FF, 0xF0E8E0FF, 0x1C2C50FF, 0x303038FF], [0xC0342CFF, 0xE06050FF, 0x6A1C1AFF, 0xF0A030FF]][(h >> 14) as usize % 5];
        // bando em V atrás do líder
        for k in 0..3 + (h >> 18 & 3) as i32 {
            let (rank, side) = (((k + 1) / 2) as f32, if k % 2 == 0 { 1.0 } else { -1.0 });
            let a = t * 0.012 + (h >> 20 & 63) as f32 * 0.1 - rank * 1.1 / r;
            let rr = r + side * rank * 0.8;
            let p = [(gx * BIRD_CELL + BIRD_CELL / 2) as f32 + a.cos() * rr, alt + (a * 3.0 + k as f32 * 0.4).sin() * 0.7, (gz * BIRD_CELL + BIRD_CELL / 2) as f32 + a.sin() * rr];
            // bate por um tempo e depois plana
            let power = ((t * 0.025 + k as f32 * 0.7).sin() * 2.0 + 0.8).clamp(0.0, 1.0);
            bird(&mut b, &frame(p, a.sin_cos(), 0.28), t * 0.55 + k as f32 * 1.3, power, kind);
        }
    } }
    b
}

// Cardumes e algas: só onde há água com fundo (aparecem em qualquer hora e com chuva).
thread_local!(static HARVESTED: std::cell::RefCell<std::collections::HashMap<(i32, i32), (f32, std::time::Instant)>> = Default::default());
/// Tempo até a planta quebrada voltar (não vai para o save: reabrir o jogo também traz de volta).
const REGROW: std::time::Duration = std::time::Duration::from_secs(600);
/// Quanto sobrou da planta da coluna (`None` = inteira).
fn left(col: (i32, i32)) -> Option<f32> { HARVESTED.with(|s| s.borrow().get(&col).filter(|h| h.1.elapsed() < REGROW).map(|h| h.0)) }
fn reef(gx: i32, gz: i32, depth: i32) -> bool { (3..=20).contains(&depth) && hash(gx.div_euclid(5), gz.div_euclid(5), 77) % 3 == 0 }

/// Alga (`kelp`) ou capim da célula `(gx, gz)`: coluna, base e altura que resta.
struct Plant { col: (i32, i32), base: [f32; 3], len: f32, ph: f32, kelp: bool }
fn plant(w: &World, gx: i32, gz: i32, cy: i32) -> Option<Plant> {
    let h = hash(gx, gz, 23);
    let kelp = h % 2 == 0;
    if !kelp && h % 4 != 3 { return None }
    let col = (gx * 4 + (h >> 4 & 3) as i32, gz * 4 + (h >> 8 & 3) as i32);
    let (top, floor) = water_column(w, col.0, cy, col.1)?;
    let depth = top - floor;
    if reef(gx, gz, depth) && !(kelp && h >> 24 & 3 == 0) { return None }
    let full = if kelp { (depth as f32 - 0.6).min(1.6 + (h >> 20 & 7) as f32 * 0.6) } else { 0.75f32.min(depth as f32 - 0.2) };
    let len = left(col).map_or(full, |l| l.min(full));
    (len > 0.3).then_some(Plant { col, base: [col.0 as f32 + 0.5, floor as f32 + 1.0, col.1 as f32 + 0.5], len, ph: (h >> 12 & 255) as f32 * 0.1, kelp })
}
fn kelp_sway(ph: f32, t: f32, y: f32) -> f32 { (t * 0.035 + ph + y * 0.9).sin() * (y * 0.07).min(0.25) }

/// Golpe na planta mirada: quebra na altura acertada (o que está acima vai junto).
/// Devolve onde pegou e se é alga (só a alga solta item).
pub(crate) fn cut_plant(w: &World, eye: [f32; 3], dir: [f32; 3], reach: f32, t: f32) -> Option<([f32; 3], bool)> {
    let (cx, cy, cz) = ((eye[0].floor() as i32).div_euclid(4), eye[1].floor() as i32, (eye[2].floor() as i32).div_euclid(4));
    let near: Vec<Plant> = (cx - 2..=cx + 2).flat_map(|gx| (cz - 2..=cz + 2).map(move |gz| (gx, gz))).filter_map(|(gx, gz)| plant(w, gx, gz, cy)).collect();
    for k in 1..(reach.min(8.0) * 20.0) as i32 {
        let q: [f32; 3] = std::array::from_fn(|a| eye[a] + dir[a] * k as f32 * 0.05);
        for p in &near {
            let y = q[1] - p.base[1];
            if !(0.0..=p.len).contains(&y) { continue }
            let (sway, r) = if p.kelp { (kelp_sway(p.ph, t, y), 0.28) } else { (0.0, 0.35) };
            if (q[0] - p.base[0] - sway).hypot(q[2] - p.base[2] - sway * 0.6) > r { continue }
            let rest = if p.kelp && y >= 0.4 { y } else { 0.0 };
            HARVESTED.with(|s| s.borrow_mut().insert(p.col, (rest, std::time::Instant::now())));
            return Some((q, p.kelp))
        }
    }
    None
}

/// Desenhos 8×8 em pixels de 1/8 de bloco (de cima para baixo), como as plantas do jogo: `#` claro, `+` escuro.
const KELP_PX: [&str; 8] = ["...++...", ".##++...", "..#++...", "...++##.", "...++.##", "...++...", ".##++...", "##.++..."];
const KELP_TOP: [&str; 8] = ["........", "....#...", "...##...", "..#++...", "...++#..", "...++##.", ".##++...", "..#++..."];
const GRASS_PX: [&str; 8] = ["........", ".#....#.", ".#..#.#.", ".+..#.+.", "#+.#+.+.", "++.+..+#", ".+.++.++", ".++++++."];

/// Dois planos em cruz com o desenho, de `base` até `height`; `sway(y)` desloca a planta.
fn cross(b: &mut Batch, base: [f32; 3], height: f32, art: &[&str; 8], cols: [u32; 2], mirror: bool, y0: f32, sway: &dyn Fn(f32) -> f32) {
    const PX: f32 = 0.125;
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    for (dx, dz) in [(D, D), (D, -D)] {
        let tf = |p: [f32; 3]| { let o = sway(p[1]); [base[0] + p[0] * dx - p[2] * dz + o, base[1] + p[1], base[2] + p[0] * dz + p[2] * dx + o * 0.6] };
        for (r, row) in art.iter().enumerate() {
            let y = y0 + (7 - r) as f32 * PX;
            if y >= height { continue }
            let px = row.as_bytes();
            let at = |i: usize| px[if mirror { 7 - i } else { i }];
            let mut i = 0;
            while i < 8 {
                let c = at(i);
                let mut n = i + 1;
                while n < 8 && at(n) == c { n += 1 }
                if c != b'.' {
                    let col = cols[(c == b'+') as usize];
                    // só as duas faces do plano
                    cuboid(b, [i as f32 * PX - 0.5, y, -0.004], [n as f32 * PX - 0.5, (y + PX).min(height), 0.004], &tf, &|f, _| (f >= 4).then_some((col, 0)));
                }
                i = n;
            }
        }
    }
}

/// Alga: um desenho por bloco, empilhado e espelhado alternadamente, com a ponta em cima.
fn kelp(b: &mut Batch, base: [f32; 3], len: f32, ph: f32, t: f32) {
    let sway = move |y: f32| kelp_sway(ph, t, y);
    let n = len.ceil() as i32;
    for k in 0..n {
        let top = k == n - 1;
        // o último pedaço termina exatamente na altura que sobrou
        let y0 = if top { (len - 1.0).max(0.0) } else { k as f32 };
        cross(b, base, len, if top { &KELP_TOP } else { &KELP_PX }, [0x5C9A32FF, 0x3F6E28FF], k % 2 == 1, y0, &sway);
    }
}

/// Coral em galhos, cérebro, leque ou tubos; `h` escolhe forma e cor, `room` é a água livre acima.
fn coral(b: &mut Batch, p: [f32; 3], h: u32, room: f32) {
    let col = [0xE8508CFF, 0xF07830FF, 0x9A4FD0FF, 0xE8C83CFF, 0xD83C3CFF, 0x3C8CE0FF][(h >> 8) as usize % 6];
    let size = (0.7 + (h >> 11 & 3) as f32 * 0.15).min(room / 0.9);
    let a = (h >> 16 & 63) as f32 * 0.1;
    // caixa em torno de `p`, em blocos (escalada por `size`)
    let mut bx = |min: [f32; 3], max: [f32; 3], k: f32| {
        let (s, c) = a.sin_cos();
        let tf = |q: [f32; 3]| [p[0] + (q[0] * c - q[2] * s) * size, p[1] + q[1] * size, p[2] + (q[0] * s + q[2] * c) * size];
        cuboid(b, min, max, &tf, &|i, _| Some((shade(col, k * [0.86, 0.86, 0.68, 1.0, 0.78, 0.78][i]), 0)));
    };
    match h % 4 {
        0 => {   // galhos
            bx([-0.07, 0.0, -0.07], [0.07, 0.4, 0.07], 0.85);
            for (x, z, top) in [(0.25, 0.0, 0.7), (-0.22, 0.08, 0.6), (0.04, -0.24, 0.5), (0.0, 0.18, 0.8)] {
                let (x0, x1, z0, z1) = (f32::min(0.0, x), f32::max(0.0, x), f32::min(0.0, z), f32::max(0.0, z));
                bx([x0 - 0.045, 0.25, z0 - 0.045], [x1 + 0.045, 0.34, z1 + 0.045], 0.95);
                bx([x - 0.05, 0.3, z - 0.05], [x + 0.05, top, z + 0.05], 1.0);
                bx([x - 0.065, top, z - 0.065], [x + 0.065, top + 0.08, z + 0.065], 1.2);
            }
        }
        1 => {   // cérebro
            bx([-0.28, 0.0, -0.28], [0.28, 0.12, 0.28], 0.8);
            bx([-0.34, 0.12, -0.34], [0.34, 0.32, 0.34], 1.0);
            bx([-0.26, 0.32, -0.26], [0.26, 0.43, 0.26], 1.1);
            for k in [-0.16, 0.02, 0.18] { bx([-0.22, 0.43, k - 0.03], [0.22, 0.46, k + 0.03], 0.75) }
        }
        2 => {   // leque
            bx([-0.05, 0.0, -0.04], [0.05, 0.2, 0.04], 0.8);
            for (y, w) in [(0.2, 0.16), (0.32, 0.3), (0.44, 0.4), (0.56, 0.36), (0.68, 0.22)] {
                bx([-w, y, -0.025], [w, y + 0.07, 0.025], 1.0 + y * 0.2);
            }
            for x in [-0.2, 0.0, 0.2] { bx([x - 0.02, 0.2, -0.015], [x + 0.02, 0.7, 0.015], 0.8) }
        }
        _ => {   // tubos
            for (x, z, top) in [(0.0, 0.0, 0.55), (0.2, 0.1, 0.35), (-0.18, 0.12, 0.42), (0.05, -0.2, 0.28)] {
                bx([x - 0.08, 0.0, z - 0.08], [x + 0.08, top, z + 0.08], 0.9);
                bx([x - 0.1, top, z - 0.1], [x + 0.1, top + 0.06, z + 0.1], 1.2);
                bx([x - 0.05, top + 0.06, z - 0.05], [x + 0.05, top + 0.062, z + 0.05], 0.4);
            }
        }
    }
}

// Peixes: um por célula de 4×4; apanham e voltam depois de 5 min.
thread_local!(static HURT: std::cell::RefCell<std::collections::HashMap<(i32, i32), (u8, std::time::Instant)>> = Default::default());
const FISH_HP: u8 = 3;
const RESPAWN: std::time::Duration = std::time::Duration::from_secs(300);
fn hurt(cell: (i32, i32)) -> Option<(u8, std::time::Instant)> { HURT.with(|s| s.borrow().get(&cell).copied().filter(|h| h.1.elapsed() < RESPAWN)) }

/// (superfície, fundo) da coluna d’água perto da altura `cy`.
fn water_column(w: &World, x: i32, cy: i32, z: i32) -> Option<(i32, i32)> {
    let at = |y| w.get(BlockPos::new(x, y, z));
    let top = (cy - 20..=cy + 20).rev().find(|&y| at(y) == WATER)?;
    let floor = (top - 32..top).rev().find(|&y| at(y) != WATER)?;
    Some((top, floor))
}
/// Posição e rumo do peixe da célula `(gx, gz)`, se ele está vivo.
fn fish(w: &World, gx: i32, gz: i32, cy: i32, t: f32) -> Option<([f32; 3], f32)> {
    let h = hash(gx, gz, 23);
    if h % 4 != 1 || hurt((gx, gz)).is_some_and(|d| d.0 >= FISH_HP) { return None }
    let (x, z) = (gx * 4 + (h >> 4 & 3) as i32, gz * 4 + (h >> 8 & 3) as i32);
    let (top, floor) = water_column(w, x, cy, z)?;
    let a = t * 0.03 + (h >> 12 & 255) as f32 * 0.1;
    let p = [x as f32 + 0.5 + a.cos() * 0.9, top as f32 - ((top - floor) as f32 * 0.4).min(1.2) + 0.5 + (a * 2.0).sin() * 0.12, z as f32 + 0.5 + a.sin() * 0.9];
    (w.get(BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)) == WATER).then_some((p, a))
}
/// Golpe no peixe mirado (até `reach`): devolve onde pegou e se morreu.
pub(crate) fn strike(w: &World, eye: [f32; 3], dir: [f32; 3], reach: f32, damage: i32, t: f32) -> Option<([f32; 3], bool)> {
    let (cx, cy, cz) = ((eye[0].floor() as i32).div_euclid(4), eye[1].floor() as i32, (eye[2].floor() as i32).div_euclid(4));
    let mut best: Option<(f32, (i32, i32), [f32; 3])> = None;
    for gx in cx - 2..=cx + 2 { for gz in cz - 2..=cz + 2 {
        let Some((p, _)) = fish(w, gx, gz, cy, t) else { continue };
        let Some(d) = crate::chicken::ray_box(eye, dir, [p[0] - 0.35, p[1] - 0.25, p[2] - 0.35], [p[0] + 0.35, p[1] + 0.25, p[2] + 0.35]) else { continue };
        if d < reach && best.map_or(true, |b| d < b.0) { best = Some((d, (gx, gz), p)) }
    } }
    let (_, cell, p) = best?;
    let hits = hurt(cell).map_or(0, |d| d.0).saturating_add(damage.clamp(1, 255) as u8);
    HURT.with(|s| s.borrow_mut().insert(cell, (hits, std::time::Instant::now())));
    Some((p, hits >= FISH_HP))
}

fn water_life(w: &World, eye: [f32; 3], t: f32, b: &mut Batch, light: &dyn Fn([f32; 3]) -> f32) {
    const W: i32 = 4;
    let (cx, cy, cz) = ((eye[0].floor() as i32).div_euclid(W), eye[1].floor() as i32, (eye[2].floor() as i32).div_euclid(W));
    let at = |x, y, z| w.get(BlockPos::new(x, y, z));
    for gx in cx - 6..=cx + 6 { for gz in cz - 6..=cz + 6 {
        let h = hash(gx, gz, 23);
        let (x, z) = (gx * W + (h >> 4 & 3) as i32, gz * W + (h >> 8 & 3) as i32);
        let Some((top, floor)) = water_column(w, x, cy, z) else { continue };
        let depth = top - floor;
        let ph = (h >> 12 & 255) as f32 * 0.1;
        let (first, k_luz) = (b.vertices.len(), light([x as f32 + 0.5, top as f32 + 0.5, z as f32 + 0.5]) * (1.0 - depth.min(16) as f32 * 0.025));
        // recifes: manchas de 20×20 blocos em água de 3 a 20 de fundo
        if h % 4 != 1 && reef(gx, gz, depth) && !(h % 2 == 0 && h >> 24 & 3 == 0) {
            for k in 0..3u32 {
                let q = hash(gx * 3 + k as i32, gz, 91);
                let (cx, cz) = (x + (q >> 20 & 3) as i32 - 1, z + (q >> 22 & 3) as i32 - 1);
                let Some((top, floor)) = water_column(w, cx, cy, cz) else { continue };
                coral(b, [cx as f32 + 0.5, floor as f32 + 1.0, cz as f32 + 0.5], q, (top - floor) as f32 - 0.2);
            }
        } else if h % 4 != 1 {
            let Some(p) = plant(w, gx, gz, cy) else { continue };
            if p.kelp { kelp(b, p.base, p.len, p.ph, t) } else {
                let sway = |y: f32| (t * 0.06 + p.ph).sin() * y * 0.1;
                cross(b, p.base, p.len, &GRASS_PX, [0x57A645FF, 0x35772FFF], h >> 24 & 1 == 0, 0.0, &sway);
            }
        } else if let Some((p, a)) = fish(w, gx, gz, cy, t) {
            let col = [0xF08A30FF, 0x6AA8D8FF, 0xC8C8D0FF, 0xE0C040FF][(h >> 20) as usize % 4];
            // vermelho por um instante quando apanha
            let col = if hurt((gx, gz)).is_some_and(|d| d.1.elapsed().as_millis() < 250) { 0xE02020FF } else { col };
            let yaw = a.sin_cos();
            let tail = (t * 0.6 + ph).sin();
            let (pale, dim) = (mix(col, 0xFFFFFFFF), mix(col, 0x101014FF));
            part(b, p, yaw, [-0.8, -1.1, -1.8], [0.8, 1.4, 1.8], col);
            part(b, p, yaw, [-0.6, -0.8, 1.8], [0.6, 1.0, 3.0], col);   // cabeça afilada
            part(b, p, yaw, [-0.35, -0.5, 3.0], [0.35, 0.4, 3.6], pale);   // boca
            part(b, p, yaw, [-0.65, -1.5, -1.4], [0.65, -1.1, 2.0], pale);   // barriga
            part(b, p, yaw, [-0.82, -0.2, -1.7], [0.82, 0.3, 1.7], dim);   // listra
            part(b, p, yaw, [-0.15, 1.4, -1.4], [0.15, 2.3, 0.8], dim);   // nadadeira dorsal
            part(b, p, yaw, [tail * 0.2 - 0.45, -0.6, -2.8], [tail * 0.2 + 0.45, 0.7, -1.8], col);
            for y in [-1.0f32, 1.0] {   // cauda bifurcada
                part(b, p, yaw, [tail * 0.5 - 0.12, y * 0.6 - 0.6, -3.6], [tail * 0.5 + 0.12, y * 0.6 + 0.6, -2.8], dim);
                part(b, p, yaw, [tail * 0.8 - 0.12, y * 1.3 - 0.5, -4.5], [tail * 0.8 + 0.12, y * 1.3 + 0.5, -3.6], dim);
            }
            for side in [-1.0f32, 1.0] {
                part(b, p, yaw, [side * 0.65 - 0.08, 0.1, 2.0], [side * 0.65 + 0.08, 0.8, 2.6], 0x101418FF);   // olhos
                part(b, p, yaw, [side * 1.1 - 0.35, -0.7, 0.2], [side * 1.1 + 0.35, -0.5, 1.3], dim);   // nadadeira peitoral
            }
        }
        for v in &mut b.vertices[first..] { v.rgba = crate::mesh::shade(v.rgba, k_luz) }
    } }
}

#[cfg(test)]
mod plant_tests {
    use super::*;
    #[test]
    fn kelp_breaks_where_hit() {
        let mut w = World::flat(1);
        let g = (0..).find(|&g| { let h = hash(g, 0, 23); h % 2 == 0 && h >> 24 & 3 == 0 }).unwrap();
        for x in g * 4..g * 4 + 4 { for z in 0..4 { for y in 4..10 { w.set(BlockPos::new(x, y, z), WATER) } } }
        let p = plant(&w, g, 0, 6).unwrap();
        let y = p.len - 0.5;
        let eye = [p.base[0] + kelp_sway(p.ph, 0.0, y) - 2.0, p.base[1] + y, p.base[2] + kelp_sway(p.ph, 0.0, y) * 0.6];
        let (_, drop) = cut_plant(&w, eye, [1.0, 0.0, 0.0], 3.5, 0.0).unwrap();
        assert!(drop);
        assert!(plant(&w, g, 0, 6).unwrap().len < p.len - 0.3);
    }
}

/// A vida do ambiente (~30 mil vértices) é remontada a 60 Hz; nos quadros entre uma e outra, só copia a pronta.
/// Os vértices são em coordenadas do mundo, então virar a câmera não exige refazer nada.
#[derive(Default)]
pub struct Cache { key: ([i32; 3], i64, bool, bool), last: Option<Batch> }

impl Cache {
    pub fn get(&mut self, w: &World, eye: [f32; 3], t: f32, day: u64, rain: bool, light: &dyn Fn([f32; 3]) -> f32) -> Batch {
        // t em ticks (20 por segundo): 3 passos por tick = 60 Hz
        let key = (eye.map(|v| v.floor() as i32), (t * 3.0).floor() as i64, (13000..23000).contains(&day), rain);
        if self.key != key { self.last = None; self.key = key }
        let b = self.last.get_or_insert_with(|| batch(w, eye, t, day, rain, light));
        Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: b.pipeline, vertices: b.vertices.clone(), indices: b.indices.clone(), id: 0 }
    }
}

#[cfg(test)]
mod fish_tests {
    use super::*;
    #[test]
    fn fish_dies_after_three_punches() {
        let mut w = World::flat(1);
        let g = (0..).find(|&g| hash(g, 0, 23) % 4 == 1).unwrap();
        for x in g * 4 - 2..g * 4 + 6 { for z in -2..6 { for y in 4..8 { w.set(BlockPos::new(x, y, z), WATER) } } }
        let (p, _) = fish(&w, g, 0, 6, 0.0).unwrap();
        let eye = [p[0], p[1] + 2.0, p[2]];
        let dead: Vec<bool> = (0..3).map(|_| strike(&w, eye, [0.0, -1.0, 0.0], 3.5, 1, 0.0).unwrap().1).collect();
        assert_eq!(dead, [false, false, true]);
        assert!(fish(&w, g, 0, 6, 0.0).is_none());
    }
}
