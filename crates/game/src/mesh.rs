//! Mesher por chunk: faces voltadas para ar/transparente, fundidas em retângulos (greedy). Cor por bloco × sombreamento por face.
//! Mesma imagem do mesher ingênuo com ~10x menos triângulos: menos transformação, setup e varredura de bordas.
use crate::hud::PAL;
use rc_core::{BlockPos, ChunkPos};
use rc_gfx::{atlas, Batch, Pipeline, Vertex};
use rc_world::{Biome, Chunk, block::{GRASS, WATER, boxes, boxes_in, is_log, is_plant, is_shaped, is_torch, log_axis, WALL_TORCHES}, Blocks, World};

/// Os 3x3 chunks em volta, buscados uma vez só: ler bloco não passa mais pelo HashMap.
struct Near<'a>([Option<&'a Chunk>; 9], ChunkPos);
impl<'a> Near<'a> {
    fn new(w: &'a World, c: ChunkPos) -> Self { Self(std::array::from_fn(|i| w.chunk(ChunkPos { x: c.x + i as i32 % 3 - 1, z: c.z + i as i32 / 3 - 1 })), c) }
    fn get(&self, x: i32, y: i32, z: i32) -> u16 {
        let p = BlockPos::new(x, y, z);
        let c = p.chunk();
        self.0[((c.z - self.1.z + 1) * 3 + c.x - self.1.x + 1) as usize].map_or(0, |ch| ch.get(p))
    }
}
pub(crate) fn shade(c: u32, k: f32) -> u32 { let f = |s: u32| (((c >> s) & 255) as f32 * k) as u32; f(24) << 24 | f(16) << 16 | f(8) << 8 | (c & 255) }

/// Blocos da área 48×48 em volta do chunk, índice (y*48+z)*48+x, com y deslocado de 1. Copiados uma vez, por linha.
fn volume(w: &World, cp: ChunkPos, h: usize) -> Vec<u16> {
    let near = Near::new(w, cp);
    let mut v = vec![0u16; 48 * 48 * h];
    for (i, ch) in near.0.iter().enumerate() {
        let Some(ch) = ch else { continue };
        for y in 1..h { for z in 0..16 {
            let Some(row) = ch.row(y - 1, z) else { continue };
            let o = (y * 48 + i / 3 * 16 + z) * 48 + i % 3 * 16;
            v[o..o + 16].copy_from_slice(row);
        } }
    }
    v
}
/// Propriedades de luz por id, calculadas uma vez: bits 0-1 = face cheia de laje/escada (1 topo, 2 base), 2 = folha, 3 = bloco com formato, 4-7 = luz emitida.
const LEAF: u8 = 4;
const SHAPED: u8 = 8;
fn props() -> &'static [u8] {
    static P: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    P.get_or_init(|| (0..=u16::MAX).map(|id| cut_of(id) | if rc_world::block::is_leaves(id) { LEAF } else { 0 } | if is_shaped(id) { SHAPED } else { 0 } | rc_world::block::emits(id) << 4).collect())
}

