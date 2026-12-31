//! Animações de bloco: ao colocar ele surge e assenta; ao quebrar se parte em pedaços 3D com a própria textura.
use crate::Game;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{block::{boxes_in, is_flower, is_plant, is_shaped, is_torch, CHEST, FIRE, TALL_GRASS, WALL_TORCHES, WATER}, World};

const RISE: u32 = 5;   // ticks saindo da face
const HOLD: u32 = 4;   // cobre o bloco enquanto a malha nova não chega
const LID: u32 = 8;    // ticks para a tampa do baú abrir ou fechar

/// Baú aberto ou se mexendo. `back` = lado da dobradiça; `done` = ticks já fechado.
struct Lid { p: BlockPos, back: [f32; 2], light: [u32; 6], t: u32, prev: u32, done: u32 }

/// Giro da tampa (radianos) para `k` de 0 (fechada) a 1; abrindo passa um pouco e volta.
fn lid_angle(k: f32, opening: bool) -> f32 {
    let e = if opening { let x = k - 1.0; 1.0 + 2.7 * x * x * x + 1.7 * x * x } else { k * k };
    e * 1.75
}

struct Rise { p: BlockPos, id: u16, tint: u8, light: [u32; 6], age: u32, axis: usize, low: bool, parts: Vec<Part> }
struct Piece { pos: [f32; 3], prev: [f32; 3], vel: [f32; 3], rot: [f32; 2], spin: [f32; 2], age: u32, life: u32, id: u16, tint: u8, light: [u32; 6], size: [f32; 3], off: [f32; 3], span: [f32; 3] }
/// Caixa do modelo em coordenadas do bloco: centro, tamanho, trecho da textura e giro em Y.
#[derive(Clone, Copy)]
struct Part { c: [f32; 3], size: [f32; 3], off: [f32; 3], span: [f32; 3], yaw: f32 }
/// Plantas e tochas crescem do chão em vez de sair da face.
fn grows(id: u16) -> bool { is_plant(id) || is_torch(id) }
#[derive(Default)]
pub(crate) struct Fx { rise: Vec<Rise>, pieces: Vec<Piece>, lids: Vec<Lid>, pub(crate) stalks: Vec<crate::bend::Stalk> }

impl Fx {
    /// Tira da cópia que vai para a malha os blocos que ainda estão surgindo.
    pub(crate) fn hide(&self, snap: &mut World) { for r in self.rise.iter().filter(|r| r.age < RISE) { snap.set(r.p, 0) } for l in self.lids.iter().filter(|l| l.done == 0) { snap.set(l.p, 0) } for s in self.stalks.iter().filter(|s| s.done == 0) { snap.set(s.p, 0) } }
    pub(crate) fn any(&self) -> bool { !self.rise.is_empty() || !self.pieces.is_empty() || !self.lids.is_empty() || !self.stalks.is_empty() }
}

