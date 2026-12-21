use crate::{block::*, Chunk};
use rc_core::{BlockPos, ChunkPos};
use std::collections::{HashMap, HashSet};
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex};

/// Bioma (define topo, árvores e relevo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Biome { Plains, Forest, Desert, Mountains }

/// Resultado de um raycast: bloco atingido e o bloco vazio imediatamente antes (onde se coloca).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit { pub pos: BlockPos, pub prev: BlockPos }

#[derive(Default)]
pub struct World { pub(crate) chunks: HashMap<ChunkPos, Arc<Chunk>>, dirty: HashSet<ChunkPos>, edited: HashSet<ChunkPos>, /// chunks a regravar no próximo save
    pub(crate) saveq: HashSet<ChunkPos>, /// há edições ainda não gravadas
    pub unsaved: bool,
    /// editados fora do alcance: ficam só os dados (sem malha) até o jogador voltar
    stash: HashMap<ChunkPos, Arc<Chunk>>, /// edições locais ainda não enviadas pela rede
    pub log: Vec<(BlockPos, u16)> }

impl World {
    pub fn get(&self, p: BlockPos) -> u16 { self.chunks.get(&p.chunk()).map_or(AIR, |c| c.get(p)) }
    pub fn set(&mut self, p: BlockPos, id: u16) { self.log.push((p, id)); if self.log.len() > 4096 { self.log.remove(0); } self.put(p, id) }
    /// Edição vinda da rede (não volta para o `log`); chunk não carregado vai para o `stash`.
    pub fn set_remote(&mut self, p: BlockPos, id: u16, seed: u32) {
        let c = p.chunk();
        if self.chunks.contains_key(&c) { return self.put(p, id) }
        Arc::make_mut(self.stash.entry(c).or_insert_with(|| Arc::new(Self::gen_chunk(seed, c)))).set(p, id);
    }
    /// Blocos que diferem do terreno gerado (enviados a quem entra).
    pub fn diffs(&self, seed: u32) -> Vec<(BlockPos, u16)> {
        let mut out = vec![];
        for (k, ch) in self.all_chunks().filter(|(k, _)| self.edited.contains(k)) {
            let g = Self::gen_chunk(seed, k);
            for x in 0..16 { for z in 0..16 { for y in 0..256 {
                let p = BlockPos::new(k.x * 16 + x, y, k.z * 16 + z);
                if ch.get(p) != g.get(p) { out.push((p, ch.get(p))) }
            } } }
        }
        out
    }
    fn put(&mut self, p: BlockPos, id: u16) {
        let c = p.chunk();
        Arc::make_mut(self.chunks.entry(c).or_default()).set(p, id);   // Arc: snapshot é barato, cópia só se alguém ainda lê
        self.dirty.insert(c); self.edited.insert(c); self.saveq.insert(c); self.unsaved = true;
        let (x, _, z) = p.local();
        if x == 0 { self.dirty.insert(ChunkPos { x: c.x - 1, z: c.z }); }
        if x == 15 { self.dirty.insert(ChunkPos { x: c.x + 1, z: c.z }); }
        if z == 0 { self.dirty.insert(ChunkPos { x: c.x, z: c.z - 1 }); }
        if z == 15 { self.dirty.insert(ChunkPos { x: c.x, z: c.z + 1 }); }
    }
    /// Cópia dos 3x3 chunks ao redor de `cp` (tudo que o mesher lê): permite malhar em outra thread sem travar o mundo.
    pub fn snapshot(&self, cp: ChunkPos) -> World {
        let mut s = World::default();
        for dx in -1..=1 { for dz in -1..=1 { let k = ChunkPos { x: cp.x + dx, z: cp.z + dz }; if let Some(c) = self.chunks.get(&k) { s.chunks.insert(k, c.clone()); } } }
        s
    }
    /// Chunks alterados desde a última chamada (e que existem): o mesher refaz só esses.
    pub fn take_dirty(&mut self) -> Vec<ChunkPos> {
        let d = std::mem::take(&mut self.dirty);
        d.into_iter().filter(|c| self.chunks.contains_key(c)).collect()
    }
    pub fn chunk_top(&self, c: ChunkPos) -> i32 { self.chunks.get(&c).map_or(0, |c| c.top()) }