/// Luz do céu (0..15) numa área 48×48 em volta do chunk: desce direto (folha tira 1) e se espalha perdendo 1 por bloco.
fn skylight(ids: &[u16], bl: &Blocks, h: usize) -> Vec<u8> {
    let at = |x: usize, y: usize, z: usize| (y * 48 + z) * 48 + x;
    let (mut l, mut solid, mut q) = (vec![0u8; 48 * 48 * h], vec![false; 48 * 48 * h], std::collections::VecDeque::new());
    let mut cut = vec![0u8; 48 * 48 * h];
    let pr = props();
    // camada por camada, de cima para baixo (ordem da memória): `sky` guarda a luz que ainda desce em cada coluna
    let mut sky = [15u8; 48 * 48];
    // acima do último bloco é tudo céu aberto: preenche de uma vez e nem entra nos laços
    let top = ids.iter().rposition(|&id| id != 0).map_or(0, |i| i / 2304);
    l[(top + 1).min(h) * 2304..].fill(15);
    for y in (0..(top + 1).min(h)).rev() { for (c, sky) in sky.iter_mut().enumerate() {
        let i = y * 2304 + c;
        let id = ids[i];
        let p = pr[id as usize];
        cut[i] = p & 3;
        if rc_world::block::is_glass(id) && y != 0 {} else if y == 0 || (id != 0 && p & LEAF == 0 && bl.get(id).opaque) { solid[i] = true; *sky = 0 } else if p & LEAF != 0 { *sky = sky.saturating_sub(1) } else if p & SHAPED != 0 { *sky = 0 }
        l[i] = *sky;
    } }
    // só entra na fila quem tem vizinho a clarear (o ar aberto, quase tudo, fica de fora)
    // por linha de 48 (o compilador vetoriza): menor vizinho de cada célula; sólido vale 255 e nunca "precisa de luz"
    let m: Vec<u8> = l.iter().zip(&solid).map(|(&l, &s)| if s { 255 } else { l }).collect();
    for y in 0..(top + 2).min(h) { for z in 0..48 {
        let o = at(0, y, z);
        let mut mn = [255u8; 48];
        for n in [(z > 0).then(|| o - 48), (z < 47).then(|| o + 48), (y > 0).then(|| o - 2304), (y + 1 < h).then(|| o + 2304)].into_iter().flatten() {
            for (a, &b) in mn.iter_mut().zip(&m[n..n + 48]) { *a = (*a).min(b) }
        }
        for x in 1..48 { mn[x] = mn[x].min(m[o + x - 1]) }
        for x in 0..47 { mn[x] = mn[x].min(m[o + x + 1]) }
        for x in 0..48 { let v = l[o + x]; if v >= 2 && mn[x] < v - 1 { q.push_back((x, y, z)) } }
    } }
    spread(&mut l, &solid, &cut, q, h);
    l
}
/// Face cheia de laje/escada, que a luz não atravessa: 1 = topo, 2 = base.
fn cut_of(id: u16) -> u8 { if !is_shaped(id) || rc_world::block::is_branch(id) || rc_world::block::is_furniture(id) || rc_world::block::is_street_prop(id) || rc_world::block::is_pane(id) || rc_world::block::is_mobilia(id) { 0 } else if boxes(id).0[0][4] == 0.5 { 2 } else { 1 } }
fn spread(l: &mut [u8], solid: &[bool], cut: &[u8], mut q: std::collections::VecDeque<(usize, usize, usize)>, h: usize) {
    let at = |x: usize, y: usize, z: usize| (y * 48 + z) * 48 + x;
    while let Some((x, y, z)) = q.pop_front() {
        let v = l[at(x, y, z)];
        for (nx, ny, nz) in [(x.wrapping_sub(1), y, z), (x + 1, y, z), (x, y.wrapping_sub(1), z), (x, y + 1, z), (x, y, z.wrapping_sub(1)), (x, y, z + 1)] {
            if nx < 48 && ny < h && nz < 48 { let i = at(nx, ny, nz); let c = at(x, y, z);
                let shut = ny < y && (cut[c] & 2 | cut[i] & 1) != 0 || ny > y && (cut[c] & 1 | cut[i] & 2) != 0;
                if !solid[i] && !shut && l[i] + 1 < v { l[i] = v - 1; q.push_back((nx, ny, nz)) } }
        }
    }
}
/// Luz das tochas (nível 14, -1 por bloco); vazio = nenhuma tocha por perto.
// (procura fontes só na cópia local: varrer as seções dos 9 chunks custava ~0,5 ms por chunk)
fn torchlight(ids: &[u16], w: &World, bl: &Blocks, cp: ChunkPos, h: usize) -> Vec<u8> {
    let pr = props();
    // blocos de 32 iguais (ar, pedra: quase tudo) são testados de uma vez, com comparação vetorizada
    let glows = |id: &u16| pr[*id as usize] >> 4 > 0;
    if w.held.is_none() && !ids.chunks(32).any(|c| if c.iter().fold(0, |d, &i| d | (i ^ c[0])) == 0 { glows(&c[0]) } else { c.iter().any(glows) }) { return vec![] }
    let (mut l, mut solid, mut q) = (vec![0u8; 48 * 48 * h], vec![false; 48 * 48 * h], std::collections::VecDeque::new());
    let mut cut = vec![0u8; 48 * 48 * h];
    for (i, &id) in ids.iter().enumerate() {
        let p = pr[id as usize];
        cut[i] = p & 3;
        solid[i] = i < 2304 || (id != 0 && !rc_world::block::is_glass(id) && p & LEAF == 0 && bl.get(id).opaque);
        if p >> 4 > 0 { l[i] = p >> 4; q.push_back((i % 48, i / 2304, i / 48 % 48)) }
    }
    // luz na mão: uma fonte que anda com o jogador
    if let Some((p, e)) = w.held {
        let (x, z) = (p.x - cp.x * 16 + 16, p.z - cp.z * 16 + 16);
        let y = (p.y + 1).clamp(0, h as i32 - 1);
        let e = (e as i32 - (p.y + 1 - y).abs()).max(0) as u8;
        if (0..48).contains(&x) && (0..48).contains(&z) && e > 0 {
            let (x, y, z) = (x as usize, y as usize, z as usize);
            let i = (y * 48 + z) * 48 + x;
            if e > l[i] { l[i] = e; q.push_back((x, y, z)) }
        }
    }
    spread(&mut l, &solid, &cut, q, h);
    l
}
/// Cor do vértice texturizado: cinza = luz do céu. Com tocha: R = a maior das duas, G = só a tocha (não escurece à noite).
fn lit(sky: u8, blk: u8) -> u32 {
    if blk == 0 { return gray(sky) }
    let r = sky.max(blk);
    let g = if blk < r { blk } else { r - 1 };
    (r as u32) << 24 | (g as u32) << 16 | (r as u32) << 8 | 255
}
/// Curva de brilho do vanilla (nível 0..15 -> 0..1), com um mínimo para a caverna não ficar preta.
fn bright(level: f32) -> f32 { let f = level / 15.0; 0.05 + 0.95 * f / (4.0 - 3.0 * f) }
fn gray(l: u8) -> u32 { l as u32 * 0x0101_0100 | 255 }

