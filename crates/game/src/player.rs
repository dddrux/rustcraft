use rc_world::{block::*, Hit, World};
use rc_core::BlockPos;

/// Hotbar: 9 slots com ids de bloco. (Itens/quantidade: patch futuro.)
pub struct Hotbar { pub slots: [u16; 9], pub sel: usize }
impl Default for Hotbar { fn default() -> Self { Self { slots: [STONE, DIRT, GRASS, COBBLE, PLANKS, 0, 0, 0, 0], sel: 0 } } }
impl Hotbar {
    pub fn select(&mut self, i: usize) { self.sel = i.min(8) }
    pub fn scroll(&mut self, d: i32) { self.sel = (self.sel as i32 - d.signum()).rem_euclid(9) as usize }
    pub fn held(&self) -> u16 { self.slots[self.sel] }
}

const EYE: f32 = 1.62;
const REACH: f32 = 5.0;

/// Jogador: posição dos pés, olhar (radianos), hotbar e progresso de quebra.
pub struct Player { pub pos: [f32; 3], pub yaw: f32, pub pitch: f32, pub hotbar: Hotbar, breaking: Option<(BlockPos, u32)>, pub vel: [f32; 3], pub ground: bool, pub flying: bool }
impl Default for Player { fn default() -> Self { Self { pos: [0.5, 4.0, 0.5], yaw: 0.0, pitch: 0.0, hotbar: Hotbar::default(), breaking: None, vel: [0.0; 3], ground: false, flying: false } } }

impl Player {
    pub fn look(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * 0.0018;
        self.pitch = (self.pitch + dy * 0.0018).clamp(-1.5707, 1.5707);
    }
    /// Direção do olhar, convenção Minecraft (yaw 0 = +Z).
    pub fn dir(&self) -> [f32; 3] {
        let (sy, cy, sp, cp) = (self.yaw.sin(), self.yaw.cos(), self.pitch.sin(), self.pitch.cos());
        [-sy * cp, -sp, cy * cp]
    }
    pub fn target(&self, w: &World) -> Option<Hit> {
        w.raycast([self.pos[0], self.pos[1] + EYE, self.pos[2]], self.dir(), REACH)
    }
    /// 1 tick de "botão esquerdo". Tempo de quebra = dureza*30 ticks (mão nua). Retorna true se quebrou.
    pub fn tick_break(&mut self, w: &mut World, blocks: &Blocks, attack: bool) -> bool {
        let Some(h) = self.target(w).filter(|_| attack) else { self.breaking = None; return false };
        let hard = blocks.get(w.get(h.pos)).hardness;
        if hard < 0.0 { return false }
        let n = match self.breaking { Some((p, n)) if p == h.pos => n + 1, _ => 1 };
        if n >= ((hard * 30.0).round() as u32).max(1) { w.set(h.pos, AIR); self.breaking = None; true }
        else { self.breaking = Some((h.pos, n)); false }
    }
    /// Botão direito: coloca o bloco da mão na face atingida (não dentro do próprio corpo).
    pub fn place(&self, w: &mut World) -> bool {
        let (Some(h), id) = (self.target(w), self.hotbar.held()) else { return false };
        let feet = BlockPos::new(self.pos[0].floor() as i32, self.pos[1].floor() as i32, self.pos[2].floor() as i32);
        let body = h.prev == feet || h.prev == BlockPos::new(feet.x, feet.y + 1, feet.z);
        if id == AIR || body { return false }
        w.set(h.prev, id); true
    }
}

impl Player {
    pub fn eye(&self) -> [f32; 3] { [self.pos[0], self.pos[1] + EYE, self.pos[2]] }
    /// Caixa 0.6×1.8×0.6 (pés em `pos`) intersecta algum bloco opaco?
    fn solid(w: &World, bl: &Blocks, p: [f32; 3]) -> bool {
        let (lo, hi) = (Self::LO, Self::HI);
        let r = |a: usize| ((p[a] + lo[a]).floor() as i32)..=((p[a] + hi[a] - 1e-4).floor() as i32);
        r(0).any(|x| r(1).any(|y| r(2).any(|z| bl.get(w.get(BlockPos::new(x, y, z))).opaque)))
    }
    const LO: [f32; 3] = [-0.3, 0.0, -0.3];
    const HI: [f32; 3] = [0.3, 1.8, 0.3];
    /// Física por quadro: gravidade, pulo (Espaço), colisão AABB por eixo. F alterna voo; Ctrl corre.
    pub fn update(&mut self, w: &World, bl: &Blocks, k: &[bool; 256], dt: f32) {
        let dt = dt.min(0.05);
        let g = |c: usize| k[c] as i32 as f32;
        let (fw, st) = (g(87) - g(83), g(68) - g(65));
        let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
        let (mut mx, mut mz) = (-sy * fw - cy * st, cy * fw - sy * st);
        let l = (mx * mx + mz * mz).sqrt(); if l > 1.0 { mx /= l; mz /= l }
        let sp = if self.flying { 11.0 } else { 4.3 } * (1.0 + 0.6 * g(17));
        self.vel[0] = mx * sp; self.vel[2] = mz * sp;
        if self.flying { self.vel[1] = (g(32) - g(16)) * sp }
        else {
            self.vel[1] = (self.vel[1] - 32.0 * dt).max(-78.0);
            if g(32) > 0.0 && self.ground { self.vel[1] = 9.0 }
        }
        self.ground = false;
        let d = self.vel.map(|v| v * dt);
        let n = (d.iter().fold(0f32, |m, v| m.max(v.abs())) / 0.25).ceil().max(1.0) as i32;
        for _ in 0..n { for a in 0..3 {
            let s = d[a] / n as f32;
            if s == 0.0 { continue }
            let mut q = self.pos; q[a] += s;
            if !Self::solid(w, bl, q) { self.pos = q; continue }
            // encosta na face do bloco
            self.pos[a] = if s > 0.0 { (self.pos[a] + Self::HI[a] + s).floor() - Self::HI[a] - 1e-3 }
                          else { (self.pos[a] + Self::LO[a] + s).floor() + 1.0 - Self::LO[a] + 1e-3 };
            if a == 1 { if s < 0.0 { self.ground = true } self.vel[1] = 0.0 }
        } }
        if self.pos[1] < -64.0 { self.pos = [0.5, 80.0, 0.5]; self.vel = [0.0; 3] }
    }
    /// Matriz projeção×visão (linhas; clip = M·p). Visão: x direita, y cima, z frente; z de 0 (near) a 1 (far).
    pub fn view_proj(&self, aspect: f32) -> [[f32; 4]; 4] {
        let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
        let (f, r) = (self.dir(), [-cy, 0.0, -sy]);
        let u = [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]];
        let e = [self.pos[0], self.pos[1] + EYE, self.pos[2]];
        let d = |a: [f32; 3]| -(a[0] * e[0] + a[1] * e[1] + a[2] * e[2]);
        let t = 1.0 / (70f32.to_radians() / 2.0).tan();
        let (n, fa) = (0.05, 512.0);
        let (a, b, tx) = (fa / (fa - n), -fa * n / (fa - n), t / aspect);
        [[r[0] * tx, r[1] * tx, r[2] * tx, d(r) * tx],
         [u[0] * t, u[1] * t, u[2] * t, d(u) * t],
         [f[0] * a, f[1] * a, f[2] * a, d(f) * a + b],
         [f[0], f[1], f[2], d(f)]]
    }
}