    fn noise(seed: u32, x: i32, z: i32) -> f32 {
        let mut h = (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    }
    fn vnoise(seed: u32, x: f32, z: f32) -> f32 {
        let (xi, zi) = (x.floor(), z.floor());
        let (fx, fz) = (x - xi, z - zi);
        let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
        let g = |dx, dz| Self::noise(seed, xi as i32 + dx, zi as i32 + dz);
        let (a, b) = (g(0, 0) + (g(1, 0) - g(0, 0)) * sx, g(0, 1) + (g(1, 1) - g(0, 1)) * sx);
        a + (b - a) * sz
    }
    fn noise3(seed: u32, x: i32, y: i32, z: i32) -> f32 { Self::noise(seed ^ (y as u32).wrapping_mul(0x9E37_79B1), x, z) }
    /// Ruído de valor 3D suave (0..1).
    fn vnoise3(seed: u32, x: f32, y: f32, z: f32) -> f32 {
        let (xi, yi, zi) = (x.floor(), y.floor(), z.floor());
        let s = |f: f32| f * f * (3.0 - 2.0 * f);
        let (fx, fy, fz) = (s(x - xi), s(y - yi), s(z - zi));
        let g = |a, b, c| Self::noise3(seed, xi as i32 + a, yi as i32 + b, zi as i32 + c);
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let (p, q) = (l(l(g(0, 0, 0), g(1, 0, 0), fx), l(g(0, 0, 1), g(1, 0, 1), fx), fz), l(l(g(0, 1, 0), g(1, 1, 0), fx), l(g(0, 1, 1), g(1, 1, 1), fx), fz));
        l(p, q, fy)
    }
    /// Quão montanhoso (0..1, contínuo: altura sem degraus entre biomas).
    fn mount(seed: u32, x: i32, z: i32) -> f32 { let t = ((Self::vnoise(seed ^ 0x53, x as f32 / 150.0, z as f32 / 150.0) - 0.55) / 0.15).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
    pub fn biome(seed: u32, x: i32, z: i32) -> Biome {
        let (t, h) = (Self::vnoise(seed ^ 0x51, x as f32 / 200.0, z as f32 / 200.0), Self::vnoise(seed ^ 0x52, x as f32 / 170.0, z as f32 / 170.0));
        if Self::mount(seed, x, z) > 0.5 { Biome::Mountains } else if t > 0.58 && h < 0.5 { Biome::Desert } else if h > 0.56 { Biome::Forest } else { Biome::Plains }
    }
    /// Y do bloco mais alto da coluna (x, z): colinas suaves + montanhas.
    pub fn height(seed: u32, x: i32, z: i32) -> i32 {
        let (fx, fz) = (x as f32, z as f32);
        (64.0 + (Self::vnoise(seed, fx / 60.0, fz / 60.0) - 0.5) * 14.0 + (Self::vnoise(seed ^ 0x9e37, fx / 14.0, fz / 14.0) - 0.5) * 5.0
            + Self::mount(seed, x, z) * (6.0 + Self::vnoise(seed ^ 0x54, fx / 28.0, fz / 28.0) * 50.0)) as i32
    }
    /// (altura, bloco do topo, bloco abaixo do topo) da coluna: deserto = areia, montanha alta = pedra, manchas de cascalho.
    fn column(seed: u32, x: i32, z: i32) -> (i32, u16, u16) {
        let h = Self::height(seed, x, z);
        let gravel = Self::vnoise(seed ^ 0xA1, x as f32 / 9.0, z as f32 / 9.0) > 0.8;
        match Self::biome(seed, x, z) {
            Biome::Desert => (h, SAND, SAND),
            Biome::Mountains if h > 100 => (h, STONE, STONE),
            _ if gravel => (h, GRAVEL, DIRT),
            _ => (h, GRASS, DIRT),
        }
    }
    /// Altura do tronco se há árvore na coluna (densidade por bioma; só sobre grama).
    fn tree(seed: u32, x: i32, z: i32) -> Option<i32> {
        let d = match Self::biome(seed, x, z) { Biome::Forest => 0.03, Biome::Plains => 0.003, Biome::Mountains => 0.006, Biome::Desert => 0.0 };
        let n = Self::noise(seed ^ 0x7EE, x, z);
        if n >= 0.03 { return None }   // atalho: 99% das colunas saem aqui sem calcular bioma
        (n < d && Self::column(seed, x, z).1 == GRASS).then(|| 4 + (n * 1e5) as i32 % 3)
    }
    /// Minério pelo bloco de pedra (x, y, z): manchas 3D, mais raras e mais fundas conforme o tipo.
    fn ore(seed: u32, x: i32, y: i32, z: i32) -> Option<u16> {
        let v = |k: u32, s: f32| Self::vnoise3(seed ^ k, x as f32 / s, y as f32 / s, z as f32 / s);
        if y < 16 && v(0xD1, 2.0) > 0.9 { Some(DIAMOND_ORE) } else if y < 32 && v(0xD2, 2.0) > 0.9 { Some(GOLD_ORE) }
        else if y < 64 && v(0xD3, 2.2) > 0.88 { Some(IRON_ORE) } else if y < 100 && v(0xD4, 2.4) > 0.86 { Some(COAL_ORE) } else { None }
    }
    /// Caverna = interseção de dois "túneis" de ruído 3D (finos, achatados na vertical); nunca perto da superfície.
    fn cave(seed: u32, x: i32, y: i32, z: i32) -> bool {
        let n = |k: u32| Self::vnoise3(seed ^ k, x as f32 / 22.0, y as f32 / 11.0, z as f32 / 22.0);
        (n(0xC1) - 0.5).abs() < 0.04 && (n(0xC2) - 0.5).abs() < 0.04
    }

    pub fn has(&self, c: ChunkPos) -> bool { self.chunks.contains_key(&c) }
    /// Instala um chunk gerado e marca ele e os 4 vizinhos p/ nova malha (bordas).
    pub fn insert_chunk(&mut self, c: ChunkPos, ch: Chunk) {
        let ch = self.stash.remove(&c).unwrap_or_else(|| Arc::new(ch));   // a versão editada vale mais que a gerada
        self.chunks.insert(c, ch);
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { self.dirty.insert(ChunkPos { x: c.x + dx, z: c.z + dz }); }
    }
    /// Chunks alterados pelo jogador (os que vão para o save).
    /// Todos os chunks carregados (o save grava os que ainda não estão em disco).
    pub(crate) fn all_chunks(&self) -> impl Iterator<Item = (ChunkPos, &Chunk)> { self.chunks.iter().chain(&self.stash).map(|(k, c)| (*k, &**c)) }
    pub(crate) fn restore_chunk(&mut self, k: ChunkPos, c: Chunk) { self.insert_chunk(k, c); self.edited.insert(k); }
    /// Gera 1 chunk só a partir de (seed, posição): sem depender de vizinhos, logo o terreno é infinito e determinístico
    /// (árvores de chunks vizinhos são recalculadas aqui e só a parte interna é escrita).
    /// Camadas: bedrock irregular (0-4), pedra com minérios e cavernas, 3 de subsolo, topo por bioma; depois árvores.
    pub fn gen_chunk(seed: u32, cp: ChunkPos) -> Chunk {
        let mut c = Chunk::default();
        let (bx, bz) = (cp.x * 16, cp.z * 16);
        for x in bx..bx + 16 { for z in bz..bz + 16 {
            let (h, top, sub) = Self::column(seed, x, z);
            for y in 0..=h {
                let id = if y == 0 || (y < 5 && Self::noise3(seed ^ 0xBED, x, y, z) < 0.7 - y as f32 * 0.14) { BEDROCK }
                    else if y == h { top } else if y >= h - 3 { sub }
                    else if y > 5 && y < h - 4 && Self::cave(seed, x, y, z) { continue }
                    else { Self::ore(seed, x, y, z).unwrap_or(STONE) };
                c.set(BlockPos::new(x, y, z), id);
            }
        } }
        let inside = |x: i32, z: i32| x >= bx && x < bx + 16 && z >= bz && z < bz + 16;
        for x in bx - 2..bx + 18 { for z in bz - 2..bz + 18 {
            let Some(th) = Self::tree(seed, x, z) else { continue };
            let h = Self::height(seed, x, z);
            for ly in h + th - 2..=h + th + 1 {
                let r = if ly >= h + th { 1 } else { 2 };
                for dx in -r..=r { for dz in -r..=r {
                    let (lx, lz) = (x + dx, z + dz);
                    if !inside(lx, lz) || (dx == 0 && dz == 0 && ly <= h + th) { continue }
                    if dx.abs() == r && dz.abs() == r && (r == 1 || ly == h + th + 1 || Self::noise3(seed ^ 0x1EAF, lx, ly, lz) < 0.5) { continue }
                    let p = BlockPos::new(lx, ly, lz);
                    if c.get(p) == AIR { c.set(p, LEAVES) }
                } }
            }
            if inside(x, z) { for y in h + 1..=h + th { c.set(BlockPos::new(x, y, z), LOG) } }
        } }
        c
    }
    /// Terreno inicial: `radius` chunks ao redor da origem, gerado por todos os núcleos (resultado idêntico ao serial).
    pub fn terrain(radius: i32, seed: u32) -> Self {
        let ks: Vec<ChunkPos> = (-radius..=radius).flat_map(|x| (-radius..=radius).map(move |z| ChunkPos { x, z })).collect();
        let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(ks.len())));
        std::thread::scope(|s| { for _ in 0..crate::gen::workers() { s.spawn(|| loop {
            let Some(&k) = ks.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
            let c = Self::gen_chunk(seed, k); out.lock().unwrap().push((k, c));
        }); } });
        let mut w = Self::default();
        for (k, c) in out.into_inner().unwrap() { w.insert_chunk(k, c) }
        w
    }
    /// Até `max` chunks faltantes num raio `r` (em chunks) de `c`, os mais próximos primeiro.
    pub fn missing(&self, c: ChunkPos, r: i32, max: usize) -> Vec<ChunkPos> {
        let mut miss: Vec<(i32, ChunkPos)> = vec![];
        for dx in -r..=r { for dz in -r..=r {
            let k = ChunkPos { x: c.x + dx, z: c.z + dz };
            if dx * dx + dz * dz <= r * r && !self.has(k) { miss.push((dx * dx + dz * dz, k)) }
        } }
        miss.sort_unstable_by_key(|m| m.0);
        miss.into_iter().take(max).map(|m| m.1).collect()
    }
    /// Terreno infinito síncrono: gera até `max` chunks faltantes (o jogo usa `Gen`, em threads).
    pub fn stream(&mut self, seed: u32, c: ChunkPos, r: i32, max: usize) {
        for k in self.missing(c, r, max) { self.insert_chunk(k, Self::gen_chunk(seed, k)) }
    }
    /// Descarrega chunks além de `r` de `c` e devolve os removidos. Os editados vão p/ `stash` e voltam quando entram no raio.
    pub fn drop_far(&mut self, c: ChunkPos, r: i32) -> Vec<ChunkPos> {
        let out = |k: &ChunkPos| (k.x - c.x).pow(2) + (k.z - c.z).pow(2) > r * r;
        let back: Vec<ChunkPos> = self.stash.keys().copied().filter(|k| !out(k)).collect();
        for k in back { self.insert_chunk(k, Chunk::default()) }
        let far: Vec<ChunkPos> = self.chunks.keys().copied().filter(out).collect();
        for k in &far { if let Some(ch) = self.chunks.remove(k) { if self.edited.contains(k) { self.stash.insert(*k, ch); } } }
        far
    }