/// Tom de grama/folha de cada coluna do chunk (índice z*16+x; 0 = planície ou mundo sem semente).
/// Degradê: mede a mistura de biomas num raio de 24 blocos e passa de um tom ao outro pelo meio-tom, em manchas.
/// Deslocamento (±0.14 em x/z) e altura (0.7..1.05) de uma planta: fixos por coluna.
/// Deslocamento, altura e planos de uma planta (a malha e a dobra ao passar usam o mesmo formato).
pub(crate) fn plant_shape(id: u16, x: i32, z: i32) -> (f32, f32, f32, &'static [[f32; 4]]) {
    let (dx, dz, tall) = if id == rc_world::block::TALL_GRASS || rc_world::block::is_flower(id) { plant_jitter(x, z) } else { (0.0, 0.0, 1.0) };
    // capim: 3 planos em estrela; lavoura: 4 em grade (#); resto: X
    let planes: &[[f32; 4]] = if id == rc_world::block::TALL_GRASS { &[[0.08, 0.5, 0.92, 0.5], [0.29, 0.14, 0.71, 0.86], [0.71, 0.14, 0.29, 0.86]] }
        else if rc_world::block::is_crop(id) || id == rc_world::block::WHEAT_TOP { &[[0.0, 0.25, 1.0, 0.25], [0.0, 0.75, 1.0, 0.75], [0.25, 0.0, 0.25, 1.0], [0.75, 0.0, 0.75, 1.0]] }
        else { &[[0.15, 0.15, 0.85, 0.85], [0.15, 0.85, 0.85, 0.15]] };
    (dx, dz, tall, planes)
}
pub(crate) fn plant_jitter(x: i32, z: i32) -> (f32, f32, f32) {
    let mut h = (x as u32).wrapping_mul(73_856_093) ^ (z as u32).wrapping_mul(19_349_663);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    let f = |s: u32| (h >> s & 255) as f32 / 255.0;
    ((f(0) - 0.5) * 0.28, (f(8) - 0.5) * 0.28, 0.7 + f(16) * 0.35)
}
pub(crate) fn tints(w: &World, cp: ChunkPos) -> [u8; 256] {
    let Some(s) = w.seed else { return [0; 256] };
    let (bx, bz) = (cp.x * 16, cp.z * 16);
    let tone = |x: i32, z: i32| match World::biome(s, x, z) {
        Biome::Plains => 0usize, Biome::Forest => 1, Biome::Snow => 2, Biome::Mountains => 3, Biome::Birch => 4, Biome::Taiga => 5, Biome::Swamp => 6, Biome::Savanna | Biome::Desert => 7, Biome::Jungle => 8, Biome::DarkForest => 9, Biome::Cherry => 4, Biome::Meadow => 0, Biome::Lavender => 3, Biome::Shards => 7,
        Biome::GiantTaiga => 5, Biome::OldBirch => 4, Biome::FlowerForest => 1, Biome::PaleGarden => 2, Biome::Mangrove => 6, Biome::Oasis => 8, Biome::Badlands => 7, Biome::WheatFields => 7,
    };
    // amostras a cada 4 blocos, alinhadas ao mundo (sem emenda entre chunks)
    let grid: [usize; 225] = std::array::from_fn(|i| tone(bx + (i % 15) as i32 * 4 - 24, bz + (i / 15) as i32 * 4 - 24));
    // um bioma só em volta (o caso comum): sem degradê para calcular
    if grid.iter().all(|&t| t == grid[0]) { return [grid[0] as u8; 256] }
    std::array::from_fn(|i| {
        let (x, z) = ((i % 16) as i32, (i / 16) as i32);
        let mut mix = [0f32; 10];
        for (k, &t) in grid.iter().enumerate() {
            let (dx, dz) = (((k % 15) as i32 * 4 - 24 - x) as f32, ((k / 15) as i32 * 4 - 24 - z) as f32);
            mix[t] += (1.0 - (dx * dx + dz * dz) / 576.0).max(0.0);
        }
        let top = |skip: usize| (0..10).filter(|&t| t != skip).max_by(|&a, &b| mix[a].total_cmp(&mix[b])).unwrap_or(0);
        let a = top(10); let b = top(a);
        if mix[b] == 0.0 { return a as u8 }
        let (lo, hi) = (a.min(b), a.max(b));
        let v = mix[hi] / (mix[lo] + mix[hi]) + (World::vnoise(s ^ 0x71, (bx + x) as f32 / 2.5, (bz + z) as f32 / 2.5) - 0.5) * 0.34;
        (if v < 0.32 { lo } else if v > 0.68 { hi } else { atlas::blend(lo, hi) }) as u8
    })
}

/// Textura de uma face do bloco cheio (`a` = eixo, `pos` = lado positivo) e se ela vai girada.
/// Usada pela malha e pelos cubos animados, para as duas sempre baterem.
/// Móveis: a textura principal só na frente (o lado oposto ao encosto); o resto é liso. `bi` = índice da caixa.
fn decor_tex(id: u16, bi: usize, a: usize, s: i32) -> Option<&'static str> {
    use rc_world::block::*;
    if id < TV0 || (RUG0..STOVE0).contains(&id) { return None }
    let front = [(0, -1), (0, 1), (2, -1), (2, 1)][((id - TV0) % 4) as usize] == (a, s);
    let top = (a, s) == (1, 1);
    match furniture_base(id) {
        TV0 if !front => Some("tv_side"),
        DRESSER0 | WARDROBE0 if !front => Some("dresser_side"),
        STOVE0 if bi >= 2 => Some("stove_burner"),
        STOVE0 if !front || bi == 1 => Some(if top { "stove_top" } else { "stove_side" }),
        PC0 if bi == 4 => (!front).then_some("tv_side"),
        PC0 if bi != 5 => Some("dresser_side"),
        FIREPLACE0 => match bi { 0 => Some("fireplace_stone"), 3 => Some("clock_wood"), 5 if front => Some("fireplace"), _ => None },
        SINK0 => match bi { 0 if top => Some("sink_steel"), 0 if front => None, 0 => Some("dresser_side"), 1 => Some("sink_tile"), 5 => Some("sink_tap"), _ => Some("sink_steel") },
        CLOCK0 if !front || bi == 0 || bi == 3 => Some("clock_wood"),
        BATH0 => Some(if bi == 5 { "bath_water" } else { "toilet" }),
        _ => None,
    }
}
pub(crate) fn face_tex(id: u16, name: &str, a: usize, pos: bool) -> (&str, bool) {
    use rc_world::block::{CHEST, CRAFT_TABLE, FURNACE_LIT};
    let name = match name { "grass_top" => match (a, pos) { (1, true) => "grass_top", (1, _) => "dirt", _ => "grass_side" }, "farmland" if (a, pos) != (1, true) => "dirt", n => n };
    // tronco deitado: topo nas pontas do eixo, casca acompanhando o eixo
    let axis = if is_log(id) { log_axis(id) } else { 1 };
    let cap = (is_log(id) && a == axis) || (((CRAFT_TABLE..=FURNACE_LIT).contains(&id) || id == CHEST) && a == 1);
    (if cap { atlas::top_of(name) } else { name }, (axis == 0 && a != 0) || (axis == 2 && a == 0))
}

