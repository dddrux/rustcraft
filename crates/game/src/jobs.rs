//! Trabalho do dia por profissão (a mesma da fala): guarda patrulha, lavrador planta, minerador cava,
//! construtor abre a estrada até o poço (o lenhador estoca troncos, em `people.rs`).
use super::*;

const DEPTH: i32 = 8;
/// Blocos carregados a partir dos quais o minerador vai ao baú.
const LOAD: u32 = 8;
const ORE: [u16; 4] = [COBBLE, DIRT, SAND, GRAVEL];
pub(super) const LOGS: u32 = 32;

impl Person {
    /// 0 lenhador, 1 construtor, 2 guarda, 3 lavrador, 4 minerador.
    pub fn trade(&self) -> u32 { self.seed / 7 % 5 }

    /// Canteiro 3x3 a oeste da casa (`y` = altura da planta).
    pub fn plot(c: BlockPos) -> impl Iterator<Item = BlockPos> {
        (0..9).map(move |i| BlockPos::new(c.x - 4 + i % 3, c.y, c.z + i / 3))
    }

    /// Lugar do baú do minerador: ao lado do começo da escada.
    pub fn chest(c: BlockPos) -> BlockPos { BlockPos::new(c.x + 1, c.y, c.z + 6) }

    fn carried(&self) -> u32 { self.inv.s.iter().filter(|s| !s.is_empty() && ORE.contains(&s.id)).map(|s| s.n as u32).sum() }

    /// Leva o material ao baú (monta um se faltar). `false` se o lugar está ocupado ou inalcançável.
    fn store(&mut self, w: &mut World, bl: &Blocks, c: BlockPos) -> bool {
        let q = Self::chest(c);
        let (id, floor) = (w.get(q), w.get(BlockPos::new(q.x, q.y - 1, q.z)));
        let free = id == AIR || is_plant(id) && !is_crop(id);
        if id != CHEST && !(free && bl.get(floor).opaque) { return false }
        self.goal = [q.x as f32 + 0.5, q.z as f32 - 0.5];
        let far = (self.goal[0] - self.body.pos[0]).hypot(self.goal[1] - self.body.pos[2]) > 1.2;
        if far {
            self.reaching += 1;
            if self.reaching > 600 { return false }
        } else {
            (self.working, self.reaching) = (true, 0);
            self.look_at(q);
            w.set(q, CHEST);
            for s in self.inv.s.iter_mut().filter(|s| !s.is_empty() && ORE.contains(&s.id)) {
                self.deposit.push((s.id, s.n as u32));
                *s = Default::default();
            }
        }
        self.walk(w, bl, far, 0.8);
        self.anim.tick(&self.body, self.working);
        true
    }

    /// Ronda em quadrado em volta da vila.
    pub(super) fn patrol(&mut self, w: &mut World, bl: &Blocks) -> bool {
        let Some(v) = self.village.filter(|_| self.guard()) else { return false };
        let (dx, dz) = [(-10.0, -6.0), (8.0, -6.0), (8.0, 8.0), (-10.0, 8.0)][self.leg % 4];
        self.goal = [v.x as f32 + dx, v.z as f32 + dz];
        // chegou, ou o ponto é inalcançável: vai para o próximo
        self.reaching += 1;
        if (self.goal[0] - self.body.pos[0]).hypot(self.goal[1] - self.body.pos[2]) < 1.5 || self.reaching > 400 {
            (self.leg, self.reaching) = (self.leg + 1, 0);
        }
        self.walk(w, bl, true, 1.0);
        self.anim.tick(&self.body, false);
        true
    }

    /// Construtor, lavrador e minerador adultos; `false` se não há o que fazer agora.
    pub(super) fn trade_task(&mut self, w: &mut World, bl: &Blocks) -> bool {
        let Some(c) = self.site.filter(|_| self.age >= ADULT) else { return false };
        match self.trade() { 1 => self.pave(w, bl, c), 3 => self.farm(w, bl, c), 4 => self.mine(w, bl, c), _ => false }
    }

    /// Estrada de cascalho da porta até a beira do poço (sai em z, depois vai em x).
    pub fn road(c: BlockPos, v: BlockPos) -> impl Iterator<Item = BlockPos> {
        let (x, z, y) = (c.x + 2, c.z - 1, c.y - 1);
        let end = if v.x > x { v.x - 3 } else { v.x + 3 };
        let zs = (0..=(v.z - z).abs().min(40)).map(move |i| BlockPos::new(x, y, z + i * (v.z - z).signum()));
        let xs = (1..=(end - x).abs().min(40)).map(move |i| BlockPos::new(x + i * (end - x).signum(), y, v.z));
        zs.chain(xs)
    }

