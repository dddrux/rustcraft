//! Save no formato Anvil do Minecraft Java 1.12.2 (DataVersion 1343): `<mundo>/level.dat` (NBT + gzip) e
//! `<mundo>/region/r.X.Z.mca` (32x32 chunks, setores de 4 KiB, NBT + zlib). Abre no Minecraft 1.12.2 e em editores Anvil.
//! Blocos são traduzidos entre os ids internos e os ids vanilla (`VANILLA`); ids desconhecidos viram ar ao carregar.
use crate::flate::{gzip_compress, gzip_decompress, zlib_compress, zlib_decompress};
use crate::nbt::{compound, Tag};
use crate::{Chunk, World};
use rc_core::ChunkPos;
use std::{collections::HashMap, io, path::Path};

const DATA_VERSION: i32 = 1343;
const MAX_CHUNK: usize = 16 << 20;

/// Posição do jogador gravada junto do mundo.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct SavedPlayer { pub pos: [f32; 3], pub yaw: f32, pub pitch: f32, pub flying: bool, pub creative: bool }

/// id interno -> (id vanilla, data), na ordem de `block::vanilla()`.
const BASE: [(u8, u8); 26] = [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0), (7, 0), (12, 0), (13, 0), (17, 0), (18, 0), (45, 0), (16, 0), (15, 0), (14, 0), (56, 0), (31, 1), (37, 0), (38, 0), (17, 4), (17, 8), (50, 5), (50, 1), (50, 2), (50, 3), (50, 4)];
const LEAF_LAST: u16 = crate::block::LEAF_END - 1;
fn vanilla_of(id: u16) -> (u8, u8) {
    use crate::block::*;
    if let Some(&v) = BASE.get(id as usize) { return v }
    // variações novas: ids 219..228 (livres neste jogo), 16 por id
    if (WOOD1..NEW_END).contains(&id) { let k = id - WOOD1; return (219 + (k / 16) as u8, (k % 16) as u8) }
    // galhos: uma cerca do 1.12.2 por espécie; o data guarda eixo e grossura
    if id == MAGMA { return (213, 0) }
    if id == crate::block::TELAO { return (255, 0) }
    if id == crate::block::FIRE { return (51, 0) }
    if id == crate::block::GLOWSTONE { return (89, 0) }
    if id == crate::block::LANTERN { return (169, 0) }
    // flores: red_flower do 1.12.2 (data 1..8; 9 e 10 são livres)
    if (crate::block::FLOWER0..crate::block::CHERRY_LEAVES).contains(&id) { return (38, (id - crate::block::FLOWER0) as u8 + 1) }
    if id == crate::block::CHERRY_LEAVES { return (161, 2) }
    if id == crate::block::TERRACOTTA { return (172, 0) }
    // sem equivalente no 1.12.2: cimento em pó cinza-claro e bloco de quartzo
    if id == crate::block::MOON_DUST { return (252, 8) }
    if id == crate::block::MOON_SHARD { return (155, 0) }
    if id == crate::block::FARMLAND { return (60, 7) }
    if id == crate::block::WHEAT_TOP { return (59, 8) }
    if (BEET0..=BEET_RIPE).contains(&id) { return (207, [0, 1, 3][(id - BEET0) as usize]) }
    if id == CHEST { return (54, 3) }
    if id == CANE { return (83, 0) }
    if is_hopper(id) { let k = (id - HOPPER0) as u8; return (154, [0, 5, 4, 3, 2][k as usize]) }
    if is_piston(id) { let k = (id - PISTON0) as u8; return (33, k % 6 + 8 * (k / 6)) }
    if is_head(id) { return (34, (id - HEAD0) as u8) }
    if (CARROT0..=POTATO_RIPE).contains(&id) { let k = id - CARROT0; return (141 + (k / 3) as u8, [0, 4, 7][(k % 3) as usize]) }
    if is_crop(id) { return (59, [0, 4, 7][(id - CROP0) as usize]) }
    // móveis: porta no id 64; mesa 253; cadeira e sofá 254 (ids livres no 1.12.2)
    if crate::block::is_door(id) { return (64, (id - crate::block::DOOR0) as u8) }
    if crate::block::is_trapdoor(id) { return (96, (id - crate::block::TRAP0) as u8) }
    if id == crate::block::TABLE { return (253, 0) }
    if crate::block::is_furniture(id) { return (254, (id - crate::block::CHAIR0) as u8) }
    if is_branch(id) { let k = id - BRANCH0; return ([85, 188, 189, 190, 192, 191][(k / 6) as usize], (k % 6) as u8) }
    if id >= BLOCKS_END { return match id { crate::block::STONE_BRICK => (98, 0), WATER => (9, 0), SNOW => (80, 0), CRAFT_TABLE => (58, 0), FURNACE => (61, 2), FURNACE_LIT => (62, 2), LEAF0..=LEAF_LAST => if id - LEAF0 < 3 { (18, (id - LEAF0) as u8 + 1) } else { (161, (id - LEAF0) as u8 - 3) }, _ => (0, 0) } }
    if id < SLAB0 {
        let (w, k) = (((id - WOOD0) / 4) as u8 + 1, (id - WOOD0) % 4);   // espécie 1..5
        if k == 3 { return (5, w) }
        let axis = [0, 4, 8][k as usize];
        return if w < 4 { (17, w + axis) } else { (162, w - 4 + axis) };
    }
    if id < STAIR0 {
        let (m, top) = (((id - SLAB0) / 2) as usize, ((id - SLAB0) % 2) as u8 * 8);
        return match m { 0..=5 => (126, m as u8 + top), 6 => (44, 3 + top), 7 => (44, top), _ => (44, 4 + top) };
    }
    ([53, 134, 135, 136, 163, 164, 67, 108][((id - STAIR0) / 8) as usize], ((id - STAIR0) % 8) as u8)
}
fn from_vanilla(id: u16, data: u8) -> u16 {
    if (219..=228).contains(&id) { let n = crate::block::WOOD1 + (id - 219) * 16 + data as u16; return if n < crate::block::NEW_END { n } else { 0 } }
    if id == 60 { return crate::block::FARMLAND }
    if id == 64 { return crate::block::DOOR0 + data as u16 }
    if id == 96 { return crate::block::TRAP0 + data as u16 }
    if id == 253 { return crate::block::TABLE }
    if id == 254 && data < 8 { return crate::block::CHAIR0 + data as u16 }
    if id == 207 { return crate::block::BEET0 + if data >= 3 { 2 } else if data >= 1 { 1 } else { 0 } }
    if id == 54 { return crate::block::CHEST }
    if id == 51 { return crate::block::FIRE }
    if id == 89 { return crate::block::GLOWSTONE }
    if id == 169 { return crate::block::LANTERN }
    if id == 38 && (1..=crate::block::FLOWERS_N as u8).contains(&data) { return crate::block::FLOWER0 + data as u16 - 1 }
    if id == 161 && data == 2 { return crate::block::CHERRY_LEAVES }
    if id == 172 { return crate::block::TERRACOTTA }
    if id == 252 { return crate::block::MOON_DUST }
    if id == 255 { return crate::block::TELAO }
    if id == 155 { return crate::block::MOON_SHARD }
    if id == 83 { return crate::block::CANE }
    if id == 154 { return crate::block::HOPPER0 + [0u16, 0, 4, 3, 2, 1][(data as usize).min(5)] }
    if id == 33 { return crate::block::PISTON0 + (data as u16 & 7).min(5) + 6 * (data as u16 >> 3 & 1) }
    if id == 34 { return crate::block::HEAD0 + (data as u16 & 7).min(5) }
    if id == 141 || id == 142 { return crate::block::CARROT0 + (id - 141) * 3 + if data >= 7 { 2 } else if data >= 3 { 1 } else { 0 } }
    if id == 59 && data == 8 { return crate::block::WHEAT_TOP }
    if id == 59 { return crate::block::CROP0 + if data >= 7 { 2 } else if data >= 3 { 1 } else { 0 } }
    (0..=crate::block::MAGMA).find(|&i| { let v = vanilla_of(i); v.0 as u16 == id && v.1 == data }).or_else(|| (0..=crate::block::SNOW).find(|&i| vanilla_of(i).0 as u16 == id)).unwrap_or(0)
}   // variantes (data) viram o bloco base

