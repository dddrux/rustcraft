//! Animações de bloco: ao colocar ele surge e assenta; ao quebrar se parte em pedaços 3D com a própria textura.
use crate::Game;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{block::is_shaped, World};

const RISE: u32 = 5;   // ticks saindo da face
const HOLD: u32 = 4;   // cobre o bloco enquanto a malha nova não chega

struct Rise { p: BlockPos, id: u16, tint: u8, light: [u32; 6], age: u32, axis: usize, low: bool }
struct Piece { pos: [f32; 3], prev: [f32; 3], vel: [f32; 3], rot: [f32; 2], spin: [f32; 2], age: u32, life: u32, id: u16, tint: u8, light: [u32; 6], cell: [u8; 3] }
#[derive(Default)]
pub(crate) struct Fx { rise: Vec<Rise>, pieces: Vec<Piece> }

impl Fx {
    /// Tira da cópia que vai para a malha os blocos que ainda estão surgindo.
    pub(crate) fn hide(&self, snap: &mut World) { for r in self.rise.iter().filter(|r| r.age < RISE) { snap.set(r.p, 0) } }
    pub(crate) fn any(&self) -> bool { !self.rise.is_empty() || !self.pieces.is_empty() }
}

/// Caixa texturizada: mostra o trecho `off..off+span` do bloco; `rot` = giro em Y e em X.
pub(crate) fn cube(b: &mut Batch, name: &str, tint: u8, light: &[u32; 6], c: [f32; 3], size: [f32; 3], rot: [f32; 2], off: [f32; 3], span: [f32; 3]) {
    let (sy, cy) = rot[0].sin_cos();
    let (sx, cx) = rot[1].sin_cos();
    for a in 0..3usize { for pos in [false, true] {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        let face = match name { "grass_top" if a != 1 => "grass_side", "grass_top" if !pos => "dirt", "farmland" if a != 1 || !pos => "dirt", f => f };
        let lvl = match (a, pos) { (1, true) => 0, (0, _) => 1, (1, _) => 3, _ => 2 };   // o sombreado da face já vem no tile
        let tile = atlas::tile(atlas::tinted(face, tint as usize), lvl);
        if tile == 0 { continue }
        let q = b.vertices.len() as u32;
        for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let mut l = [0.0f32; 3]; l[a] = pos as u8 as f32; l[u] = du; l[v] = dv;
            let t: [f32; 3] = std::array::from_fn(|k| off[k] + l[k] * span[k]);
            let (tx, ty) = match a { 0 => (if pos { 1.0 - t[2] } else { t[2] }, 1.0 - t[1]), 1 => (t[0], t[2]), _ => (if pos { t[0] } else { 1.0 - t[0] }, 1.0 - t[1]) };
            let [x, y, z]: [f32; 3] = std::array::from_fn(|k| (l[k] - 0.5) * size[k]);
            let (y, z) = (y * cx - z * sx, y * sx + z * cx);
            let (x, z) = (x * cy + z * sy, z * cy - x * sy);
            b.vertices.push(Vertex { pos: [c[0] + x, c[1] + y, c[2] + z], uv: [(tx * 256.0) as u16, (ty * 256.0) as u16], rgba: light[a * 2 + pos as usize], tile });
        }
        b.indices.extend(if pos { [q, q + 1, q + 2, q, q + 2, q + 3] } else { [q, q + 2, q + 1, q, q + 3, q + 2] });
    } }
}