    /// Mundo plano estilo superflat: bedrock, 2 dirt, grass (topo em y=3). `radius` em chunks.
    pub fn flat(radius: i32) -> Self {
        let mut w = Self::default();
        for (cx, cz) in (-radius..=radius).flat_map(|x| (-radius..=radius).map(move |z| (x, z))) {
            for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
                for (y, id) in [BEDROCK, DIRT, DIRT, GRASS].into_iter().enumerate() {
                    w.set(BlockPos::new(cx * 16 + x, y as i32, cz * 16 + z), id);
                }
            }
        }
        w
    }

    /// Raio voxel (Amanatides-Woo): visita cada célula atravessada, sem pular cantos.
    pub fn raycast(&self, o: [f32; 3], d: [f32; 3], max: f32) -> Option<Hit> {
        let mut p = o.map(|v| v.floor() as i32);
        let step = d.map(|v| if v > 0.0 { 1 } else { -1 });
        let delta = d.map(|v| if v == 0.0 { f32::INFINITY } else { (1.0 / v).abs() });
        let mut tmax = [0, 1, 2].map(|i| if d[i] == 0.0 { f32::INFINITY }
            else { (if d[i] > 0.0 { p[i] as f32 + 1.0 - o[i] } else { o[i] - p[i] as f32 }) * delta[i] });
        let mut prev = p;
        loop {
            if self.get(BlockPos::new(p[0], p[1], p[2])) != AIR {
                return Some(Hit { pos: BlockPos::new(p[0], p[1], p[2]), prev: BlockPos::new(prev[0], prev[1], prev[2]) });
            }
            let a = (0..3).min_by(|&i, &j| tmax[i].total_cmp(&tmax[j])).unwrap();
            if tmax[a] > max { return None }
            prev = p; p[a] += step[a]; tmax[a] += delta[a];
        }
    }
}
