//! Luz de tocha com sombra (Shaders 16x): grade 64×32×64 do que barra a luz em volta da câmera, as tochas dentro dela
//! e as caixas dos mobs. A grade é refeita 2 fatias por quadro (tudo de uma vez quando a origem muda).
use rc_core::BlockPos;
use rc_gfx::Lamps;
use rc_world::{block::{is_leaves, is_shaped, is_torch}, Blocks, World};

#[derive(Default)]
pub struct Grid { org: Option<[i32; 3]>, next: usize, torches: [Vec<[f32; 3]>; 32] }

impl Grid {
    pub fn clear(&mut self) { self.org = None }
    /// Atualiza a grade no backend e devolve as 6 tochas mais perto de `eye`.
    pub fn update(&mut self, w: &World, bl: &Blocks, gfx: &mut dyn rc_gfx::Backend, eye: [f32; 3]) -> Lamps {
        let snap = |v: f32, half: f32, step: i32| ((v - half).floor() as i32).div_euclid(step) * step;
        let org = [snap(eye[0], 28.0, 8), snap(eye[1], 14.0, 4), snap(eye[2], 28.0, 8)];
        let n = if self.org != Some(org) { self.org = Some(org); self.next = 0; 32 } else { 2 };
        for _ in 0..n {
            let s = self.next;
            self.next = (s + 1) % 32;
            let mut px = vec![0u8; 64 * 64 * 4];
            self.torches[s].clear();
            let y = org[1] + s as i32;
            if (0..256).contains(&y) {
                for (i, p) in px.chunks_exact_mut(4).enumerate() {
                    let (x, z) = (org[0] + (i % 64) as i32, org[2] + (i / 64) as i32);
                    let id = w.get(BlockPos::new(x, y, z));
                    if id == 0 { continue }
                    if is_torch(id) || id == rc_world::block::STREET_LAMP || id == rc_world::block::LAMP_ON || rc_world::block::is_lumi(id) { self.torches[s].push([x as f32 + 0.5, y as f32 + 0.6, z as f32 + 0.5]) }
                    else if id == rc_world::block::WATER { p[3] = 16 }   // marca para as cáusticas; nenhum raio para nela
                    else if rc_world::block::is_glass(id) {}
                    else if is_shaped(id) { p[3] = 64 }   // laje/escada: a tocha passa, o sol confia no mapa de alturas
                    else if bl.get(id).opaque || is_leaves(id) { p.fill(255) }
                }
            }
            gfx.shadow_voxels(s, &px);
        }
        let mut list: Vec<[f32; 3]> = self.torches.iter().flatten().copied().collect();
        nearest(&mut list, eye, |p| *p);
        Lamps { org: org.map(|v| v as f32), list, bodies: vec![] }
    }
}

/// Fica só com os 6 mais perto de `eye`.
pub fn nearest<T>(v: &mut Vec<T>, eye: [f32; 3], at: impl Fn(&T) -> [f32; 3]) {
    let d = |t: &T| { let p = at(t); (0..3).map(|i| (p[i] - eye[i]).powi(2)).sum::<f32>() };
    v.sort_by(|a, b| d(a).total_cmp(&d(b)));
    v.truncate(6);
}