pub fn chunk(w: &World, bl: &Blocks, cp: ChunkPos) -> Batch {
    let tints = tints(w, cp);
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 };
    let top = w.chunk_top(cp) as usize;
    if top == 0 { return b }
    // cópia local com borda de 1 bloco: (x+1, y+1, z+1); y=-1 conta como opaco (sem face de baixo em y=0).
    let (dx, dy) = (18usize, top + 2);
    let at = |x: usize, y: usize, z: usize| (y * 18 + z) * 18 + x;
    let vol = volume(w, cp, dy);
    let (mut ids, mut opq) = (vec![0u16; dx * dy * 18], vec![false; dx * dy * 18]);
    for y in 0..dy { for z in 0..18 { for x in 0..18 {
        let i = at(x, y, z);
        if y == 0 { opq[i] = true; continue }
        let id = vol[(y * 48 + z + 15) * 48 + x + 15];
        ids[i] = id; opq[i] = id != 0 && !rc_world::block::is_glass(id) && !rc_world::block::is_leaves(id) && id != rc_world::block::FARMLAND && bl.get(id).opaque; // terra arada é 2/16 mais baixa: vizinhos mostram a face // folha não esconde faces vizinhas
    } } }
    let sky = skylight(&vol, bl, dy);
    let light = |p: [usize; 3]| sky[(p[1] * 48 + p[2] + 15) * 48 + p[0] + 15] as f32;
    let tl = torchlight(&vol, w, bl, cp, dy);
    let torch = |p: [usize; 3]| tl.get((p[1] * 48 + p[2] + 15) * 48 + p[0] + 15).map_or(0.0, |&v| v as f32);
    // iluminação suave do vanilla: cada canto = média dos 4 blocos que o tocam (oclusão: opaco vale 0,2)
    let corners = |n: [usize; 3], u: usize, v: usize| -> [u16; 4] { [(false, false), (true, false), (true, true), (false, true)].map(|(pu, pv)| {
        let step = |mut p: [usize; 3], d: usize, up: bool| { p[d] = if up { p[d] + 1 } else { p[d] - 1 }; p };
        let (a, b) = (step(n, u, pu), step(n, v, pv));
        let c = step(a, v, pv);
        let solid = |p: [usize; 3]| opq[at(p[0], p[1], p[2])];
        let around = [(n, false), (a, solid(a)), (b, solid(b)), (c, solid(c) || (solid(a) && solid(b)))];
        let (mut ao, mut sum, mut count, mut bs) = (0.0, 0.0, 0.0, 0.0);
        for (p, hid) in around { ao += if hid { 0.2 } else { 1.0 }; if !hid { sum += light(p); bs += torch(p); count += 1.0 } }
        let f = |v: f32| (ao / 4.0 * v * 255.0).round() as u16;
        f(bright(sum / count)) | if bs > 0.0 { f(bright(bs / count)) << 8 } else { 0 }
    }) };
    b.links = links(&ids, &opq, top);
    let mut tags: Vec<(u8, u8)> = vec![];   // (grupo = seção*7 + direção, nº de índices) de cada peça, na ordem de emissão
    let dim = [16usize, top, 16];
    let mut mask: Vec<(u16, [u16; 4])> = vec![];
    for a in 0..3usize { for s in [-1i32, 1] {
        let (u, v) = ((a + 1) % 3, (a + 2) % 3);
        let (nu, nv) = (dim[u], dim[v]);
        let lvl = match (a, s) { (1, 1) => 0, (0, _) => 1, (1, _) => 3, _ => 2 };
        let k = atlas::LEVELS[lvl];
        for l in 0..dim[a] {
            // máscara da fatia: id do bloco com face visível (0 = nenhuma)
            mask.clear(); mask.resize(nu * nv, (0, [0; 4]));
            let stride = [1usize, 18 * 18, 18];   // passo de x, y, z em `ids`
            for j in 0..nv { let row = (l + 1) * stride[a] + (j + 1) * stride[v] + stride[u]; for i in 0..nu {
                let c = row + i * stride[u];
                let id = ids[c];
                // ar ou face enterrada (quase tudo): sai antes de qualquer outra conta
                let nb = if s > 0 { c + stride[a] } else { c - stride[a] };
                if id == 0 || opq[nb] { continue }
                if id == ids[nb] && rc_world::block::is_glass(id) { continue }
                let mut p = [0usize; 3];
                p[a] = l + 1; p[u] = i + 1; p[v] = j + 1; let mut n = p; n[a] = (l as i32 + 1 + s) as usize;
                // folha contra folha enterrada (os 6 lados são folha ou opaco): a face não aparece (ideia do CullLeaves/MoreCulling)
                if rc_world::block::is_leaves(id) && rc_world::block::is_leaves(ids[nb]) && (1..17).contains(&n[0]) && (1..17).contains(&n[2]) && n[1] >= 1 && n[1] + 1 < dy
                    && stride.iter().all(|&d| [nb - d, nb + d].iter().all(|&k| opq[k] || rc_world::block::is_leaves(ids[k]))) { continue }
                if id != WATER && !is_plant(id) && !is_torch(id) && !is_shaped(id) { let t = if id == GRASS || rc_world::block::is_leaves(id) { tints[(p[2] - 1) * 16 + p[0] - 1] } else { 0 };
                    mask[j * nu + i] = (id | (t as u16) << 10, if rc_world::block::emits(id) > 0 { [0xFFFF; 4] } else { corners(n, u, v) }); if rc_world::block::is_leaves(id) || rc_world::block::is_glass(id) { b.pipeline = Pipeline::Cutout } }
            } }
            for j in 0..nv { let mut i = 0; while i < nu {
                let key = mask[j * nu + i]; let (id, li) = (key.0 & 1023, key.1); let t = (key.0 >> 10) as usize;
                if id == 0 { i += 1; continue }
                let (along_u, along_v) = (li[0] == li[1] && li[2] == li[3], li[0] == li[3] && li[1] == li[2]);   // funde só onde a luz não muda
                let mut w_ = 1; while along_u && i + w_ < nu && (u != 1 || (i + w_) % 16 != 0) && mask[j * nu + i + w_] == key { w_ += 1 }
                let mut h_ = 1;
                'g: while along_v && j + h_ < nv && (v != 1 || (j + h_) % 16 != 0) { for x in i..i + w_ { if mask[(j + h_) * nu + x] != key { break 'g } } h_ += 1 }
                for y in j..j + h_ { for x in i..i + w_ { mask[y * nu + x] = (0, [0; 4]) } }
                // textura do atlas (grama: topo / lateral / terra embaixo); sem textura no atlas -> cor lisa
                let name = bl.get(id).tex;
                let (name, turn) = face_tex(id, name, a, s > 0);
                let tile = atlas::tile(atlas::tinted(name, t), lvl);
                let c = if tile == 0 { shade(PAL.get(rc_world::block::like(id) as usize).copied().unwrap_or(0xFF00FFFF), k) } else { 0xFFFF_FFFF };
                let mut o = [cp.x as f32 * 16.0, 0.0, cp.z as f32 * 16.0];
                o[a] += (l + (s > 0) as usize) as f32; o[u] += i as f32; o[v] += j as f32;
                let q = b.vertices.len() as u32;
                for (ci, (du, dv)) in [(0, 0), (w_, 0), (w_, h_), (0, h_)].into_iter().enumerate() {
                    let mut p = o; p[u] += du as f32; p[v] += dv as f32;
                    // uv em 1/16 de texel: 256 por bloco; laterais com o topo da imagem para cima, sem espelhar
                    let (tx, ty) = match a { 0 => (if s > 0 { h_ - dv } else { dv }, w_ - du), 1 => (dv, du), _ => (if s > 0 { du } else { w_ - du }, h_ - dv) };
                    let (tx, ty) = if turn { (ty, tx) } else { (tx, ty) };
                    b.vertices.push(Vertex { pos: p, uv: [(tx * 256) as u16, (ty * 256) as u16], rgba: if tile == 0 { shade(c, (li[ci] & 255) as f32 / 255.0) } else { lit(li[ci] as u8, (li[ci] >> 8) as u8) }, tile });
                }
                if id == rc_world::block::FARMLAND {
                    let v = &mut b.vertices[q as usize..];
                    let top = v.iter().fold(f32::MIN, |m, v| m.max(v.pos[1]));
                    for p in v.iter_mut().filter(|p| p.pos[1] == top) { p.pos[1] -= 0.125 }
                }
                // diagonal pelo par mais claro, para a sombra não "torcer"
                let q_ = if (li[0] & 255) + (li[2] & 255) < (li[1] & 255) + (li[3] & 255) { [1, 2, 3, 0] } else { [0, 1, 2, 3] };
                let [q0, q1, q2, q3] = q_.map(|o| q + o);
                b.indices.extend(if s > 0 { [q0, q1, q2, q0, q2, q3] } else { [q0, q2, q1, q0, q3, q2] });
                let y0 = if a == 1 { l } else if a == 0 { i } else { j };
                tags.push(((y0 / 16 * 7 + a * 2 + (s > 0) as usize) as u8, 6));
                i += w_;
            } }
        }
    } }
    // lajes e escadas: caixas com a textura recortada, iluminadas pelo próprio espaço
    for y in 1..dy - 1 { for z in 1..17 { for x in 1..17 {
        let id = ids[at(x, y, z)];
        if !is_shaped(id) { continue }
        if rc_world::block::is_pane(id) { b.pipeline = Pipeline::Cutout }
        let (bx, n) = boxes_in(id, |dx, dz| ids[at((x as i32 + dx) as usize, y, (z as i32 + dz) as usize)]);
        let o = [(cp.x * 16) as f32 + x as f32 - 1.0, y as f32 - 1.0, (cp.z * 16) as f32 + z as f32 - 1.0];
        for (bi, bb) in bx[..n].iter().enumerate() {
            for a in 0..3usize { for s in [-1i32, 1] {
                let (u, v) = ((a + 1) % 3, (a + 2) % 3);
                let plane = bb[a + if s > 0 { 3 } else { 0 }];
                let mut from = [x, y, z];   // face na borda recebe a luz do vizinho; a de dentro, a da própria célula
                if plane == if s > 0 { 1.0 } else { 0.0 } {
                    let mut q = [x, y, z]; q[a] = (q[a] as i32 + s) as usize;
                    if opq[at(q[0], q[1], q[2])] { continue }
                    from = q;
                } else if bi > 0 && a == 1 && rc_world::block::is_stair(id) { continue }   // junção do degrau com a metade cheia
                let lvl = if rc_world::block::is_branch(id) { (a != log_axis(id)) as usize } else { match (a, s) { (1, 1) => 0, (0, _) => 1, (1, _) => 3, _ => 2 } };
                let mut tex = bl.get(id).tex;
                if rc_world::block::is_piston(id) {   // face de madeira na frente, base atrás
                    let d = rc_world::block::DIRS[rc_world::block::piston_dir(id)][a];
                    if d == s { tex = "piston_top" } else if d == -s { tex = "piston_bottom" }
                }
                let chest = id == rc_world::block::CHEST;
                if chest { tex = face_tex(id, tex, a, s > 0).0 }
                if rc_world::block::is_decor(id) { tex = decor_tex(id, bi, a, s).unwrap_or(tex) }
                let tile = atlas::tile(tex, lvl);
                let sky_v = (bright(light(from)) * 255.0).round() as u8;
                let torch_v = if torch(from) > 0.0 { (bright(torch(from)) * 255.0).round() as u8 } else { 0 };
                let q = b.vertices.len() as u32;
                for (du, dv) in [(0, 0), (1, 0), (1, 1), (0, 1)] {
                    let mut p = [0.0f32; 3];
                    p[a] = plane; p[u] = bb[u + du * 3]; p[v] = bb[v + dv * 3];
                    // baú: a textura inteira (com a borda) cabe na caixa menor
                    let mut t: [f32; 3] = if chest { std::array::from_fn(|k| (p[k] - bb[k]) / (bb[k + 3] - bb[k])) } else { p };
                    // baú duplo: uma textura só nas duas metades (uma fechadura, sem borda no meio)
                    if let Some((dx, dz)) = chest.then(|| rc_world::block::chest_side(|dx, dz| ids[at((x as i32 + dx) as usize, y, (z as i32 + dz) as usize)])).flatten() {
                        let k = if dx != 0 { 0 } else { 2 };
                        t[k] = (t[k] + if dx + dz < 0 { 1.0 } else { 0.0 }) / 2.0;
                    }
                    let (tx, ty) = match a { 0 => (if s > 0 { 1.0 - t[2] } else { t[2] }, 1.0 - t[1]), 1 => (t[0], t[2]), _ => (if s > 0 { t[0] } else { 1.0 - t[0] }, 1.0 - t[1]) };
                    b.vertices.push(Vertex { pos: [o[0] + p[0], o[1] + p[1], o[2] + p[2]], uv: [(tx * 256.0) as u16, (ty * 256.0) as u16], rgba: lit(sky_v, torch_v), tile });
                }
                b.indices.extend(if s > 0 { [q, q + 1, q + 2, q, q + 2, q + 3] } else { [q, q + 2, q + 1, q, q + 3, q + 2] });
                tags.push((((y - 1) / 16 * 7 + 6) as u8, 6));
            } }
        }
    } } }
    // plantas: dois planos em diagonal, visíveis dos dois lados
    for y in 1..dy - 1 { for z in 1..17 { for x in 1..17 {
        let id = ids[at(x, y, z)];
        if !is_plant(id) { continue }
        b.pipeline = Pipeline::Cutout;
        let tile = atlas::tile(atlas::tinted(if id == rc_world::block::CROP_RIPE && ids[at(x, y + 1, z)] == rc_world::block::WHEAT_TOP { "wheat_stalk" } else { bl.get(id).tex }, tints[(z - 1) * 16 + x - 1] as usize), 0);
        let (ox, oy, oz) = ((cp.x * 16) as f32 + x as f32 - 1.0, y as f32 - 1.0, (cp.z * 16) as f32 + z as f32 - 1.0);
        let (dx, dz, tall, planes) = plant_shape(id, ox as i32, oz as i32);
        let (ox, oz) = (ox + dx, oz + dz);
        for &[x0, z0, x1, z1] in planes {
            let q = b.vertices.len() as u32;
            for (px, py, pz, u, v) in [(x0, 0.0, z0, 4, 252), (x1, 0.0, z1, 252, 252), (x1, 1.0, z1, 252, 4), (x0, 1.0, z0, 4, 4)] {
                b.vertices.push(Vertex { pos: [ox + px, oy + py * tall, oz + pz], uv: [u, v], rgba: if id == rc_world::block::FIRE { lit(255, 255) } else { lit((bright(light([x, y, z])) * 255.0).round() as u8, if torch([x, y, z]) > 0.0 { (bright(torch([x, y, z])) * 255.0).round() as u8 } else { 0 }) }, tile });
            }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
            tags.push((((y - 1) / 16 * 7 + 6) as u8, 12));
        }
    } } }
    // tochas: palito 2x10 texels; na parede fica inclinada, encostada no apoio
    for y in 1..dy - 1 { for z in 1..17 { for x in 1..17 {
        let id = ids[at(x, y, z)];
        if !is_torch(id) { continue }
        b.pipeline = Pipeline::Cutout;
        let tile = atlas::tile("torch", 0);
        let o = [(cp.x * 16) as f32 + x as f32 - 1.0, y as f32 - 1.0, (cp.z * 16) as f32 + z as f32 - 1.0];
        let mut quad = |p: [[f32; 3]; 4], uv: [[u16; 2]; 4]| {
            let q = b.vertices.len() as u32;
            for i in 0..4 { b.vertices.push(Vertex { pos: p[i], uv: uv[i], rgba: lit(255, 255), tile }) }
            b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3, q, q + 2, q + 1, q, q + 3, q + 2]);
            tags.push((((y - 1) / 16 * 7 + 6) as u8, 12));
        };
        for (p, uv) in torch_quads(id, o) { quad(p, uv) }
    } } }
    group(&mut b, &tags, top / 16);
    b
}

