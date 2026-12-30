//! Pessoas vivas: a civilização aqui não morreu. Cortam árvores, juntam tábuas, erguem uma casa e ficam por perto.
//! Usam a física, o corpo e as animações do jogador. Ainda não são salvas no mundo (as casas sim).
use crate::{anim::Anim, inv::Inventory, player::{Player, REACH}, skin::Skin, skingen};
use rc_core::BlockPos;
use rc_world::{block::*, world::Hit, Blocks, World};

/// Maior número de blocos de uma casa (duas águas com varanda).
pub const HOUSE: usize = 124;
#[path = "jobs.rs"]
mod jobs;
use jobs::LOGS;
/// Tábua de destaque na planta: vira a madeira do telhado.
const ACCENT: u16 = WOOD0 + 3;

/// Canto (5×5) do poço de uma vila de centro `v`.
pub fn well_at(v: BlockPos) -> BlockPos { BlockPos::new(v.x - 2, v.y, v.z - 2) }
/// Poço: mureta, 4 postes e cobertura de lajes; a água é posta depois.
pub fn well(c: BlockPos) -> Vec<(BlockPos, u16)> {
    let mut v = Vec::new();
    for y in 0..4 { for x in 1..4 { for z in 1..4 {
        let (edge, corner) = (x != 2 || z != 2, x != 2 && z != 2);
        let id = match y { 0 if edge => PLANKS, 1 | 2 if corner => ACCENT, 3 => SLAB0, _ => continue };
        v.push((BlockPos::new(c.x + x, c.y + y, c.z + z), id));
    } } }
    v
}
/// Rua de terra da porta da casa `c` até o poço da vila `v` (colunas x, z).
pub fn path_to(c: BlockPos, v: BlockPos) -> Vec<(i32, i32)> {
    let door = c.x + 2;
    let mut p = vec![(door, c.z - 1)];
    p.extend((door.min(v.x)..=door.max(v.x)).map(|x| (x, c.z - 2)));
    p.extend(((c.z - 2).min(v.z)..=(c.z - 2).max(v.z)).map(|z| (v.x, z)));
    p.retain(|&(x, z)| (x - v.x).abs() > 1 || (z - v.z).abs() > 1);
    p
}
/// `c` cai dentro de uma vila do gerador: já vem pronta, ninguém constrói ali.
fn in_village(w: &World, c: BlockPos) -> bool { w.seed.is_some_and(|s| rc_world::village::near(s, c.x + 2, c.z + 2).is_some()) }
/// Terreno plano 5×5 livre em `c`.
/// Bloco que só aparece onde alguém construiu.
fn man_made(id: u16) -> bool { is_planks(id) || is_door(id) || is_slab(id) || is_stair(id) || is_furniture(id) || matches!(id, COBBLE | BRICK | STONE_BRICK) }
/// Há no terreno de `c` uma construção que não é o nosso molde (casa de outro formato, do jogador, ruína)?
/// Folga de 3 blocos: andaime ou bloco solto não conta.
fn occupied(w: &World, c: BlockPos) -> bool {
    let mine: std::collections::HashSet<(i32, i32, i32)> = plan(c).iter().map(|b| (b.0.x, b.0.y, b.0.z)).collect();
    let mut other = 0;
    for x in 0..5 { for z in 0..5 { for h in 0..4 {
        let q = (c.x + x, c.y + h, c.z + z);
        if man_made(w.get(BlockPos::new(q.0, q.1, q.2))) && !mine.contains(&q) { other += 1 }
    } } }
    other > 3
}
fn flat(w: &World, bl: &Blocks, c: BlockPos) -> bool {
    if in_village(w, c) { return false }
    // parede encostada no lote: já mora alguém ali
    if (-1..6).any(|x| (-1..6).any(|z| (0..4).any(|h| man_made(w.get(BlockPos::new(c.x + x, c.y + h, c.z + z)))))) { return false }
    // inclui a fileira da porta (z = -1) e a folga do beiral até o telhado
    (-1..5).all(|z| (0..5).all(|x| {
        let ground = w.get(BlockPos::new(c.x + x, c.y - 1, c.z + z));
        bl.get(ground).opaque && !is_log(ground) && !is_planks(ground) && (0..7).all(|h| free(w.get(BlockPos::new(c.x + x, c.y + h, c.z + z))))
    })) && (-1..6).all(|x| (-1..6).all(|z| (3..7).all(|h| { let id = w.get(BlockPos::new(c.x + x, c.y + h, c.z + z)); id == AIR || is_leaves(id) })))
}
const PER_LOG: u32 = 4;
use rc_world::block::{is_door, DOOR0};
const AXE: u16 = ITEM0 + 12;

fn free(id: u16) -> bool { id == AIR || is_plant(id) || is_leaves(id) }
/// Índice da madeira (0 = carvalho) de um tronco ou tábua, e as tábuas de cada índice.
fn kind(id: u16) -> usize { let b = if is_log(id) { log_base(id) } else { id }; if (WOOD0..SLAB0).contains(&b) { (b - WOOD0) as usize / 4 + 1 } else { 0 } }
fn planks(k: usize) -> u16 { if k == 0 { PLANKS } else { WOOD0 + k as u16 * 4 - 1 } }

/// Modelo da casa no canto `c`: (telhado: 0 duas águas, 1 reto, 2 pirâmide; janelas largas; faixa; varanda).
pub fn design(c: BlockPos) -> (u32, bool, bool, bool) {
    let h = (c.x as u32).wrapping_mul(0x9E37_79B9) ^ (c.z as u32).wrapping_mul(0x85EB_CA6B);
    let h = (h ^ h >> 15).wrapping_mul(0x2C1B_3C6D) >> 16;
    (h % 3, h / 3 % 2 == 1, h / 6 % 2 == 1, h / 12 % 2 == 1)
}

/// Casa a partir do canto `c` (1º espaço livre acima do chão): (lugar, bloco) na ordem de construção.
pub fn plan(c: BlockPos) -> Vec<(BlockPos, u16)> {
    let (roof, wide, band, porch) = design(c);
    let mut v: Vec<(BlockPos, u16)> = Vec::with_capacity(HOUSE);
    let at = |x: i32, y: i32, z: i32| BlockPos::new(c.x + x, c.y + y, c.z + z);
    // contorno em volta, para quem constrói dar a volta em vez de cruzar
    let ring: Vec<(i32, i32)> = (0..5).map(|x| (x, 0)).chain((1..5).map(|z| (4, z))).chain((0..4).rev().map(|x| (x, 4))).chain((1..4).rev().map(|z| (0, z))).collect();
    for y in 0..3 {
        // tocha por dentro enquanto a parede ainda é baixa e dá para alcançar
        if y == 1 { v.push((at(1, 0, 1), TORCH)) }
        if y == 1 { v.push((at(3, 0, 3), rc_world::block::CHAIR0)) }   // cadeira no canto
        if y == 1 { v.push((at(2, 0, 3), rc_world::block::TABLE)) }   // mesa ao lado
        if y == 1 { v.push((at(1, 0, 3), rc_world::block::SOFA0 + 2)) }   // sofá no outro canto, encosto na parede do fundo
        for &(x, z) in &ring {
            let door = x == 2 && z == 0 && y < 2;
            let side = |a: i32| a == 2 || wide && (a == 1 || a == 3);
            let window = y == 1 && (z == 4 && side(x) || (x == 0 || x == 4) && side(z));
            if door || window { continue }
            v.push((at(x, y, z), if (x == 0 || x == 4) && (z == 0 || z == 4) { LOG } else if band && y == 0 { ACCENT } else { PLANKS }));
        }
    }
    let high = v.len();
    if porch { for x in 1..4 { v.push((at(x, 2, -1), SLAB0)) } }
    let mut put = |x: i32, y: i32, z: i32, id: u16| v.push((at(x, y, z), id));
    match roof {
        // duas águas com beiral de 1 bloco
        0 => for y in 3..7 {
            for z in [0, 4] { for x in y - 3..=7 - y { put(x, y, z, PLANKS) } }
            for z in -1..6 {
                if y == 6 { put(2, y, z, SLAB0) } else { put(y - 4, y, z, STAIR0); put(8 - y, y, z, STAIR0 + 1) }
            }
        },
        // reto, com beirada de lajes
        1 => {
            for x in 0..5 { for z in 0..5 { put(x, 3, z, PLANKS) } }
            for x in 0..5 { for z in 0..5 { if x == 0 || x == 4 || z == 0 || z == 4 { put(x, 4, z, SLAB0) } } }
        }
        // pirâmide de escadas
        _ => {
            // apoios por dentro: sem eles os degraus ficariam soltos (jogador só coloca encostado em outro bloco)
            for x in 0..5 { for z in 0..5 { if x == 0 || x == 4 || z == 0 || z == 4 { put(x, 3, z, PLANKS) } } }
            for x in 1..4 { for z in 1..4 { if x != 2 || z != 2 { put(x, 4, z, PLANKS) } } }
            put(2, 5, 2, PLANKS);
            for k in 0..3 {
                let (lo, hi) = (k - 1, 5 - k);
                for i in lo..hi { put(i, 3 + k, lo, STAIR0 + 2); put(hi, 3 + k, i, STAIR0 + 1); put(lo + hi - i, 3 + k, hi, STAIR0 + 3); put(lo, 3 + k, lo + hi - i, STAIR0) }
            }
            put(2, 6, 2, SLAB0);
        }
    }
    // parte alta agrupada por lado e coluna: de cada torre dá para subir colocando vários blocos
    v[high..].sort_by_key(|&(q, _)| {
        let (x, z) = (q.x - c.x, q.z - c.z);
        let (side, along) = if x <= 1 { (0, z) } else if x >= 3 { (2, z) } else if z <= 2 { (1, x) } else { (3, x) };
        (side, along, q.y)
    });
    v
}

