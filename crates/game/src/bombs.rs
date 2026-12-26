//! Explosivos extras, com reação em cadeia. No máximo `PER_TICK` detonações por tick para não travar.
use crate::{blockfx::cube, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::block::*;
use std::cell::RefCell;

const PER_TICK: usize = 3;
const MAX: usize = 96;

struct Armed { p: BlockPos, id: u16, t: u32, dir: [i32; 2], light: [u32; 6] }
/// Efeito em andamento: perfuradora/túnel avançam em passos; buraco negro suga.
struct Job { p: BlockPos, kind: u16, step: i32, dir: [i32; 3] }
struct Frag { pos: [f32; 3], vel: [f32; 3] }
#[derive(Default)]
pub(crate) struct State { armed: Vec<Armed>, jobs: Vec<Job>, frags: Vec<Frag> }

fn center(p: BlockPos) -> [f32; 3] { [p.x as f32 + 0.5, p.y as f32 + 0.5, p.z as f32 + 0.5] }
fn cell(p: [f32; 3]) -> BlockPos { BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32) }

impl Game {
    /// Acende o explosivo em `p`; `fuse` 0 = pavio normal.
    pub(crate) fn arm(&mut self, p: BlockPos, id: u16, fuse: u32) {
        if self.bombs.armed.len() >= MAX { return }
        let d = self.player.dir();
        let dir = if d[0].abs() > d[2].abs() { [d[0].signum() as i32, 0] } else { [0, d[2].signum() as i32] };
        let light = crate::mesh::face_light(&self.world, &self.blocks, p);
        let light = [light.into_iter().max().unwrap_or(0); 6];
        self.world.set(p, AIR);
        self.bombs.armed.push(Armed { p, id, t: if fuse == 0 { 45 } else { fuse }, dir, light });
    }

    /// Esfera de destruição: destroços, dano e reação em cadeia.
    fn boom(&mut self, c: BlockPos, r: f32, loud: bool) {
        let chain = RefCell::new(vec![]);
        let debris = RefCell::new(vec![]);
        self.world.blast(c, 0.0, r, |p, id, d| {
            if id == BEDROCK { return None }
            if is_bomb(id) || id == NUKE { chain.borrow_mut().push((p, id)); return None }
            if d > r * 0.6 && (p.x * 7 + p.y * 13 + p.z * 3).rem_euclid(11) == 0 { debris.borrow_mut().push((p, id)) }
            Some(AIR)
        });
        for (i, (p, id)) in chain.into_inner().into_iter().enumerate() {
            // a nuclear só é acesa pelo isqueiro
            if id != NUKE { self.arm(p, id, 6 + (i as u32 % 5) * 3) }
        }
        let o = center(c);
        for (p, id) in debris.into_inner().into_iter().take(14) {
            let q = center(p);
            let v: [f32; 3] = std::array::from_fn(|k| (q[k] - o[k]) / r * 0.55);
            self.debris(id, q, [v[0], v[1].abs() + 0.3, v[2]]);
        }
        for i in 0..36u32 {
            let (a, k) = (i as f32 * 2.4, (i % 6) as f32 / 6.0);
            let color = [0xFFF0A0FF, 0xFF8020FF, 0x504848FF][i as usize % 3];
            self.particle(o, [a.cos() * (0.15 + k * 0.3), k * 0.5 - 0.1, a.sin() * (0.15 + k * 0.3)], 12 + i % 14, color, 0.12 + k * 0.2, 0.01);
        }
        let dist = |q: [f32; 3]| (0..3).map(|i| (q[i] - o[i]).powi(2)).sum::<f32>().sqrt();
        let hit = r + 2.0;
        self.zombies.retain(|z| dist(z.body.pos) > hit);
        self.people.retain(|h| dist(h.body.pos) > hit);
        for a in &mut self.chickens { if dist(a.pos) < hit { a.hit([a.pos[0] - o[0], a.pos[2] - o[2]], 100); } }
        let d = dist(self.player.pos);
        let k = (1.0 - d / (r * 2.0)).max(0.0);
        if k > 0.0 {
            self.player.damage((k * r * 2.5) as i32);
            for i in [0, 2] { self.player.vel[i] += (self.player.pos[i] - o[i]) / d.max(1.0) * k }
            self.player.vel[1] += k * 0.6;
        }
        if loud { if let Some(s) = &self.sounds { s.boom((1.0 - d / 90.0).clamp(0.15, 0.8)) } }
    }

    fn set_off(&mut self, a: Armed) {
        match a.id - BOMB0 {
            0 => self.boom(a.p, 5.0, true),
            1 => {
                self.boom(a.p, 3.0, true);
                let o = center(a.p);
                for i in 0..8 {
                    let ang = i as f32 * std::f32::consts::TAU / 8.0;
                    let s = if i % 2 == 0 { 0.35 } else { 0.55 };
                    self.bombs.frags.push(Frag { pos: [o[0], o[1] + 1.0, o[2]], vel: [ang.cos() * s, 0.8, ang.sin() * s] });
                }
            }
            2 => self.bombs.jobs.push(Job { p: a.p, kind: 2, step: 0, dir: [0, -3, 0] }),
            3 => self.bombs.jobs.push(Job { p: a.p, kind: 3, step: 0, dir: [a.dir[0] * 3, 0, a.dir[1] * 3] }),
            _ => self.bombs.jobs.push(Job { p: a.p, kind: 4, step: 0, dir: [0; 3] }),
        }
    }

