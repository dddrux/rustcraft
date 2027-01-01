use crate::{block::*, Chunk};
use rc_core::{BlockPos, ChunkPos};
use std::collections::{HashMap, HashSet};
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc, Mutex};

/// Bioma (define topo, árvores e relevo).
/// Lado da célula que sorteia uma torre de pedra.
pub const TOWER_CELL: i32 = 160;
/// Comprimento do caminho para o leste.
pub const PATH_LEN: i32 = 48;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Biome { Plains, Forest, Desert, Mountains, Birch, Taiga, Swamp, Savanna, Jungle, DarkForest, Snow, /// biomas inspirados em mods: cerejeiras, prado florido e campo de lavanda
    Cherry, Meadow, Lavender,
    /// Onde os cacos da lua caíram: poeira, crateras, cristais e nada verde.
    Shards,
    GiantTaiga, OldBirch, FlowerForest, PaleGarden, Mangrove, Oasis, Badlands, /// pastagens enormes de trigo
    WheatFields }
/// Nível do mar: água preenche as colunas mais baixas que isto.
pub const SEA: i32 = 62;

/// Resultado de um raycast: bloco atingido e o bloco vazio imediatamente antes (onde se coloca).
#[derive(Clone, Copy, Debug, PartialEq)]
/// `fy` = altura (0..1) do ponto atingido dentro da célula.
pub struct Hit { pub pos: BlockPos, pub prev: BlockPos, pub fy: f32 }

#[derive(Default)]
pub struct World { pub seed: Option<u32>, pub(crate) chunks: HashMap<ChunkPos, Arc<Chunk>>, dirty: HashSet<ChunkPos>, edited: HashSet<ChunkPos>, /// chunks a regravar no próximo save
    pub(crate) saveq: HashSet<ChunkPos>, /// há edições ainda não gravadas
    pub unsaved: bool,
    /// luz na mão do jogador (bloco, nível); só afeta a malha, não é salva
    pub held: Option<(BlockPos, u8)>,
    /// editados fora do alcance: ficam só os dados (sem malha) até o jogador voltar
    stash: HashMap<ChunkPos, Arc<Chunk>>, /// edições locais ainda não enviadas pela rede
    pub log: Vec<(BlockPos, u16)>, /// lugares mexidos por `set`, onde areia/cascalho podem ter perdido o apoio
    pub loose: Vec<BlockPos>,
    /// Células que a água vai ocupar: (posição, alcance horizontal que resta).
    pub flow: Vec<(BlockPos, u8)>, /// água corrente (o resto é fonte): alcance que resta
    pub wet: HashMap<BlockPos, u8>, /// água corrente a conferir se ainda tem de onde vir
    pub(crate) check: HashSet<BlockPos>, /// hora do mundo em ticks (DayTime)
    pub time: u64, /// fogos lidos do save, para o jogo voltar a queimar
    pub ignited: Vec<BlockPos> }

