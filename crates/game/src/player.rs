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
const STEP: f32 = 0.6;   // altura de degrau automático

/// Jogador: posição dos pés, olhar (radianos), hotbar e progresso de quebra.
/// Movimento em TICKS de 50 ms como no vanilla 1.12.2: `vel` em blocos/tick; `prev`/`cam` servem à interpolação de câmera.
pub struct Player { pub pos: [f32; 3], pub prev: [f32; 3], pub cam: [f32; 3], pub yaw: f32, pub pitch: f32, pub hotbar: Hotbar, breaking: Option<(BlockPos, u32)>,
    pub vel: [f32; 3], pub ground: bool, pub flying: bool, pub sprint: bool, jump_cd: u8, hcol: bool }
impl Default for Player { fn default() -> Self { Self { pos: [0.5, 4.0, 0.5], prev: [0.5, 4.0, 0.5], cam: [0.5, 4.0, 0.5], yaw: 0.0, pitch: 0.0, hotbar: Hotbar::default(), breaking: None, vel: [0.0; 3], ground: false, flying: false, sprint: false, jump_cd: 0, hcol: false } } }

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
    /// Olho da câmera (posição interpolada entre ticks).
    pub fn eye(&self) -> [f32; 3] { [self.cam[0], self.cam[1] + EYE, self.cam[2]] }
    /// `alpha` 0..1 = fração do tick atual já decorrida: câmera suave a qualquer FPS.
    pub fn set_cam(&mut self, alpha: f32) { self.cam = std::array::from_fn(|i| self.prev[i] + (self.pos[i] - self.prev[i]) * alpha) }
    /// Caixa 0.6×1.8×0.6 (pés em `pos`) intersecta algum bloco opaco?
    fn solid(w: &World, bl: &Blocks, p: [f32; 3]) -> bool {
        let (lo, hi) = (Self::LO, Self::HI);
        let r = |a: usize| ((p[a] + lo[a]).floor() as i32)..=((p[a] + hi[a] - 1e-4).floor() as i32);
        r(0).any(|x| r(1).any(|y| r(2).any(|z| bl.get(w.get(BlockPos::new(x, y, z))).opaque)))
    }
    const LO: [f32; 3] = [-0.3, 0.0, -0.3];
    const HI: [f32; 3] = [0.3, 1.8, 0.3];
    /// Move o corpo no eixo `a` por `s`, parando na face do bloco (passos de 0.25 p/ não atravessar). true = bateu.
    fn mv(&mut self, w: &World, bl: &Blocks, a: usize, s: f32) -> bool {
        if s == 0.0 { return false }
        let n = (s.abs() / 0.25).ceil() as i32; let st = s / n as f32;
        for _ in 0..n {
            let mut q = self.pos; q[a] += st;
            if !Self::solid(w, bl, q) { self.pos = q; continue }
            self.pos[a] = if st > 0.0 { (self.pos[a] + Self::HI[a] + st).floor() - Self::HI[a] - 1e-3 } else { (self.pos[a] + Self::LO[a] + st).floor() + 1.0 - Self::LO[a] + 1e-3 };
            return true;
        }
        false
    }
    /// 1 tick de física (20/s), mesmas constantes do vanilla 1.12.2: gravidade 0.08 e arrasto 0.98, pulo 0.42 (1.25 bloco),
    /// atrito 0.6·0.91 no chão e 0.91 no ar, aceleração 0.1 (corre ×1.3; ar 0.02/0.026), degrau 0.6, pulo a cada 10 ticks.
    /// Teclas: WASD, Espaço pula/sobe, Shift agacha/desce, Ctrl corre, F alterna voo.
    pub fn tick_move(&mut self, w: &World, bl: &Blocks, k: &[bool; 256]) {
        self.prev = self.pos;
        let g = |c: usize| k[c] as i32 as f32;
        let sneak = g(16) > 0.0 && !self.flying;
        let (mut fw, mut st) = (g(87) - g(83), g(68) - g(65));
        if sneak { fw *= 0.3; st *= 0.3 }
        if fw <= 0.0 || sneak || self.hcol { self.sprint = false } else if g(17) > 0.0 { self.sprint = true }
        let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
        for v in &mut self.vel { if v.abs() < 0.003 { *v = 0.0 } }
        self.jump_cd = self.jump_cd.saturating_sub(1);
        if self.flying { self.vel[1] += (g(32) - g(16)) * 0.15 }
        else if g(32) > 0.0 && self.ground && self.jump_cd == 0 {
            self.vel[1] = 0.42; self.jump_cd = 10;
            if self.sprint { self.vel[0] -= sy * 0.2; self.vel[2] += cy * 0.2 }
        }
        // aceleração relativa ao olhar (entrada ×0.98, normalizada se > 1)
        let (fw, st) = (fw * 0.98, st * 0.98);
        let f4 = if self.ground { 0.546 } else { 0.91 };
        let fr = if self.ground { 0.1 * if self.sprint { 1.3 } else { 1.0 } } else if self.flying { 0.05 * if self.sprint { 2.0 } else { 1.0 } } else if self.sprint { 0.026 } else { 0.02 };
        let l = (fw * fw + st * st).sqrt();
        if l >= 0.01 { let k = fr / l.max(1.0); self.vel[0] += (-sy * fw - cy * st) * k; self.vel[2] += (cy * fw - sy * st) * k }
        // colisão: y, depois x e z; se bateu de lado no chão (ou caindo) tenta subir degrau de 0.6
        let (d, was) = (self.vel, self.ground);
        let vy = d[1];
        let by = self.mv(w, bl, 1, d[1]);
        let after_y = self.pos;
        let (bx, bz) = (self.mv(w, bl, 0, d[0]), self.mv(w, bl, 2, d[2]));
        let (mut hit, mut gr) = ([bx, by, bz], by && vy < 0.0);
        if (bx || bz) && (was || gr) {
            let (plain, h2) = (self.pos, |p: [f32; 3]| (p[0] - after_y[0]).powi(2) + (p[2] - after_y[2]).powi(2));
            self.pos = after_y;
            self.mv(w, bl, 1, STEP);
            let (sx, sz) = (self.mv(w, bl, 0, d[0]), self.mv(w, bl, 2, d[2]));
            let down = self.mv(w, bl, 1, -STEP);
            if h2(self.pos) > h2(plain) { hit = [sx, false, sz]; gr = down || gr } else { self.pos = plain }
        }
        self.ground = gr; self.hcol = hit[0] || hit[2];
        for a in 0..3 { if hit[a] { self.vel[a] = 0.0 } }
        if self.flying { self.vel[1] *= 0.6; if gr && vy < 0.0 { self.flying = false } } else { self.vel[1] = (self.vel[1] - 0.08) * 0.98 }
        self.vel[0] *= f4; self.vel[2] *= f4;
        if self.pos[1] < -64.0 { self.pos = [0.5, 80.0, 0.5]; self.prev = self.pos; self.vel = [0.0; 3] }
    }
    /// Matriz projeção×visão (linhas; clip = M·p). Visão: x direita, y cima, z frente; z de 0 (near) a 1 (far).
    pub fn view_proj(&self, aspect: f32) -> [[f32; 4]; 4] { Self::view_proj_from(aspect, self.eye(), self.yaw, self.pitch) }
    /// Base da câmera [direita, cima, frente] (mundo) para yaw/pitch.
    pub fn basis(yaw: f32, pitch: f32) -> [[f32; 3]; 3] {
        let (sy, cy, sp, cp) = (yaw.sin(), yaw.cos(), pitch.sin(), pitch.cos());
        let (f, r) = ([-sy * cp, -sp, cy * cp], [-cy, 0.0, -sy]);
        [r, [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]], f]
    }
    /// Projeção×visão para uma câmera qualquer (1ª pessoa ou 3ª pessoa).
    pub fn view_proj_from(aspect: f32, e: [f32; 3], yaw: f32, pitch: f32) -> [[f32; 4]; 4] {
        let [r, u, f] = Self::basis(yaw, pitch);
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