/// As 5 faces (posição, uv) da tocha no bloco de origem `o`.
pub(crate) fn torch_quads(id: u16, o: [f32; 3]) -> [([[f32; 3]; 4], [[u16; 2]; 4]); 5] {
    let n = WALL_TORCHES.iter().find(|t| t.0 == id).map(|t| t.1);
    let at_ = |dx: f32, h: f32, dz: f32| -> [f32; 3] {
        let (bx, by, bz) = n.map_or((0.0, 0.0, 0.0), |n| { let k = -0.42 + 0.3 * h / 0.625; (n[0] as f32 * k, 0.2, n[2] as f32 * k) });
        [o[0] + 0.5 + dx + bx, o[1] + h + by, o[2] + 0.5 + dz + bz]
    };
    let (e, t) = (0.0625, 0.625);
    let side = |x0: f32, z0: f32, x1: f32, z1: f32| ([at_(x0, 0.0, z0), at_(x1, 0.0, z1), at_(x1, t, z1), at_(x0, t, z0)], [[113, 255], [143, 255], [143, 97], [113, 97]]);
    [side(-e, -e, e, -e), side(e, -e, e, e), side(e, e, -e, e), side(-e, e, -e, -e), ([at_(-e, t, -e), at_(e, t, -e), at_(e, t, e), at_(-e, t, e)], [[113, 97], [143, 97], [143, 127], [113, 127]])]
}