fn bad(m: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, m.to_string()) }

// ---------- chunk <-> NBT ----------
fn nibbles(v: impl Fn(usize) -> u8) -> Vec<u8> { (0..2048).map(|i| v(2 * i) & 15 | (v(2 * i + 1) & 15) << 4).collect() }

fn chunk_bytes(c: &Chunk, k: ChunkPos, seed: u32, now: i64) -> Vec<u8> {
    let mut secs = vec![];
    let mut heights = vec![0i32; 256];
    for (y, s) in c.sections.iter().enumerate() {
        let Some(s) = s else { continue };
        if s.iter().all(|&b| b == 0) { continue }
        for (i, &b) in s.iter().enumerate() { if b != 0 { let h = &mut heights[i & 255]; *h = (*h).max((y * 16 + (i >> 8)) as i32 + 1) } }
        secs.push(compound([("Y", Tag::Byte(y as i8)),
            ("Blocks", Tag::Bytes(s.iter().map(|&b| vanilla_of(b as u16).0).collect())),
            ("Data", Tag::Bytes(nibbles(|i| vanilla_of(s[i] as u16).1))),
            ("BlockLight", Tag::Bytes(vec![0; 2048])), ("SkyLight", Tag::Bytes(vec![0xFF; 2048]))]));
    }
    let biomes = (0..256).map(|i| match World::biome(seed, k.x * 16 + (i & 15), k.z * 16 + (i >> 4)) {
        crate::Biome::Plains => 1, crate::Biome::Desert => 2, crate::Biome::Mountains => 3, crate::Biome::Forest => 4, crate::world::Biome::Birch => 27, crate::world::Biome::Taiga => 5, crate::world::Biome::Swamp => 6, crate::world::Biome::Savanna => 35, crate::world::Biome::Jungle => 21, crate::world::Biome::DarkForest => 29, crate::world::Biome::Snow => 12, crate::Biome::Shards => 1, crate::Biome::Cherry => 4, crate::Biome::Meadow | crate::Biome::Lavender => 1,
        crate::Biome::GiantTaiga => 32, crate::Biome::OldBirch => 155, crate::Biome::FlowerForest => 132, crate::Biome::PaleGarden => 29, crate::Biome::Mangrove => 6, crate::Biome::Oasis => 17, crate::Biome::Badlands => 37, crate::Biome::WheatFields => 1 }).collect();
    let level = compound([("xPos", Tag::Int(k.x)), ("zPos", Tag::Int(k.z)), ("LastUpdate", Tag::Long(0)), ("LightPopulated", Tag::Byte(0)),
        ("TerrainPopulated", Tag::Byte(1)), ("V", Tag::Byte(1)), ("InhabitedTime", Tag::Long(0)), ("Biomes", Tag::Bytes(biomes)),
        ("HeightMap", Tag::Ints(heights)), ("Sections", Tag::List(10, secs)), ("Entities", Tag::List(10, vec![])), ("TileEntities", Tag::List(10, vec![]))]);
    let _ = now;
    let mut p = vec![2u8];   // 2 = zlib
    p.extend(zlib_compress(&compound([("DataVersion", Tag::Int(DATA_VERSION)), ("Level", level)]).to_bytes("")));
    p
}

