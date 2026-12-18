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
pub struct Player { pub pos: [f32; 3], pub yaw: f32, pub pitch: f32, pub hotbar: Hotbar, breaking: Option<(BlockPos, u32)> }
impl Default for Player { fn default() -> Self { Self { pos: [0.5, 4.0, 0.5], yaw: 0.0, pitch: 0.0, hotbar: Hotbar::default(), breaking: None } } }

impl Player {
    pub fn look(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * 0.0025;
        self.pitch = (self.pitch + dy * 0.0025).clamp(-1.5707, 1.5707);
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