/// O jogador (pés em `f`) ocupa o bloco `q`.
/// Aplica uma linha `V` recebida; cria ou troca a pessoa daquele índice quando preciso.
pub fn apply_net(list: &mut Vec<Person>, w: &[&str]) {
    let [_, i, female, seed, x, y, z, yaw, pitch, sneak, hand, working, age] = w else { return };
    let (Ok(i), Ok(seed), Ok(hand)) = (i.parse::<usize>(), seed.parse::<u32>(), hand.parse::<u16>()) else { return };
    let f: Vec<f32> = [x, y, z, yaw, pitch].iter().filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect();
    if f.len() != 5 || i > list.len() { return }
    let at = [f[0], f[1], f[2]];
    let new = || Person::new(at, *female == "1", seed);
    if i == list.len() { list.push(new()) } else if list[i].seed != seed { list[i] = new() }
    let p = &mut list[i];
    p.age = age.parse().unwrap_or(ADULT);
    (p.remote, p.body.yaw, p.body.pitch, p.body.sneak) = (Some(at), f[3], f[4], *sneak == "1");
    p.body.h = if p.body.sneak { 1.65 } else { 1.8 };
    (p.hand, p.working) = (if hand == 0 || rc_world::block::is_item(hand) || hand < rc_world::block::ITEM0 { hand } else { 0 }, *working == "1");
}

fn inside_of(f: [f32; 3], q: BlockPos) -> bool { (f[0] - q.x as f32 - 0.5).abs() < 0.8 && (f[2] - q.z as f32 - 0.5).abs() < 0.8 && f[1] < q.y as f32 + 1.0 && f[1] + 1.8 > q.y as f32 }

/// Folhas da copa do tronco cortado em `t`; poupa as encostadas em outro tronco.
fn crown(w: &World, t: BlockPos) -> Vec<BlockPos> {
    let mut v = Vec::new();
    for y in t.y..t.y + 14 { for x in t.x - 2..=t.x + 2 { for z in t.z - 2..=t.z + 2 {
        let near_log = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&(a, b, c)| is_log(w.get(BlockPos::new(x + a, y + b, z + c))));
        if is_leaves(w.get(BlockPos::new(x, y, z))) && !near_log { v.push(BlockPos::new(x, y, z)) }
    } } }
    v.reverse();   // consumida do fim: de baixo para cima
    v
}

pub struct Person {
    /// Porta que esta pessoa abriu e ainda vai fechar.
    door: Option<BlockPos>,
    /// Morador de vila pronta: já tem casa, não corta árvore nem refaz a construção.
    pub resident: bool,
    /// Missões cumpridas pelo jogador para esta pessoa.
    pub quests: u32,
    pub body: Player, pub anim: Anim, pub skin: &'static Skin,
    pub inv: Inventory, pub hand: u16, pub tower: Vec<BlockPos>, pub village: Option<BlockPos>, pub work: Option<BlockPos>, rank: usize, wall: usize, roof: usize, base: i32, crouch: bool, pub site: Option<BlockPos>, pub built: usize,
    tree: Option<BlockPos>, skip: Vec<(i32, i32)>, timer: u32, stuck: u32, best: f32, rng: u32, goal: [f32; 2], pub working: bool, /// material entregue ao baú, à espera do jogo
    pub deposit: Vec<(u16, u32)>,
    path: Vec<[i32; 3]>, path_goal: [f32; 2], path_age: u32,
    crown: Vec<BlockPos>,
    digging: u32, since: u32,
    wait: u32,
    stare: u32, flee: u32, hits: u32, calm: u32, rest: u32,
    /// Quebrados neste tick (o jogo vira item) e troncos caídos por perto (o jogo informa).
    pub broke: Vec<(BlockPos, u16)>, pub items: Vec<[f32; 3]>, chase: u32, reaching: u32, ignored: Vec<(i32, i32)>,
    face: [f32; 2], glance: [f32; 2], greet: u32, near: bool,
    anchor: [f32; 3], jam: u32, escape: u32,
    still: u32, miss: u32,
    /// Bloco da obra em andamento, célula de onde clicar e altura da torre.
    aim: Option<(BlockPos, u16, [i32; 3], i32)>,
    /// Lugares aonde não conseguiu chegar (esquecidos quando coloca um bloco).
    bad: Vec<[i32; 3]>,
    /// Ticks parado sem conseguir avançar na obra, e o jeito de cada um.
    stall: u32, temper: u32, greet_wait: u32,
    remote: Option<[f32; 3]>, talks: u32,
    /// Para recriar a mesma pessoa (skin e jeito) ao abrir o mundo.
    female: bool, seed: u32,
    /// Ticks de vida; criança enquanto menor que `ADULT`.
    pub age: u32,
    /// Trecho atual da ronda do guarda.
    leg: usize,
}
pub const ADULT: u32 = 72000;

impl Person {
    pub fn new(pos: [f32; 3], female: bool, seed: u32) -> Self {
        let mut body = Player::default();
        (body.pos, body.prev, body.cam) = (pos, pos, pos);
        let skin = Box::leak(Box::new(Skin::from_pixels(skingen::generate(female, seed))));
        let anim = Anim::new(&body);
        let mut inv = Inventory::default();
        for id in [AXE, TORCH] { inv.give(id); }
        Self { door: None, resident: false, leg: 0, age: if seed % 4 == 0 { 0 } else { ADULT }, female, seed, body, anim, skin, inv, hand: 0, tower: vec![], village: None, work: None, rank: 0, wall: 0, roof: 0, base: 0, crouch: false, site: None, built: 0, tree: None, skip: vec![], timer: 0, stuck: 0, best: f32::MAX, rng: seed | 1, goal: [pos[0], pos[2]], working: false, path: vec![], path_goal: [f32::MAX; 2], path_age: 0, crown: vec![], digging: 0, deposit: vec![], since: 0, wait: 0, stare: 0, flee: 0, hits: 0, calm: 0, rest: 0, broke: vec![], items: vec![], chase: 0, reaching: 0, ignored: vec![], face: [0.0; 2], glance: [0.0; 2], greet: 0, near: false, anchor: pos, jam: 0, escape: 0, still: 0, miss: 0, aim: None, bad: vec![], stall: 0, talks: 0, quests: 0, remote: None, greet_wait: 0, temper: seed.wrapping_mul(0x9E37_79B9).rotate_left(13) ^ 0x5bd1_e995 }
    }

    /// Tamanho do desenho: criança começa em 60% e cresce em 3 dias de jogo.
    pub fn scale(&self) -> f32 { 0.6 + 0.4 * self.age.min(ADULT) as f32 / ADULT as f32 }

    /// Proporção de bebê (cabeça grande); some ao virar adulto.
    pub fn baby(&self) -> f32 { (1.0 - self.scale()) * 1.25 }

    /// Uma linha do save: `mulher semente x y z falas blocos obra vila | inventário`.
    pub fn to_line(&self) -> String {
        let at = |b: Option<BlockPos>| b.map_or("-".to_string(), |b| format!("{},{},{}", b.x, b.y, b.z));
        let p = self.body.pos;
        format!("{} {} {} {} {} {} {} {} {} {} {} {}|{}", self.female as u8, self.seed, p[0], p[1], p[2], self.talks, self.built, at(self.site), at(self.village), self.age, self.quests, self.resident as u8, self.inv.to_text().trim_end().replace('\n', ";"))
    }
    pub fn from_line(line: &str, valid: impl Fn(u16) -> bool) -> Option<Self> {
        let (head, inv) = line.split_once('|')?;
        let w: Vec<&str> = head.split(' ').collect();
        if w.len() < 9 { return None }
        let [female, seed, x, y, z, talks, built, site, village] = w[..9] else { return None };
        let at = |s: &str| { let v: Vec<i32> = s.split(',').filter_map(|n| n.parse().ok()).collect(); match v[..] { [x, y, z] => Some(BlockPos::new(x, y, z)), _ => None } };
        let pos = [x.parse::<f32>().ok()?, y.parse().ok()?, z.parse().ok()?];
        if !pos.iter().all(|v| v.is_finite()) { return None }
        let mut p = Self::new(pos, female == "1", seed.parse().ok()?);
        (p.talks, p.built, p.site, p.village) = (talks.parse().ok()?, built.parse().ok()?, at(site), at(village));
        p.age = w.get(9).and_then(|a| a.parse().ok()).unwrap_or(ADULT);   // saves antigos: adulto
        p.quests = w.get(10).and_then(|a| a.parse().ok()).unwrap_or(0);
        p.resident = w.get(11) == Some(&"1");
        p.inv = Inventory::from_text(&inv.replace(';', "\n"), valid);
        Some(p)
    }