fn decode_chunk(payload: &[u8]) -> io::Result<(Option<(i32, i32)>, Chunk)> {
    let (&kind, data) = payload.split_first().ok_or_else(|| bad("chunk vazio"))?;
    let raw = match kind { 1 => gzip_decompress(data, MAX_CHUNK)?, 2 => zlib_decompress(data, MAX_CHUNK)?, _ => return Err(bad("compressão de chunk desconhecida")) };
    let (_, root) = Tag::from_bytes(&raw)?;
    let lv = root.get("Level").ok_or_else(|| bad("chunk sem Level"))?;
    let pos = lv.get("xPos").and_then(Tag::int).zip(lv.get("zPos").and_then(Tag::int)).map(|(x, z)| (x as i32, z as i32));
    let mut c = Chunk::default();
    for s in lv.get("Sections").map_or(&[][..], Tag::list) {
        let y = s.get("Y").and_then(Tag::int).ok_or_else(|| bad("seção sem Y"))?;
        if !(0..16).contains(&y) { continue }
        let blocks = s.get("Blocks").and_then(Tag::bytes).filter(|b| b.len() == 4096).ok_or_else(|| bad("Blocks inválido"))?;
        let add = s.get("Add").and_then(Tag::bytes).filter(|b| b.len() == 2048);
        let data = s.get("Data").and_then(Tag::bytes).filter(|b| b.len() == 2048);
        let mut sec = Box::new([0u16; 4096]);
        for i in 0..4096 {
            let hi = add.map_or(0, |a| (a[i / 2] >> (4 * (i & 1)) & 15) as u16);
            let d = data.map_or(0, |a| a[i / 2] >> (4 * (i & 1)) & 15);
            sec[i] = from_vanilla(blocks[i] as u16 | hi << 8, d);
        }
        if sec.iter().any(|&b| b != 0) { c.sections[y as usize] = Some(sec) }
    }
    Ok((pos, c))
}

