use rc_world::{block::*, Hit, World};
use rc_core::BlockPos;
use std::f32::consts::PI;

/// Hotbar: 9 slots com ids de bloco. (Itens/quantidade: patch futuro.)
pub struct Hotbar { pub slots: [u16; 9], pub sel: usize, pub inv: crate::inv::Inventory }
impl Default for Hotbar { fn default() -> Self { let mut h = Self { slots: [0; 9], sel: 0, inv: Default::default() }; h.sync(); h } }
impl Hotbar {
    /// `slots` = ids visíveis (0 = vazio), espelho dos 9 primeiros slots do inventário (a fonte da verdade).
    pub fn sync(&mut self) { for i in 0..9 { let s = self.inv.s[i]; self.slots[i] = if s.is_empty() { 0 } else { s.id } } }
    pub fn counts(&self) -> [u8; 9] { std::array::from_fn(|i| self.inv.s[i].n) }
    pub fn select(&mut self, i: usize) { self.sel = i.min(8) }
    pub fn scroll(&mut self, d: i32) { self.sel = (self.sel as i32 - d.signum()).rem_euclid(9) as usize }
    pub fn held(&self) -> u16 { self.slots[self.sel] }
}

const EYE: f32 = 1.62;
/// Altura da superfície da água dentro do bloco (vanilla: 1 - 1/9).
pub const WATER_H: f32 = 8.0 / 9.0;
pub(crate) const REACH: f32 = 5.0;
const SENS: f32 = 0.0026179938;   // 0.15° em radianos
const STEP: f32 = 0.6;   // altura de degrau automático

/// Escalada em andamento: de `from` até `to` (pés), em `dur` ticks; `yaw` = de frente para a parede.
#[derive(Clone, Copy)]
pub struct Climb { pub from: [f32; 3], pub to: [f32; 3], pub t: u8, pub dur: u8, pub yaw: f32, /// pendurado, esperando o pulo
    pub hang: bool }
impl Climb { pub fn k(&self) -> f32 { self.t as f32 / self.dur as f32 } }
/// Altura máxima escalável, em blocos.
const CLIMB_MAX: f32 = 3.0;
/// Distância dos pés até as mãos quando pendurado.
const HANG: f32 = 1.9;

/// Jogador: posição dos pés, olhar (radianos), hotbar e progresso de quebra.
/// Movimento em TICKS de 50 ms como no vanilla 1.12.2: `vel` em blocos/tick; `prev`/`cam` servem à interpolação de câmera.
pub struct Player { /// altura de onde saiu o último pulo (None: não pode agarrar)
    jump_y: Option<f32>, /// só o jogador de verdade agarra bordas (NPCs usam a mesma física)
    pub grabs: bool, pub climb: Option<Climb>, pub vit: crate::survival::Vitals, pub wet: bool, /// nado de mergulho (correr dentro d’água): segue o olhar
    pub dive: bool, pub dropped: Option<(BlockPos, u16)>, pub area: Vec<(BlockPos, u16)>, pub bonus: Option<u16>, pub cane_extra: Option<(BlockPos, u8)>, pub placed: Option<(BlockPos, u16)>, pub placed_hoppers: Vec<BlockPos>, pub felled: Vec<(u32, BlockPos, u16)>, pub creative: bool, dig_cd: u8, pub dip: f32, pub sens: f32, pub fov_base: f32, pub pos: [f32; 3], pub prev: [f32; 3], pub cam: [f32; 3], pub yaw: f32, pub pitch: f32, pub hotbar: Hotbar, breaking: Option<(BlockPos, u32)>, progress: f32,
    pub vel: [f32; 3], pub ground: bool, pub flying: bool, pub sprint: bool, pub sneak: bool, /// montado: [rumo da montaria, corrida, fase]
    pub ride: [f32; 3], /// altura da caixa (1.8 em pé, 1.65 agachado)
    pub h: f32, /// emote: 0 nenhum, 1 sentado, 2 rastejando, 3 deitado, 4 dormindo
    pub pose: u8, jump_cd: u8, hcol: bool, fly_t: u8, spr_t: u8, jump_prev: bool, fwd_prev: bool, sneak_prev: bool, fovm: f32, fovm_prev: f32,
    /// agachar suave (0..1) no tick atual e no anterior; `alpha` = fração do tick para interpolar
    crouch: f32, crouch_prev: f32, alpha: f32,
    /// mouse ainda não aplicado (câmera suave) e o instante do último quadro; `dip_prev` = `dip` do tick anterior
    look_acc: [f32; 2], look_t: Option<std::time::Instant>, dip_prev: f32, /// impulso de entrada na água, repassado aos poucos a `dip`
    pub(crate) soak: f32 }
impl Default for Player { fn default() -> Self { Self { grabs: false, jump_y: None, climb: None, ride: [0.0; 3], vit: Default::default(), wet: false, dive: false, dropped: None, area: Vec::new(), bonus: None, cane_extra: None, placed: None, placed_hoppers: Vec::new(), felled: Vec::new(), creative: false, dig_cd: 0, dip: 0.0, sens: 1.0, fov_base: 70.0, pos: [0.5, 4.0, 0.5], prev: [0.5, 4.0, 0.5], cam: [0.5, 4.0, 0.5], yaw: 0.0, pitch: 0.0, hotbar: Hotbar::default(), breaking: None, progress: 0.0, vel: [0.0; 3], ground: false, flying: false, sprint: false, sneak: false, h: 1.8, pose: 0, jump_cd: 0, hcol: false, fly_t: 0, spr_t: 0, jump_prev: false, fwd_prev: false, sneak_prev: false, fovm: 1.0, fovm_prev: 1.0, crouch: 0.0, crouch_prev: 0.0, alpha: 1.0, look_acc: [0.0; 2], look_t: None, dip_prev: 0.0, soak: 0.0 } } }