    fn pave(&mut self, w: &mut World, bl: &Blocks, c: BlockPos) -> bool {
        let Some(v) = self.village else { return false };
        let task = Self::road(c, v).find(|&q| {
            let up = w.get(BlockPos::new(q.x, q.y + 1, q.z));
            [GRASS, DIRT].contains(&w.get(q)) && (up == AIR || is_plant(up) && !is_crop(up)) && !self.skip.contains(&(q.x, q.z))
        });
        let Some(q) = task else { return false };
        self.goal = [q.x as f32 + 0.5, q.z as f32 + 0.5];
        let far = (self.goal[0] - self.body.pos[0]).hypot(self.goal[1] - self.body.pos[2]) > 2.0;
        if far {
            self.reaching += 1;
            if self.reaching > 600 { self.skip.push((q.x, q.z)); self.reaching = 0 }
        } else {
            (self.working, self.hand, self.reaching) = (true, AXE, 0);
            self.look_at(q);
            self.digging += 1;
            if self.digging >= 10 {
                let up = BlockPos::new(q.x, q.y + 1, q.z);
                if is_plant(w.get(up)) { w.set(up, AIR) }
                w.set(q, GRAVEL);
                self.digging = 0;
            }
        }
        self.walk(w, bl, far, 1.5);
        self.anim.tick(&self.body, self.working);
        true
    }

    fn farm(&mut self, w: &mut World, bl: &Blocks, c: BlockPos) -> bool {
        let task = Self::plot(c).find(|&q| {
            let soil = w.get(BlockPos::new(q.x, q.y - 1, q.z));
            let id = w.get(q);
            rc_world::block::is_soil(soil) && (id == AIR || is_ripe(id) || is_plant(id) && !is_crop(id))
        });
        let Some(q) = task else { return false };
        self.goal = [q.x as f32 + 0.5, q.z as f32 + 0.5];
        let far = (self.goal[0] - self.body.pos[0]).hypot(self.goal[1] - self.body.pos[2]) > 2.0;
        if !far {
            self.working = true;
            self.look_at(q);
            self.digging += 1;
            if self.digging >= 12 {
                // replanta a mesma cultura
                let next = match w.get(q) { CROP_RIPE => { self.inv.give(WHEAT); CROP0 } BEET_RIPE => { self.inv.give(BEETROOT); BEET0 } rc_world::block::CARROT_RIPE => { self.inv.give(rc_world::block::CARROT); rc_world::block::CARROT0 } rc_world::block::POTATO_RIPE => { self.inv.give(rc_world::block::POTATO); rc_world::block::POTATO0 } _ => CROP0 };
                if !w.wheat_field(q.x, q.z) { w.set(BlockPos::new(q.x, q.y - 1, q.z), rc_world::block::FARMLAND) }
                w.set(q, next);
                self.digging = 0;
            }
        }
        self.walk(w, bl, far, 1.5);
        self.anim.tick(&self.body, self.working);
        true
    }

    /// Escada descendo ao sul da casa; o material vai para o inventário.
    fn mine(&mut self, w: &mut World, bl: &Blocks, c: BlockPos) -> bool {
        let natural = |id: u16| [STONE, DIRT, GRASS, SAND, GRAVEL].contains(&id) || is_plant(id);
        let mut task = None;
        'steps: for i in 0..DEPTH {
            let (y, z) = (c.y - 1 - i, c.z + 7 + i);
            if !bl.get(w.get(BlockPos::new(c.x, y - 1, z))).opaque { break }
            for h in (0..3).rev() {
                let q = BlockPos::new(c.x, y + h, z);
                let id = w.get(q);
                if id == AIR { continue }
                // construção, água ou minério raro no caminho: para por aqui
                if natural(id) { task = Some((q, z - 1)) }
                break 'steps;
            }
        }
        let task = task.filter(|_| self.miss <= 200);
        // carga cheia, ou acabou a escada com material na mochila
        let carried = self.carried();
        if (carried >= LOAD || task.is_none() && carried > 0) && self.store(w, bl, c) { return true }
        let Some((q, from)) = task else { return false };
        self.goal = [c.x as f32 + 0.5, from as f32 + 0.5];
        let far = (self.goal[0] - self.body.pos[0]).hypot(self.goal[1] - self.body.pos[2]) > 0.4;
        match self.aim_break(w, q).filter(|_| !far) {
            Some(a) => {
                (self.working, self.hand, self.miss) = (true, AXE, 0);
                self.look_to(a);
                self.digging += 1;
                if self.digging >= 20 {
                    let id = w.get(q);
                    if !is_plant(id) { self.inv.give(match id { STONE => COBBLE, GRASS => DIRT, _ => id }); }
                    w.set(q, AIR);
                    self.digging = 0;
                }
            }
            // parado no lugar e sem enxergar o bloco: desiste depois de um tempo
            None => if !far { self.miss += 1 }
        }
        self.walk(w, bl, far, 0.3);
        self.anim.tick(&self.body, self.working);
        true
    }
}