// ---------- arquivo de região (.mca) ----------
/// 1024 entradas (tipo de compressão + dados). Arquivo inconsistente é erro, para nunca regravar por cima e perder chunks.
fn read_region(path: &Path) -> io::Result<Vec<Option<Vec<u8>>>> {
    let mut slots = vec![None; 1024];
    let f = match std::fs::read(path) { Ok(f) => f, Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(slots), Err(e) => return Err(e) };
    if f.len() < 8192 { return Err(bad("região truncada")) }
    for (i, slot) in slots.iter_mut().enumerate() {
        let loc = u32::from_be_bytes(f[i * 4..i * 4 + 4].try_into().unwrap());
        if loc == 0 { continue }
        let st = (loc >> 8) as usize * 4096;
        let n = u32::from_be_bytes(f.get(st..st + 4).ok_or_else(|| bad("região truncada"))?.try_into().unwrap()) as usize;
        if n == 0 || n > (loc as usize & 255) * 4096 { return Err(bad("entrada de região inválida")) }
        *slot = Some(f.get(st + 4..st + 4 + n).ok_or_else(|| bad("região truncada"))?.to_vec());
    }
    Ok(slots)
}
fn write_region(path: &Path, slots: &[Option<Vec<u8>>], ts: u32) -> io::Result<()> {
    let mut o = vec![0u8; 8192];
    for (i, s) in slots.iter().enumerate() {
        let Some(p) = s else { continue };
        let sectors = (4 + p.len()).div_ceil(4096);
        let loc = (((o.len() / 4096) as u32) << 8 | sectors as u32).to_be_bytes();
        o[i * 4..i * 4 + 4].copy_from_slice(&loc);
        o[4096 + i * 4..4096 + i * 4 + 4].copy_from_slice(&ts.to_be_bytes());
        o.extend((p.len() as u32).to_be_bytes()); o.extend(p);
        o.resize((o.len() + 4095) / 4096 * 4096, 0);
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, o)?;
    std::fs::rename(&tmp, path)
}

/// Semente gravada no `level.dat` de `dir`.
pub fn read_seed(dir: &Path) -> Option<u32> {
    let raw = gzip_decompress(&std::fs::read(dir.join("level.dat")).ok()?, 1 << 24).ok()?;
    let (_, root) = Tag::from_bytes(&raw).ok()?;
    root.get("Data")?.get("RandomSeed")?.int().map(|v| v as u32)
}

