//! Eco: resíduo de ambiente. Não mexer.
use crate::{model::cuboid, Game};
use rc_gfx::{Batch, Pipeline};
use rc_core::BlockPos;
use std::cell::RefCell;

#[derive(Default)]
struct Eco { at: Option<[f32; 3]>, age: u32, held: u32, wait: u32, seed: u32 }

thread_local!(static ECO: RefCell<Eco> = RefCell::new(Eco { wait: 2400, seed: 0x6D2B_79F5, ..Default::default() }));

impl Eco {
    fn roll(&mut self, n: u32) -> u32 { self.seed ^= self.seed << 13; self.seed ^= self.seed >> 17; self.seed ^= self.seed << 5; self.seed % n }
    /// Some se chegarem perto, se for encarado por 1,5 s, se demorar demais ou se clarear.
    fn fades(&mut self, dist: f32, facing: f32, dark: bool) -> bool {
        self.age += 1;
        self.held = if facing > 0.985 { self.held + 1 } else { 0 };
        !dark || dist < 14.0 || dist > 64.0 || self.held > 30 || self.age > 600
    }
}

pub(crate) fn tick(g: &Game) {
    ECO.with(|c| {
        let c = &mut *c.borrow_mut();
        let dark = crate::sky::light((g.world.time % 24000) as f32) < 0.3;
        let (p, look) = (g.player.pos, g.player.dir());
        if let Some(at) = c.at {
            let d = [at[0] - p[0], at[1] + 1.7 - (p[1] + g.player.eye_h()), at[2] - p[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.001);
            let facing = (d[0] * look[0] + d[1] * look[1] + d[2] * look[2]) / len;
            if c.fades(len, facing, dark) { c.at = None; c.wait = 3600 + c.roll(3600) }
            return
        }
        let test = std::env::var_os("RC_ECO").is_some();   // atalho para testar
        if c.wait > 0 && !test { c.wait -= 1; return }
        if !dark || g.ticks % 20 != 0 || !test && c.roll(90) != 0 { return }
        let a = c.roll(6283) as f32 / 1000.0;
        let r = 24.0 + c.roll(16) as f32;
        let (x, z) = ((p[0] + a.cos() * r).floor() as i32, (p[2] + a.sin() * r).floor() as i32);
        let from = p[1] as i32 + 12;
        let ground = (from - 28..=from).rev().find(|&y| g.world.get(BlockPos::new(x, y, z)) != 0);
        // precisa de chão e de dois blocos livres em cima
        if let Some(y) = ground.filter(|&y| y < from - 1 && g.world.get(BlockPos::new(x, y + 2, z)) == 0) {
            (c.at, c.age, c.held) = (Some([x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5]), 0, 0);
        }
    })
}

/// Sempre de frente para quem olha. No passe translúcido não escurece nem some na névoa: os olhos brilham.
pub(crate) fn draw(eye: [f32; 3], out: &mut Vec<Batch>) {
    let Some(at) = ECO.with(|c| c.borrow().at) else { return };
    out.push(figure(at, eye));
}

fn figure(at: [f32; 3], eye: [f32; 3]) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    let (dx, dz) = (eye[0] - at[0], eye[2] - at[2]);
    let n = dx.hypot(dz).max(0.001);
    let (s, c) = (dx / n, dz / n);
    let tf = |v: [f32; 3]| [at[0] + v[0] * c + v[2] * s, at[1] + v[1], at[2] - v[0] * s + v[2] * c];
    let mut part = |min: [f32; 3], max: [f32; 3], col: u32| cuboid(&mut b, min, max, &tf, &|_, _| Some((col, 0)));
    const BLACK: u32 = 0x0000_00FF;
    for x in [-0.25, 0.01] { part([x, 0.0, -0.11], [x + 0.24, 0.85, 0.11], BLACK) }   // pernas
    part([-0.27, 0.85, -0.13], [0.27, 1.6, 0.13], BLACK);
    for x in [-0.48, 0.29] { part([x, 0.55, -0.09], [x + 0.19, 1.58, 0.09], BLACK) }   // braços compridos
    part([-0.25, 1.6, -0.25], [0.25, 2.1, 0.25], BLACK);
    for x in [-0.18, 0.06] {
        part([x - 0.05, 1.79, 0.255], [x + 0.17, 1.95, 0.257], 0xFFFF_FF38);   // halo
        part([x, 1.84, 0.26], [x + 0.12, 1.90, 0.264], 0xFFFF_FFFF);
    }
    b
}

#[cfg(test)]
mod tests {
    #[test]
    fn fades_when_watched_or_near() {
        let mut e = super::Eco::default();
        assert!(!e.fades(30.0, 0.0, true) && e.fades(10.0, 0.0, true) && e.fades(30.0, 0.0, false));
        assert_eq!((0..40).position(|_| e.fades(30.0, 1.0, true)), Some(30));
    }
}