    /// Buraco negro: arranca uma casca por vez e puxa tudo para o centro.
    fn suck(&mut self, c: BlockPos, step: i32) {
        let o = center(c);
        if step % 4 == 0 {
            let (r0, r1) = ((step / 4) as f32, (step / 4 + 1) as f32);
            let taken = RefCell::new(vec![]);
            self.world.blast(c, r0, r1, |p, id, _| {
                if id == BEDROCK || is_bomb(id) { return None }
                if (p.x * 5 + p.y * 11 + p.z * 7).rem_euclid(13) == 0 { taken.borrow_mut().push((p, id)) }
                Some(AIR)
            });
            for (p, id) in taken.into_inner().into_iter().take(8) {
                let q = center(p);
                // a gravidade dos pedaços é compensada no impulso para cima
                self.debris(id, q, std::array::from_fn(|k| (o[k] - q[k]) * 0.09 + if k == 1 { 0.3 } else { 0.0 }));
            }
        }
        for i in 0..6 {
            let a = (step * 6 + i) as f32 * 1.3;
            let q = [o[0] + a.cos() * 4.0, o[1] + (a * 0.7).sin() * 2.0, o[2] + a.sin() * 4.0];
            self.particle(q, std::array::from_fn(|k| (o[k] - q[k]) * 0.1), 10, if i % 2 == 0 { 0xC060FFFF } else { 0x180828FF }, 0.15, 0.0);
        }
        let d: f32 = (0..3).map(|k| (o[k] - self.player.pos[k]).powi(2)).sum::<f32>().sqrt();
        if d < 20.0 { for k in 0..3 { self.player.vel[k] += (o[k] - self.player.pos[k]) / d.max(1.0) * 0.06 } }
    }

    pub(crate) fn tick_bombs(&mut self) {
        let mut ready = vec![];
        let mut i = 0;
        while i < self.bombs.armed.len() {
            let a = &mut self.bombs.armed[i];
            a.t = a.t.saturating_sub(1);
            if a.t == 0 && ready.len() < PER_TICK { ready.push(self.bombs.armed.remove(i)) } else { i += 1 }
        }
        for a in ready { self.set_off(a) }

        let mut jobs = std::mem::take(&mut self.bombs.jobs);
        jobs.retain_mut(|j| {
            let s = j.step;
            j.step += 1;
            match j.kind {
                4 => {
                    if s < 40 { self.suck(j.p, s); true } else { self.boom(j.p, 6.0, true); false }
                }
                _ => {
                    if s % 2 != 0 { return true }
                    let n = s / 2;
                    let q = BlockPos::new(j.p.x + j.dir[0] * n, j.p.y + j.dir[1] * n, j.p.z + j.dir[2] * n);
                    if q.y < 2 { return false }
                    self.boom(q, if j.kind == 2 { 3.2 } else { 3.0 }, n % 3 == 0);
                    n < 15
                }
            }
        });
        jobs.append(&mut self.bombs.jobs);
        self.bombs.jobs = jobs;

        let mut hits = vec![];
        let mut i = 0;
        while i < self.bombs.frags.len() {
            let f = &mut self.bombs.frags[i];
            f.vel[1] -= 0.06;
            for k in 0..3 { f.pos[k] += f.vel[k] }
            let (p, falling) = (f.pos, f.vel[1] < 0.0);
            if (p[1] < 1.0 || falling && self.world.get(cell(p)) != AIR) && hits.len() < PER_TICK { hits.push(cell(p)); self.bombs.frags.remove(i); continue }
            self.particle(p, [0.0; 3], 6, 0xFFC040FF, 0.14, 0.0);
            i += 1;
        }
        for p in hits { self.boom(p, 3.0, true) }
    }

    /// Explosivos acesos: piscam e incham antes de estourar.
    pub(crate) fn bomb_batch(&self) -> Option<Batch> {
        if self.bombs.armed.is_empty() { return None }
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        for a in &self.bombs.armed {
            let flash = (a.t / 4) % 2 == 0;
            let swell = 1.0 + (1.0 - (a.t as f32 - self.alpha) / 10.0).clamp(0.0, 1.0) * 0.3;
            let light = if flash { [u32::MAX; 6] } else { a.light };
            cube(&mut b, self.blocks.get(a.id).tex, 0, &light, center(a.p), [swell * if flash { 1.04 } else { 1.0 }; 3], [0.0; 2], [0.0; 3], [1.0; 3]);
        }
        Some(b)
    }
}