impl World {
    /// Cópia barata (os chunks são `Arc`) do que há para gravar, para o save rodar em outra thread. Limpa as pendências daqui.
    pub fn take_save(&mut self) -> World {
        let mut j = World::default();
        j.time = self.time;
        (j.chunks, j.saveq) = (self.chunks.clone(), std::mem::take(&mut self.saveq));
        j.wet = self.wet.clone();   // sem isto o autosave gravava `agua.txt` vazio
        self.unsaved = false;
        j
    }
    /// A gravação de `job` falhou: devolve as pendências para a próxima tentativa.
    pub fn retry_save(&mut self, job: World) { self.saveq.extend(job.saveq); self.unsaved = true; }
    /// Grava o mundo em `dir` (pasta de save 1.12.2). Escreve só chunks novos ou editados desde o último save;
    /// os demais ficam como estão nas regiões. Arquivos via temporário + rename: queda no meio não corrompe.
    pub fn save(&mut self, dir: &Path, seed: u32, p: &SavedPlayer) -> io::Result<()> {
        let reg = dir.join("region");
        std::fs::create_dir_all(&reg)?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        let mut by: HashMap<(i32, i32), Vec<(ChunkPos, &Chunk)>> = HashMap::new();
        for (k, c) in self.all_chunks() { by.entry((k.x >> 5, k.z >> 5)).or_default().push((k, c)) }
        for ((rx, rz), list) in by {
            let path = reg.join(format!("r.{rx}.{rz}.mca"));
            let mut slots = read_region(&path)?;
            let mut changed = false;
            for (k, c) in list {
                let i = (k.x & 31) as usize + (k.z & 31) as usize * 32;
                if slots[i].is_none() || self.saveq.contains(&k) { slots[i] = Some(chunk_bytes(c, k, seed, now)); changed = true }
            }
            if changed { write_region(&path, &slots, (now / 1000) as u32)? }
        }
        let [x, y, z] = p.pos.map(|v| v as f64);
        let player = compound([("Dimension", Tag::Int(0)), ("Pos", Tag::List(6, vec![Tag::Double(x), Tag::Double(y), Tag::Double(z)])),
            ("Rotation", Tag::List(5, vec![Tag::Float(p.yaw.to_degrees()), Tag::Float(p.pitch.to_degrees())])),
            ("Motion", Tag::List(6, vec![Tag::Double(0.0); 3])), ("OnGround", Tag::Byte(0)), ("Health", Tag::Float(20.0)), ("foodLevel", Tag::Int(20)),
            ("Inventory", Tag::List(10, vec![])), ("playerGameType", Tag::Int(p.creative as i32)),
            ("abilities", compound([("flying", Tag::Byte(p.flying as i8)), ("mayfly", Tag::Byte(1)), ("invulnerable", Tag::Byte(0)),
                ("instabuild", Tag::Byte(0)), ("mayBuild", Tag::Byte(1)), ("flySpeed", Tag::Float(0.05)), ("walkSpeed", Tag::Float(0.1))]))]);
        let data = compound([("version", Tag::Int(19133)), ("initialized", Tag::Byte(1)), ("DataVersion", Tag::Int(DATA_VERSION)),
            ("LevelName", Tag::Str("Rustcraft".into())), ("generatorName", Tag::Str("default".into())), ("generatorVersion", Tag::Int(1)),
            ("generatorOptions", Tag::Str(String::new())), ("RandomSeed", Tag::Long(seed as i64)), ("MapFeatures", Tag::Byte(1)),
            ("GameType", Tag::Int(0)), ("hardcore", Tag::Byte(0)), ("allowCommands", Tag::Byte(0)), ("Difficulty", Tag::Byte(2)),
            ("SpawnX", Tag::Int(x.floor() as i32)), ("SpawnY", Tag::Int(y.floor() as i32)), ("SpawnZ", Tag::Int(z.floor() as i32)),
            ("Time", Tag::Long(self.time as i64)), ("DayTime", Tag::Long(self.time as i64)), ("LastPlayed", Tag::Long(now)), ("SizeOnDisk", Tag::Long(0)),
            ("raining", Tag::Byte(0)), ("rainTime", Tag::Int(0)), ("thundering", Tag::Byte(0)), ("thunderTime", Tag::Int(0)), ("clearWeatherTime", Tag::Int(0)),
            ("GameRules", compound([])), ("Player", player),
            ("Version", compound([("Id", Tag::Int(DATA_VERSION)), ("Name", Tag::Str("1.12.2".into())), ("Snapshot", Tag::Byte(0))]))]);
        let tmp = dir.join("level.tmp");
        std::fs::write(&tmp, gzip_compress(&compound([("Data", data)]).to_bytes("")))?;
        std::fs::rename(&tmp, dir.join("level.dat"))?;
        let wet: String = self.wet.iter().map(|(p, r)| format!("{} {} {} {r}\n", p.x, p.y, p.z)).collect();
        std::fs::write(dir.join("agua.txt"), wet)?;
        self.saveq.clear();
        self.unsaved = false;
        Ok(())
    }