    /// Começa uma conversa: olha para o jogador e conta a visita (o total é salvo).
    /// Estado visível para o convidado: `V índice mulher semente x y z yaw pitch agachado mão trabalhando`.
    pub fn net_line(&self, i: usize) -> String {
        let (b, p) = (&self.body, self.body.pos);
        format!("V {i} {} {} {} {} {} {} {} {} {} {} {}", self.female as u8, self.seed, p[0], p[1], p[2], b.yaw, b.pitch, b.sneak as u8, self.hand, self.working as u8, self.age)
    }
    /// Convidado: anda suavemente até onde o anfitrião disse e anima (sem IA).
    pub fn follow(&mut self) {
        self.body.prev = self.body.pos;
        if let Some(t) = self.remote { for a in 0..3 { self.body.pos[a] += (t[a] - self.body.pos[a]) * 0.5 } }
        // sem física no convidado: sem isto o corpo ficava para sempre na pose de queda
        let dy = self.body.pos[1] - self.body.prev[1];
        (self.body.vel[1], self.body.ground) = (dy, dy.abs() < 0.2);
        self.body.set_sneak(self.body.sneak);
        self.anim.tick(&self.body, self.working);
    }
    pub fn meet(&mut self) -> crate::dialog::Who {
        let talks = self.talks;
        self.talks = talks.saturating_add(1);
        self.attend();
        crate::dialog::Who { seed: self.seed, female: self.female, talks, quests: self.quests, building: self.site.is_some() && !self.done(), village: self.village.is_some(), night: false, animals: [0; 3] }
    }
    /// Profissão de guarda (a mesma que aparece na fala) e já adulta.
    pub fn guard(&self) -> bool { self.trade() == 2 && self.age >= ADULT }
    /// Fica parada olhando quem conversa com ela.
    pub fn attend(&mut self) { self.stare = 60 }

