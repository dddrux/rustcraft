//! Eco: resíduo de ambiente. Não mexer.
use crate::{anim::Anim, model::cuboid, player::Player, Game};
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

/// true = o jogador acabou de encarar o Eco por 1 s.
pub(crate) fn tick(g: &Game) -> bool {
    if g.guest() { return false }   // quem decide é o anfitrião
    let before = ECO.with(|c| c.borrow().at);
    let seen = ECO.with(|c| {
        let c = &mut *c.borrow_mut();
        let dark = crate::sky::light((g.world.time % 24000) as f32) < 0.3;
        let (p, look) = (g.player.pos, g.player.dir());
        if let Some(at) = c.at {
            let d = [at[0] - p[0], at[1] + 1.7 - (p[1] + g.player.eye_h()), at[2] - p[2]];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.001);
            let facing = (d[0] * look[0] + d[1] * look[1] + d[2] * look[2]) / len;
            // convidados também assustam: vale o mais perto e quem estiver encarando
            let (len, facing) = g.others.values().fold((len, facing), |(near, most), o| {
                let d = [at[0] - o.0[0], at[1] + 1.7 - (o.0[1] + 1.62), at[2] - o.0[2]];
                let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(0.001);
                let (yaw, pitch) = (o.1, o.3);
                let f = (-d[0] * yaw.sin() * pitch.cos() - d[1] * pitch.sin() + d[2] * yaw.cos() * pitch.cos()) / n;
                (near.min(n), most.max(f))
            });
            let gone = c.fades(len, facing, dark);
            let seen = c.held == 20;
            if gone { c.at = None; c.wait = 3600 + c.roll(3600) }
            return seen
        }
        if g.story.done() { return false }   // o sineiro descansou
        // no capítulo dele, a lanterna o atrai
        let called = g.story.stage == crate::story::SEEK && g.player.hotbar.inv.s.iter().any(|s| s.n > 0 && s.id == rc_world::block::LANTERN);
        let test = std::env::var_os("RC_ECO").is_some();   // atalho para testar
        if c.wait > 0 && !test && !called { c.wait -= 1; return false }
        if !dark || g.ticks % (if called { 100 } else { 20 }) != 0 || !test && !called && c.roll(90) != 0 { return false }
        let a = c.roll(6283) as f32 / 1000.0;
        let r = 24.0 + c.roll(16) as f32;
        let (x, z) = ((p[0] + a.cos() * r).floor() as i32, (p[2] + a.sin() * r).floor() as i32);
        let from = p[1] as i32 + 12;
        let ground = (from - 28..=from).rev().find(|&y| g.world.get(BlockPos::new(x, y, z)) != 0);
        // precisa de chão e de dois blocos livres em cima
        let eye = [p[0], p[1] + g.player.eye_h(), p[2]];
        // o rosto precisa estar à vista (sem morro nem parede na frente)
        let visible = |y: i32| { let head = [x as f32 + 0.5, y as f32 + 2.7, z as f32 + 0.5]; (1..100).all(|i| { let k = i as f32 / 100.0; let q: [i32; 3] = std::array::from_fn(|j| (eye[j] + (head[j] - eye[j]) * k).floor() as i32); g.world.get(BlockPos::new(q[0], q[1], q[2])) == 0 }) };
        if let Some(y) = ground.filter(|&y| y < from - 1 && g.world.get(BlockPos::new(x, y + 2, z)) == 0 && visible(y)) {
            (c.at, c.age, c.held) = (Some([x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5]), 0, 0);
        }
        false
    });
    ring(g, before);
    seen
}

/// Apareceu agora: uma badalada ao longe.
fn ring(g: &Game, before: Option<[f32; 3]>) {
    if let (None, Some(at), Some(s)) = (before, ECO.with(|c| c.borrow().at), &g.sounds) { s.bell((at[0] - g.player.pos[0]).hypot(at[2] - g.player.pos[2])) }
}
/// Linha `E x y z` (anfitrião → convidado); `E` sozinho = sumiu.
pub(crate) fn net_line() -> String { ECO.with(|c| c.borrow().at).map_or("E".into(), |p| format!("E {} {} {}", p[0], p[1], p[2])) }
pub(crate) fn apply_net(g: &Game, w: &[&str]) {
    let at = match *w {
        ["E", x, y, z] => match [x, y, z].map(|v| v.parse::<f32>().ok().filter(|v| v.is_finite())) { [Some(x), Some(y), Some(z)] => Some([x, y, z]), _ => return },
        ["E"] => None,
        _ => return,
    };
    let before = ECO.with(|c| std::mem::replace(&mut c.borrow_mut().at, at));
    ring(g, before);
}
pub(crate) fn reset() { ECO.with(|c| c.borrow_mut().at = None) }

/// O modelo do jogador, sempre de frente para quem olha, com os olhos brancos.
pub(crate) fn draw(eye: [f32; 3], out: &mut Vec<Batch>) {
    let Some(at) = ECO.with(|c| c.borrow().at) else { return };
    let yaw = (at[0] - eye[0]).atan2(eye[2] - at[2]);
    let mut p = Player::default();
    (p.pos, p.prev, p.cam, p.yaw) = (at, at, at, yaw);
    let pose = Anim::new(&p).at(0.0);
    out.push(crate::skin::with(crate::skin::eco(), || crate::model::player(&p, &pose, false)));
    out.push(eyes(at, yaw));
}

/// Os mesmos pixels brancos repetidos no passe translúcido: não escurecem nem somem na névoa.
fn eyes(at: [f32; 3], yaw: f32) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
    const PX: f32 = 0.0625 * 0.9375;   // 1 pixel do modelo do jogador
    let (s, c) = yaw.sin_cos();
    // x para o lado, z para a frente do rosto
    let tf = |v: [f32; 3]| [at[0] + v[0] * c - v[2] * s, at[1] + v[1], at[2] + v[0] * s + v[2] * c];
    for x in [-3.0, 1.0] {
        cuboid(&mut b, [x * PX, 26.0 * PX, 4.02 * PX], [(x + 2.0) * PX, 28.0 * PX, 4.06 * PX], &tf, &|_, _| Some((0xFFFF_FFFF, 0)));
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