    /// Carrega o save de `dir` por cima do mundo. Em erro (corrompido, outra seed) o mundo não muda.
    /// `NotFound` = não há level.dat (mundo novo).
    pub fn load(&mut self, dir: &Path, seed: u32) -> io::Result<SavedPlayer> {
        let raw = gzip_decompress(&std::fs::read(dir.join("level.dat"))?, 1 << 24)?;
        let (_, root) = Tag::from_bytes(&raw)?;
        let d = root.get("Data").ok_or_else(|| bad("level.dat sem Data"))?;
        self.time = match d.get("DayTime") { Some(&Tag::Long(v)) => v.max(0) as u64, _ => 0 };
        if d.get("RandomSeed").and_then(Tag::int) != Some(seed as i64) { return Err(bad("save de outra seed")) }
        let pl = d.get("Player");
        let pos = pl.and_then(|p| p.get("Pos")).map_or(&[][..], Tag::list);
        let rot = pl.and_then(|p| p.get("Rotation")).map_or(&[][..], Tag::list);
        let f = |l: &[Tag], i: usize| l.get(i).and_then(Tag::num).filter(|v| v.is_finite()).ok_or_else(|| bad("jogador inválido"));
        let sp = SavedPlayer { pos: [f(pos, 0)? as f32, f(pos, 1)? as f32, f(pos, 2)? as f32], yaw: (f(rot, 0)? as f32).to_radians(), pitch: (f(rot, 1)? as f32).to_radians(),
            flying: pl.and_then(|p| p.get("abilities")).and_then(|a| a.get("flying")).and_then(Tag::int) == Some(1),
            creative: pl.and_then(|p| p.get("playerGameType")).and_then(Tag::int) == Some(1) };
        let mut chunks = vec![];
        if let Ok(rd) = std::fs::read_dir(dir.join("region")) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                let mut it = name.strip_prefix("r.").and_then(|n| n.strip_suffix(".mca")).into_iter().flat_map(|n| n.split('.'));
                let (Some(Ok(rx)), Some(Ok(rz))) = (it.next().map(str::parse::<i32>), it.next().map(str::parse::<i32>)) else { continue };
                for (i, s) in read_region(&e.path())?.into_iter().enumerate() {
                    let Some(s) = s else { continue };
                    let (pos, c) = decode_chunk(&s)?;
                    let (cx, cz) = pos.unwrap_or((rx * 32 + (i & 31) as i32, rz * 32 + (i >> 5) as i32));
                    chunks.push((ChunkPos { x: cx, z: cz }, c));
                }
            }
        }
        for (k, c) in chunks { self.restore_chunk(k, c) }
        // água corrente (sem o arquivo, como em saves antigos, toda água é fonte)
        self.wet = std::fs::read_to_string(dir.join("agua.txt")).unwrap_or_default().lines().filter_map(|l| {
            let mut n = l.split(' ').map(|v| v.parse::<i32>().ok());
            Some((rc_core::BlockPos::new(n.next()??, n.next()??, n.next()??), n.next()??.clamp(0, 7) as u8))
        }).collect();
        self.check = self.wet.keys().copied().collect();
        Ok(sp)
    }
}

#[cfg(test)]
mod agua_autosave {
    use super::*;
    #[test] fn a_copia_do_autosave_leva_o_nivel_da_agua() {
        let mut w = World::default();
        let p = rc_core::BlockPos::new(1, 2, 3);
        w.wet.insert(p, 4);
        assert_eq!(w.take_save().wet.get(&p), Some(&4));
    }
}