/// Reordena os índices por (seção, direção) e anota onde cada grupo termina.
fn group(b: &mut Batch, tags: &[(u8, u8)], n: usize) {
    let mut at = vec![0u32; n * 7];
    for &(k, len) in tags { at[k as usize] += len as u32 }
    let mut sum = 0; for a in at.iter_mut() { let c = *a; *a = sum; sum += c }   // início de cada grupo
    let (mut out, mut from) = (vec![0u32; b.indices.len()], 0);
    for &(k, len) in tags { let (to, len) = (at[k as usize] as usize, len as usize); out[to..to + len].copy_from_slice(&b.indices[from..from + len]); at[k as usize] += len as u32; from += len }
    b.indices = out; b.secs = at;   // após copiar, cada início virou o fim do grupo
}

/// "Cave culling" (Sodium/vanilla): em cada seção 16³, quais faces se enxergam através de blocos não opacos.
fn links(ids: &[u16], opq: &[bool], top: usize) -> Vec<u64> {
    let (mut seen, mut stack) = ([false; 4096], Vec::with_capacity(4096));
    (0..top / 16).map(|sec| {
        let open: [bool; 4096] = std::array::from_fn(|i| { let c = ((sec * 16 + (i >> 8) + 1) * 18 + (i >> 4 & 15) + 1) * 18 + (i & 15) + 1; !opq[c] || is_shaped(ids[c]) });
        seen.fill(false);
        let mut bits = 0u64;
        for first in 0..4096 {
            if seen[first] || !open[first] { continue }
            let mut faces = 0u64;
            seen[first] = true; stack.push(first);
            while let Some(i) = stack.pop() {
                for (d, (shift, step)) in [(0, 1), (8, 256), (4, 16)].into_iter().enumerate() {   // x, y, z
                    let p = i >> shift & 15;
                    for (up, edge) in [(false, p == 0), (true, p == 15)] {
                        if edge { faces |= 1 << (d * 2 + up as usize); continue }
                        let j = if up { i + step } else { i - step };
                        if open[j] && !seen[j] { seen[j] = true; stack.push(j) }
                    }
                }
            }
            for f in 0..6 { if faces >> f & 1 == 1 { bits |= faces << (f * 6) } }
        }
        bits
    }).collect()
}