/// Caixa texturizada: mostra o trecho `off..off+span` do bloco; `rot` = giro em Y e em X.
pub(crate) fn cube(b: &mut Batch, id: u16, name: &str, tint: u8, light: &[u32; 6], c: [f32; 3], size: [f32; 3], rot: [f32; 2], off: [f32; 3], span: [f32; 3]) {
    let (sy, cy) = rot[0].sin_cos();
    let (sx, cx) = rot[1].sin_cos();
    for a in 0..3usize { for pos in [false, true] {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        let (face, turn) = crate::mesh::face_tex(id, name, a, pos);
        let lvl = match (a, pos) { (1, true) => 0, (0, _) => 1, (1, _) => 3, _ => 2 };   // o sombreado da face já vem no tile
        let tile = atlas::tile(atlas::tinted(face, tint as usize), lvl);
        if tile == 0 { continue }
        let q = b.vertices.len() as u32;
        for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let mut l = [0.0f32; 3]; l[a] = pos as u8 as f32; l[u] = du; l[v] = dv;
            let t: [f32; 3] = std::array::from_fn(|k| off[k] + l[k] * span[k]);
            let (tx, ty) = match a { 0 => (if pos { 1.0 - t[2] } else { t[2] }, 1.0 - t[1]), 1 => (t[0], t[2]), _ => (if pos { t[0] } else { 1.0 - t[0] }, 1.0 - t[1]) };
            let (tx, ty) = if turn { (ty, tx) } else { (tx, ty) };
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
    fn has_model(&self, id: u16) -> bool { id != 0 && id != WATER && id != FIRE && atlas::tile(self.blocks.get(id).tex, 0) != 0 }
    /// Formato real do bloco (lajes, escadas, móveis, plantas em X, tocha ou cubo).
    fn parts(&self, id: u16, p: BlockPos) -> Vec<Part> {
        let of = |b: [f32; 6]| { let size = [b[3] - b[0], b[4] - b[1], b[5] - b[2]]; Part { c: std::array::from_fn(|k| (b[k] + b[k + 3]) / 2.0), size, off: [b[0], b[1], b[2]], span: size, yaw: 0.0 } };
        if is_plant(id) {
            let (dx, dz, tall) = if id == TALL_GRASS || is_flower(id) { crate::mesh::plant_jitter(p.x, p.z) } else { (0.0, 0.0, 1.0) };
            return [1.0f32, -1.0].map(|s| Part { c: [0.5 + dx, tall / 2.0, 0.5 + dz], size: [1.0, tall, 0.004], off: [0.0, 0.0, 0.5], span: [1.0, 1.0, 0.004], yaw: s * std::f32::consts::FRAC_PI_4 }).to_vec()
        }
        if is_torch(id) {
            let mut t = of([0.4375, 0.0, 0.4375, 0.5625, 0.625, 0.5625]);
            if let Some(w) = WALL_TORCHES.iter().find(|w| w.0 == id) { t.c = [t.c[0] - w.1[0] as f32 * 0.27, t.c[1] + 0.2, t.c[2] - w.1[2] as f32 * 0.27] }
            return vec![t]
        }
        if !is_shaped(id) { return vec![of([0.0, 0.0, 0.0, 1.0, 1.0, 1.0])] }
        let (bx, n) = boxes_in(id, |dx, dz| self.world.get(BlockPos::new(p.x + dx, p.y, p.z + dz)));
        bx[..n].iter().map(|&b| of(b)).collect()
    }
    /// Bloco colocado: o modelo surge da face (plantas e tochas brotam).
    pub(crate) fn build_fx(&mut self, id: u16, p: BlockPos) {
        if !self.has_model(id) { return }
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
        let light = if grows(id) { [light.into_iter().max().unwrap_or(0); 6] } else { light };
        let parts = self.parts(id, p);
        self.fx.rise.push(Rise { p, id, tint, light, age: 0, axis, low, parts });
    }
    /// Bloco quebrado: o próprio modelo se parte em pedaços que estouram, giram, quicam e encolhem.
    pub(crate) fn break_fx(&mut self, id: u16, p: BlockPos) {
        if !self.has_model(id) { return self.burst(id, p) }
        let tint = self.tint_at(p);
        let light = crate::mesh::face_light(&self.world, &self.blocks, p);
        // os pedaços giram: todas as faces usam a face mais clara (as encostadas em vizinhos dariam preto)
        let light = [light.into_iter().max().unwrap_or(0); 6];
        let mut i = 0u32;
        for part in self.parts(id, p) {
            let n: [usize; 3] = if is_plant(id) { [3, 3, 1] } else if is_torch(id) { [2, 3, 2] } else { part.size.map(|s| ((s * 3.0).round() as usize).clamp(1, 3)) };
            let (sin, cos) = part.yaw.sin_cos();
            for j in 0..n[0] * n[1] * n[2] {
                let cell = [j % n[0], j / n[0] % n[1], j / (n[0] * n[1])];
                i += 1;
                let h = i.wrapping_mul(2_654_435_761) ^ (self.ticks as u32).wrapping_mul(1_013_904_223);
                let r = |k: u32| (h.wrapping_mul(k * 2 + 1).wrapping_mul(1_664_525) >> 24) as f32 / 255.0 - 0.5;
                let d: [f32; 3] = std::array::from_fn(|k| ((cell[k] as f32 + 0.5) / n[k] as f32 - 0.5) * part.size[k]);
                let local = [part.c[0] + d[0] * cos + d[2] * sin, part.c[1] + d[1], part.c[2] + d[2] * cos - d[0] * sin];
                let o = local.map(|v| v - 0.5);
                let pos = [p.x as f32 + local[0], p.y as f32 + local[1], p.z as f32 + local[2]];
                let vel = [o[0] * 0.22 + r(1) * 0.05, o[1] * 0.12 + 0.1 + r(2) * 0.08, o[2] * 0.22 + r(3) * 0.05];
                if self.fx.pieces.len() >= 270 { self.fx.pieces.remove(0); }
                let size = std::array::from_fn(|k| part.size[k] / n[k] as f32);
                let off = std::array::from_fn(|k| part.off[k] + part.span[k] * cell[k] as f32 / n[k] as f32);
                let span = std::array::from_fn(|k| part.span[k] / n[k] as f32);
                self.fx.pieces.push(Piece { pos, prev: pos, vel, rot: [part.yaw, 0.0], spin: [r(4) * 0.5, r(5) * 0.7], age: 0, life: 20 + ((r(6) + 0.5) * 14.0) as u32, id, tint, light, size, off, span });
                // um pouco de pó junto
                if i % 2 == 0 { if let Some(color) = self.texel(id, h) { self.particle(pos, [r(7) * 0.15, r(8) * 0.12 + 0.04, r(9) * 0.15], 9, color, 0.03, 0.02) } }
            }
        }
    }
    /// Um pedaço solto do bloco voando (destroços de explosão).
    pub(crate) fn debris(&mut self, id: u16, pos: [f32; 3], vel: [f32; 3]) {
        if !self.is_cube(id) { return }
        if self.fx.pieces.len() >= 270 { self.fx.pieces.remove(0); }
        let n = self.fx.pieces.len() as u32;
        let cell = [(n % 3) as u8, (n / 3 % 3) as u8, (n / 9 % 3) as u8];
        let spin = [vel[0] + 0.2, vel[2] + 0.3];
        self.fx.pieces.push(Piece { pos, prev: pos, vel, rot: [0.0; 2], spin, age: 0, life: 30 + n % 20, id, tint: self.tint_at(BlockPos::new(pos[0] as i32, pos[1] as i32, pos[2] as i32)), light: [u32::MAX; 6], size: [1.0 / 3.0; 3], off: cell.map(|k| k as f32 / 3.0), span: [1.0 / 3.0; 3] });
    }
    pub(crate) fn tick_blockfx(&mut self) {
        let mut redo = vec![];
        for p in [self.chest, self.chest2].into_iter().flatten() {
            if self.world.get(p) != CHEST || self.fx.lids.iter().any(|l| l.p == p) { continue }
            let (x, z) = (self.player.pos[0] - p.x as f32 - 0.5, self.player.pos[2] - p.z as f32 - 0.5);
            // no baú duplo a dobradiça segue o comprimento
            let along_x = match crate::chest::partner(&self.world, p) { Some(q) => q.z == p.z, None => x.abs() <= z.abs() };
            let back = if along_x { [0.0, -z.signum()] } else { [-x.signum(), 0.0] };
            let light = crate::mesh::face_light(&self.world, &self.blocks, p);
            self.fx.lids.push(Lid { p, back, light, t: 0, prev: 0, done: 0 });
            redo.push(p);
        }
        for l in &mut self.fx.lids {
            l.prev = l.t;
            if self.chest == Some(l.p) || self.chest2 == Some(l.p) { if l.done > 0 { redo.push(l.p) } l.done = 0; l.t = (l.t + 1).min(LID); }
            else if l.t > 0 { l.t -= 1 }
            else { l.done += 1; if l.done == 1 { redo.push(l.p) } }
            if self.world.get(l.p) != CHEST { l.done = HOLD; redo.push(l.p) }
        }
        self.fx.lids.retain(|l| l.done < HOLD);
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
    /// Baú em duas partes: caixa e tampa girando na dobradiça.
    fn chest_mesh(&self, b: &mut Batch, l: &Lid) {
        const CUT: f32 = 9.0 / 14.0;   // fração da altura que é caixa
        let near = |x, z| self.world.get(BlockPos::new(l.p.x + x, l.p.y, l.p.z + z));
        let [x0, y0, z0, x1, y1, z1] = rc_world::block::boxes_in(CHEST, near).0[0];
        let (h, cut) = (y1 - y0, y0 + (y1 - y0) * CUT);
        let tex = self.blocks.get(CHEST).tex;
        let (mut u0, mut du) = ([0.0f32; 3], [1.0f32; 3]);   // baú duplo: cada tampa leva metade da textura
        if let Some((dx, dz)) = rc_world::block::chest_side(near) { let a = if dx != 0 { 0 } else { 2 }; du[a] = 0.5; if dx + dz < 0 { u0[a] = 0.5 } }
        let centre = [l.p.x as f32 + (x0 + x1) / 2.0, l.p.y as f32, l.p.z as f32 + (z0 + z1) / 2.0];
        let k = (l.prev as f32 + (l.t as f32 - l.prev as f32) * self.alpha) / LID as f32;
        let (sin, cos) = lid_angle(k, self.chest == Some(l.p) || self.chest2 == Some(l.p)).sin_cos();
        let hinge = 0.4375;   // meia profundidade do baú
        for lid in [false, true] {
            let (lo, hi) = if lid { (cut, y1) } else { (y0, cut) };
            let start = b.vertices.len();
            cube(b, CHEST, tex, 0, &l.light, [centre[0], centre[1] + (lo + hi) / 2.0, centre[2]], [x1 - x0, hi - lo, z1 - z0], [0.0; 2], [u0[0], (lo - y0) / h, u0[2]], [du[0], (hi - lo) / h, du[2]]);
            // faces de dentro (topo da caixa e fundo da tampa) ficam escuras
            for q in b.vertices[start..].chunks_mut(4) {
                if q.iter().all(|v| (v.pos[1] - centre[1] - cut).abs() < 1e-4) {
                    for v in q { let [r, g, bl, a] = v.rgba.to_be_bytes(); v.rgba = u32::from_be_bytes([r / 3, g / 3, bl / 3, a]) }
                }
            }
            if !lid { continue }
            for v in &mut b.vertices[start..] {
                let (x, y, z) = (v.pos[0] - centre[0], v.pos[1] - centre[1] - cut, v.pos[2] - centre[2]);
                let a = x * l.back[0] + z * l.back[1] - hinge;
                let d = a * cos + y * sin - a;
                v.pos = [v.pos[0] + d * l.back[0], centre[1] + cut + y * cos - a * sin, v.pos[2] + d * l.back[1]];
            }
        }
    }
    pub(crate) fn blockfx_batch(&self) -> Batch {
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        for r in &self.fx.rise {
            let t = ((r.age as f32 + self.alpha) / RISE as f32).min(1.0);
            let e = 1.0 - (1.0 - t).powi(3);   // sai rápido e freia no fim
            for part in &r.parts {
                let (mut c, mut size, mut off, mut span) = (part.c, part.size, part.off, part.span);
                if grows(r.id) {
                    c[1] *= e; size[0] *= e; size[1] *= e;
                } else {
                    // desliza da face de apoio, cortando o que ainda está "dentro" dela
                    let a = r.axis;
                    let shift = if r.low { e - 1.0 } else { 1.0 - e };
                    let lo = part.off[a] + shift;
                    let (from, to) = (lo.max(0.0), (lo + part.size[a]).min(1.0));
                    if to <= from { continue }
                    (c[a], size[a], off[a], span[a]) = ((from + to) / 2.0, to - from, part.off[a] + from - lo, to - from);
                    size = size.map(|v| v + 0.002);
                }
                let c = [r.p.x as f32 + c[0], r.p.y as f32 + c[1], r.p.z as f32 + c[2]];
                cube(&mut b, r.id, self.blocks.get(r.id).tex, r.tint, &r.light, c, size, [part.yaw, 0.0], off, span);
            }
        }
        for l in &self.fx.lids { self.chest_mesh(&mut b, l) }
        self.stalk_mesh(&mut b);
        for q in &self.fx.pieces {
            let c = std::array::from_fn(|i| q.prev[i] + (q.pos[i] - q.prev[i]) * self.alpha);
            let fade = ((q.life as f32 - q.age as f32 - self.alpha) / (q.life as f32 * 0.4)).clamp(0.0, 1.0);
            let rot = std::array::from_fn(|i| q.rot[i] + q.spin[i] * self.alpha);
            cube(&mut b, q.id, self.blocks.get(q.id).tex, q.tint, &q.light, c, q.size.map(|v| v * 0.93 * fade), rot, q.off, q.span);
        }
        b
    }
}
#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn modelos_quebram_em_3d() {
        use rc_world::block::{SLAB0, SLAB1, STAIR0, STAIR1, TORCH};
        let mut g = Game::new(&[]);
        for id in [SLAB0, SLAB1, STAIR0, STAIR1, TALL_GRASS, TORCH, CHEST] {
            g.fx.pieces.clear(); g.fx.rise.clear();
            g.break_fx(id, BlockPos::new(1, 70, 1));
            g.build_fx(id, BlockPos::new(1, 70, 1));
            assert!(!g.fx.pieces.is_empty() && g.fx.rise.len() == 1, "{id}");
            assert!(!g.blockfx_batch().vertices.is_empty(), "{id}");
        }
    }
}