impl World {
    pub fn chunk(&self, c: ChunkPos) -> Option<&Chunk> { self.chunks.get(&c).map(|c| &**c) }
    pub fn get(&self, p: BlockPos) -> u16 { self.chunks.get(&p.chunk()).map_or(AIR, |c| c.get(p)) }
    pub fn set(&mut self, p: BlockPos, id: u16) { self.wet.remove(&p); self.log.push((p, id)); if self.log.len() > 40_000 { self.log.remove(0); }
        self.loose.extend([p, BlockPos::new(p.x, p.y + 1, p.z)]); self.put(p, id); self.tall_wheat(p, id) }
    /// Trigo maduro nos Campos de Trigo ganha a segunda metade; sem a base madura ela some.
    fn tall_wheat(&mut self, p: BlockPos, id: u16) {
        use crate::block::{CROP_RIPE, WHEAT_TOP};
        let up = BlockPos::new(p.x, p.y + 1, p.z);
        if id == CROP_RIPE && self.get(up) == 0 && self.wheat_field(p.x, p.z) { self.set(up, WHEAT_TOP) }
        else if id != CROP_RIPE && self.get(up) == WHEAT_TOP { self.set(up, 0) }
    }
    /// A coluna está nos Campos de Trigo (lá a plantação dispensa terra arada).
    pub fn wheat_field(&self, x: i32, z: i32) -> bool { self.seed.is_some_and(|s| Self::biome(s, x, z) == Biome::WheatFields) }
    /// Onde a geração semeia o trigal: quase plano, cortado por trilhas sinuosas.
    fn trigal(seed: u32, x: i32, z: i32, h: i32) -> bool {
        Self::biome(seed, x, z) == Biome::WheatFields && Self::slope(seed, x, z, h) <= 1 && (Self::vnoise(seed ^ 0x7717, x as f32 / 23.0, z as f32 / 23.0) - 0.5).abs() > 0.025
    }
    /// Edição vinda da rede (não volta para o `log`); chunk não carregado vai para o `stash`.
    pub fn set_remote(&mut self, p: BlockPos, id: u16, seed: u32) {
        self.wet.remove(&p);
        self.loose.extend([p, BlockPos::new(p.x, p.y + 1, p.z)]);   // edição do convidado também solta areia e água no host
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
    /// Edição em massa (explosões) na casca `r0..r1` ao redor de `c`; abaixo do centro a distância é
    /// esticada (cratera rasa). Cada chunk é copiado e marcado uma vez só.
    pub fn blast(&mut self, c: BlockPos, r0: f32, r1: f32, map: impl Fn(BlockPos, u16, f32) -> Option<u16>) -> usize {
        let (r, mut total) = (r1.ceil() as i32, 0);
        for cx in (c.x - r) >> 4..=(c.x + r) >> 4 { for cz in (c.z - r) >> 4..=(c.z + r) >> 4 {
            let cp = ChunkPos { x: cx, z: cz };
            let Some(arc) = self.chunks.get_mut(&cp) else { continue };
            let mut edits = vec![];
            for x in (cx * 16).max(c.x - r)..=(cx * 16 + 15).min(c.x + r) { for z in (cz * 16).max(c.z - r)..=(cz * 16 + 15).min(c.z + r) {
                let flat = ((x - c.x).pow(2) + (z - c.z).pow(2)) as f32;
                if flat >= r1 * r1 { continue }
                for y in (c.y - r).max(1)..=(c.y + r).min(255) {
                    let dy = (y - c.y) as f32 * if y < c.y { 1.6 } else { 1.0 };
                    let d = (flat + dy * dy).sqrt();
                    if d < r0 || d >= r1 { continue }
                    let p = BlockPos::new(x, y, z);
                    let id = arc.get(p);
                    if id == 0 { continue }
                    if let Some(n) = map(p, id, d) { if n != id { edits.push((p, n, d > r1 - 2.0)) } }
                }
            } }
            if edits.is_empty() { continue }
            let ch = Arc::make_mut(arc);
            for &(p, n, rim) in &edits {
                ch.set(p, n); self.wet.remove(&p); self.log.push((p, n));
                if rim { self.loose.extend([p, BlockPos::new(p.x, p.y + 1, p.z)]) }
            }
            total += edits.len();
            for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { self.dirty.insert(ChunkPos { x: cx + dx, z: cz + dz }); }
            self.edited.insert(cp); self.saveq.insert(cp); self.unsaved = true;
        } }
        if self.log.len() > 40_000 { let over = self.log.len() - 40_000; self.log.drain(..over); }
        total
    }
    fn put(&mut self, p: BlockPos, id: u16) {
        let c = p.chunk();
        let old = self.get(p);
        Arc::make_mut(self.chunks.entry(c).or_default()).set(p, id);
        if crate::block::emits(old) > 0 || crate::block::emits(id) > 0 {   // a luz alcança os vizinhos
            for dx in -1..=1 { for dz in -1..=1 { self.dirty.insert(ChunkPos { x: c.x + dx, z: c.z + dz }); } }
        }   // Arc: snapshot é barato, cópia só se alguém ainda lê
        self.dirty.insert(c); self.edited.insert(c); self.saveq.insert(c); self.unsaved = true;
        let (x, _, z) = p.local();
        if x == 0 { self.dirty.insert(ChunkPos { x: c.x - 1, z: c.z }); }
        if x == 15 { self.dirty.insert(ChunkPos { x: c.x + 1, z: c.z }); }
        if z == 0 { self.dirty.insert(ChunkPos { x: c.x, z: c.z - 1 }); }
        if z == 15 { self.dirty.insert(ChunkPos { x: c.x, z: c.z + 1 }); }
    }
    /// Cópia dos 3x3 chunks ao redor de `cp` (tudo que o mesher lê): permite malhar em outra thread sem travar o mundo.
    pub fn has_torch(&self, c: ChunkPos) -> bool { self.chunks.get(&c).is_some_and(|c| c.sections.iter().flatten().any(|s| s.iter().any(|&b| crate::block::emits(b) > 0))) }
    pub fn loaded(&self, p: BlockPos) -> bool { self.chunks.contains_key(&ChunkPos { x: p.x >> 4, z: p.z >> 4 }) }
    pub fn snapshot(&self, cp: ChunkPos) -> World {
        let mut s = World::default();
        s.seed = self.seed;
        s.held = self.held;
        for dx in -1..=1 { for dz in -1..=1 { let k = ChunkPos { x: cp.x + dx, z: cp.z + dz }; if let Some(c) = self.chunks.get(&k) { s.chunks.insert(k, c.clone()); } } }
        // níveis da água corrente (a malha precisa deles para a altura da superfície)
        s.wet = self.wet.iter().filter(|(p, _)| { let c = p.chunk(); (c.x - cp.x).abs() <= 1 && (c.z - cp.z).abs() <= 1 }).map(|(p, r)| (*p, *r)).collect();
        s
    }
    /// Chunks alterados desde a última chamada (e que existem): o mesher refaz só esses.
    pub fn take_dirty(&mut self) -> Vec<ChunkPos> {
        let d = std::mem::take(&mut self.dirty);
        d.into_iter().filter(|c| self.chunks.contains_key(c)).collect()
    }
    /// Altura (0..1) da água na célula `p`: cheia sob mais água; corrente baixa conforme se afasta da fonte.
    pub fn water_height(&self, p: BlockPos) -> f32 {
        if self.get(BlockPos::new(p.x, p.y + 1, p.z)) == crate::block::WATER { return 1.0 }
        self.wet.get(&p).map_or(8.0, |&r| r as f32 + 1.0) / 9.0
    }
    pub fn chunk_top(&self, c: ChunkPos) -> i32 { self.chunks.get(&c).map_or(0, |c| c.top()) }

    pub(crate) fn noise(seed: u32, x: i32, z: i32) -> f32 {
        let mut h = (x as u32).wrapping_mul(374761393) ^ (z as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(2246822519);
        h = (h ^ (h >> 13)).wrapping_mul(1274126177);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32
    }
    pub fn vnoise(seed: u32, x: f32, z: f32) -> f32 {
        let (xi, zi) = (floor(x), floor(z));
        let (fx, fz) = (x - xi as f32, z - zi as f32);
        let (sx, sz) = (fx * fx * (3.0 - 2.0 * fx), fz * fz * (3.0 - 2.0 * fz));
        let g = |dx, dz| Self::noise(seed, xi + dx, zi + dz);
        let (a, b) = (g(0, 0) + (g(1, 0) - g(0, 0)) * sx, g(0, 1) + (g(1, 1) - g(0, 1)) * sx);
        a + (b - a) * sz
    }
    pub(crate) fn noise3(seed: u32, x: i32, y: i32, z: i32) -> f32 { Self::noise(seed ^ (y as u32).wrapping_mul(0x9E37_79B1), x, z) }
    /// Ruído de valor 3D suave (0..1).
    fn vnoise3(seed: u32, x: f32, y: f32, z: f32) -> f32 {
        let (xi, yi, zi) = (floor(x) as f32, floor(y) as f32, floor(z) as f32);
        let s = |f: f32| f * f * (3.0 - 2.0 * f);
        let (fx, fy, fz) = (s(x - xi), s(y - yi), s(z - zi));
        let g = |a, b, c| Self::noise3(seed, xi as i32 + a, yi as i32 + b, zi as i32 + c);
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let (p, q) = (l(l(g(0, 0, 0), g(1, 0, 0), fx), l(g(0, 0, 1), g(1, 0, 1), fx), fz), l(l(g(0, 1, 0), g(1, 1, 0), fx), l(g(0, 1, 1), g(1, 1, 1), fx), fz));
        l(p, q, fy)
    }
    /// O tipo de mundo vai dentro da semente: assim o save e o convidado já o recebem sem formato novo.
    pub fn is_flat(seed: u32) -> bool { seed >> 16 == 0xF1A7 }
    pub fn typed_seed(seed: u32, flat: bool) -> u32 {
        if flat { 0xF1A7_0000 | (seed & 0xFFFF) } else if Self::is_flat(seed) { seed ^ 0x8000_0000 } else { seed }
    }
    pub fn biome(seed: u32, x: i32, z: i32) -> Biome {
        const N: usize = 64;
        thread_local! { static C: std::cell::RefCell<Vec<Option<(u32, i32, i32, Biome)>>> = std::cell::RefCell::new(vec![None; N * N]); }
        let i = (x as usize & (N - 1)) * N + (z as usize & (N - 1));
        if let Some((s, a, b, v)) = C.with(|c| c.borrow()[i]) { if (s, a, b) == (seed, x, z) { return v } }
        let v = Self::biome_at(seed, x, z);
        C.with(|c| c.borrow_mut()[i] = Some((seed, x, z, v)));
        v
    }
    fn biome_at(seed: u32, x: i32, z: i32) -> Biome {
        if Self::is_flat(seed) { return Biome::Plains }
        let v = |k: u32, s: f32| Self::vnoise(seed ^ k, x as f32 / s, z as f32 / s);
        if crate::terrain::mountains(seed, x, z) > 0.3 { return Biome::Mountains }
        if Self::shards(seed, x, z) > 0.5 { return Biome::Shards }
        let rough = |k: u32| (v(k, 11.0) - 0.5) * 0.045;
        let (t, h) = (v(0x51, 340.0) + rough(0x61), v(0x52, 290.0) + rough(0x62));
        if t < 0.27 { Biome::Snow }
        else if t < 0.37 { if v(0x55, 240.0) > 0.58 { Biome::GiantTaiga } else { Biome::Taiga } }
        else if t > 0.6 { if h < 0.45 { let w = v(0x56, 200.0); if w > 0.62 { Biome::Badlands } else if w < 0.3 { Biome::Oasis } else { Biome::Desert } } else if h < 0.58 { Biome::Savanna } else if h > 0.71 { Biome::Mangrove } else { Biome::Jungle } }
        else if h > 0.67 { Biome::Swamp }
        else if v(0x59, 380.0) > 0.6 { Biome::WheatFields }
        else if v(0x54A, 220.0) > 0.66 { if h > 0.5 { Biome::Cherry } else { Biome::Meadow } }
        else if v(0x54A, 220.0) < 0.27 && h < 0.53 { Biome::Lavender }
        else if h > 0.5 { let w = v(0x53, 220.0); if w > 0.6 { if v(0xBA1E, 160.0) > 0.58 { Biome::PaleGarden } else { Biome::DarkForest } } else if w < 0.4 { if v(0x57, 180.0) > 0.55 { Biome::OldBirch } else { Biome::Birch } } else if v(0x58, 160.0) > 0.63 { Biome::FlowerForest } else { Biome::Forest } }
        else { Biome::Plains }
    }
    /// Peso (0..1) do bioma dos Cacos. Longe do ponto inicial, para o começo do jogo ter madeira.
    pub(crate) fn shards(seed: u32, x: i32, z: i32) -> f32 {
        let ramp = |v: f32| v.clamp(0.0, 1.0);
        let n = Self::vnoise(seed ^ 0xCAC0, x as f32 / 190.0, z as f32 / 190.0);
        ramp((n - 0.66) / 0.08) * ramp(((x as f32).hypot(z as f32) - 200.0) / 80.0)
    }
    /// Cratera da célula 40×40: centro e raio.
    fn crater(seed: u32, gx: i32, gz: i32) -> (i32, i32, i32) {
        let r = |k: u32| Self::noise(seed ^ k, gx, gz);
        (gx * 40 + 12 + (r(0xCAC1) * 16.0) as i32, gz * 40 + 12 + (r(0xCAC2) * 16.0) as i32, 6 + (r(0xCAC3) * 6.0) as i32)
    }
    /// Desnível da cratera: fundo côncavo e borda levantada.
    pub(crate) fn crater_dy(seed: u32, x: i32, z: i32) -> f32 {
        let (cx, cz, r) = Self::crater(seed, x.div_euclid(40), z.div_euclid(40));
        let t = ((x - cx) as f32).hypot((z - cz) as f32) / r as f32;
        if t < 1.0 { -(1.0 - t * t) * r as f32 * 0.5 + t * t * 2.0 } else { (2.0 - (t - 1.0) * 6.0).max(0.0) }
    }
    /// Cristais no fundo das crateras, lascas soltas e troncos secos.
    fn shard_features(seed: u32, c: &mut Chunk, bx: i32, bz: i32) {
        for x in bx..bx + 16 { for z in bz..bz + 16 {
            if Self::shards(seed, x, z) <= 0.5 || Self::biome(seed, x, z) != Biome::Shards { continue }
            let (cx, cz, r) = Self::crater(seed, x.div_euclid(40), z.div_euclid(40));
            let (dx, dz) = ((x - cx).abs(), (z - cz).abs());
            let n = Self::noise(seed ^ 0xCAC4, x, z);
            let (id, len) = if dx + dz == 0 { (MOON_SHARD, r - 2) }
                else if dx <= 2 && dz <= 2 && n < 0.4 { (MOON_SHARD, 1 + (n * 10.0) as i32) }
                else if n < 0.004 { (MOON_SHARD, 1 + (n * 500.0) as i32) }
                else if n > 0.996 { (LOG, 2 + ((n - 0.996) * 700.0) as i32) }
                else { continue };
            let h = Self::height(seed, x, z);
            if h <= SEA { continue }
            for y in 1..=len { c.set(BlockPos::new(x, h + y, z), id) }
        } }
    }
    /// Y do bloco mais alto da coluna (x, z): colinas suaves + montanhas.
    /// Torre da célula `(gx, gz)`: centro e altura do chão. Só em terra firme.
    pub fn tower_at(seed: u32, gx: i32, gz: i32) -> Option<(i32, i32, i32)> {
        if Self::noise(seed ^ 0x70E0, gx, gz) >= 0.35 { return None }
        let at = |k: u32| 8 + (Self::noise(seed ^ k, gx, gz) * (TOWER_CELL - 16) as f32) as i32;
        let (x, z) = (gx * TOWER_CELL + at(0x70E1), gz * TOWER_CELL + at(0x70E2));
        let h = Self::height(seed, x, z);
        (h > SEA && h < 200).then_some((x, h, z))
    }
    pub fn height(seed: u32, x: i32, z: i32) -> i32 { if Self::is_flat(seed) { return 3 } crate::village::level(seed, x, z, Self::raw_height(seed, x, z)) }
    /// Relevo natural, antes de nivelar o terreno das vilas.
    pub(crate) fn raw_height(seed: u32, x: i32, z: i32) -> i32 { crate::terrain::height(seed, x, z) }
    /// (altura, bloco do topo, bloco abaixo do topo) da coluna: fundo/praia e deserto = areia, neve, montanha alta = pedra.
    pub(crate) fn column(seed: u32, x: i32, z: i32) -> (i32, u16, u16) {
        let h = Self::height(seed, x, z);
        let gravel = Self::vnoise(seed ^ 0xA1, x as f32 / 9.0, z as f32 / 9.0) > 0.8;
        let edge = (Self::vnoise(seed ^ 0xA2, x as f32 / 6.0, z as f32 / 6.0) * 8.0) as i32 - 4;
        let beach = SEA + (Self::vnoise(seed ^ 0xA3, x as f32 / 30.0, z as f32 / 30.0) * 2.4) as i32;
        match Self::biome(seed, x, z) {
            _ if h < SEA => {
                // fundo em manchas: areia no raso, argila, cascalho e pedra nua no fundo
                let p = Self::vnoise(seed ^ 0x5EAB, x as f32 / 14.0, z as f32 / 14.0);
                let d = SEA - h;
                let top = if d > 16 && p > 0.62 { STONE } else if d > 4 && p < 0.22 { DIRT } else if gravel || d > 14 && p < 0.5 { GRAVEL } else { SAND };
                (h, top, if top == STONE { STONE } else { DIRT })
            }
            Biome::Snow => (h, SNOW, DIRT),
            Biome::Shards => (h, MOON_DUST, STONE),
            // montanha: neve no alto e onde não é íngreme, paredões de pedra, cascalho nas encostas, prado alpino abaixo
            Biome::Mountains if h > SEA + 6 => {
                let steep = Self::slope(seed, x, z, h);
                if h > 122 + edge * 2 && steep < 5 { (h, SNOW, STONE) }
                else if steep >= 4 || h > 112 + edge * 3 { (h, STONE, STONE) }
                else if gravel && (steep >= 2 || h > 96) { (h, GRAVEL, STONE) }
                else { (h, GRASS, DIRT) }
            }
            Biome::Desert => (h, SAND, SAND),
            Biome::Badlands => (h, Self::strata(h).unwrap_or(TERRACOTTA), TERRACOTTA),
            Biome::Oasis if Self::vnoise(seed ^ 0x0A515, x as f32 / 11.0, z as f32 / 11.0) < 0.5 => (h, SAND, SAND),
            b if h <= beach && b != Biome::Swamp => (h, SAND, SAND),
            _ if gravel && h <= SEA + 2 => (h, GRAVEL, DIRT),
            b if b != Biome::Swamp && h > SEA + 3 && Self::slope(seed, x, z, h) >= 4 => (h, if edge > 1 { COBBLE } else { STONE }, STONE),
            _ => (h, GRASS, DIRT),
        }
    }
    /// Camada colorida dos paredões em terras quentes (None = pedra normal).
    fn strata(y: i32) -> Option<u16> { if y <= 66 { return None } match y % 9 { 0 | 1 | 4 => Some(TERRACOTTA), 6 => Some(SAND), _ => None } }
    /// Pedra do subsolo: bolsões de granito, diorito, andesito e calcita.
    fn rock(seed: u32, x: i32, y: i32, z: i32) -> u16 {
        let n = Self::noise3(seed ^ 0x57CE, (x + (y & 1)).div_euclid(5), y.div_euclid(4), (z + (y >> 1 & 1)).div_euclid(5));
        if n < 0.04 { GRANITE } else if n < 0.08 { DIORITE } else if n < 0.12 { ANDESITE } else if n < 0.13 && y > 48 { CALCITE } else { STONE }
    }
    /// Maior desnível para os 4 vizinhos a 1 bloco.
    fn slope(seed: u32, x: i32, z: i32, h: i32) -> i32 { [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|&(a, b)| (Self::height(seed, x + a, z + b) - h).abs()).max().unwrap_or(0) }
    /// Altura do tronco se há árvore na coluna (densidade por bioma; só sobre grama).
    fn tree(seed: u32, x: i32, z: i32) -> Option<i32> {
        let n = Self::noise(seed ^ 0x7EE, x, z);
        if n >= 0.05 { return None }   // atalho: 99% das colunas saem aqui sem calcular bioma
        let d = match Self::biome(seed, x, z) { Biome::Forest => 0.03, Biome::Plains => 0.003, Biome::Mountains => 0.006, Biome::Desert => 0.0, Biome::Shards => 0.0,
            Biome::Birch => 0.028, Biome::Taiga => 0.028, Biome::Swamp => 0.01, Biome::Savanna => 0.005, Biome::Jungle => 0.048, Biome::DarkForest => 0.048, Biome::Snow => 0.008,
            Biome::Cherry => 0.022, Biome::Meadow => 0.0015, Biome::Lavender => 0.001,
            Biome::GiantTaiga => 0.018, Biome::OldBirch => 0.028, Biome::FlowerForest => 0.012, Biome::PaleGarden => 0.045, Biome::Mangrove => 0.04, Biome::Oasis => 0.014, Biome::Badlands => 0.003, Biome::WheatFields => 0.0006 };
        if crate::village::near(seed, x, z).is_some_and(|v| v.1 < 27.0) { return None }
        let grove = (Self::vnoise(seed ^ 0x7EF, x as f32 / 28.0, z as f32 / 28.0) * 2.6 - 0.3).clamp(0.15, 1.6);
        let d = (d * grove).min(0.049);
        // altura mínima e variação por tipo; 1 em 5 carvalhos é grande
        let (lo, var) = match Self::biome(seed, x, z) { Biome::Jungle => (7, 6), Biome::Taiga | Biome::Snow | Biome::Mountains => (6, 5), Biome::Birch => (5, 4), Biome::Savanna => (4, 3), Biome::DarkForest => (5, 3), Biome::Cherry => (5, 2), Biome::GiantTaiga => (13, 6), Biome::OldBirch => (8, 4), Biome::Mangrove => (6, 3), Biome::Oasis => (6, 3), Biome::Badlands => (3, 3), Biome::PaleGarden => (5, 3), _ => (4, 4) };
        let v = Self::noise(seed ^ 0x7A11, x, z);
        (n < d && { let top = Self::column(seed, x, z).1; matches!(top, GRASS | SNOW) || Self::biome(seed, x, z) == Biome::Badlands && Self::height(seed, x, z) > SEA }).then(|| lo + (v * var as f32) as i32 % var + if var == 4 && v > 0.8 { 2 } else { 0 })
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
    pub(crate) fn restore_chunk(&mut self, k: ChunkPos, c: Chunk) {
        for (s, sec) in c.sections.iter().enumerate().filter_map(|(s, b)| Some((s, b.as_ref()?))) {
            for (i, _) in sec.iter().enumerate().filter(|b| *b.1 == FIRE) {
                self.ignited.push(BlockPos::new(k.x * 16 + (i & 15) as i32, (s * 16 + (i >> 8)) as i32, k.z * 16 + (i >> 4 & 15) as i32));
            }
        }
        self.insert_chunk(k, c); self.edited.insert(k);
    }
    /// Gera 1 chunk só a partir de (seed, posição): sem depender de vizinhos, logo o terreno é infinito e determinístico
    /// (árvores de chunks vizinhos são recalculadas aqui e só a parte interna é escrita).
    /// Camadas: bedrock irregular (0-4), pedra com minérios e cavernas, 3 de subsolo, topo por bioma; depois árvores.
    pub fn gen_chunk(seed: u32, cp: ChunkPos) -> Chunk {
        let mut c = Chunk::default();
        let (bx, bz) = (cp.x * 16, cp.z * 16);
        if Self::is_flat(seed) {   // mundo plano: bedrock, 2 de terra e grama
            for x in bx..bx + 16 { for z in bz..bz + 16 { for (y, id) in [BEDROCK, DIRT, DIRT, GRASS].into_iter().enumerate() { c.set(BlockPos::new(x, y as i32, z), id) } } }
            return c;
        }
        for x in bx..bx + 16 { for z in bz..bz + 16 {
            let (h, top, sub) = Self::column(seed, x, z);
            // cavernas e minérios: o ruído 3D é reaproveitado ao subir a coluna (mesmo resultado, bem menos contas)
            let col = |k: u32, sx: f32, sy: f32| Noise3Col::new(seed ^ k, x as f32 / sx, z as f32 / sx, sy);
            let mut caves = [col(0xC1, 22.0, 11.0), col(0xC2, 22.0, 11.0)];
            let mut ores = [col(0xD1, 2.0, 2.0), col(0xD2, 2.0, 2.0), col(0xD3, 2.2, 2.2), col(0xD4, 2.4, 2.4)];
            let bio = Self::biome(seed, x, z);
            let mesa = h > 70 && matches!(bio, Biome::Desert | Biome::Savanna) || bio == Biome::Badlands;
            // camadas inclinadas de rocha visíveis nos paredões
            let tilt = (Self::vnoise(seed ^ 0x57A7, x as f32 / 40.0, z as f32 / 40.0) * 14.0) as i32;
            let layered = h > 80 && bio == Biome::Mountains;
            for y in 0..=h {
                let id = if y == 0 || (y < 5 && Self::noise3(seed ^ 0xBED, x, y, z) < 0.7 - y as f32 * 0.14) { BEDROCK }
                    else if y == h { top }
                    else if let Some(s) = Self::strata(y).filter(|_| mesa) { s }
                    else if layered && y > 72 && y < h && (y + tilt) % 13 < 2 { COBBLE }
                    else if y >= h - 3 { sub }
                    else if y > 5 && y < h - 4 && (caves[0].at(y) - 0.5).abs() < 0.04 && (caves[1].at(y) - 0.5).abs() < 0.04 { continue }
                    else if y > 5 && y < 14 && y < h - 5 && Self::cave(seed, x, y + 1, z) && Self::noise3(seed ^ 0x1A7A, x, y, z) < 0.3 { MAGMA }
                    else if y < 16 && ores[0].at(y) > 0.9 { DIAMOND_ORE } else if y < 32 && ores[1].at(y) > 0.9 { GOLD_ORE }
                    else if y < 64 && ores[2].at(y) > 0.88 { IRON_ORE } else if y < 100 && ores[3].at(y) > 0.86 { COAL_ORE } else { Self::rock(seed, x, y, z) };
                c.set(BlockPos::new(x, y, z), id);
            }
            for y in h + 1..=SEA { c.set(BlockPos::new(x, y, z), WATER) }
        } }
        let inside = |x: i32, z: i32| x >= bx && x < bx + 16 && z >= bz && z < bz + 16;
        for x in bx - 7..bx + 23 { for z in bz - 7..bz + 23 {
            let Some(th) = Self::tree(seed, x, z) else { continue };
            let h = Self::height(seed, x, z);
            let bio = Self::biome(seed, x, z);
            let log = match bio { Biome::Taiga | Biome::Snow | Biome::Mountains => WOOD0, Biome::Birch => WOOD0 + 4, Biome::Jungle => WOOD0 + 8, Biome::Savanna => WOOD0 + 12, Biome::PaleGarden => WOOD1 + 8, Biome::DarkForest => WOOD0 + 16, Biome::GiantTaiga => WOOD0, Biome::OldBirch => WOOD0 + 4, Biome::Mangrove => WOOD1 + 4, Biome::Oasis => WOOD0 + 8, Biome::Badlands => WOOD0 + 12, Biome::FlowerForest if Self::noise(seed ^ 0x313, x, z) < 0.45 => WOOD0 + 4, Biome::Cherry => WOOD1, Biome::Swamp => WOOD1 + 4, Biome::Forest if Self::noise(seed ^ 0x313, x, z) < 0.18 => WOOD0 + 4, _ => LOG };
            if Self::special_tree(&mut c, seed, cp, (x, h, z), th, bio, log) { continue }
            let top = h + th;
            let leaf = if bio == Biome::Cherry { CHERRY_LEAVES } else { crate::block::leaves_of(log) };
            let conifer = matches!(bio, Biome::Taiga | Biome::Snow | Biome::Mountains);
            // super árvore: tronco 2x2, galhos longos e copa larga (selva e floresta escura têm mais)
            let often = if matches!(bio, Biome::Jungle | Biome::DarkForest) { 0.3 } else { 0.1 };
            let giant = !conifer && bio != Biome::Savanna && bio != Biome::Cherry && th >= 7 && Self::noise(seed ^ 0x61A7, x, z) < often;
            let top = if giant { top + 4 } else { top };
            // copa: (camada, raio) por tipo de árvore
            let layers: &[(i32, i32)] = match bio {
                Biome::Taiga | Biome::Snow | Biome::Mountains if th >= 8 => &[(-6, 2), (-5, 1), (-4, 2), (-3, 1), (-2, 2), (-1, 1), (0, 1), (1, 1), (2, 0)],
                Biome::Taiga | Biome::Snow | Biome::Mountains => &[(-3, 2), (-2, 1), (-1, 2), (0, 1), (1, 1), (2, 0)],   // pinheiro
                Biome::Savanna => &[(0, 2), (1, 1)],                                                       // acácia chata
                Biome::Cherry => &[(-2, 2), (-1, 3), (0, 3), (1, 2), (2, 1)],   // copa larga e redonda
                _ if giant => &[(-3, 2), (-2, 3), (-1, 3), (0, 2), (1, 2), (2, 1)],
                _ => &[(-2, 2), (-1, 2), (0, 1), (1, 1)],
            };
            for &(dy, r) in layers {
                let ly = top + dy;
                for dx in -r..=r { for dz in -r..=r {
                    let (lx, lz) = (x + dx, z + dz);
                    if !inside(lx, lz) || (dx == 0 && dz == 0 && ly <= top) { continue }
                    if r > 0 && dx.abs() + dz.abs() > r + 1 && (giant || bio == Biome::Cherry) { continue }
                    if r > 0 && dx.abs() == r && dz.abs() == r && (r == 1 || dy == 1 || Self::noise3(seed ^ 0x1EAF, lx, ly, lz) < 0.5) { continue }
                    let p = BlockPos::new(lx, ly, lz);
                    if c.get(p) == AIR { c.set(p, leaf) }
                } }
            }
            // tronco: grosso embaixo, afina na ponta (os 2 últimos blocos)
            let thin_from = top - 1;
            let foot: &[(i32, i32)] = if giant { &[(0, 0), (1, 0), (0, 1), (1, 1)] } else { &[(0, 0)] };
            for &(ox, oz) in foot {
                let (tx, tz) = (x + ox, z + oz);
                if !inside(tx, tz) { continue }
                let end = if ox + oz == 0 { top } else { top - 3 };
                for y in Self::height(seed, tx, tz).min(h) + 1..=end {
                    let id = if y >= thin_from && th >= 6 { crate::block::branch_of(log, 1, true) } else { log };
                    c.set(BlockPos::new(tx, y, tz), id)
                }
            }
            // galhos: grossos junto ao tronco e finos na ponta, com um tufo de folhas (pinheiros não têm)
            if th < 6 || conifer { continue }
            let pick = (Self::noise(seed ^ 0xB4A, x, z) * 1e4) as usize;
            let count = if giant { 6 } else { 1 + (th >= 8) as usize + (th >= 10) as usize };
            for i in 0..count {
                let (dx, dz) = [(1, 0), (0, 1), (-1, 0), (0, -1)][(pick + i) % 4];
                let len = if giant { 3 + ((pick >> (i + 2)) & 1) as i32 } else { 1 + ((pick >> (i + 2)) & 1) as i32 };
                let y = if giant { top - 4 - i as i32 } else { top - 2 - i as i32 };
                // no tronco 2x2, o galho sai da face do lado para onde vai
                let (sx, sz) = if giant { (x + (dx > 0) as i32, z + (dz > 0) as i32) } else { (x, z) };
                for ox in -1..=1 { for oz in -1..=1 { for oy in 0..=1 {
                    let (lx, lz) = (sx + dx * len + ox, sz + dz * len + oz);
                    if !inside(lx, lz) || (oy == 1 && ox != 0 && oz != 0) { continue }
                    let p = BlockPos::new(lx, y + oy, lz);
                    if c.get(p) == AIR { c.set(p, leaf) }
                } } }
                for k in 1..=len {
                    let p = BlockPos::new(sx + dx * k, y, sz + dz * k);
                    let id = crate::block::branch_of(log, if dx != 0 { 0 } else { 2 }, k <= len / 2 || giant && k <= 2);
                    if inside(p.x, p.z) && (c.get(p) == AIR || crate::block::is_leaves(c.get(p))) { c.set(p, id) }
                }
            }
        } }
        // torres de vigia de pedra (raras; base 5x5, porta ao sul, topo quebrado)
        for gx in (bx - 8).div_euclid(TOWER_CELL)..=(bx + 23).div_euclid(TOWER_CELL) { for gz in (bz - 8).div_euclid(TOWER_CELL)..=(bz + 23).div_euclid(TOWER_CELL) {
            let Some((tx, h, tz)) = Self::tower_at(seed, gx, gz) else { continue };
            for dx in -2..=2i32 { for dz in -2..=2i32 {
                if !inside(tx + dx, tz + dz) { continue }
                let wall = dx.abs() == 2 || dz.abs() == 2;
                let top = if wall { 6 + (Self::noise(seed ^ 0x70E3, tx + dx, tz + dz) * 3.0) as i32 } else { 8 };
                for y in -4..=top {
                    let door = dz == 2 && dx == 0 && (y == 1 || y == 2);
                    let id = if y <= 0 { COBBLE } else if !wall || door { AIR } else if (dx + y) % 3 == 0 { STONE } else { COBBLE };
                    c.set(BlockPos::new(tx + dx, h + y, tz + dz), id);
                }
            } }
        } }
        // caminho de cascalho que sai de cada torre para o leste
        for gx in (bx - 7 - PATH_LEN).div_euclid(TOWER_CELL)..=(bx + 15).div_euclid(TOWER_CELL) { for gz in bz.div_euclid(TOWER_CELL)..=(bz + 15).div_euclid(TOWER_CELL) {
            let Some((tx, _, tz)) = Self::tower_at(seed, gx, gz) else { continue };
            // no fim do caminho: um quadrado partido de pedra, com um canto faltando
            let (ex, eh) = (tx + 5 + PATH_LEN, Self::height(seed, tx + 5 + PATH_LEN, tz));
            for dx in -2..=2i32 { for dz in -2..=2i32 {
                if (dx.abs() != 2 && dz.abs() != 2) || (dx > 0 && dz > 0) || !inside(ex + dx, tz + dz) || eh <= SEA { continue }
                for y in -2..=if dx.abs() == 2 && dz.abs() == 2 { 3 } else { 1 } { c.set(BlockPos::new(ex + dx, eh + y, tz + dz), if y == 3 { STONE } else { COBBLE }) }
            } }
            for x in tx + 3..tx + 3 + PATH_LEN { for z in tz..=tz + 1 {
                if !inside(x, z) || Self::noise(seed ^ 0x70E4, x, z) < 0.15 { continue }
                let p = BlockPos::new(x, Self::height(seed, x, z), z);
                if matches!(c.get(p), GRASS | DIRT | SNOW | SAND) { c.set(p, GRAVEL) }
            } }
        } }
        // arbustos (moitas arredondadas, algumas floridas) e pedras soltas; margem p/ atravessar a divisa de chunks
        for x in bx - 2..bx + 18 { for z in bz - 2..bz + 18 {
            let n = Self::noise(seed ^ 0xB054, x, z);
            if n >= 0.045 { continue }
            let (h, top, _) = Self::column(seed, x, z);
            if !matches!(top, GRASS | SNOW | STONE) || h < SEA || Self::tree(seed, x, z).is_some() { continue }
            if crate::village::near(seed, x, z).is_some_and(|v| v.1 < 25.0) { continue }
            let bio = Self::biome(seed, x, z);
            let (bush, rock, log) = match bio { Biome::Jungle => (0.045, 0.0, WOOD0 + 8), Biome::DarkForest => (0.022, 0.001, WOOD0 + 16), Biome::Forest => (0.016, 0.001, LOG), Biome::Birch => (0.012, 0.0, WOOD0 + 4),
                Biome::Taiga => (0.009, 0.003, WOOD0), Biome::Swamp => (0.01, 0.0, LOG), Biome::Savanna => (0.006, 0.002, WOOD0 + 12), Biome::Plains => (0.004, 0.0007, LOG), Biome::Meadow => (0.006, 0.0, WOOD0 + 4),
                Biome::Cherry => (0.008, 0.0, LOG), Biome::Lavender => (0.002, 0.0, LOG), Biome::Mountains => (0.0, 0.006, LOG),
                Biome::FlowerForest => (0.012, 0.0, LOG), Biome::PaleGarden => (0.012, 0.0, WOOD1 + 8), Biome::Mangrove => (0.035, 0.0, WOOD1 + 4), Biome::GiantTaiga => (0.014, 0.004, WOOD0), _ => (0.0, 0.0, LOG) };
            let stone = n < rock;
            if !stone && (top != GRASS || n >= rock + bush) { continue }
            if stone {
                for (i, (dx, dz)) in [(0, 0), (1, 0), (0, 1)].into_iter().enumerate() {
                    let p = BlockPos::new(x + dx, Self::height(seed, x + dx, z + dz) + 1, z + dz);
                    if inside(p.x, p.z) && c.get(p) == AIR { c.set(p, if i % 2 == 0 { COBBLE } else { STONE }) }
                }
                continue
            }
            let flowery = matches!(bio, Biome::Cherry | Biome::Meadow) && Self::noise(seed ^ 0xB056, x, z) < 0.5;
            let leaf = if flowery { CHERRY_LEAVES } else { crate::block::leaves_of(log) };
            let big = Self::noise(seed ^ 0xB057, x, z) < 0.45;
            let r = if big { 2 } else { 1 };
            for dx in -r..=r { for dz in -r..=r { for dy in 0..=r {
                // cúpula: borda irregular, topo mais estreito
                let d = dx * dx + dz * dz + dy * dy * 2;
                if d > r * r + 1 || (d >= r * r && Self::noise3(seed ^ 0xB055, x + dx, dy, z + dz) < 0.45) { continue }
                let p = BlockPos::new(x + dx, Self::height(seed, x + dx, z + dz) + 1 + dy, z + dz);
                if inside(p.x, p.z) && c.get(p) == AIR && c.get(BlockPos::new(p.x, p.y - 1, p.z)) != WATER { c.set(p, leaf) }
            } } }
        } }
        // troncos caídos (florestas) e matacões (montanha, taiga, prados); margem p/ atravessar chunks
        for x in bx - 5..bx + 16 { for z in bz - 5..bz + 16 {
            let n = Self::noise(seed ^ 0xFA11, x, z);
            if n >= 0.004 { continue }
            let (h, top, _) = Self::column(seed, x, z);
            if h <= SEA || top != GRASS || crate::village::near(seed, x, z).is_some_and(|v| v.1 < 26.0) { continue }
            let bio = Self::biome(seed, x, z);
            let log = match bio { Biome::Forest | Biome::Jungle => Some(LOG), Biome::Birch => Some(WOOD0 + 4), Biome::Taiga => Some(WOOD0), Biome::DarkForest => Some(WOOD0 + 16), _ => None };
            let pick = Self::noise(seed ^ 0xFA12, x, z);
            if let Some(log) = log.filter(|_| n < 0.0025) {
                let (dx, dz) = if pick < 0.5 { (1, 0) } else { (0, 1) };
                let len = 3 + (pick * 97.0) as i32 % 3;
                // só em chão plano, para não ficar flutuando
                if (0..len).any(|k| Self::height(seed, x + dx * k, z + dz * k) != h) { continue }
                for k in 0..len {
                    let p = BlockPos::new(x + dx * k, h + 1, z + dz * k);
                    if inside(p.x, p.z) && c.get(p) == AIR { c.set(p, crate::block::log_on_axis(log, if dx == 1 { 0 } else { 2 })) }
                }
            } else if matches!(bio, Biome::Mountains | Biome::Taiga | Biome::Plains | Biome::Meadow) && n < 0.0012 {
                for (dx, dy, dz) in [(0, 0, 0), (1, 0, 0), (0, 0, 1), (1, 0, 1), (-1, 0, 0), (0, 0, -1), (0, 1, 0), (1, 1, 0)] {
                    let p = BlockPos::new(x + dx, Self::height(seed, x + dx, z + dz) + dy, z + dz);
                    let p = BlockPos::new(p.x, p.y + 1, p.z);
                    if inside(p.x, p.z) && c.get(p) == AIR { c.set(p, if Self::noise3(seed ^ 0xFA13, p.x, p.y, p.z) < 0.5 { COBBLE } else { STONE }) }
                }
            }
        } }
        // grama alta e flores sobre a grama (flores em manchas; uma cor por mancha)
        for x in bx..bx + 16 { for z in bz..bz + 16 {
            let (h, top, _) = Self::column(seed, x, z);
            let above = BlockPos::new(x, h + 1, z);
            if top == GRASS && c.get(BlockPos::new(x, h, z)) == GRASS && c.get(above) == AIR && Self::trigal(seed, x, z, h) && !crate::village::near(seed, x, z).is_some_and(|v| v.1 < 26.0) {
                c.set(above, if Self::noise(seed ^ 0x7216, x, z) < 0.08 { CROP0 + 1 } else { CROP_RIPE });
                if c.get(above) == CROP_RIPE { c.set(BlockPos::new(x, h + 2, z), crate::block::WHEAT_TOP) }
            }
            if top != GRASS || c.get(BlockPos::new(x, h, z)) != GRASS || c.get(above) != AIR { continue }
            let f = |i: u16| FLOWER0 + i;
            let (orchid, allium, bluet, red, orange, white, pink, daisy, corn, lavender) = (f(0), f(1), f(2), f(3), f(4), f(5), f(6), f(7), f(8), f(9));
            // (densidade de grama, densidade de flor, corte da mancha, espécies do bioma)
            let (grass, flower, cut, kinds): (f32, f32, f32, &[u16]) = match Self::biome(seed, x, z) {
                Biome::Plains => (0.18, 0.14, 0.68, &[DANDELION, POPPY, daisy, bluet, red, orange, white, pink, corn]),
                Biome::Forest => (0.08, 0.1, 0.7, &[POPPY, DANDELION, allium, corn]), Biome::Mountains => (0.05, 0.07, 0.68, &[bluet, corn, DANDELION]),
                Biome::Birch => (0.1, 0.12, 0.68, &[daisy, white, bluet, allium]), Biome::Taiga => (0.12, 0.03, 0.72, &[bluet, corn]),
                Biome::Swamp => (0.14, 0.08, 0.66, &[orchid]), Biome::Savanna => (0.3, 0.02, 0.72, &[orange, DANDELION]),
                Biome::Jungle => (0.35, 0.06, 0.7, &[POPPY, orchid, orange]), Biome::DarkForest => (0.1, 0.02, 0.72, &[allium, POPPY]),
                Biome::Cherry => (0.1, 0.2, 0.55, &[pink, white, daisy, allium]),
                Biome::Meadow => (0.2, 0.4, 0.4, &[DANDELION, POPPY, allium, bluet, red, orange, white, pink, daisy, corn]),
                Biome::Lavender => (0.1, 0.65, 0.3, &[lavender]), Biome::GiantTaiga => (0.2, 0.03, 0.72, &[bluet, corn]), Biome::OldBirch => (0.16, 0.1, 0.68, &[daisy, white, allium]),
                Biome::FlowerForest => (0.14, 0.5, 0.42, &[DANDELION, POPPY, allium, bluet, red, orange, white, pink, daisy, corn, lavender]),
                Biome::PaleGarden => (0.12, 0.02, 0.72, &[white]), Biome::Mangrove => (0.25, 0.05, 0.7, &[orchid]), Biome::Oasis => (0.3, 0.1, 0.62, &[orange, red, DANDELION]),
                Biome::WheatFields => (0.25, 0.05, 0.72, &[corn, POPPY, daisy]),
                Biome::Desert | Biome::Snow | Biome::Shards | Biome::Badlands => continue };
            let n = Self::noise(seed ^ 0xF10, x, z);
            let patch = Self::vnoise(seed ^ 0xF11, x as f32 / 7.0, z as f32 / 7.0) > cut;
            if patch && n < flower {
                // uma espécie por mancha, com algumas de outra misturadas
                let pick = if Self::noise(seed ^ 0xF13, x, z) < 0.15 { Self::noise(seed ^ 0xF14, x, z) } else { Self::noise(seed ^ 0xF12, x.div_euclid(11), z.div_euclid(11)) };
                c.set(above, kinds[(pick * kinds.len() as f32) as usize % kinds.len()])
            }
            else if n > 1.0 - grass { c.set(above, TALL_GRASS) }
        } }

        // cana na beira da água (1 a 3 de altura)
        for x in bx..bx + 16 { for z in bz..bz + 16 {
            // o bloco já pronto é testado antes de recalcular o ruído da coluna (a maioria para aqui)
            let ground = c.get(BlockPos::new(x, SEA, z));
            if (ground != GRASS && ground != SAND) || c.get(BlockPos::new(x, SEA + 1, z)) != AIR { continue }
            let (h, top, _) = Self::column(seed, x, z);
            if h != SEA || top != ground { continue }
            if Self::noise(seed ^ 0xCA4E, x, z) > 0.2 || ![(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| Self::column(seed, x + dx, z + dz).0 < SEA) { continue }
            for y in 1..=1 + (Self::noise(seed ^ 0xCA4F, x, z) * 3.0) as i32 { c.set(BlockPos::new(x, h + y, z), CANE) }
        } }

        crate::features::build(seed, &mut c, bx, bz);
        for x in bx..bx + 16 { for z in bz..bz + 16 { Self::ruins(seed, &mut c, x, z) } }
        Self::shard_features(seed, &mut c, bx, bz);
        crate::village::build(seed, &mut c, bx, bz);
        c
    }
    /// Terreno inicial: `radius` chunks ao redor da origem, gerado por todos os núcleos (resultado idêntico ao serial).
    pub fn terrain(radius: i32, seed: u32) -> Self {
        let ks: Vec<ChunkPos> = (-radius..=radius).flat_map(|x| (-radius..=radius).map(move |z| ChunkPos { x, z })).collect();
        let (next, out) = (AtomicUsize::new(0), Mutex::new(Vec::with_capacity(ks.len())));
        #[cfg(target_arch = "wasm32")] for &k in &ks { let _ = &next; out.lock().unwrap().push((k, Self::gen_chunk(seed, k))); }
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::scope(|s| { for _ in 0..crate::gen::workers() { s.spawn(|| loop {
            let Some(&k) = ks.get(next.fetch_add(1, Ordering::Relaxed)) else { break };
            let c = Self::gen_chunk(seed, k); out.lock().unwrap().push((k, c));
        }); } });
        let mut w = Self::default();
        w.seed = Some(seed);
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
    /// Caixas do bloco `id` na posição `p` (a escada de canto depende dos vizinhos).
    pub fn boxes_at(&self, p: BlockPos, id: u16) -> ([[f32; 6]; 6], usize) {
        boxes_in(id, |dx, dz| self.get(BlockPos::new(p.x + dx, p.y, p.z + dz)))
    }
    pub fn raycast(&self, o: [f32; 3], d: [f32; 3], max: f32) -> Option<Hit> {
        let mut p = o.map(|v| v.floor() as i32);
        let step = d.map(|v| if v > 0.0 { 1 } else { -1 });
        let delta = d.map(|v| if v == 0.0 { f32::INFINITY } else { (1.0 / v).abs() });
        let mut tmax = [0, 1, 2].map(|i| if d[i] == 0.0 { f32::INFINITY }
            else { (if d[i] > 0.0 { p[i] as f32 + 1.0 - o[i] } else { o[i] - p[i] as f32 }) * delta[i] });
        let (mut prev, mut t) = (p, 0.0f32);
        loop {
            let id = self.get(BlockPos::new(p[0], p[1], p[2]));
            if id != AIR && id != WATER {
                let pos = BlockPos::new(p[0], p[1], p[2]);
                let fy = |t: f32| (o[1] + d[1] * t - p[1] as f32).clamp(0.0, 1.0);
                if !crate::block::is_shaped(id) { return Some(Hit { pos, prev: BlockPos::new(prev[0], prev[1], prev[2]), fy: fy(t) }) }
                // laje/escada: interseção com as caixas; a face atingida dá o `prev`
                let (bx, n) = self.boxes_at(pos, id);
                let mut best: Option<(f32, usize)> = None;
                for b in &bx[..n] {
                    let (mut t0, mut t1, mut axis) = (0.0f32, max, 1);
                    for a in 0..3 {
                        let (lo, hi) = (p[a] as f32 + b[a] - o[a], p[a] as f32 + b[a + 3] - o[a]);
                        if d[a] == 0.0 { if lo > 0.0 || hi < 0.0 { t1 = -1.0 } continue }
                        let (x, y) = (lo / d[a], hi / d[a]);
                        if x.min(y) > t0 { t0 = x.min(y); axis = a }
                        t1 = t1.min(x.max(y));
                    }
                    if t0 <= t1 && best.map_or(true, |b| t0 < b.0) { best = Some((t0, axis)) }
                }
                if let Some((th, a)) = best {
                    let mut q = p; q[a] -= step[a];
                    return Some(Hit { pos, prev: BlockPos::new(q[0], q[1], q[2]), fy: fy(th) })
                }
            }
            let a = (0..3).min_by(|&i, &j| tmax[i].total_cmp(&tmax[j])).unwrap();
            if tmax[a] > max { return None }
            prev = p; t = tmax[a]; p[a] += step[a]; tmax[a] += delta[a];
        }
    }
}

impl World {
    /// 1 tick: areia e cascalho sem apoio descem um bloco (20 blocos/s); o `set` acorda o bloco de cima, em cascata.
    /// Um passo da água: cai sempre que pode; só se espalha de lado quando está apoiada. Sem origem, seca.
    fn pour(&mut self) {
        use crate::block::{is_plant, WATER};
        for (p, reach) in std::mem::take(&mut self.flow) {
            if p.y <= 0 || p.y >= 256 || !self.chunks.contains_key(&p.chunk()) { continue }
            let here = self.get(p);
            if here != 0 && !is_plant(here) { continue }
            self.set(p, WATER);
            self.wet.insert(p, reach);
            let below = BlockPos::new(p.x, p.y - 1, p.z);
            let under = self.get(below);
            if under == 0 || is_plant(under) { self.flow.push((below, 7)) }
            else if under != WATER && reach > 0 {
                for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { self.flow.push((BlockPos::new(p.x + dx, p.y, p.z + dz), reach - 1)) }
            }
        }
    }
    /// Um passo da secagem: some a água corrente sem água em cima nem vizinho mais forte (ou fonte) ao lado.
    fn dry(&mut self) {
        use crate::block::WATER;
        let mut gone = vec![];
        for p in std::mem::take(&mut self.check) {
            let Some(&reach) = self.wet.get(&p) else { continue };
            let sides = Self::sides(p);
            // vizinho fora da memória: não dá para saber, fica como está
            if !self.chunks.contains_key(&p.chunk()) || sides.iter().any(|q| !self.chunks.contains_key(&q.chunk())) { continue }
            if self.get(p) != WATER { self.wet.remove(&p); continue }
            let fed = self.get(BlockPos::new(p.x, p.y + 1, p.z)) == WATER
                || sides.iter().any(|q| self.get(*q) == WATER && self.wet.get(q).is_none_or(|&r| r > reach));
            if !fed { gone.push(p) }
        }
        for p in gone { self.set(p, 0) }   // o `set` acorda os vizinhos para o próximo passo
    }
    fn sides(p: BlockPos) -> [BlockPos; 4] { [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dz)| BlockPos::new(p.x + dx, p.y, p.z + dz)) }
    pub fn fall(&mut self) {
        use crate::block::{is_plant, GRAVEL, SAND, WATER};
        if self.time % 5 == 0 { self.dry(); self.pour() }
        for p in std::mem::take(&mut self.loose) {
            let id = if p.y > 0 && p.y < 256 { self.get(p) } else { continue };
            if !self.wet.is_empty() {
                let near = [p, BlockPos::new(p.x, p.y + 1, p.z), BlockPos::new(p.x, p.y - 1, p.z)].into_iter().chain(Self::sides(p));
                self.check.extend(near.filter(|q| self.wet.contains_key(q)));
            }
            if id == 0 || is_plant(id) {   // buraco aberto ao lado ou embaixo de água: ela entra
                if self.get(BlockPos::new(p.x, p.y + 1, p.z)) == WATER { self.flow.push((p, 7)) }
                else {
                    // o alcance vem do vizinho mais forte (fonte = 7); água ainda caindo não espalha
                    let from = Self::sides(p).into_iter().filter(|&q| self.get(q) == WATER).filter_map(|q| match self.wet.get(&q) {
                        None => Some(7),
                        Some(&r) => { let u = self.get(BlockPos::new(q.x, q.y - 1, q.z)); (u != 0 && u != WATER && !is_plant(u)).then_some(r) }
                    }).max();
                    if let Some(r) = from.filter(|&r| r > 0) { self.flow.push((p, r - 1)) }
                }
            }
            if id != SAND && id != GRAVEL { continue }
            let below = BlockPos::new(p.x, p.y - 1, p.z);
            let under = self.get(below);
            if (under == 0 || under == WATER || is_plant(under)) && self.chunks.contains_key(&p.chunk()) { self.set(below, id); self.set(p, 0) }
        }
    }
}

/// Ruído 3D de uma coluna (x, z fixos): guarda os dois planos da célula atual.
struct Noise3Col { seed: u32, xi: i32, zi: i32, fx: f32, fz: f32, sy: f32, yi: i32, p: f32, q: f32 }

impl Noise3Col {
    fn new(seed: u32, x: f32, z: f32, sy: f32) -> Self {
        let s = |f: f32| f * f * (3.0 - 2.0 * f);
        Self { seed, xi: x.floor() as i32, zi: z.floor() as i32, fx: s(x - x.floor()), fz: s(z - z.floor()), sy, yi: i32::MIN, p: 0.0, q: 0.0 }
    }
    fn plane(&self, y: i32) -> f32 {
        let g = |a, c| World::noise3(self.seed, self.xi + a, y, self.zi + c);
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        l(l(g(0, 0), g(1, 0), self.fx), l(g(0, 1), g(1, 1), self.fx), self.fz)
    }
    fn at(&mut self, y: i32) -> f32 {
        let v = y as f32 / self.sy;
        let yi = floor(v);
        if yi != self.yi {
            self.p = if yi == self.yi.wrapping_add(1) { self.q } else { self.plane(yi) };
            (self.q, self.yi) = (self.plane(yi + 1), yi);
        }
        let f = v - yi as f32;
        self.p + (self.q - self.p) * (f * f * (3.0 - 2.0 * f))
    }
}

/// `floor` sem chamada à libm (x86 sem SSE4.1 chama função a cada ruído).
#[inline] fn floor(x: f32) -> i32 { let i = x as i32; i - (x < i as f32) as i32 }