/// Faces de água (lote separado, translúcido): superfície a 8/9 do bloco, só faces que dão para fora da água.
pub fn water(w: &World, bl: &Blocks, cp: ChunkPos) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Water, vertices: vec![], indices: vec![], id: 0 };
    let top = w.chunk_top(cp) as i32;
    // chunk sem água sai já; os 3x3 chunks são buscados uma vez (sem HashMap por bloco)
    let Some(own) = w.chunk(cp) else { return b };
    let at = |i: i32, y: i32| BlockPos::new(cp.x * 16 + i % 16, y, cp.z * 16 + i / 16);
    if !(0..top).any(|y| (0..256).any(|i| own.get(at(i, y)) == WATER)) { return b }
    let near = Near::new(w, cp);
    let get = |x: i32, y: i32, z: i32| near.get(x, y, z);
    let opaque = |id: u16| id != 0 && !rc_world::block::is_glass(id) && !rc_world::block::is_leaves(id) && bl.get(id).opaque;
    for z in cp.z * 16..cp.z * 16 + 16 { for x in cp.x * 16..cp.x * 16 + 16 {
        let mut sky = 15u8;   // escurece sob teto e 1 nível por bloco de água
        for y in (0..top).rev() {
            let id = get(x, y, z);
            if id != WATER { if opaque(id) { sky = sky.min(8) } continue }
            let above = get(x, y + 1, z);
            // altura de cada canto = média das águas que o tocam: a superfície desce suave e sem frestas
            let corner = |cx: i32, cz: i32| {
                let (mut sum, mut n) = (0.0f32, 0.0f32);
                for (dx, dz) in [(-1, -1), (0, -1), (-1, 0), (0, 0)] {
                    let q = BlockPos::new(x + cx + dx, y, z + cz + dz);
                    if get(q.x, y, q.z) != WATER { continue }
                    if get(q.x, y + 1, q.z) == WATER { return 1.0 }
                    let h = w.water_height(q);
                    (sum, n) = (sum + h, n + 1.0);
                }
                sum / n.max(1.0)
            };
            let top_h = if above == WATER { [[1.0; 2]; 2] } else { [[corner(0, 0), corner(0, 1)], [corner(1, 0), corner(1, 1)]] };
            let light = (bright(sky as f32) * 255.0).round() as u8;
            sky = sky.saturating_sub(1);
            for (a, s) in [(0usize, -1i32), (0, 1), (1, -1), (1, 1), (2, -1), (2, 1)] {
                let mut n = [x, y, z]; n[a] += s;
                if a == 1 && s < 0 && y == 0 { continue }
                let o = get(n[0], n[1], n[2]);
                let mut step = false;
                if o == WATER {   // degrau: coluna cheia ao lado de uma superfície
                    if a == 1 || above != WATER || get(n[0], y + 1, n[2]) == WATER { continue }
                    step = true;
                } else if opaque(o) && !(a == 1 && s > 0) { continue }
                let lvl = match (a, s) { (1, 1) => 0, (0, _) => 1, (1, _) => 3, _ => 2 };
                let tile = atlas::tile("water", lvl);
                let (u, v) = ((a + 1) % 3, (a + 2) % 3);
                let q = b.vertices.len() as u32;
                for (du, dv) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
                    let mut p = [0.0f32; 3];
                    p[a] = if s > 0 { 1.0 } else { 0.0 }; p[u] = du; p[v] = dv;
                    let (cx, cz) = (p[0] as i32, p[2] as i32);
                    p[1] = if p[1] > 0.5 { top_h[cx as usize][cz as usize] } else if step { w.water_height(BlockPos::new(n[0], y, n[2])) } else { 0.0 };
                    let (tx, ty) = match a { 0 => (p[2], 1.0 - p[1]), 1 => (p[0], p[2]), _ => (p[0], 1.0 - p[1]) };
                    b.vertices.push(Vertex { pos: [x as f32 + p[0], y as f32 + p[1], z as f32 + p[2]], uv: [(tx * 256.0) as u16, (ty * 256.0) as u16], rgba: gray(light), tile });
                }
                b.indices.extend(if s > 0 { [q, q + 1, q + 2, q, q + 2, q + 3] } else { [q, q + 2, q + 1, q, q + 3, q + 2] });
            }
        }
    } }
    b
}