impl Game {
    fn is_cube(&self, id: u16) -> bool { let d = self.blocks.get(id); !is_shaped(id) && d.opaque && atlas::tile(d.tex, 0) != 0 }
    fn tint_at(&self, p: BlockPos) -> u8 { crate::mesh::tints(&self.world, p.chunk())[(p.z.rem_euclid(16) * 16 + p.x.rem_euclid(16)) as usize] }
    fn remesh_around(&mut self, p: BlockPos) {
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let cp: ChunkPos = BlockPos::new(p.x + dx, p.y, p.z + dz).chunk();
            if !self.pending.contains(&cp) { self.pending.push(cp) }
        }
    }
    /// Bloco colocado: cubos surgem; formas especiais mantêm o efeito antigo.
    pub(crate) fn build_fx(&mut self, id: u16, p: BlockPos) {
        if !self.is_cube(id) { return self.place_fx(id, p) }
        let tint = self.tint_at(p);
        let light = crate::mesh::face_light(&self.world, &self.blocks, p);
        // sai do bloco de apoio: o vizinho sólido que está na direção do olhar
        let d = self.player.dir();
        let (mut axis, mut low, mut best) = (1, true, f32::MIN);
        for a in 0..3 { for s in [-1i32, 1] {
            let mut n = [p.x, p.y, p.z]; n[a] += s;
            let look = d[a] * s as f32;
            if look > best && self.blocks.get(self.world.get(BlockPos::new(n[0], n[1], n[2]))).opaque { (axis, low, best) = (a, s < 0, look) }
        } }
        self.fx.rise.push(Rise { p, id, tint, light, age: 0, axis, low });
    }
    /// Bloco quebrado: 27 pedaços que estouram, giram, quicam e encolhem.
    pub(crate) fn break_fx(&mut self, id: u16, p: BlockPos) {
        if !self.is_cube(id) { return self.burst(id, p) }
        let tint = self.tint_at(p);
        let light = crate::mesh::face_light(&self.world, &self.blocks, p);
        // os pedaços giram: todas as faces usam a face mais clara (as encostadas em vizinhos dariam preto)
        let light = [light.into_iter().max().unwrap_or(0); 6];
        for i in 0..27u32 {
            let h = (i + 1).wrapping_mul(2_654_435_761) ^ (self.ticks as u32).wrapping_mul(1_013_904_223);
            let r = |k: u32| (h.wrapping_mul(k * 2 + 1).wrapping_mul(1_664_525) >> 24) as f32 / 255.0 - 0.5;
            let cell = [(i % 3) as u8, (i / 9) as u8, (i / 3 % 3) as u8];
            let o = cell.map(|k| (k as f32 - 1.0) / 3.0);
            let pos = [p.x as f32 + 0.5 + o[0], p.y as f32 + 0.5 + o[1], p.z as f32 + 0.5 + o[2]];
            let vel = [o[0] * 0.22 + r(1) * 0.05, o[1] * 0.12 + 0.1 + r(2) * 0.08, o[2] * 0.22 + r(3) * 0.05];
            if self.fx.pieces.len() >= 270 { self.fx.pieces.remove(0); }
            self.fx.pieces.push(Piece { pos, prev: pos, vel, rot: [0.0; 2], spin: [r(4) * 0.5, r(5) * 0.7], age: 0, life: 20 + ((r(6) + 0.5) * 14.0) as u32, id, tint, light, cell });
            // um pouco de pó junto
            if let Some(color) = self.texel(id, h) { self.particle(pos, [r(7) * 0.15, r(8) * 0.12 + 0.04, r(9) * 0.15], 9, color, 0.03, 0.02) }
        }
    }
    /// Um pedaço solto do bloco voando (destroços de explosão).
    pub(crate) fn debris(&mut self, id: u16, pos: [f32; 3], vel: [f32; 3]) {
        if !self.is_cube(id) { return }
        if self.fx.pieces.len() >= 270 { self.fx.pieces.remove(0); }
        let n = self.fx.pieces.len() as u32;
        let cell = [(n % 3) as u8, (n / 3 % 3) as u8, (n / 9 % 3) as u8];
        let spin = [vel[0] + 0.2, vel[2] + 0.3];
        self.fx.pieces.push(Piece { pos, prev: pos, vel, rot: [0.0; 2], spin, age: 0, life: 30 + n % 20, id, tint: self.tint_at(BlockPos::new(pos[0] as i32, pos[1] as i32, pos[2] as i32)), light: [u32::MAX; 6], cell });
    }
    pub(crate) fn tick_blockfx(&mut self) {
        let mut redo = vec![];
        for r in &mut self.fx.rise {
            let gone = self.world.get(r.p) != r.id;
            r.age += 1;
            if (gone && r.age <= RISE) || r.age == RISE { redo.push(r.p) }
            if gone { r.age = RISE + HOLD }
        }
        self.fx.rise.retain(|r| r.age < RISE + HOLD);
        for p in redo { self.remesh_around(p) }
        let (w, bl) = (&self.world, &self.blocks);
        for q in &mut self.fx.pieces {
            q.prev = q.pos; q.age += 1; q.vel[1] -= 0.04;
            for i in 0..3 {
                let mut next = q.pos; next[i] += q.vel[i];
                let mut probe = next; if i == 1 { probe[1] -= 0.14 }
                if !bl.get(w.get(BlockPos::new(probe[0].floor() as i32, probe[1].floor() as i32, probe[2].floor() as i32))).opaque { q.pos = next }
                else if i == 1 { q.vel = [q.vel[0] * 0.6, q.vel[1] * -0.35, q.vel[2] * 0.6]; q.spin = q.spin.map(|s| s * 0.5) }
                else { q.vel[i] *= -0.3 }
            }
            q.rot = [q.rot[0] + q.spin[0], q.rot[1] + q.spin[1]];
        }
        self.fx.pieces.retain(|q| q.age < q.life);
    }
    pub(crate) fn blockfx_batch(&self) -> Batch {
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        for r in &self.fx.rise {
            let t = ((r.age as f32 + self.alpha) / RISE as f32).min(1.0);
            let e = 1.0 - (1.0 - t).powi(3);   // sai rápido e freia no fim
            let (mut c, mut size, mut off, mut span) = ([r.p.x as f32 + 0.5, r.p.y as f32 + 0.5, r.p.z as f32 + 0.5], [1.002; 3], [0.0; 3], [1.0; 3]);
            c[r.axis] += if r.low { e - 1.0 } else { 1.0 - e } * 0.5;
            size[r.axis] = e * 1.002;
            span[r.axis] = e;
            if r.low { off[r.axis] = 1.0 - e }   // a textura desliza junto, sem esticar
            cube(&mut b, self.blocks.get(r.id).tex, r.tint, &r.light, c, size, [0.0; 2], off, span);
        }
        for q in &self.fx.pieces {
            let c = std::array::from_fn(|i| q.prev[i] + (q.pos[i] - q.prev[i]) * self.alpha);
            let fade = ((q.life as f32 - q.age as f32 - self.alpha) / (q.life as f32 * 0.4)).clamp(0.0, 1.0);
            let rot = std::array::from_fn(|i| q.rot[i] + q.spin[i] * self.alpha);
            cube(&mut b, self.blocks.get(q.id).tex, q.tint, &q.light, c, [0.31 * fade; 3], rot, q.cell.map(|k| k as f32 / 3.0), [1.0 / 3.0; 3]);
        }
        b
    }
}