impl Player {
    pub fn look(&mut self, dx: f32, dy: f32) {
        // vanilla 1.12.2, sensibilidade 100%: 0.15° por pixel, pitch travado em ±90°
        self.yaw += dx * SENS * self.sens;
        self.pitch = (self.pitch + dy * SENS * self.sens).clamp(-PI / 2.0, PI / 2.0);
    }
    /// Direção do olhar, convenção Minecraft (yaw 0 = +Z).
    pub fn dir(&self) -> [f32; 3] {
        let (sy, cy, sp, cp) = (self.yaw.sin(), self.yaw.cos(), self.pitch.sin(), self.pitch.cos());
        [-sy * cp, -sp, cy * cp]
    }
    pub fn target(&self, w: &World) -> Option<Hit> {
        w.raycast([self.pos[0], self.pos[1] + self.eye_h(), self.pos[2]], self.dir(), REACH)
    }
    /// 1 tick de "botão esquerdo". Tempo de quebra = dureza*30 ticks (mão nua). Retorna true se quebrou.
    pub fn tick_break(&mut self, w: &mut World, blocks: &Blocks, attack: bool) -> bool {
        let Some(mut h) = self.target(w).filter(|_| attack) else { self.breaking = None; self.dig_cd = 0; return false };
        if w.get(h.pos) == rc_world::block::WHEAT_TOP { h.pos.y -= 1 }   // trigo alto: colhe pela base
        if self.creative {   // quebra na hora (inclusive rocha-mãe), sem drop; segurando, um a cada 6 ticks
            if self.dig_cd > 0 { self.dig_cd -= 1; return false }
            self.dig_cd = 5; let id = w.get(h.pos); w.set(h.pos, AIR);
            crate::machine::piston_broken(w, h.pos, id);
            unsupported(w, h.pos);
            self.hammer(w, h.pos, h.prev, id);
            return true
        }
        let hard = blocks.get(w.get(h.pos)).hardness;
        if hard < 0.0 { return false }
        // como no vanilla: sem a ferramenta que o bloco exige, demora 100 ticks por dureza (em vez de 30)
        let fits = rc_world::block::can_harvest(self.hotbar.held(), w.get(h.pos));
        let base = hard * if fits { 30.0 } else { 100.0 };
        let n = match self.breaking { Some((p, n)) if p == h.pos => n + 1, _ => 1 };
        // como no vanilla: 5x mais lento com a cabeça na água e 5x fora do chão
        let slow = if Self::submerged(w, [self.pos[0], self.pos[1] + self.eye_h(), self.pos[2]]) { 5.0 } else { 1.0 } * if self.wet && !self.ground { 5.0 } else { 1.0 };
        let base = base / (1.0 + 0.15 * self.vit.perk[1] as f32);
        if n >= ((base * slow / mine_speed(self.hotbar.held(), w.get(h.pos))).round() as u32).max(1) {
            let id = w.get(h.pos);
            // capim: só semente de trigo ou de beterraba, sorteada pela posição
            use rc_world::block::{crop_drop, is_crop, is_ripe, CARROT, POTATO, SEEDS};
            let seed = [SEEDS[0], SEEDS[3], CARROT, POTATO][(h.pos.x.wrapping_mul(73) ^ h.pos.z.wrapping_mul(31) ^ h.pos.y).rem_euclid(4) as usize];
            // 1 em 12 folhas solta uma muda de carvalho
            let sapling = (rc_world::block::is_leaves(id) && (h.pos.x.wrapping_mul(31) ^ h.pos.z.wrapping_mul(17) ^ h.pos.y.wrapping_mul(7)).rem_euclid(12) == 0).then_some(rc_world::block::SAPLING0);
            self.dropped = crate::inv::drop_of(id).or(sapling).map(|d| (h.pos, if id == rc_world::block::TALL_GRASS { seed } else if is_crop(id) { crop_drop(id) } else { d }));
            if !fits { self.dropped = None }
            // cenoura e batata maduras rendem uma extra
            self.bonus = self.dropped.map(|d| d.1).filter(|&i| is_ripe(id) && (i == CARROT || i == POTATO || ((h.pos.x * 7 + h.pos.z * 13 + n as i32).rem_euclid(3) as u8) < self.vit.perk[4]));
            let wet = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, 0, 1), (0, 0, -1)].iter().any(|&(x, y, z)| w.get(BlockPos { x: h.pos.x + x, y: h.pos.y + y, z: h.pos.z + z }) == rc_world::block::WATER);
            if wet && matches!(id, rc_world::block::DIRT | rc_world::block::SAND) { self.dropped = Some((h.pos, rc_world::block::CLAY_BALL)) }
            self.felled.extend(crate::fell::fell(w, h.pos));
            self.cane_extra = Some((h.pos, crate::machine::canes_above(w, h.pos)));
            w.set(h.pos, AIR); self.breaking = None;
            if crate::machine::piston_broken(w, h.pos, id) { self.dropped = Some((h.pos, rc_world::block::PISTON)) }
            unsupported(w, h.pos);
            let broken = self.hammer(w, h.pos, h.prev, id);
            if hard > 0.0 {   // espada gasta o dobro; o martelo gasta por bloco
                let cost = if rc_world::block::is_sword(self.hotbar.held()) { 2 } else { 1 + broken.len() as u16 };
                self.wear_held(cost);
            }
            self.area = broken;
            true }
        else { self.breaking = Some((h.pos, n)); self.progress = n as f32 / (base * slow / mine_speed(self.hotbar.held(), w.get(h.pos))).round().max(1.0); false }
    }
    /// Vizinhos que o martelo leva junto com `c` (3x3 na face mirada; `id` = bloco central). Vazio sem martelo.
    pub fn hammer_area(&self, w: &World, c: BlockPos, prev: BlockPos, id: u16) -> Vec<BlockPos> {
        use rc_world::block::{COBBLE, STONE};
        if !rc_world::block::is_hammer(self.hotbar.held()) || !matches!(id, STONE | COBBLE) { return Vec::new() }
        let mut out = Vec::new();
        for a in -1..=1 { for b in -1..=1 {
            // o plano é o perpendicular à face atingida: chão/teto, parede em X ou parede em Z
            let (x, y, z) = if prev.y != c.y { (a, 0, b) } else if prev.x != c.x { (0, b, a) } else { (a, b, 0) };
            let q = BlockPos { x: c.x + x, y: c.y + y, z: c.z + z };
            if q != c && matches!(w.get(q), STONE | COBBLE) { out.push(q) }
        } }
        out
    }
    /// Com o martelo, quebra o 3x3 junto. Devolve os drops.
    fn hammer(&self, w: &mut World, c: BlockPos, prev: BlockPos, id: u16) -> Vec<(BlockPos, u16)> {
        let mut drops = Vec::new();
        for q in self.hammer_area(w, c, prev, id) {
            let got = w.get(q);
            w.set(q, AIR);
            unsupported(w, q);
            if let Some(d) = crate::inv::drop_of(got).filter(|_| rc_world::block::can_harvest(self.hotbar.held(), got)) { drops.push((q, d)) }
        }
        drops
    }
    /// Bloco sendo quebrado e o progresso 0..1.
    pub fn crack(&self) -> Option<(BlockPos, f32)> { self.breaking.map(|b| (b.0, self.progress.min(0.99))) }
    /// Ticks já gastos quebrando o bloco mirado (diagnóstico F3).
    pub fn dig(&self) -> Option<u32> { self.breaking.map(|b| b.1) }
    /// Botão direito: coloca o bloco da mão na face atingida (não dentro do próprio corpo).
    pub fn place(&mut self, w: &mut World) -> bool {
        let (Some(h), id) = (self.target(w), self.hotbar.held()) else { return false };
        // mirando na grama alta, o bloco entra no lugar dela; planta só assenta em grama ou terra
        let c = if w.get(h.pos) == TALL_GRASS { h.pos } else { h.prev };
        if id == rc_world::block::CANE {
            if !crate::machine::cane_fits(w, c) { return false }
        } else if is_plant(id) && !rc_world::block::is_soil(w.get(BlockPos { y: c.y - 1, ..c })) { return false }
        if rc_world::block::is_hoe(id) {   // ara grama ou terra com o espaço de cima livre
            let up = BlockPos { y: h.pos.y + 1, ..h.pos };
            if !matches!(w.get(h.pos), GRASS | DIRT) || !(w.get(up) == AIR || w.get(up) == TALL_GRASS) { return false }
            w.set(up, AIR);
            w.set(h.pos, rc_world::block::FARMLAND);
            self.wear_held(1);
            return true;
        }
        if let Some(crop) = rc_world::block::crop_of(id) {
            if w.get(c) != AIR || !rc_world::block::is_soil(w.get(BlockPos { y: c.y - 1, ..c })) { return false }
            w.set(c, crop);
            if !self.creative { self.hotbar.inv.take_one(self.hotbar.sel); self.hotbar.sync(); }
            return true;
        }
        if id == AIR || is_item(id) { return false }
        if id == rc_world::block::CHEST && crate::chest::blocked(w, c) { return false }   // sem baú triplo
        let n = [h.prev.x - h.pos.x, h.prev.y - h.pos.y, h.prev.z - h.pos.z];
        let (mut c, mut id) = (c, id);
        if is_slab(id) {
            // laje sobre a metade igual completa o bloco
            let same = |t: u16| is_slab(t) && full_of(t) == full_of(id);
            let t = w.get(h.pos);
            if same(t) && n[1] == if (t - SLAB0) % 2 == 0 { 1 } else { -1 } { (c, id) = (h.pos, full_of(id)) }
            else if same(w.get(c)) { id = full_of(id) }
            else { id = id - (id - SLAB0) % 2 + (n[1] < 0 || (n[1] == 0 && h.fy > 0.5)) as u16 }
        } else if is_stair(id) {
            let (x, z) = (-self.yaw.sin(), self.yaw.cos());
            let facing = if x.abs() > z.abs() { if x > 0.0 { 0 } else { 1 } } else if z > 0.0 { 2 } else { 3 };
            id = id - (id - STAIR0) % 8 + facing + 4 * (n[1] < 0 || (n[1] == 0 && h.fy > 0.5)) as u16;
        } else if rc_world::block::is_furniture(id) {
            use rc_world::block::{is_door, CHAIR0, SOFA0, TABLE, TRAP0, AIR};
            let (x, z) = (-self.yaw.sin(), self.yaw.cos());
            let facing = if x.abs() > z.abs() { if x > 0.0 { 0 } else { 1 } } else if z > 0.0 { 2 } else { 3 };
            if id == TRAP0 {   // dobradiça na parede clicada (ou no lado oposto ao jogador); metade como a laje
                let side = match (n[0], n[2]) { (-1, _) => 0, (1, _) => 1, (_, -1) => 2, (_, 1) => 3, _ => facing };
                id += side + 8 * (n[1] < 0 || (n[1] == 0 && h.fy > 0.5)) as u16;
            } else if is_door(id) {   // ocupa duas células; fecha do lado de quem coloca
                if w.get(BlockPos { y: c.y + 1, ..c }) != AIR { return false }
                id += facing ^ 1;
            } else if id == CHAIR0 || id == SOFA0 { id += facing } else { debug_assert_eq!(id, TABLE) }
        } else if rc_world::block::is_hopper(id) {   // o bico aponta para o bloco clicado
            let k = rc_world::block::HOPPER_DIRS.iter().position(|d| *d == [-n[0], 0, -n[2]] && n[1] == 0).unwrap_or(0);
            id = rc_world::block::HOPPER0 + k as u16;
        } else if rc_world::block::is_piston(id) {   // a face olha para o jogador
            let f = self.dir();
            let a = (0..3).max_by(|&a, &b| f[a].abs().total_cmp(&f[b].abs())).unwrap_or(1);
            let mut d = [0; 3]; d[a] = if f[a] > 0.0 { -1 } else { 1 };
            id = rc_world::block::PISTON0 + rc_world::block::DIRS.iter().position(|x| *x == d).unwrap_or(1) as u16;
        } else if id == rc_world::block::BENCH0 || id == rc_world::block::LINE_X {   // banco: encosto do lado de lá; faixa: no sentido do olhar
            let (x, z) = (-self.yaw.sin(), self.yaw.cos());
            if id == rc_world::block::LINE_X { if x.abs() <= z.abs() { id = rc_world::block::LINE_Z } }
            else { id += if x.abs() > z.abs() { if x > 0.0 { 0 } else { 1 } } else if z > 0.0 { 2 } else { 3 } }
        } else if [rc_world::block::FRIDGE0, rc_world::block::SHELF0, rc_world::block::TV0, rc_world::block::DRESSER0, rc_world::block::PAINTING0, rc_world::block::STOVE0, rc_world::block::SINK0, rc_world::block::PC0, rc_world::block::FIREPLACE0, rc_world::block::TOILET0, rc_world::block::BATH0, rc_world::block::CLOCK0, rc_world::block::WARDROBE0].contains(&id) {   // frente para quem colocou
            let (x, z) = (-self.yaw.sin(), self.yaw.cos());
            id += if x.abs() > z.abs() { if x > 0.0 { 0 } else { 1 } } else if z > 0.0 { 2 } else { 3 };
        } else if is_log(id) { id = log_on_axis(id, if n[0] != 0 { 0 } else if n[2] != 0 { 2 } else { 1 }) }
        else if is_torch(id) {
            id = if n[1] > 0 { TORCH } else if let Some(t) = WALL_TORCHES.iter().find(|t| t.1 == n) { t.0 } else { return false };
            let base = w.get(h.pos);
            if w.get(c) != AIR || is_plant(base) || is_torch(base) || is_shaped(base) { return false }
        }
        let there = w.get(c);
        if !(there == AIR || there == rc_world::block::WATER && !is_torch(id) && !is_plant(id) || is_plant(there) || is_slab(there) && full_of(id) == id) { return false }
        let (bx, count) = w.boxes_at(c, id);
        let (p, half) = (self.pos, [0.3, self.h, 0.3]);
        let lo = [p[0] - 0.3, p[1], p[2] - 0.3];
        let hi = [p[0] + half[0], p[1] + half[1], p[2] + half[2]];
        let cell = [c.x as f32, c.y as f32, c.z as f32];
        if !is_torch(id) && !is_plant(id) && bx[..count].iter().any(|b| (0..3).all(|a| hi[a] > cell[a] + b[a] + 1e-4 && lo[a] < cell[a] + b[a + 3] - 1e-4)) { return false }
        if rc_world::block::is_door(id) {
            let top = BlockPos { y: c.y + 1, ..c };
            let y = cell[1] + 1.0;
            if bx[..count].iter().any(|b| (0..3).all(|a| { let o = if a == 1 { y } else { cell[a] }; hi[a] > o + b[a] + 1e-4 && lo[a] < o + b[a + 3] - 1e-4 })) { return false }
            w.set(top, id + 8);
        }
        if rc_world::block::is_hopper(id) { self.placed_hoppers.push(c) }
        w.set(c, id); if self.creative { crate::build::stamp(w, c, id, self.yaw) } self.placed = Some((c, id)); if !self.creative { self.hotbar.inv.take_one(self.hotbar.sel); self.hotbar.sync() } true
    }
}