    fn roll(&mut self, n: u32) -> u32 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
        (self.rng ^ self.temper) % n.max(1)
    }
    /// Traço fixo da personalidade, de 0 a n-1.
    fn trait_(&self, k: u32, n: u32) -> u32 { (self.temper.wrapping_mul(2 * k + 1) >> 11) % n }

    pub fn done(&self) -> bool { self.resident || self.built >= self.size() && self.tower.is_empty() }
    /// Blocos da casa desta pessoa.
    fn size(&self) -> usize { self.active().map_or(HOUSE, |c| self.blueprint(c).len()) }
    /// Obra atual: a ajuda a um vizinho/poço ou a própria casa.
    fn active(&self) -> Option<BlockPos> { self.work.or(self.site) }
    fn blueprint(&self, c: BlockPos) -> Vec<(BlockPos, u16)> { if self.village.map(well_at) == Some(c) { well(c) } else { plan(c) } }
    /// Obra da vila que precisa de ajuda: primeiro o poço, depois a casa de um vizinho.
    fn job(&self, w: &World, bl: &Blocks, taken: &[BlockPos]) -> Option<BlockPos> {
        let v = self.village?;
        let pit = well_at(v);
        if in_village(w, pit) { return None }
        let missing = |p: Vec<(BlockPos, u16)>| p.iter().any(|b| free(w.get(b.0)));
        // poço: só começa em terreno plano (ou já começado)
        if missing(well(pit)) && ((1..4).all(|x| (1..4).all(|z| bl.get(w.get(BlockPos::new(pit.x + x, pit.y - 1, pit.z + z))).opaque && (0..4).all(|y| free(w.get(BlockPos::new(pit.x + x, pit.y + y, pit.z + z)))))) || well(pit).iter().any(|b| !free(w.get(b.0)))) { return Some(pit) }
        // casa pronta do gerador tem outro formato: "completar" com o nosso molde era bater blocos nela para sempre
        let ready = |c: BlockPos| [(0, 0), (4, 4), (0, 4)].iter().all(|&(a, b)| w.get(BlockPos::new(c.x + a, c.y - 1, c.z + b)) == COBBLE);
        taken.iter().copied().find(|&c| (c.x - v.x).abs() < 40 && (c.z - v.z).abs() < 40 && !in_village(w, c) && !ready(c) && !occupied(w, c) && missing(plan(c)))
    }
    /// Chão a arrumar: água do poço pronto e a rua de terra da própria casa.
    fn ground_task(&self, w: &World) -> Option<(BlockPos, u16)> {
        let (v, c) = (self.village?, self.site?);
        let hole = BlockPos::new(v.x, v.y - 1, v.z);
        if w.get(hole) != WATER && well(well_at(v)).iter().all(|b| !free(w.get(b.0))) { return Some((hole, WATER)) }
        path_to(c, v).into_iter().filter(|p| !self.skip.contains(p)).find_map(|(x, z)| {
            (c.y - 3..=c.y + 1).rev().map(|y| BlockPos::new(x, y, z)).find(|&q| w.get(q) == GRASS && { let up = w.get(BlockPos::new(x, q.y + 1, z)); up == AIR || is_plant(up) }).map(|q| (q, DIRT))
        })
    }

    fn count(&self, f: impl Fn(u16) -> bool) -> u32 { self.inv.s.iter().filter(|s| !s.is_empty() && f(s.id)).map(|s| s.n as u32).sum() }
    /// Madeira guardada, em tábuas (1 tronco = 4).
    pub fn units(&self) -> u32 { self.count(is_planks) + self.count(is_log) * PER_LOG }
    fn take(&mut self, f: impl Fn(u16) -> bool) -> Option<u16> {
        let s = self.inv.s.iter_mut().find(|s| !s.is_empty() && f(s.id))?;
        let id = s.id;
        s.n -= 1;
        if s.n == 0 { s.id = 0 }
        Some(id)
    }
    /// Uma tábua, de preferência da madeira `k`; sem tábua, serra um tronco (sem gastar os `keep` dos cantos).
    fn plank(&mut self, k: usize, keep: u32) -> Option<u16> {
        let spare = self.count(is_log) > keep;
        if let Some(id) = self.take(|i| i == planks(k)) { return Some(id) }
        let log = if spare { self.take(|i| is_log(i) && kind(i) == k) } else { None };
        if log.is_none() { if let Some(id) = self.take(is_planks) { return Some(id) } }
        let log = log.or_else(|| if spare { self.take(is_log) } else { None })?;
        for _ in 0..PER_LOG { self.inv.give(planks(kind(log))); }
        self.take(|i| i == planks(kind(log)))
    }
    /// (troncos, outros blocos de madeira) que ainda faltam na obra.
    fn missing(&self, w: &World) -> (u32, u32) {
        let Some(c) = self.active() else { return (12, HOUSE as u32 - 13) };
        self.blueprint(c).iter().filter(|b| b.1 != TORCH && free(w.get(b.0))).fold((0, 0), |a, b| if b.1 == LOG { (a.0 + 1, a.1) } else { (a.0, a.1 + 1) })
    }
    fn enough(&self, w: &World) -> bool {
        let (logs, rest) = self.missing(w);
        // +4 para a torre
        self.count(is_log) >= logs && self.units() + self.tower.len() as u32 >= logs * PER_LOG + rest + 4
    }
    /// Escolhe a madeira da casa: a que mais tem. Sobras de outras contam, mas saem na madeira escolhida.
    fn style(&mut self) {
        let mut n: Vec<(u32, usize)> = (0..6).map(|k| (self.count(|i| (is_log(i) || is_planks(i)) && kind(i) == k), k)).collect();
        n.sort_by(|a, b| b.cmp(a));
        (self.wall, self.roof) = (n[0].1, n[0].1);   // uma madeira só por casa
    }
    /// Desmonta a torre de cima para baixo e guarda as tábuas de volta.
    fn dismantle(&mut self, w: &mut World, bl: &Blocks) {
        let Some(&top) = self.tower.last() else { return };
        if !is_planks(w.get(top)) { self.tower.pop(); return }
        let p = self.body.pos;
        self.goal = [top.x as f32 + 0.5, top.z as f32 + 0.5];
        if (self.goal[0] - p[0]).hypot(self.goal[1] - p[2]) > 3.5 { self.walk(w, bl, true, 1.5); return }
        let Some(t) = self.aim_break(w, top) else {
            self.miss += 1;
            if self.miss > 100 { self.tower.pop(); self.miss = 0 }   // não alcança: deixa lá
            self.walk(w, bl, true, 0.3);
            return
        };
        self.working = true;
        self.hand = AXE;
        self.look_to(t);
        self.digging += 1;
        if self.digging >= 6 {
            self.inv.give(w.get(top));
            w.set(top, AIR);
            self.tower.pop();
            self.digging = 0;
        }
        let mut keys = [false; 256];
        keys[16] = true;
        self.step(w, bl, keys);
    }
    /// Um tick preso: abre passagem em bloco natural na direção do destino; em buraco (ou parede dura), sobe.
    fn unstick(&mut self, w: &mut World, bl: &Blocks) {
        self.doors(w);
        let p = self.body.pos;
        if self.body.ground || self.body.wet { self.base = (p[1] + 0.1).floor() as i32 }
        let (x, y, z) = (p[0].floor() as i32, self.base, p[2].floor() as i32);
        let (dx, dz) = (self.goal[0] - p[0], self.goal[1] - p[2]);
        let (sx, sz) = if dx.abs() > dz.abs() { (dx.signum() as i32, 0) } else { (0, dz.signum() as i32) };
        let solid = |w: &World, q: BlockPos| { let id = w.get(q); !free(id) && id != WATER && !is_torch(id) };
        let natural = |id: u16| matches!(id, STONE | GRASS | DIRT | COBBLE | SAND | GRAVEL | SNOW | COAL_ORE | IRON_ORE | GOLD_ORE | DIAMOND_ORE) || is_leaves(id);
        let (low, high) = (BlockPos::new(x + sx, y, z + sz), BlockPos::new(x + sx, y + 1, z + sz));
        if self.body.ground && !solid(w, low) && !solid(w, high) { self.escape = 0; return }
        // buraco: paredes de 2 em pelo menos 3 lados
        let hole = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|&&(a, b)| solid(w, BlockPos::new(x + a, y + 1, z + b))).count() >= 3;
        let head = BlockPos::new(x, y + 2, z);
        let wall = [high, low].into_iter().find(|&q| solid(w, q));
        let breakable = |w: &World, q: &BlockPos| natural(w.get(*q));
        let dig = if solid(w, head) { Some(head).filter(|q| breakable(w, q)) } else { wall.filter(|q| !hole && solid(w, high) && breakable(w, q)) };
        if let Some(q) = dig.filter(|&q| self.aim_break(w, q).is_some()) {
            (self.working, self.hand) = (true, AXE);
            self.look_at(q);
            self.digging += 1;
            if self.digging >= 8 {
                // o que quebra vai para o inventário, para servir de degrau
                if let Some(item) = crate::inv::drop_of(w.get(q)) { self.inv.give(item); }
                w.set(q, AIR);
                self.digging = 0;
            }
            self.step(w, bl, [false; 256]);
            return;
        }
        let mut keys = [false; 256];
        let (cx, cz) = (x as f32 + 0.5 - p[0], z as f32 + 0.5 - p[2]);
        if cx.hypot(cz) > 0.18 {
            self.body.yaw = (-cx).atan2(cz);
            (keys[87], keys[16]) = (true, true);
        } else {
            (self.body.pitch, keys[32]) = (1.5, true);
            let cell = BlockPos::new(x, y, z);
            if p[1] >= y as f32 + 1.0 && free(w.get(cell)) {
                let id = if self.aim_place(w, cell).is_none() { None } else { self.take(|i| i == DIRT || i == COBBLE).or_else(|| self.plank(self.wall, 0)) };
                match id { Some(id) => { w.set(cell, id); self.hand = id } None => self.escape = 0 }
            }
        }
        self.step(w, bl, keys);
    }
    /// Procura de onde dá para clicar e colocar `q`: chão mais perto; se não der, subindo numa torre.
    fn spot(&mut self, w: &World, bl: &Blocks, c: BlockPos, q: BlockPos) -> Option<([i32; 3], i32)> {
        let old = self.body.pos;
        let solid = |x: i32, y: i32, z: i32| { let id = w.get(BlockPos::new(x, y, z)); is_shaped(id) || bl.get(id).opaque };
        let mut best: Option<(f32, [i32; 3], i32)> = None;
        for x in q.x - 4..=q.x + 4 { for z in q.z - 4..=q.z + 4 {
            let Some(base) = (c.y - 2..=c.y + 1).find(|&y| solid(x, y - 1, z) && !solid(x, y, z) && !solid(x, y + 1, z)) else { continue };
            if self.bad.contains(&[x, base, z]) { continue }
            let inside = (c.x..c.x + 5).contains(&x) && (c.z..c.z + 5).contains(&z);
            let near = (x as f32 + 0.5 - old[0]).hypot(z as f32 + 0.5 - old[2]) + if inside { 8.0 } else { 0.0 };
            for h in 0..=8 {
                let score = h as f32 * 20.0 + near;
                if best.is_some_and(|b| b.0 <= score) { break }
                if solid(x, base + h, z) || solid(x, base + h + 1, z) { break }
                self.body.pos = [x as f32 + 0.5, (base + h) as f32, z as f32 + 0.5];
                if self.aim_place(w, q).is_some() { best = Some((score, [x, base, z], h)); break }
            }
        } }
        self.body.pos = old;
        best.map(|b| (b.1, b.2))
    }

    /// Um tick de obra: vai até onde alcança, sobe numa torre se for alto e clica agachado, como um jogador.
    fn build(&mut self, w: &mut World, bl: &Blocks, c: BlockPos, avoid: [f32; 3]) {
        let house = self.blueprint(c);
        while self.built < house.len() && !free(w.get(house[self.built].0)) { self.built += 1; }
        if self.built >= house.len() { return }
        if self.aim.is_some_and(|a| !free(w.get(a.0))) { self.aim = None }
        if self.aim.is_none() {
            // próximo da planta que tenha apoio e um lugar de onde clicar (quem ajuda começa mais à frente)
            let open: Vec<(BlockPos, u16)> = house[self.built..].iter().filter(|b| free(w.get(b.0))).copied().collect();
            let n = open.len();
            let first = if open.first().is_some_and(|b| b.0.y < c.y + 2) { self.roll(4) as usize } else { 0 };
            for k in 0..n {
                let (q, t) = open[(self.rank + first + k) % n];
                if inside_of(avoid, q) { continue }
                if let Some((cell, h)) = self.spot(w, bl, c, q) { self.aim = Some((q, t, cell, h)); (self.reaching, self.stall) = (0, 0); break }
            }
            // nada dá certo agora: descansa e tenta de outro jeito
            if self.aim.is_none() { self.bad.clear(); self.rank += 1; self.rest = 20 + self.roll(40) }
        }
        let p = self.body.pos;
        let Some((q, template, cell, h)) = self.aim else {
            if !self.tower.is_empty() { self.dismantle(w, bl) } else { self.walk(w, bl, false, 0.8) }
            return
        };
        let (cx, cz) = (cell[0] as f32 + 0.5, cell[2] as f32 + 0.5);
        if let Some(&top) = self.tower.last() {
            let off = p[0].floor() as i32 != top.x || p[2].floor() as i32 != top.z || p[1] < top.y as f32;
            if off || top.x != cell[0] || top.z != cell[2] || self.tower.len() as i32 > h { self.dismantle(w, bl); return }
        } else {
            self.goal = [cx, cz];
            if (cx - p[0]).hypot(cz - p[2]) > 0.4 || (p[1] - cell[1] as f32).abs() > 1.2 {
                self.reaching += 1;
                if self.reaching > 200 { (self.aim, self.reaching) = (None, 0); self.bad.push(cell) }
                self.walk(w, bl, true, 0.2);
                return;
            }
        }
        self.working = true;
        self.crouch = true;
        self.stall += 1;
        if self.stall > 45 { (self.aim, self.stall) = (None, 0); self.bad.push(cell); return }
        if (self.tower.len() as i32) < h {
            let mut keys = [false; 256];
            keys[16] = true;
            let (dx, dz) = (cx - p[0], cz - p[2]);
            let under = BlockPos::new(cell[0], cell[1] + self.tower.len() as i32, cell[2]);
            let head = BlockPos::new(under.x, under.y + 2, under.z);
            if is_leaves(w.get(head)) { self.punch(w, head); }
            else if dx.hypot(dz) > 0.18 {
                self.body.yaw = (-dx).atan2(dz);
                keys[87] = true;
            } else {
                self.hand = planks(self.wall);
                (self.body.pitch, keys[32]) = (1.5, true);
                if p[1] >= under.y as f32 + 1.0 && free(w.get(under)) && self.aim_place(w, under).is_some() {
                    let keep = self.missing(w).0;
                    if let Some(id) = self.plank(self.wall, keep) {
                        w.set(under, id);
                        self.tower.push(under);
                        self.stall = 0;
                    }
                }
            }
            self.step(w, bl, keys);
            return;
        }
        let keep = self.missing(w).0;
        self.hand = match template { LOG | TORCH => template, t if is_shaped(t) || t == ACCENT => planks(self.roof), _ => planks(self.wall) };
        match self.aim_place(w, q) { Some(a) => self.look_to(a), None => self.look_at(q) }
        self.wait = self.wait.saturating_sub(1);
        if self.wait == 0 {
            self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
            self.wait = 3 + self.trait_(1, 7) + self.rng % 6;
            if is_leaves(w.get(q)) { self.punch(w, q); self.wait = 1 }
            else if !inside_of(avoid, q) && self.aim_place(w, q).is_some() {
                let id = match template {
                    LOG => { let k = self.wall; self.take(|i| is_log(i) && kind(i) == k).or_else(|| self.take(is_log)).map(|_| if k == 0 { LOG } else { WOOD0 + (k as u16 - 1) * 4 }) }
                    TORCH => self.take(is_torch).or_else(|| self.plank(self.wall, keep).map(|_| TORCH)),
                    PLANKS | ACCENT => self.plank(self.wall, keep).map(|_| planks(self.wall)),
                    t if rc_world::block::is_furniture(t) => self.plank(self.wall, keep).map(|_| t),
                    t if is_slab(t) => self.plank(self.wall, keep).map(|_| SLAB0 + self.wall as u16 * 2),
                    t => self.plank(self.wall, keep).map(|_| STAIR0 + self.wall as u16 * 8 + (t - STAIR0)),
                };
                if let Some(id) = id {
                    w.set(q, id);
                    (self.aim, self.reaching, self.stall) = (None, 0, 0);
                    self.bad.clear();
                    // de vez em quando para e olha em volta, cada um no seu ritmo
                    if self.tower.is_empty() && self.roll(8 + self.trait_(2, 16)) == 0 { self.rest = 15 + self.roll(50) }
                }
            }
        }
        self.walk(w, bl, false, 0.8);
    }

    /// Tronco de árvore natural (tem folhas acima, para não desmontar construções) mais perto.
    fn find_tree(&self, w: &World, r: i32) -> Option<BlockPos> {
        let [px, py, pz] = self.body.pos.map(|v| v.floor() as i32);
        let mut best: Option<(i32, BlockPos)> = None;
        for x in px - r..=px + r { for z in pz - r..=pz + r {
            let taste = (x.wrapping_mul(31) ^ z.wrapping_mul(17) ^ self.temper as i32).rem_euclid(80);
            let d = (x - px).pow(2) + (z - pz).pow(2) + taste;
            if best.is_some_and(|b| b.0 <= d) || self.skip.contains(&(x, z)) { continue }
            let Some(y) = (py - 3..=py + 5).find(|&y| is_log(w.get(BlockPos::new(x, y, z)))) else { continue };
            // copa colada no alto do tronco: poste ou esquina de casa (com folha só "por cima") não é árvore
            let top = (y..y + 14).take_while(|&h| is_log(w.get(BlockPos::new(x, h, z)))).last().unwrap_or(y);
            let crowned = [(0, 1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&(a, b, c)| is_leaves(w.get(BlockPos::new(x + a, top + b, z + c))));
            if crowned { best = Some((d, BlockPos::new(x, y, z))) }
        } }
        best.map(|b| b.1)
    }

    /// Terreno plano 5×5 livre, o mais perto possível, longe das outras casas.
    fn find_site(&self, w: &World, bl: &Blocks, taken: &[BlockPos]) -> Option<BlockPos> {
        let apart = |c: BlockPos| !taken.iter().any(|t| (t.x - c.x).abs() < 9 && (t.z - c.z).abs() < 9);
        // lotes dos dois lados da rua principal
        if let Some(v) = self.village {
            for k in [0, 1, -1, 2, -2, 3, -3] { for x in [-8, 4] { for dy in [0, 1, -1, 2, -2] {
                let c = BlockPos::new(v.x + x, v.y + dy, v.z - 2 + k * 9);
                if apart(c) && flat(w, bl, c) { return Some(c) }
            } } }
        }
        let [px, py, pz] = self.body.pos.map(|v| v.floor() as i32);
        let mut spots: Vec<(i32, i32)> = (-16..=16).flat_map(|x| (-16..=16).map(move |z| (x, z))).collect();
        spots.sort_by_key(|&(x, z)| x * x + z * z);
        for (dx, dz) in spots {
            for y in [py, py + 1, py - 1, py + 2, py - 2] {
                let c = BlockPos::new(px + dx, y, pz + dz);
                let pit = self.village.is_some_and(|v| (c.x + 2 - v.x).abs() < 6 && (c.z + 2 - v.z).abs() < 6);
                if apart(c) && !pit && flat(w, bl, c) { return Some(c) }
            }
        }
        None
    }

    /// Vira cabeça e corpo aos poucos (mouse de jogador, sem estalo) e anda.
    fn step(&mut self, w: &World, bl: &Blocks, mut keys: [bool; 256]) {
        use std::f32::consts::{PI, TAU};
        let err = (self.body.yaw - self.face[0] + PI).rem_euclid(TAU) - PI;
        // desacelera ao chegar no alvo, sem tranco
        self.face[0] += (err * 0.55).clamp(-0.45, 0.45);
        self.face[1] += ((self.body.pitch - self.face[1]) * 0.5).clamp(-0.22, 0.22);
        (self.body.yaw, self.body.pitch) = (self.face[0], self.face[1]);
        // ainda virando muito: não sai andando de lado
        if err.abs() > 1.2 { keys[87] = false; if !self.body.wet { keys[32] = false } }
        self.body.tick_move(w, bl, &keys);
    }

    /// Folha no caminho: no corpo, sobre a cabeça (para pular) ou sob os pés (para descer).
    fn blocking_leaf(&self, w: &World) -> Option<BlockPos> {
        let p = self.body.pos;
        let c = *self.path.first()?;
        let y = (p[1] + 0.1).floor() as i32;
        let (dx, dz) = (c[0] as f32 + 0.5 - p[0], c[2] as f32 + 0.5 - p[2]);
        let d = dx.hypot(dz).max(1e-3);
        let own = [p[0].floor() as i32, p[2].floor() as i32];
        let mut cells = Vec::new();
        // à frente: as duas quinas da caixa e o centro
        for side in [-0.29, 0.0, 0.29] {
            let (x, z) = ((p[0] + (dx * 0.55 - dz * side) / d).floor() as i32, (p[2] + (dz * 0.55 + dx * side) / d).floor() as i32);
            for h in c[1].min(y)..=c[1].max(y) + 1 { cells.push(BlockPos::new(x, h, z)) }
        }
        for h in y..=y + 1 + (c[1] > y) as i32 { cells.push(BlockPos::new(own[0], h, own[1])) }
        if c[1] < y && own == [c[0], c[2]] { cells.push(BlockPos::new(own[0], y - 1, own[1])) }
        cells.into_iter().find(|&q| is_leaves(w.get(q)))
    }

    /// Levou um golpe vindo de `from`: é empurrada e encara quem bateu; no 3º seguido, foge.
    pub fn hit(&mut self, from: [f32; 3]) {
        let (dx, dz) = (self.body.pos[0] - from[0], self.body.pos[2] - from[2]);
        let d = dx.hypot(dz).max(1e-3);
        self.body.set_pose(0);
        self.body.vel = [dx / d * 0.4, 0.36, dz / d * 0.4];
        self.body.ground = false;
        self.hits = if self.calm == 0 { 1 } else { self.hits + 1 };
        (self.calm, self.stare) = (100, 30);
        if self.hits >= 3 {
            (self.hits, self.stare, self.flee) = (0, 0, 80);
            self.goal = [self.body.pos[0] + dx / d * 12.0, self.body.pos[2] + dz / d * 12.0];
        }
    }

    /// Pisou no fogo: corre para longe do foco.
    pub fn scorch(&mut self) {
        let p = self.body.pos;
        if self.flee > 0 { return }
        let (dx, dz) = (p[0] - p[0].floor() - 0.5, p[2] - p[2].floor() - 0.5);
        let d = dx.hypot(dz);
        let (dx, dz) = if d > 0.05 { (dx / d, dz / d) } else { (1.0, 0.0) };
        self.body.set_pose(0);
        (self.stare, self.flee) = (0, 80);
        self.goal = [p[0] + dx * 8.0, p[2] + dz * 8.0];
    }

    /// Abre a porta fechada à frente e fecha a que ficou para trás.
    fn doors(&mut self, w: &mut World) {
        let p = self.body.pos;
        if let Some(q) = self.door {
            if (q.x as f32 + 0.5 - p[0]).hypot(q.z as f32 + 0.5 - p[2]) > 1.6 {
                if is_door(w.get(q)) && (w.get(q) - DOOR0) & 4 != 0 { crate::player::toggle_door(w, q) }
                self.door = None;
            }
        }
        // a rota passa por uma porta logo à frente: abre antes de encostar (mesmo chegando torto)
        for c in self.path.iter().take(2) {
            let q = BlockPos::new(c[0], c[1], c[2]);
            let id = w.get(q);
            if is_door(id) && (id - DOOR0) & 4 == 0 && (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) < 1.5 { crate::player::toggle_door(w, q); self.door = Some(q); return }
        }
        let c = self.path.first().copied().unwrap_or([self.goal[0].floor() as i32, (p[1] + 0.1).floor() as i32, self.goal[1].floor() as i32]);
        let (dx, dz) = (c[0] as f32 + 0.5 - p[0], c[2] as f32 + 0.5 - p[2]);
        let d = dx.hypot(dz).max(1e-3);
        for reach in [0.0, 0.45, 0.9] {
            let q = BlockPos::new((p[0] + dx / d * reach).floor() as i32, (p[1] + 0.1).floor() as i32, (p[2] + dz / d * reach).floor() as i32);
            let id = w.get(q);
            if is_door(id) && (id - DOOR0) & 4 == 0 { crate::player::toggle_door(w, q); self.door = Some(q); return }
        }
    }

    /// Recolheu `n` troncos do chão: vão para o inventário.
    pub fn gain(&mut self, id: u16, n: u8) { for _ in 0..n { self.inv.give(id); } self.chase = 0 }

    /// Tronco caído mais perto e ao alcance.
    fn loot(&self) -> Option<[f32; 3]> {
        let p = self.body.pos;
        self.items.iter().copied()
            .filter(|i| (-3.0..2.3).contains(&(i[1] - p[1])) && !self.ignored.contains(&(i[0].floor() as i32, i[2].floor() as i32)))
            .min_by(|a, b| (a[0] - p[0]).hypot(a[2] - p[2]).total_cmp(&(b[0] - p[0]).hypot(b[2] - p[2])))
    }

    fn eye(&self) -> [f32; 3] { [self.body.pos[0], self.body.pos[1] + 1.62, self.body.pos[2]] }

    /// Primeiro bloco no raio do olho até `t`, com o mesmo alcance do jogador. Plantas não tampam a mira.
    fn sight(&self, w: &World, t: [f32; 3], want: BlockPos) -> Option<Hit> {
        let mut o = self.eye();
        let v: [f32; 3] = std::array::from_fn(|i| t[i] - o[i]);
        let len = v[0].hypot(v[1]).hypot(v[2]);
        if len > REACH || len < 1e-3 { return None }
        let d = v.map(|a| a / len);
        let mut left = len + 0.02;
        loop {
            let h = w.raycast(o, d, left)?;
            if h.pos == want || !is_plant(w.get(h.pos)) { return Some(h) }
            // atravessa a célula da planta
            let c = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32];
            let mut skip = 0.05;
            while skip < 2.0 && (0..3).all(|i| { let a = o[i] + d[i] * skip; a < c[i] || a > c[i] + 1.0 }) { skip += 0.05 }
            while skip < 4.0 && (0..3).all(|i| { let a = o[i] + d[i] * skip; a >= c[i] && a <= c[i] + 1.0 }) { skip += 0.05 }
            if skip >= left { return None }
            o = std::array::from_fn(|i| o[i] + d[i] * skip);
            left -= skip;
        }
    }

    /// Ponto de `q` que dá para ver e alcançar (para quebrar).
    fn aim_break(&self, w: &World, q: BlockPos) -> Option<[f32; 3]> {
        let c = [q.x as f32 + 0.5, q.y as f32 + 0.5, q.z as f32 + 0.5];
        std::iter::once(c).chain((0..6).map(|k| { let mut t = c; t[k / 2] += if k % 2 == 0 { 0.45 } else { -0.45 }; t }))
            .find(|&t| self.sight(w, t, q).is_some_and(|h| h.pos == q))
    }

    /// Como o botão direito do jogador: só dá para colocar em `q` clicando na face visível de um bloco encostado.
    fn aim_place(&self, w: &World, q: BlockPos) -> Option<[f32; 3]> {
        // não dentro do próprio corpo
        let p = self.body.pos;
        let cell = [q.x as f32, q.y as f32, q.z as f32];
        let (lo, hi) = ([p[0] - 0.3, p[1], p[2] - 0.3], [p[0] + 0.3, p[1] + 1.8, p[2] + 0.3]);
        if (0..3).all(|a| hi[a] > cell[a] + 1e-3 && lo[a] < cell[a] + 1.0 - 1e-3) { return None }
        for (dx, dy, dz) in [(0, -1, 0), (1, 0, 0), (-1, 0, 0), (0, 0, 1), (0, 0, -1), (0, 1, 0)] {
            let n = BlockPos::new(q.x + dx, q.y + dy, q.z + dz);
            let id = w.get(n);
            if id == AIR || id == WATER || is_plant(id) || is_torch(id) { continue }
            let d = [dx as f32, dy as f32, dz as f32];
            let axis = if dx != 0 { 0 } else if dy != 0 { 1 } else { 2 };
            for (a, b) in [(0.0, 0.0), (-0.3, 0.0), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)] {
                let mut t: [f32; 3] = std::array::from_fn(|i| cell[i] + 0.5 + d[i] * 0.501);
                t[(axis + 1) % 3] += a;
                t[(axis + 2) % 3] += b;
                if self.sight(w, t, n).is_some_and(|h| h.pos == n && h.prev == q) { return Some(t) }
            }
        }
        None
    }

    fn look_to(&mut self, t: [f32; 3]) {
        let e = self.eye();
        let (dx, dy, dz) = (t[0] - e[0], t[1] - e[1], t[2] - e[2]);
        self.body.yaw = (-dx).atan2(dz);
        self.body.pitch = (-dy).atan2(dx.hypot(dz));
    }

    fn look_at(&mut self, q: BlockPos) {
        let p = self.body.pos;
        let (dx, dy, dz) = (q.x as f32 + 0.5 - p[0], q.y as f32 + 0.5 - p[1] - 1.62, q.z as f32 + 0.5 - p[2]);
        self.body.yaw = (-dx).atan2(dz);
        self.body.pitch = (-dy).atan2(dx.hypot(dz));
    }

    /// Olha para o bloco e bate até quebrar (como um jogador com a mão).
    /// Falso se não alcança: folha na frente é quebrada primeiro.
    fn punch(&mut self, w: &mut World, q: BlockPos) -> bool {
        let (q, t) = match self.aim_break(w, q) {
            Some(t) => (q, t),
            None => {
                let c = [q.x as f32 + 0.5, q.y as f32 + 0.5, q.z as f32 + 0.5];
                match self.sight(w, c, q) { Some(h) if is_leaves(w.get(h.pos)) => (h.pos, c), _ => return false }
            }
        };
        self.look_to(t);
        self.working = true;
        self.digging += 1;
        if self.digging >= 6 { self.cut(w, q); self.digging = 0 }
        true
    }

    /// Quebra `q` como o jogador: tronco no pé leva a árvore inteira junto (devolve se levou).
    fn cut(&mut self, w: &mut World, q: BlockPos) -> bool {
        let fallen = crate::fell::fell(w, q);
        let whole = !fallen.is_empty();
        self.body.felled.extend(fallen);
        self.broke.push((q, w.get(q)));
        w.set(q, AIR);
        whole
    }

    /// Anda até `goal` pelo caminho calculado; pula degraus e nada para não afundar.
    /// Primeiro rumo, o mais perto de `yaw`, em que o corpo cabe um passo adiante; se nenhum couber, o próprio `yaw`.
    fn around(&mut self, w: &World, bl: &Blocks, yaw: f32) -> f32 {
        let p = self.body.pos;
        let found = [0.0f32, 0.35, -0.35, 0.7, -0.7, 1.05, -1.05].into_iter().find(|a| {
            let (s, c) = (yaw + a).sin_cos();
            self.body.pos = [p[0] - s * 0.25, p[1] + 0.01, p[2] + c * 0.25];
            self.body.fits(w, bl, 1.8)
        });
        self.body.pos = p;
        yaw + found.unwrap_or(0.0)
    }
    fn walk(&mut self, w: &mut World, bl: &Blocks, go: bool, reach: f32) {
        let mut keys = [false; 256];
        keys[32] = self.body.wet;
        // cumprimento: agacha e levanta, como jogador
        keys[16] = !go && (self.crouch || !self.working && (8..24).contains(&self.greet) && self.greet / 4 % 2 == 1);
        // quer andar e não sai do lugar há 2 s: está preso
        let at = self.body.pos;
        if !go || (self.goal[0] - at[0]).hypot(self.goal[1] - at[2]) < 2.5 || (at[0] - self.anchor[0]).hypot(at[2] - self.anchor[2]) > 0.8 || (at[1] - self.anchor[1]).abs() > 1.4 {   // pular no lugar não conta
            (self.anchor, self.jam) = (at, 0);
        } else {
            self.jam += 1;
            if self.jam > 40 { (self.jam, self.escape) = (0, 120) }
        }
        self.doors(w);
        if go {
            let p = self.body.pos;
            self.path_age += 1;
            // caminho vazio (destino sem rota) só tenta de novo a cada meio segundo, não a cada tick
            let lost = self.path.first().map_or(self.path_age > 10, |c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) > 2.0);
            // só recalcula no chão ou na água: no ar a origem seria falsa
            if (self.body.ground || self.body.wet) && (self.goal != self.path_goal || lost || self.path_age > 40) {
                let start = [p[0].floor() as i32, (p[1] + 0.1).floor() as i32, p[2].floor() as i32];
                self.path = crate::path::find(w, bl, start, self.goal, reach);
                (self.path_goal, self.path_age) = (self.goal, 0);
            }
            if let Some(q) = self.blocking_leaf(w) {
                self.punch(w, q);
                self.stuck = 0;
                self.step(w, bl, keys);
                return;
            }
            // corta caminho em diagonal quando a reta está livre
            while self.path.len() > 1 && crate::path::straight(w, bl, p, self.path[1]) { self.path.remove(0); self.stuck = 0; }
            // no vão da porta (e na célula antes dela) só avança quando está bem no meio
            let door = |c: &[i32; 3]| is_door(w.get(BlockPos::new(c[0], c[1], c[2])));
            while self.path.first().is_some_and(|c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) < if door(c) || self.path.get(1).is_some_and(door) { 0.12 } else { 0.2 } && (c[1] as f32 - p[1]).abs() < 1.1) {
                self.path.remove(0);
                self.stuck = 0;
            }
            let (tx, ty, tz) = self.path.first().map_or((self.goal[0], p[1], self.goal[1]), |c| (c[0] as f32 + 0.5, c[1] as f32, c[2] as f32 + 0.5));
            // porta aberta encosta num dos lados: mira no meio do vão que sobra
            let (mut tx, mut tz) = (tx, tz);
            if let Some(&c) = self.path.first().filter(|c| door(c)) {
                let q = BlockPos::new(c[0], c[1], c[2]);
                let b = w.boxes_at(q, w.get(q)).0[0];
                if b[3] - b[0] < 0.5 { tx += if b[0] < 0.5 { -0.09 } else { 0.09 } }
                if b[5] - b[2] < 0.5 { tz += if b[2] < 0.5 { -0.09 } else { 0.09 } }
            }
            self.body.yaw = (p[0] - tx).atan2(tz - p[2]);
            keys[87] = true;
            keys[17] = self.trait_(3, 4) != 0 && (self.goal[0] - p[0]).hypot(self.goal[1] - p[2]) > 4.0 + self.trait_(4, 12) as f32;   // corre quando está longe
            self.body.pitch = 0.0;
            // quina, batente ou móvel à frente (sem ser degrau para subir): desvia antes de raspar
            if self.body.ground && ty <= p[1] + 0.6 { self.body.yaw = self.around(w, bl, self.body.yaw); }
            let moved = (p[0] - self.body.prev[0]).hypot(p[2] - self.body.prev[2]);
            // só pula para subir degrau, ou se ficou um tempo empurrando; nunca de cara numa parede alta
            self.still = if self.body.ground && moved < 0.02 { self.still + 1 } else { 0 };
            let wall = crate::path::wall(w, bl, p, self.body.yaw);
            keys[32] |= self.body.ground && !wall && (ty > p[1] + 0.6 || self.still > 10);
            // parado na parede: recalcula a rota; sem rota, para de forçar
            if wall && self.still > 10 {
                if self.path.is_empty() { keys[87] = false } else { self.path_age = 41 }
            }
        }
        // em cima da mureta anda agachado, para não cair no poço
        keys[16] |= go && self.crouch && self.body.ground && (self.goal[0] - at[0]).hypot(self.goal[1] - at[2]) < 1.2 && self.village.is_some_and(|v| at[1] > v.y as f32 + 0.5);
        self.step(w, bl, keys);
    }

    /// 1 tick. `taken` = terrenos das outras pessoas; `avoid` = pés do jogador (não construir em cima dele).
    pub fn tick(&mut self, w: &mut World, bl: &Blocks, taken: &[BlockPos], avoid: [f32; 3]) {
        self.timer += 1;
        self.age = (self.age + 1).min(ADULT);
        (self.working, self.crouch, self.hand) = (false, false, 0);
        let p = self.body.pos;
        let dist = |g: [f32; 2]| (g[0] - p[0]).hypot(g[1] - p[2]);
        let mut go = false;
        self.calm = self.calm.saturating_sub(1);
        if self.stare > 0 || self.flee > 0 {
            let flee = self.flee > 0;
            (self.stare, self.flee) = (self.stare.saturating_sub(1), self.flee.saturating_sub(1));
            if !flee {
                let (ax, az) = (avoid[0] - p[0], avoid[2] - p[2]);
                self.body.yaw = (-ax).atan2(az);
                self.body.pitch = (p[1] - avoid[1]).atan2(ax.hypot(az));
            }
            self.walk(w, bl, flee, 1.0);
            self.anim.tick(&self.body, self.working);
            return;
        }
        let night = (13000..23000).contains(&(w.time % 24000));
        // obra antiga (save) marcada dentro de uma vila pronta: abandona
        if !self.resident && self.timer % 100 == 0 && self.active().is_some_and(|c| in_village(w, c) || self.village.map(well_at) != Some(c) && occupied(w, c)) { (self.site, self.work, self.built) = (None, None, 0) }
        // casa estragada: confere de tempos em tempos e conserta
        if let Some(c) = self.site.filter(|_| !self.resident && self.work.is_none() && self.done() && self.timer % 200 == 0) {
            if let Some(i) = plan(c).iter().position(|b| free(w.get(b.0))) { self.built = i }
        }
        // jogador chegou: para o que está fazendo, acena, faz que sim com a cabeça e agacha
        let (ax, az) = (avoid[0] - p[0], avoid[2] - p[2]);
        let near = ax.hypot(az) < 4.0 && (avoid[1] - p[1]).abs() < 3.0;
        // cumprimenta só de vez em quando: depois de um aceno, fica minutos sem repetir
        self.greet_wait = self.greet_wait.saturating_sub(1);
        if near && !self.near && self.greet_wait == 0 && self.tower.is_empty() {
            self.greet = 20 + self.roll(16);
            self.greet_wait = 2400 + self.roll(3600);
        }
        self.near = near;
        if self.greet > 0 {
            self.greet -= 1;
            self.body.yaw = (-ax).atan2(az);
            self.body.pitch = (p[1] - avoid[1]).atan2(ax.hypot(az)) + if self.greet < 12 { (self.greet as f32 * 1.05).sin().max(0.0) * 0.45 } else { 0.0 };
            self.walk(w, bl, false, 0.8);
            self.anim.tick(&self.body, false);
            self.anim.cur.wave += ((self.greet > 8) as u8 as f32 - self.anim.cur.wave) * 0.4;
            return;
        }
        self.anim.cur.wave = 0.0;
        if let Some(v) = self.village.filter(|v| self.body.wet && p[0].floor() as i32 == v.x && p[2].floor() as i32 == v.z && p[1] < v.y as f32 + 0.5) {
            let rim = BlockPos::new(v.x + 1, v.y, v.z);
            self.goal = [v.x as f32 + 3.5, v.z as f32 + 0.5];
            let mut keys = [false; 256];
            keys[32] = true;
            if !free(w.get(rim)) { self.punch(w, rim); }
            else { self.body.yaw = (p[0] - self.goal[0]).atan2(self.goal[1] - p[2]); keys[87] = true; }
            self.step(w, bl, keys);
            self.anim.tick(&self.body, self.working);
            return;
        }
        // preso: quebra o que é da natureza ou sobe colocando blocos
        if self.escape > 0 {
            self.escape -= 1;
            self.unstick(w, bl);
            self.anim.tick(&self.body, self.working);
            return;
        }
        // larga a ajuda quando termina ou anoitece; com a casa pronta, procura onde ajudar
        if self.work.is_some() && (night || self.built >= self.size() && self.tower.is_empty()) {
            (self.work, self.built, self.rank) = (None, HOUSE, 0);
        }
        let busy = (avoid[0] - p[0]).hypot(avoid[2] - p[2]) < 4.0;   // jogador perto: para e cumprimenta
        if !self.resident && !night && !busy && self.work.is_none() && self.done() && self.timer % 100 == 50 {
            if let Some(j) = self.job(w, bl, taken) {
                self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                (self.work, self.built, self.rank) = (Some(j), 0, 1 + self.rng as usize % 3);
            }
        }
        // noite com casa pronta: entra pela porta e dorme; de manhã levanta
        if let Some(c) = self.site.filter(|_| night && !self.guard() && self.work.is_none() && self.done()) {
            self.goal = [c.x as f32 + 2.5, c.z as f32 + 2.5];
            if self.body.pose == 0 {
                let inside = dist(self.goal) < 0.7;
                self.walk(w, bl, !inside, 0.3);
                if inside && self.body.ground { self.body.set_pose(4) }
            } else {
                self.body.tick_move(w, bl, &[false; 256]);
            }
            self.anim.tick(&self.body, false);
            return;
        }
        if self.body.pose != 0 { self.body.set_pose(0) }
        if self.site.is_none() && self.timer % 100 == 1 {
            self.site = self.find_site(w, bl, taken);
            // o primeiro funda a vila: poço a leste da casa dele
            if self.village.is_none() { self.village = self.site.map(|c| BlockPos::new(c.x + 8, c.y, c.z + 2)) }
        }
        // folhas primeiro: uma a cada 3 ticks, parado onde cortou
        if let Some(&q) = self.crown.last() {
            (self.working, self.hand) = (true, AXE);
            let mut go = false;
            if !is_leaves(w.get(q)) || !self.punch(w, q) {
                // longe: chega perto; alto demais ou tampada: deixa
                self.goal = [q.x as f32 + 0.5, q.z as f32 + 0.5];
                go = is_leaves(w.get(q)) && dist(self.goal) > 1.5 && self.miss < 60;
                if go { self.miss += 1 } else { self.crown.pop(); self.miss = 0 }
            }
            self.walk(w, bl, go, 1.0);
            self.anim.tick(&self.body, self.working);
            return;
        }
        // fôlego entre uma árvore e outra: para e olha em volta
        if self.rest > 0 {
            self.rest -= 1;
            if self.rest % 20 == 10 && !self.near {
                self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                self.glance = [self.face[0] + (self.rng % 25) as f32 * 0.1 - 1.2, 0.0];
                (self.body.yaw, self.body.pitch) = (self.glance[0], self.glance[1]);
            }
            self.walk(w, bl, false, 0.8);
            self.anim.tick(&self.body, false);
            return;
        }
        let enough = self.enough(w);
        // torre sobrando (obra pronta ou sem material): desce antes de sair
        if !self.tower.is_empty() && (self.built >= self.size() || !enough) {
            self.dismantle(w, bl);
            self.anim.tick(&self.body, self.working);
            return;
        }
        // lenhador com a casa pronta continua cortando para estocar
        let lumber = !self.resident && self.trade() == 0 && self.age >= ADULT && self.done() && self.work.is_none() && !night && !busy && !self.near && self.count(is_log) < LOGS;
        let chop = lumber || !self.done() && !enough;
        let loot = self.loot().filter(|_| chop && self.tree.is_none());
        if let Some(i) = loot {
            self.goal = [i[0], i[2]];
            go = true;
            self.chase += 1;
            if self.chase > 200 { self.ignored.push((i[0].floor() as i32, i[2].floor() as i32)); self.chase = 0 }
        } else if chop {
            if self.tree.is_none() && self.timer % 20 == 2 { self.tree = self.find_tree(w, 20).or_else(|| if self.timer % 200 == 2 { self.find_tree(w, 40) } else { None });   /* busca larga (cara) só a cada 10 s */ (self.stuck, self.best, self.since) = (0, f32::MAX, self.timer) }
            if let Some(t) = self.tree {
                self.goal = [t.x as f32 + 0.5, t.z as f32 + 0.5];
                let d = dist(self.goal);
                if d > 2.0 {
                    go = true;
                    if d < self.best - 0.2 { (self.best, self.stuck) = (d, 0) } else { self.stuck += 1 }
                    if self.stuck > 100 || self.timer - self.since > 1200 { self.skip.push((t.x, t.z)); self.tree = None }   // não dá para chegar: tenta outra
                } else {
                    (self.working, self.hand) = (true, AXE);
                    self.body.yaw = (p[0] - self.goal[0]).atan2(self.goal[1] - p[2]);
                    // bate no tronco mais baixo até quebrar, olhando para ele
                    match (t.y..t.y + 12).map(|y| BlockPos::new(t.x, y, t.z)).find(|&q| is_log(w.get(q))) {
                        Some(q) if self.aim_break(w, q).is_none() => {
                            let c = [q.x as f32 + 0.5, q.y as f32 + 0.5, q.z as f32 + 0.5];
                            match self.sight(w, c, q) {
                                Some(h) if is_leaves(w.get(h.pos)) => { self.punch(w, h.pos); }
                                // chega mais perto; alto demais, larga essa árvore
                                _ => {
                                    self.miss += 1;
                                    go = d > 0.4;
                                    if self.miss > 60 { self.skip.push((t.x, t.z)); self.crown = crown(w, t); self.tree = None; self.miss = 0 }
                                }
                            }
                        }
                        Some(q) => {
                            (self.miss, go) = (0, false);
                            if let Some(a) = self.aim_break(w, q) { self.look_to(a) }
                            self.digging += 1;
                            if self.digging >= 24 {
                                let whole = self.cut(w, q);
                                self.digging = 0;
                                if whole { self.tree = None; self.rest = 30 + self.rng % 30 }
                                else if !(t.y..t.y + 12).any(|y| is_log(w.get(BlockPos::new(t.x, y, t.z)))) { self.crown = crown(w, t); self.tree = None; self.rest = 30 + self.rng % 30 }
                            }
                        }
                        None => self.tree = None,
                    }
                }
            }
        } else if let Some(c) = self.active().filter(|_| self.built < self.size()) {
            // limpa as folhas do terreno antes de levantar a casa
            if self.built == 0 {
                self.style();
                for x in -1..6 { for z in -1..6 { for y in 0..7 {
                    let q = BlockPos::new(c.x + x, c.y + y, c.z + z);
                    if is_leaves(w.get(q)) { self.crown.push(q) }
                } } }
                if !self.crown.is_empty() { self.anim.tick(&self.body, true); return }
            }
            self.build(w, bl, c, avoid);
            self.anim.tick(&self.body, self.working);
            return;
        }
        if let Some((q, id)) = self.ground_task(w).filter(|_| !self.resident && self.done() && self.work.is_none() && !night && !busy) {
            // o poço é cercado: para enxergar o fundo sobe na mureta, como um jogador
            let rim = id == WATER;
            self.goal = [q.x as f32 + if rim { 1.5 } else { 0.5 }, q.z as f32 + 0.5];
            let far = dist(self.goal) > if rim { 0.35 } else { 2.2 };
            // água entra num buraco: quebra o que estiver lá e depois coloca
            let fill = id == WATER && w.get(q) == AIR;
            let aim = if fill { self.aim_place(w, q) } else { self.aim_break(w, q) };
            if far || aim.is_none() { self.reaching += 1 } else if let Some(a) = aim {
                (self.working, self.hand) = (true, AXE);
                self.look_to(a);
                self.digging += 1;
                if self.digging >= 8 {
                    let up = BlockPos::new(q.x, q.y + 1, q.z);
                    if is_plant(w.get(up)) { w.set(up, AIR) }
                    w.set(q, if id == WATER && !fill { AIR } else { id });
                    (self.digging, self.reaching) = (0, 0);
                }
            }
            if self.reaching > 300 { self.skip.push((q.x, q.z)); self.reaching = 0 }
            self.crouch = rim;
            self.walk(w, bl, far, if rim { 0.2 } else { 1.5 });
            self.anim.tick(&self.body, self.working);
            return;
        }
        if self.done() && self.work.is_none() && !busy && !self.near {
            if self.patrol(w, bl) || !night && self.trade_task(w, bl) { return }
        }
        if self.done() && !(lumber && (self.tree.is_some() || loot.is_some())) || self.site.is_none() && enough {
            // tempo livre: passeia perto de casa
            if self.timer % (70 + self.trait_(6, 90)) == 0 {
                self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                let c = self.site.map_or([p[0], p[2]], |c| [c.x as f32 + 2.5, c.z as f32 - 3.0]);
                self.goal = [c[0] + (self.rng % 9) as f32 - 4.0, c[1] - (self.rng / 9 % 4) as f32];
            }
            go = dist(self.goal) > 0.8 && self.timer % (70 + self.trait_(6, 90)) < 30 + self.trait_(7, 40);
            // jogador por perto: fica parada olhando para ele
            let (ax, az) = (avoid[0] - p[0], avoid[2] - p[2]);
            if self.near {
                go = false;
                self.body.yaw = (-ax).atan2(az);
                self.body.pitch = (p[1] - avoid[1]).atan2(ax.hypot(az));
            } else if !go {
                // parado: olha em volta de tempos em tempos
                if self.timer % (25 + self.trait_(8, 60)) == 0 {
                    self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5;
                    self.glance = [self.face[0] + (self.rng % 25) as f32 * 0.1 - 1.2, (self.rng / 25 % 7) as f32 * 0.1 - 0.25];
                }
                if self.timer > 45 { (self.body.yaw, self.body.pitch) = (self.glance[0], self.glance[1]) }
            }
        }
        let reach = if loot.is_some() { 0.3 } else if chop { 1.9 } else { 0.8 };
        self.walk(w, bl, go, reach);
        self.anim.tick(&self.body, self.working);
    }
}
#[cfg(test)]
mod door_tests {
    use super::*;
    #[test] fn atravessa_e_fecha_a_porta() {
        let bl = rc_world::block::vanilla();
        let mut w = World::flat(3);
        for x in -8..=8 { for y in 4..7 { w.set(BlockPos::new(x, y, 3), PLANKS) } }
        let door = BlockPos::new(0, 4, 3);
        w.set(door, DOOR0 + 3); w.set(BlockPos::new(0, 5, 3), DOOR0 + 11);
        let mut p = Person::new([0.5, 4.0, 0.5], false, 5);
        p.goal = [0.5, 8.5];
        for _ in 0..300 { p.timer += 1; let go = (p.body.pos[2] - 8.5).abs() > 0.8; p.walk(&mut w, &bl, go, 0.8); }
        assert!(p.body.pos[2] > 6.0, "{:?}", p.body.pos);
        assert_eq!(w.get(door), DOOR0 + 3, "porta ficou aberta");
    }
}
#[cfg(test)]
mod site_tests {
    use super::*;
    #[test] fn nao_escolhe_nem_conserta_onde_ja_tem_construcao() {
        let bl = rc_world::block::vanilla();
        let mut w = World::flat(3);
        let c = BlockPos::new(0, 4, 0);
        assert!(flat(&w, &bl, c) && !occupied(&w, c));
        for (q, id) in plan(c) { w.set(q, id) }
        assert!(!flat(&w, &bl, c) && !occupied(&w, c), "a própria casa não é de outro");
        let mut w = World::flat(3);
        for x in 1..4 { for y in 4..6 { w.set(BlockPos::new(x, y, 2), COBBLE) } }
        assert!(!flat(&w, &bl, c) && occupied(&w, c));
    }
}
