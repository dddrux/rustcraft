//! Partículas de quebra, respingo e poeira dos pés (só visuais, não vão para a rede nem para o save).
use crate::Game;
use rc_core::BlockPos;
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::block::WATER;

#[derive(Clone, Copy)]
pub struct Particle { pos: [f32; 3], prev: [f32; 3], vel: [f32; 3], age: u32, life: u32, color: u32, size: f32, grav: f32, spin: f32 }   // spin != 0: pena (fase do balanço)

fn noise(n: u32, k: u32) -> f32 { let h = (n.wrapping_mul(2_654_435_761) ^ k.wrapping_mul(1_013_904_223)).wrapping_mul(1_664_525); (h >> 24) as f32 / 255.0 }

/// Clareia/escurece um RGBA (mantém o alfa) para os pedaços não ficarem chapados.
fn shade(c: u32, f: f32) -> u32 { [24, 16, 8].iter().fold(c & 255, |o, &s| o | (((c >> s & 255) as f32 * f).min(255.0) as u32) << s) }

impl Game {
    /// `size` = meia largura em blocos; `grav` = queda por tick.
    pub(crate) fn particle(&mut self, pos: [f32; 3], vel: [f32; 3], life: u32, color: u32, size: f32, grav: f32) {
        if self.parts.len() >= 512 { self.parts.remove(0); }
        self.parts.push(Particle { pos, prev: pos, vel, age: 0, life, color, size, grav, spin: 0.0 });
    }
    /// Faíscas do acerto (laranja e em maior número no golpe crítico).
    pub(crate) fn sparks(&mut self, p: [f32; 3], crit: bool) {
        for i in 0..if crit { 24 } else { 12 } {
            let a = i as f32 * 2.4;
            let k = 0.08 + 0.03 * (i % 3) as f32;
            let color = if crit { [0xFFB020FF, 0xFFE060FF][i % 2] } else { [0xFFFFFFFF, 0xFFF0A0FF][i % 2] };
            self.particle(p, [a.cos() * k, 0.04 + 0.03 * (i % 4) as f32, a.sin() * k], 8 + i as u32 % 5, color, 0.05, 0.02);
        }
    }
    /// Penas da galinha (`kind`: 0 galinha, 1 galo, 2 pintinho): saltam e caem devagar.
    pub(crate) fn feathers(&mut self, p: [f32; 3], kind: u8, count: u32) {
        let base = [0xF0F0F0FF, 0x8A3A1EFF, 0xF7D84AFF][kind as usize % 3];
        for i in 0..count {
            let n = (self.ticks as u32).wrapping_mul(131).wrapping_add(i * 977 + self.parts.len() as u32);
            let (a, s) = (noise(n, 1) * std::f32::consts::TAU, 0.03 + noise(n, 2) * 0.08);
            let at = [p[0] + (noise(n, 3) - 0.5) * 0.3, p[1] + 0.2 + noise(n, 4) * 0.3, p[2] + (noise(n, 5) - 0.5) * 0.3];
            let color = shade(base, 0.8 + noise(n, 6) * 0.3);
            self.particle(at, [a.cos() * s, 0.03 + noise(n, 7) * 0.09, a.sin() * s], 45 + (noise(n, 8) * 40.0) as u32, color, 0.09 + noise(n, 9) * 0.05, 0.005);
            if let Some(q) = self.parts.last_mut() { q.spin = 0.1 + noise(n, 10) * std::f32::consts::TAU }
        }
    }
    /// Cor de um ponto sorteado da textura do bloco (`None` = sem textura ou pixel transparente).
    pub(crate) fn texel(&self, id: u16, n: u32) -> Option<u32> {
        let tile = atlas::tile(self.blocks.get(id).tex, 0) as usize;
        if tile == 0 { return None }
        let c = atlas::pixels()[(tile - 1) * atlas::STRIDE + (noise(n, 1) * 255.0) as usize];
        (c >> 24 != 0).then(|| shade(c << 8 | 255, 0.8 + noise(n, 7) * 0.35))
    }
    /// 4x4x4 pedacinhos de tamanhos variados que saltam a partir do centro do bloco.
    /// Lascas que saltam da face enquanto se minera.
    pub(crate) fn chips(&mut self, id: u16, p: BlockPos) {
        let c = [p.x as f32 + 0.5, p.y as f32 + 0.5, p.z as f32 + 0.5];
        let eye = [self.player.pos[0], self.player.pos[1] + 1.6, self.player.pos[2]];
        let d: [f32; 3] = std::array::from_fn(|k| eye[k] - c[k]);
        let big = (0..3).max_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs())).unwrap_or(1);
        for i in 0..4u32 {
            let n = i.wrapping_add((self.ticks as u32).wrapping_mul(71));
            let Some(color) = self.texel(id, n) else { continue };
            let mut at: [f32; 3] = std::array::from_fn(|k| c[k] + noise(n, k as u32 + 1) - 0.5);
            at[big] = c[big] + 0.53 * d[big].signum();
            let mut v: [f32; 3] = std::array::from_fn(|k| (noise(n, k as u32 + 4) - 0.5) * 0.08);
            v[big] = 0.07 * d[big].signum(); v[1] += 0.06;
            self.particle(at, v, 8 + (noise(n, 7) * 8.0) as u32, color, 0.03 + noise(n, 8) * 0.025, 0.035);
        }
    }
    pub(crate) fn burst(&mut self, id: u16, p: BlockPos) {
        // alguns pedaços grandes, que caem devagar, junto das lascas miúdas
        for i in 0..10u32 {
            let n = i.wrapping_add((self.ticks as u32).wrapping_mul(131));
            let Some(color) = self.texel(id, n) else { continue };
            let o: [f32; 3] = std::array::from_fn(|k| 0.15 + noise(n, k as u32 + 1) * 0.7);
            let v = [(o[0] - 0.5) * 0.16, 0.08 + noise(n, 4) * 0.14, (o[2] - 0.5) * 0.16];
            self.particle([p.x as f32 + o[0], p.y as f32 + o[1], p.z as f32 + o[2]], v, 24 + (noise(n, 5) * 14.0) as u32, color, 0.075 + noise(n, 6) * 0.045, 0.04);
        }
        for i in 0..64u32 {
            let n = i.wrapping_add((self.ticks as u32).wrapping_mul(97));
            let Some(color) = self.texel(id, n) else { continue };
            let o = [i % 4, i / 4 % 4, i / 16].map(|k| k as f32 * 0.22 + 0.17);
            let at = [p.x as f32 + o[0], p.y as f32 + o[1], p.z as f32 + o[2]];
            let v = [(o[0] - 0.5) * 0.18 + (noise(n, 2) - 0.5) * 0.08, noise(n, 3) * 0.18, (o[2] - 0.5) * 0.18 + (noise(n, 4) - 0.5) * 0.08];
            self.particle(at, v, 10 + (noise(n, 5) * 18.0) as u32, color, 0.025 + noise(n, 6) * 0.035, 0.04);
        }
    }
    /// Poeira nos pés, com as cores do chão. `force` espalha mais; a sobra da velocidade vai para trás.
    pub(crate) fn dust(&mut self, count: u32, force: f32) {
        let (pos, prev) = (self.player.pos, self.player.prev);
        let id = self.world.get(BlockPos::new(pos[0].floor() as i32, (pos[1] - 0.05).floor() as i32, pos[2].floor() as i32));
        for i in 0..count {
            let n = i.wrapping_add((self.ticks as u32).wrapping_mul(53));
            let Some(color) = self.texel(id, n) else { continue };
            let a = noise(n, 2) * std::f32::consts::TAU;
            let (s, c) = a.sin_cos();
            let r = 0.15 + noise(n, 3) * 0.2;
            let at = [pos[0] + c * r, pos[1] + 0.06, pos[2] + s * r];
            let out = force * (0.4 + noise(n, 4) * 0.6);
            let v = [c * out - (pos[0] - prev[0]) * 0.2, 0.04 + noise(n, 5) * 0.07, s * out - (pos[2] - prev[2]) * 0.2];
            self.particle(at, v, 7 + (noise(n, 6) * 9.0) as u32, color, 0.025 + noise(n, 8) * 0.03, 0.018);
        }
    }
    /// "Zzz" subindo da cabeça de quem dorme (`body` = yaw do corpo deitado).
    pub(crate) fn zzz(&mut self, body: f32) {
        let p = self.player.pos;
        let at = [p[0] + body.sin() * 0.75, p[1] + 0.55, p[2] - body.cos() * 0.75];
        let n = self.ticks as u32;
        self.particle(at, [(noise(n, 2) - 0.5) * 0.02, 0.025, (noise(n, 3) - 0.5) * 0.02], 34, 0xDDE8FFFF, 0.03 + noise(n, 4) * 0.025, -0.0004);
    }
    /// Impacto de um golpe: faíscas para todo lado e um anel que se abre.
    pub(crate) fn hit_sparks(&mut self, p: [f32; 3], big: bool) {
        let t = self.ticks as u32;
        for i in 0..if big { 48u32 } else { 24 } {
            let n = i.wrapping_add(t.wrapping_mul(61));
            let v = std::array::from_fn(|k| (noise(n, k as u32 + 1) - 0.5) * if big { 0.5 } else { 0.32 });
            let color = [0xFFFFFFFF, 0xFFE060FF, 0xFF8A20FF][(i % 3) as usize];
            self.particle(p, v, 5 + (noise(n, 4) * 8.0) as u32, color, 0.02 + noise(n, 5) * 0.03, 0.02);
        }
        for i in 0..if big { 24u32 } else { 0 } {
            let (s, c) = (i as f32 * std::f32::consts::TAU / 24.0).sin_cos();
            self.particle(p, [c * 0.3, 0.0, s * 0.3], 7, 0xC8E8FFFF, 0.05, 0.0);
        }
    }
    /// Gotas ao cair na água.
    /// Impacto na superfície (`p` na altura da água): coroa de gotas, borrifo fino e espuma se abrindo. `k` = força.
    pub(crate) fn water_splash(&mut self, p: [f32; 3], k: f32) {
        const G: f32 = 0.025;
        let seed = (self.ticks as u32).wrapping_mul(31);
        for i in 0..(56.0 * k) as u32 {
            let n = seed.wrapping_add(i * 7);
            let a = i as f32 * 2.399 + noise(n, 1) * 0.5;   // ângulo áureo: coroa sem buracos
            let (sn, cs) = a.sin_cos();
            let m = sn.abs().max(cs.abs());
            let (sn, cs) = (sn / m, cs / m);   // coroa quadrada
            let fine = i % 2 == 1;
            let out = (0.02 + noise(n, 2) * if fine { 0.07 } else { 0.035 }) * k.sqrt();
            let up = (0.07 + noise(n, 3) * if fine { 0.16 } else { 0.09 }) * k.sqrt();
            let color = [0xFFFFFFFF, 0xD6ECFFFF, 0x9CC8F4FF, 0x6FA6E8FF][(i % 4) as usize];
            let size = if fine { 0.007 + noise(n, 4) * 0.008 } else { 0.014 + noise(n, 4) * 0.02 };
            // vive só até voltar à água
            self.particle([p[0] + cs * 0.09, p[1] + 0.02, p[2] + sn * 0.09], [cs * out, up, sn * out], (up * 2.0 / G) as u32 + 1, color, size, G);
        }
        for i in 0..(24.0 * k) as u32 {
            let a = i as f32 / (24.0 * k).floor() * std::f32::consts::TAU;
            let v = 0.035 * k.sqrt() * (0.8 + noise(seed.wrapping_add(i), 5) * 0.4);
            let (x, z) = crate::fish::square(a / std::f32::consts::TAU);
            self.particle([p[0] + x * 0.1, p[1] + 0.015, p[2] + z * 0.1], [x * v, 0.0, z * v], 9 + i % 6, 0xE8F6FFFF, 0.022, 0.0);
        }
    }
    /// Jato central que sobe logo depois do impacto, quando a água se fecha.
    pub(crate) fn water_jet(&mut self, p: [f32; 3], k: f32) {
        for i in 0..9u32 {
            let n = (self.ticks as u32).wrapping_add(i * 13);
            let v = [(noise(n, 1) - 0.5) * 0.012, (0.07 + i as f32 * 0.017) * k, (noise(n, 2) - 0.5) * 0.012];
            self.particle([p[0], p[1] + 0.03, p[2]], v, (v[1] * 80.0) as u32 + 1, if i > 5 { 0xFFFFFFFF } else { 0xB8DCFFFF }, 0.03 - i as f32 * 0.002, 0.025);
        }
    }
    pub(crate) fn splash(&mut self, p: [f32; 3]) {
        for i in 0..40u32 {
            let n = i.wrapping_add((self.ticks as u32).wrapping_mul(17));
            let at = [p[0] + (noise(n, 1) - 0.5) * 0.6, p[1].floor() + 1.0, p[2] + (noise(n, 2) - 0.5) * 0.6];
            let v = [(noise(n, 3) - 0.5) * 0.18, 0.1 + noise(n, 4) * 0.22, (noise(n, 5) - 0.5) * 0.18];
            let color = if i % 3 == 0 { 0xC8E4FFFF } else { 0x5A8FE0FF };
            self.particle(at, v, 12 + (noise(n, 6) * 10.0) as u32, color, 0.02 + noise(n, 7) * 0.03, 0.04);
        }
    }
    pub(crate) fn tick_particles(&mut self) {
        let (w, bl) = (&self.world, &self.blocks);
        let solid = |p: [f32; 3]| { let id = w.get(BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32)); id != WATER && bl.get(id).opaque };
        for q in &mut self.parts {
            q.prev = q.pos; q.age += 1; q.vel[1] -= q.grav;
            // um eixo por vez: desliza nas paredes e quica de leve no chão
            for i in 0..3 {
                let mut next = q.pos; next[i] += q.vel[i];
                if !solid(next) { q.pos = next; continue }
                if i == 1 { q.vel[0] *= 0.7; q.vel[2] *= 0.7; q.vel[1] *= -0.3 } else { q.vel[i] = 0.0 }
            }
            for v in &mut q.vel { *v *= 0.96 }
            if q.spin != 0.0 {   // pena: o ar freia o salto e ela desce devagar, balançando
                q.vel[0] *= 0.9; q.vel[2] *= 0.9; q.vel[1] = q.vel[1].max(-0.028);
                let sway = (q.age as f32 * 0.22 + q.spin).cos() * 0.014;
                let next = [q.pos[0] + sway * q.spin.cos(), q.pos[1], q.pos[2] + sway * q.spin.sin()];
                if q.vel[1] < 0.0 && !solid([next[0], next[1] - 0.05, next[2]]) { q.pos = next }
            }
        }
        self.parts.retain(|q| q.age < q.life);
    }
    /// Quadradinhos virados para a câmera (também ao olhar para baixo), que encolhem no fim da vida.
    pub(crate) fn particle_batch(&self, seen: &dyn Fn([f32; 3], f32, f32, f32) -> bool) -> Batch {
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Cutout, vertices: vec![], indices: vec![], id: 0 };
        let d = self.player.dir();
        let len = d[0].hypot(d[2]).max(0.001);
        let right = [-d[2] / len, 0.0, d[0] / len];
        let up = [-right[2] * d[1], right[2] * d[0] - right[0] * d[2], right[0] * d[1]];
        let art = crate::hud::sprite(rc_world::block::FEATHER);
        for p in &self.parts {
            let c_: [f32; 3] = std::array::from_fn(|i| p.prev[i] + (p.pos[i] - p.prev[i]) * self.alpha);
            if !seen(c_, 0.6, -0.6, 0.6) { continue }
            let h = p.size * ((p.life as f32 - p.age as f32 + 1.0 - self.alpha) / (p.life as f32 * 0.4)).clamp(0.0, 1.0);
            if p.spin != 0.0 {
                // pena: o próprio sprite do item (pixels), tingido pela ave e balançando
                let sway = ((p.age as f32 + self.alpha) * 0.22 + p.spin).sin() * 0.5;
                let (sn, cs) = sway.sin_cos();
                let (flip, k) = (if p.spin > 3.2 { -1.0 } else { 1.0 }, h / 6.0);
                let tint = |c: u32| [24, 16, 8].iter().fold(255, |o, &s| o | (((c >> s & 255) * (p.color >> s & 255) / 0xF4).min(255)) << s);
                for (row, line) in art.chunks(16).enumerate() {
                    let mut x = 0;
                    while x < 16 {
                        let (start, c) = (x, line[x]);
                        while x < 16 && line[x] == c { x += 1 }
                        if c & 255 == 0 { continue }
                        let (u0, u1, v1) = (start as f32 - 8.0, x as f32 - 8.0, 8.0 - row as f32);
                        let q = b.vertices.len() as u32;
                        for (u, v) in [(u0, v1 - 1.0), (u1, v1 - 1.0), (u1, v1), (u0, v1)] {
                            let (x, y) = ((u * flip * cs - v * sn) * k, (u * flip * sn + v * cs) * k);
                            b.vertices.push(Vertex { pos: std::array::from_fn(|i| c_[i] + right[i] * x + up[i] * y), uv: [0, 0], rgba: tint(c), tile: 0 });
                        }
                        b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
                    }
                }
                continue;
            }
            let q = b.vertices.len() as u32;
            for (x, y) in [(-h, -h), (h, -h), (h, h), (-h, h)] { b.vertices.push(Vertex { pos: std::array::from_fn(|i| c_[i] + right[i] * x + up[i] * y), uv: [0, 0], rgba: p.color, tile: 0 }) }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
        }
        b
    }
}