impl Player {
    /// Olho da câmera (posição interpolada entre ticks).
    pub fn eye(&self) -> [f32; 3] { [self.cam[0], self.cam[1] + self.eye_h(), self.cam[2]] }
    /// Altura do olho: 1.62, agachado 1.54 (troca instantânea no 1.12.2).
    pub fn eye_h(&self) -> f32 { self.base_eye() - (self.dip_prev + (self.dip - self.dip_prev) * self.alpha) }
    /// Guarda o movimento do mouse; `smooth_look` aplica aos poucos.
    pub fn queue_look(&mut self, dx: f32, dy: f32) { self.look_acc[0] += dx; self.look_acc[1] += dy }
    /// Chamado a cada quadro: aplica o mouse com atraso curto (~35 ms), igual em qualquer FPS.
    pub fn smooth_look(&mut self) {
        const SUAVE: f32 = 0.035; // aumente para câmera mais "cinema"
        let now = std::time::Instant::now();
        let dt = self.look_t.replace(now).map_or(SUAVE, |t| now.duration_since(t).as_secs_f32());
        let k = 1.0 - (-dt / SUAVE).exp();
        let [x, y] = self.look_acc.map(|v| v * k);
        self.look_acc[0] -= x; self.look_acc[1] -= y;
        if x != 0.0 || y != 0.0 { self.look(x, y) }
    }
    fn base_eye(&self) -> f32 { match self.pose { 1 | 5 | 6 => 1.0, 2 => 0.45, 3 | 4 => 0.35, _ => EYE - 0.08 * self.crouch_k() } }
    /// Quanto está agachado (0 em pé, 1 agachado), interpolado entre ticks.
    pub fn crouch_k(&self) -> f32 { self.crouch_prev + (self.crouch - self.crouch_prev) * self.alpha }
    /// Corpo sem física (jogador remoto, convidado): agacha com a mesma transição do local. 1 vez por tick.
    pub fn set_sneak(&mut self, sneak: bool) {
        (self.sneak, self.h) = (sneak, if sneak { 1.65 } else { 1.8 });
        let t = sneak as i32 as f32;
        self.crouch_prev = self.crouch;
        self.crouch += (t - self.crouch) * 0.45;
        if (t - self.crouch).abs() < 0.02 { self.crouch = t }
    }
    /// Muda o emote; a diferença de altura do olho vira `dip`, que some aos poucos (câmera desliza).
    /// Sentado na montaria: sem a transição suave do olho (a cada tick ela faria a câmera tremer na água).
    pub(crate) fn seated(&mut self, pose: u8) { (self.pose, self.dip, self.dip_prev) = (pose, 0.0, 0.0) }
    pub fn set_pose(&mut self, pose: u8) {
        let old = self.eye_h();
        self.pose = pose; self.dip = 0.0; self.dip_prev = 0.0;
        self.dip = self.base_eye() - old; self.dip_prev = self.dip;
    }
    /// FOV vertical em graus: 70 × modificador suavizado (correr 1.15, voar 1.1), interpolado entre ticks.
    pub fn fov(&self, alpha: f32) -> f32 { self.fov_base * (self.fovm_prev + (self.fovm - self.fovm_prev) * alpha) }
    /// `alpha` 0..1 = fração do tick atual já decorrida: câmera suave a qualquer FPS.
    pub fn set_cam(&mut self, alpha: f32) { self.alpha = alpha; self.cam = std::array::from_fn(|i| self.prev[i] + (self.pos[i] - self.prev[i]) * alpha) }
    /// Caixa 0.6×1.8×0.6 (pés em `pos`): limites (mín, máx) do que ela intersecta (blocos opacos, lajes e escadas).
    fn touching(w: &World, bl: &Blocks, p: [f32; 3], h: f32) -> Option<([f32; 3], [f32; 3])> {
        let (lo, hi) = (std::array::from_fn::<f32, 3, _>(|a| p[a] + Self::LO[a]), [p[0] + 0.3, p[1] + h, p[2] + 0.3]);
        let r = |a: usize| (lo[a].floor() as i32)..=((hi[a] - 1e-4).floor() as i32);
        let mut out: Option<([f32; 3], [f32; 3])> = None;
        for x in r(0) { for y in r(1) { for z in r(2) {
            let id = w.get(BlockPos::new(x, y, z));
            if !is_shaped(id) && !bl.get(id).opaque { continue }
            let (bx, n) = w.boxes_at(BlockPos::new(x, y, z), id);
            for b in &bx[..n] {
                let c = [x as f32, y as f32, z as f32];
                let (b0, b1): ([f32; 3], [f32; 3]) = (std::array::from_fn(|a| c[a] + b[a]), std::array::from_fn(|a| c[a] + b[a + 3]));
                if !(0..3).all(|a| hi[a] - 1e-4 >= b0[a] && lo[a] < b1[a]) { continue }
                let o = out.get_or_insert((b0, b1));
                for a in 0..3 { o.0[a] = o.0[a].min(b0[a]); o.1[a] = o.1[a].max(b1[a]) }
            }
        } } }
        out
    }
    /// Cabe aqui uma caixa de altura `h`?
    pub fn fits(&self, w: &World, bl: &Blocks, h: f32) -> bool { !Self::solid(w, bl, self.pos, h) }
    fn solid(w: &World, bl: &Blocks, p: [f32; 3], h: f32) -> bool { Self::touching(w, bl, p, h).is_some() }
    const LO: [f32; 3] = [-0.3, 0.0, -0.3];
    /// Move o corpo no eixo `a` por `s`, parando na face do bloco (passos de 0.25 p/ não atravessar). true = bateu.
    fn mv(&mut self, w: &World, bl: &Blocks, a: usize, s: f32) -> bool {
        if s == 0.0 { return false }
        let hi = if a == 1 { self.h } else { 0.3 };
        let n = (s.abs() / 0.25).ceil() as i32; let st = s / n as f32;
        for _ in 0..n {
            let mut q = self.pos; q[a] += st;
            let Some((b0, b1)) = Self::touching(w, bl, q, self.h) else { self.pos = q; continue };
            self.pos[a] = if st > 0.0 { b0[a] - hi - 1e-3 } else { b1[a] - Self::LO[a] + 1e-3 };
            return true;
        }
        false
    }
    /// No ar, depois de pular de `y0`: agarra a borda à frente (parede de 2 ou 3 blocos) e fica pendurado.
    fn try_grab(&mut self, w: &World, bl: &Blocks, y0: f32) {
        let (x, z) = (-self.yaw.sin(), self.yaw.cos());
        let (a, sg) = if x.abs() > z.abs() { (0, x.signum()) } else { (2, z.signum()) };
        let p = self.pos;
        for reach in [0.45, 0.75] {
            let cell = (p[a] + sg * reach).floor();
            if cell == p[a].floor() { continue }
            let mut to = p;
            to[a] = if sg > 0.0 { cell + 0.31 } else { cell + 0.69 };
            // topos possíveis são múltiplos de meio bloco (cubo ou laje)
            for i in 0..=5 {
                let y = ((p[1] * 2.0).floor() + i as f32) * 0.5;
                if y - y0 < 1.9 || y - y0 > CLIMB_MAX + 0.01 || y - p[1] > HANG + 0.25 { continue }
                to[1] = y + 1e-3;
                if Self::solid(w, bl, to, 1.8) || !Self::solid(w, bl, [to[0], y - 0.05, to[2]], 0.04) { continue }
                let mut from = p;
                (from[a], from[1]) = (to[a] - sg * 0.62, y - HANG);
                // corpo pendurado e subida até a borda têm que estar livres
                if (0..=4).any(|j| Self::solid(w, bl, [from[0], from[1] + HANG * j as f32 / 4.0, from[2]], 1.8)) { continue }
                let yaw = if a == 0 { -sg * PI / 2.0 } else if sg > 0.0 { 0.0 } else { PI };
                let dur = 24;
                self.climb = Some(Climb { from, to, t: (dur as f32 * 0.15) as u8, dur, yaw, hang: true });
                (self.prev, self.pos, self.vel, self.sprint, self.sneak, self.h) = (p, from, [0.0; 3], false, false, 1.8);
                self.vit.fall = 0.0; self.jump_y = None;
                return;
            }
        }
    }
    /// 1 tick da escalada: agarra (0..0.2), puxa o corpo (0.2..0.75), passa para cima (0.65..1).
    fn tick_climb(&mut self, w: &World, bl: &Blocks, mut c: Climb, k: &[bool; 256]) {
        let (jump, drop) = (k[32] && !self.jump_prev, k[16] || k[83]);
        self.jump_prev = k[32];
        (self.prev, self.vel, self.ground, self.wet, self.vit.fall) = (self.pos, [0.0; 3], false, false, 0.0);
        (self.crouch_prev, self.crouch, self.dip_prev, self.dip) = (0.0, 0.0, 0.0, 0.0);
        (self.fovm_prev, self.fovm) = (self.fovm, self.fovm + (1.0 - self.fovm) * 0.5);   // sem isto o FOV da corrida oscila a cada quadro
        // apoio quebrado ou tampado no meio do caminho: solta e cai
        if Self::solid(w, bl, c.to, 1.8) || !Self::solid(w, bl, [c.to[0], c.to[1] - 0.05, c.to[2]], 0.04) { self.climb = None; return }
        if c.hang {   // Shift ou S solta; um novo toque no pulo sobe
            if drop { self.climb = None; return }
            c.hang = !jump;
            // A/D: anda de lado, enquanto houver borda para as mãos e espaço para o corpo
            let side = (k[68] as i32 - k[65] as i32) as f32 * 0.06;
            if c.hang && side != 0.0 {
                let d = [-c.yaw.cos() * side, 0.0, -c.yaw.sin() * side];
                let (from, to): ([f32; 3], [f32; 3]) = (std::array::from_fn(|i| c.from[i] + d[i]), std::array::from_fn(|i| c.to[i] + d[i]));
                if !Self::solid(w, bl, from, 1.8) && !Self::solid(w, bl, to, 1.8) && Self::solid(w, bl, [to[0], to[1] - 0.05, to[2]], 0.04) {
                    (c.from, c.to, self.pos) = (from, to, from);
                }
            }
            self.climb = Some(c); return
        }
        c.t += 1;
        let ease = |a: f32, b: f32| { let t = ((c.k() - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
        let (up, fw) = (ease(0.15, 0.7), ease(0.7, 1.0));
        self.pos = std::array::from_fn(|i| c.from[i] + (c.to[i] - c.from[i]) * if i == 1 { up } else { fw });
        if c.t >= c.dur {
            (self.climb, self.ground, self.jump_cd) = (None, true, 10);
            // W segurado num muro de 1 bloco de espessura: passa direto para o outro lado
            let (x, z) = (-c.yaw.sin(), c.yaw.cos());
            let beyond = |dy: f32| [c.to[0] + x, c.to[1] + dy, c.to[2] + z];
            if k[87] && !Self::solid(w, bl, beyond(0.0), 1.8) && !Self::solid(w, bl, beyond(-0.6), 0.5) {
                (self.vel, self.ground) = ([x * 0.3, 0.2, z * 0.3], false);
            }
        } else { self.climb = Some(c) }
    }
    /// 1 tick de física (20/s), mesmas constantes do vanilla 1.12.2: gravidade 0.08 e arrasto 0.98, pulo 0.42 (1.25 bloco),
    /// atrito 0.6·0.91 no chão e 0.91 no ar, aceleração 0.1 (corre ×1.3; ar 0.02/0.026), degrau 0.6, pulo a cada 10 ticks segurando.
    /// Teclas: WASD, Espaço pula/sobe (2 toques = voar), Shift agacha/desce (borda protegida), Ctrl ou 2×W corre.
    pub fn tick_move(&mut self, w: &World, bl: &Blocks, k: &[bool; 256]) {
        if let Some(c) = self.climb { return self.tick_climb(w, bl, c, k) }
        self.prev = self.pos;
        let g = |c: usize| k[c] as i32 as f32;
        self.dip_prev = self.dip;
        // na água a câmera afunda e volta devagar, como se a água segurasse a queda
        let keep = if self.wet { 0.82 } else { 0.6 };
        self.dip = if self.dip.abs() < 0.01 { 0.0 } else { self.dip * keep } + self.soak * 0.5;
        self.soak = if self.soak < 0.02 { 0.0 } else { self.soak * 0.5 };
        self.spr_t = self.spr_t.saturating_sub(1); self.fly_t = self.fly_t.saturating_sub(1);
        let mut jump = g(32) > 0.0;
        if jump && !self.jump_prev && self.creative { if self.fly_t == 0 { self.fly_t = 7 } else { self.flying = !self.flying; self.fly_t = 0 } }
        self.jump_prev = jump;
        if self.ground && self.flying { self.flying = false }
        // entrada: agachar ×0.3; corrida como EntityPlayerSP (frente ≥ 0.8; 2×W no chão; para ao bater ou soltar a frente)
        self.sneak = g(16) > 0.0;
        let t = if self.sneak && self.pose == 0 { 1.0 } else { 0.0 };
        self.crouch_prev = self.crouch;
        self.crouch += (t - self.crouch) * 0.45;
        if (t - self.crouch).abs() < 0.02 { self.crouch = t }
        let (mut fw, mut st) = (g(87) - g(83), g(68) - g(65));
        if self.sneak { fw *= 0.3; st *= 0.3 }
        // emote: pular, agachar, voar ou cair na água levanta (andar também, menos rastejando); sem espaço, segue rastejando
        if self.pose != 0 && (jump || self.sneak || self.flying || self.in_water(w) || (self.pose != 2 && (fw != 0.0 || st != 0.0))) {
            let up = if Self::solid(w, bl, self.pos, 1.8) { 2 } else { 0 };
            if up != self.pose { self.set_pose(up) }
            jump = false;
        }
        if self.pose != 0 { self.sneak = false; self.sprint = false; let k = if self.pose == 2 { 0.3 } else { 0.0 }; (fw, st) = ((g(87) - g(83)) * k, (g(68) - g(65)) * k) }
        let (ok, ctrl) = (fw >= 0.8, g(17) > 0.0);
        if self.ground && !self.sneak_prev && !self.fwd_prev && ok && !self.sprint { if self.spr_t == 0 && !ctrl { self.spr_t = 7 } else { self.sprint = true } }
        if !self.sprint && ok && ctrl { self.sprint = true }
        if self.sprint && (!ok || self.hcol) { self.sprint = false }
        (self.fwd_prev, self.sneak_prev) = (ok, self.sneak);
        let want = match self.pose { 1 | 5 | 6 => 1.2, 2..=4 => 0.6, _ if self.sneak => 1.65, _ => 1.8 };
        if want != self.h && !Self::solid(w, bl, self.pos, want) { self.h = want }
        let wet = !self.flying && self.in_water(w);
        self.wet = wet;
        // mergulho: começa correndo com a cabeça na água; acaba ao parar de correr ou sair da água
        self.dive = wet && self.sprint && (self.dive || Self::submerged(w, [self.pos[0], self.pos[1] + self.eye_h(), self.pos[2]]));
        let (sy, cy) = (self.yaw.sin(), self.yaw.cos());
        if self.flying { self.vel[1] += (g(32) - g(16)) * 0.15 }
        for v in &mut self.vel { if v.abs() < 0.003 { *v = 0.0 } }
        self.jump_cd = self.jump_cd.saturating_sub(1);
        if !jump { self.jump_cd = 0 }
        else if wet { self.vel[1] += 0.04 }
        else if !self.flying && self.ground && self.jump_cd == 0 {
            self.vel[1] = 0.42; self.jump_cd = 10; self.jump_y = Some(self.pos[1]);
            if self.sprint { self.vel[0] -= sy * 0.2; self.vel[2] += cy * 0.2 }
        }
        // aceleração relativa ao olhar (entrada ×0.98, normalizada se > 1)
        let (fw, st) = (fw * 0.98, st * 0.98);
        let f4 = if self.ground { 0.546 } else { 0.91 };
        let fr = if self.dive { 0.032 } else if wet { 0.02 } else if self.ground { 0.1 * if self.sprint { 1.3 } else { 1.0 } } else if self.flying { 0.05 * if self.sprint { 2.0 } else { 1.0 } } else if self.sprint { 0.026 } else { 0.02 };
        let l = (fw * fw + st * st).sqrt();
        if l >= 0.01 { let k = fr / l.max(1.0); self.vel[0] += (-sy * fw - cy * st) * k; self.vel[2] += (cy * fw - sy * st) * k }
        // colisão: y, depois x e z; se bateu de lado no chão (ou caindo) tenta subir degrau de 0.6
        let (mut d, was) = (self.vel, self.ground);
        if self.sneak && was {   // Entity.move do vanilla: agachado no chão não anda para onde a caixa 0.6 abaixo ficaria sem apoio
            let sup = |s: &Self, x: f32, z: f32| Self::solid(w, bl, [s.pos[0] + x, s.pos[1] - STEP, s.pos[2] + z], s.h);
            let dec = |v: &mut f32| if v.abs() < 0.05 { *v = 0.0 } else if *v > 0.0 { *v -= 0.05 } else { *v += 0.05 };
            while d[0] != 0.0 && !sup(self, d[0], 0.0) { dec(&mut d[0]) }
            while d[2] != 0.0 && !sup(self, 0.0, d[2]) { dec(&mut d[2]) }
            while d[0] != 0.0 && d[2] != 0.0 && !sup(self, d[0], d[2]) { dec(&mut d[0]); dec(&mut d[2]) }
        }
        let (vy, start) = (d[1], self.pos);
        let by = self.mv(w, bl, 1, d[1]);
        let (bx, bz) = (self.mv(w, bl, 0, d[0]), self.mv(w, bl, 2, d[2]));
        let (mut hit, mut gr) = ([bx, by, bz], by && vy < 0.0);
        if (bx || bz) && (was || gr) {
            let (plain, h2) = (self.pos, |p: [f32; 3]| (p[0] - start[0]).powi(2) + (p[2] - start[2]).powi(2));
            self.pos = start;
            self.mv(w, bl, 1, STEP);
            let (sx, sz) = (self.mv(w, bl, 0, d[0]), self.mv(w, bl, 2, d[2]));
            let down = self.mv(w, bl, 1, -STEP);
            if h2(self.pos) > h2(plain) {
                hit = [sx, false, sz]; gr = down || gr;
                self.dip += (self.pos[1] - plain[1]).max(0.0);   // degrau: o olho sobe deslizando
            } else { self.pos = plain }
        }
        self.ground = gr; self.hcol = hit[0] || hit[2];
        for a in 0..3 { if hit[a] { self.vel[a] = 0.0 } }
        if wet {   // vanilla 1.12.2 (travel na água): arrasto 0.8 nos 3 eixos, afunda 0.02/tick, sem atrito de chão
            for v in &mut self.vel { *v *= 0.8 }
            if self.dive {
                // sem afundar: a velocidade vertical persegue a direção do olhar
                let look = -self.pitch.sin();
                self.vel[1] += (look * 0.22 - self.vel[1]) * 0.18;
            } else { self.vel[1] -= 0.02; }
            let out = [self.pos[0] + self.vel[0], self.pos[1] + self.vel[1] + 0.6, self.pos[2] + self.vel[2]];
            if self.hcol && !Self::solid(w, bl, out, self.h) && !self.in_water_at(w, out) { self.vel[1] = 0.3 }   // sobe na margem
        } else {
            if self.flying { self.vel[1] *= 0.6 } else { self.vel[1] = (self.vel[1] - 0.08) * 0.98 }
            self.vel[0] *= f4; self.vel[2] *= f4;
        }
        if self.ground || wet || self.flying { if self.vel[1] <= 0.0 { self.jump_y = None } }
        else if let Some(y0) = self.jump_y.filter(|_| self.grabs && self.vel[1] < 0.2 && self.pose == 0) { self.try_grab(w, bl, y0) }
        // modificador de FOV (EntityPlayerSP.getFovModifier + EntityRenderer.updateFovModifierHand): suaviza 0.5 por tick
        let tgt = (if self.flying { 1.1 } else { 1.0 }) * ((if self.sprint { 0.13 } else { 0.1 }) / 0.1 + 1.0) / 2.0;
        self.fovm_prev = self.fovm; self.fovm = (self.fovm + (tgt - self.fovm) * 0.5).clamp(0.1, 1.5);
        if self.pos[1] < -64.0 { self.pos = [0.5, 80.0, 0.5]; self.prev = self.pos; self.vel = [0.0; 3] }
    }
    /// Caixa do corpo (encolhida 0.4 em cima e embaixo, como no vanilla) tocando água.
    pub fn in_water(&self, w: &World) -> bool { self.in_water_at(w, self.pos) }
    fn in_water_at(&self, w: &World, p: [f32; 3]) -> bool {
        let r = |a: f32, b: f32| (a.floor() as i32)..=(b.floor() as i32);
        r(p[0] - 0.299, p[0] + 0.299).any(|x| r(p[1] + 0.401, p[1] + self.h - 0.401).any(|y| r(p[2] - 0.299, p[2] + 0.299).any(|z| w.get(BlockPos::new(x, y, z)) == WATER)))
    }
    /// Olho abaixo da superfície (a fonte tem 8/9 de altura; cheia se houver água em cima).
    pub fn submerged(w: &World, e: [f32; 3]) -> bool {
        let c = BlockPos::new(e[0].floor() as i32, e[1].floor() as i32, e[2].floor() as i32);
        w.get(c) == WATER && e[1] - (c.y as f32) < w.water_height(c)
    }
    /// Matriz projeção×visão (linhas; clip = M·p). Visão: x direita, y cima, z frente; z de 0 (near) a 1 (far).
    pub fn view_proj(&self, aspect: f32) -> [[f32; 4]; 4] { Self::view_proj_from(aspect, self.eye(), self.yaw, self.pitch) }
    /// Base da câmera [direita, cima, frente] (mundo) para yaw/pitch.
    pub fn basis(yaw: f32, pitch: f32) -> [[f32; 3]; 3] {
        let (sy, cy, sp, cp) = (yaw.sin(), yaw.cos(), pitch.sin(), pitch.cos());
        let (f, r) = ([-sy * cp, -sp, cy * cp], [-cy, 0.0, -sy]);
        [r, [r[1] * f[2] - r[2] * f[1], r[2] * f[0] - r[0] * f[2], r[0] * f[1] - r[1] * f[0]], f]
    }
    /// Projeção×visão para uma câmera qualquer (1ª pessoa ou 3ª pessoa), FOV 70, sem balanço.
    pub fn view_proj_from(aspect: f32, e: [f32; 3], yaw: f32, pitch: f32) -> [[f32; 4]; 4] { Self::view_proj_ex(aspect, e, yaw, pitch, 70.0, [0.0; 3]) }
    /// Com FOV vertical (graus) e balanço de câmera `bob` = [fase andada, amplitude, inclinação em graus] (EntityRenderer.setupViewBobbing).
    pub fn view_proj_ex(aspect: f32, e: [f32; 3], yaw: f32, pitch: f32, fov: f32, bob: [f32; 3]) -> [[f32; 4]; 4] {
        let [r, u, f] = Self::basis(yaw, pitch);
        let d = |a: [f32; 3]| -(a[0] * e[0] + a[1] * e[1] + a[2] * e[2]);
        let mut m = [[r[0], r[1], r[2], d(r)], [u[0], u[1], u[2], d(u)], [f[0], f[1], f[2], d(f)]];
        let [walk, amp, tilt] = bob;
        if amp != 0.0 || tilt != 0.0 {
            // vanilla: translate(sin·amp·0.5, -|cos·amp|) · rotZ(sin·amp·3) · rotX(|cos(·-0.2)·amp|·5 + tilt), no espaço da câmera (z p/ frente: rotX troca de sinal)
            let (sw, cw) = ((-walk * PI).sin(), (-walk * PI).cos());
            let (sz, cz) = (sw * amp * 3.0).to_radians().sin_cos();
            let (sx, cx) = ((((-walk * PI - 0.2).cos()) * amp).abs() * 5.0 + tilt).to_radians().sin_cos();
            let lin = |a: [f32; 4], b: [f32; 4], ka: f32, kb: f32| std::array::from_fn::<f32, 4, _>(|j| ka * a[j] + kb * b[j]);
            let (y1, z1) = (lin(m[1], m[2], cx, sx), lin(m[1], m[2], -sx, cx));
            m = [lin(m[0], y1, cz, -sz), lin(m[0], y1, sz, cz), z1];
            m[0][3] += sw * amp * 0.5; m[1][3] -= (cw * amp).abs();
        }
        let t = 1.0 / (fov.to_radians() / 2.0).tan();
        let (n, fa) = (0.05, 512.0);
        let (a, b, tx) = (fa / (fa - n), -fa * n / (fa - n), t / aspect);
        [m[0].map(|v| v * tx), m[1].map(|v| v * t), [m[2][0] * a, m[2][1] * a, m[2][2] * a, m[2][3] * a + b], m[2]]
    }
}

/// Abre ou fecha as duas metades da porta em `p`.
pub(crate) fn toggle_door(w: &mut World, p: BlockPos) {
    use rc_world::block::{is_door, is_trapdoor, DOOR0, TRAP0};
    let id = w.get(p);
    if is_trapdoor(id) { w.set(p, TRAP0 + ((id - TRAP0) ^ 4)); return }
    if !is_door(id) { return }
    let other = BlockPos { y: if (id - DOOR0) & 8 == 0 { p.y + 1 } else { p.y - 1 }, ..p };
    for q in [p, other] { let d = w.get(q); if is_door(d) { w.set(q, DOOR0 + ((d - DOOR0) ^ 4)) } }
}

pub(crate) fn unsupported(w: &mut World, p: BlockPos) {
    let up = BlockPos { y: p.y + 1, ..p };
    // metade de porta que ficou sozinha some junto
    use rc_world::block::{is_door, DOOR0};
    let down = BlockPos { y: p.y - 1, ..p };
    if is_door(w.get(up)) && (w.get(up) - DOOR0) & 8 != 0 { w.set(up, AIR) }
    if is_door(w.get(down)) && (w.get(down) - DOOR0) & 8 == 0 { w.set(down, AIR) }
    if is_plant(w.get(up)) || w.get(up) == TORCH { w.set(up, AIR) }
    // cana: o resto da haste cai junto
    let mut q = BlockPos { y: up.y + 1, ..up };
    while w.get(q) == rc_world::block::CANE { w.set(q, AIR); q.y += 1 }
    for (id, n) in WALL_TORCHES { let q = BlockPos::new(p.x + n[0], p.y, p.z + n[2]); if w.get(q) == id { w.set(q, AIR) } }
}

#[cfg(test)]
mod hammer_tests {
    use super::*;
    use rc_world::block::{DIRT, HAMMER0, STONE};
    #[test] fn hammer_takes_stone_3x3_only() {
        let mut w = World::terrain(1, 1);
        let c = BlockPos::new(0, 100, 0);
        for x in -1..=1 { for y in 99..=101 { w.set(BlockPos::new(x, y, 0), STONE) } }
        w.set(BlockPos::new(1, 101, 0), DIRT);
        let mut p = Player::default();
        p.hotbar.inv.s[0] = crate::inv::Stack { id: HAMMER0, n: 1, wear: 0 };
        p.hotbar.sel = 0;
        p.hotbar.sync();
        w.set(c, AIR);
        assert_eq!(p.hammer(&mut w, c, BlockPos::new(0, 100, 1), STONE).len(), 7);
        assert_eq!(w.get(BlockPos::new(1, 101, 0)), DIRT);
    }
}