/// Luz (cor de vértice) em cada face do bloco `p` como se ele fosse ar. Ordem: eixo*2 + lado positivo.
pub(crate) fn face_light(w: &World, bl: &Blocks, p: rc_core::BlockPos) -> [u32; 6] {
    let cp = p.chunk();
    let mut snap = w.snapshot(cp); snap.set(p, 0);
    let h = (snap.chunk_top(cp).max(p.y) + 4) as usize;
    let vol = volume(&snap, cp, h);
    let (sky, torch) = (skylight(&vol, bl, h), torchlight(&vol, &snap, bl, cp, h));
    std::array::from_fn(|f| {
        let mut c = [p.x - cp.x * 16 + 16, p.y + 1, p.z - cp.z * 16 + 16]; c[f / 2] += if f % 2 == 1 { 1 } else { -1 };
        let i = ((c[1].max(0) * 48 + c[2]) * 48 + c[0]) as usize;
        let v = |l: &[u8]| l.get(i).map_or(0, |&n| (bright(n as f32) * 255.0).round() as u8);
        lit(v(&sky), v(&torch))
    })
}

#[cfg(test)]
mod face_tests {
    #[test]
    fn fornalha_nao_tem_frente_no_topo() {
        use rc_world::block::FURNACE;
        assert_eq!(super::face_tex(FURNACE, "furnace_front", 1, true).0, "furnace_top");
        assert_eq!(super::face_tex(FURNACE, "furnace_front", 0, true).0, "furnace_front");
    }
}
