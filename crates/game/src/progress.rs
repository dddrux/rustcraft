//! Progressão de sobrevivência: objetivos (dão XP), árvore de melhorias (pontos por nível) e sofá como cama.
use crate::{menu, survival::xp_level, Game};
use rc_core::BlockPos;
use rc_world::block::*;
use std::sync::Mutex;

pub const TALENTS: [(&str, &str); 5] = [("Couraça", "-8% de dano"), ("Minerador", "+15% de quebra"), ("Fôlego", "-15% de fome"),
    ("Pés leves", "+1 bloco de queda"), ("Colheita", "+colheita extra")];
pub const RANKS: u8 = 3;
/// (objetivo, XP). A ordem é o bit salvo: novos entram no fim.
pub const GOALS: [(&str, u32); 14] = [("Pegar um tronco", 7), ("Fazer uma bancada", 8), ("Picareta de madeira", 8), ("Picareta de pedra", 12),
    ("Fazer uma fornalha", 12), ("Assar uma comida", 15), ("Fazer um sofá (7 tábuas) e dormir nele à noite", 20), ("Fundir ferro", 25),
    ("Fazer um pão", 20), ("Fazer um baú", 10), ("Vara de pesca", 20), ("Vestir 4 peças de armadura", 50), ("Conseguir um diamante", 50), ("Picareta de diamante", 70)];

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Progress { pub talents: [u8; 5], /// maior nível já alcançado (gastar XP não tira pontos)
    pub best: u32, pub done: u32, /// sofá onde dormiu
    pub spawn: Option<BlockPos> }

/// Nomes curtos para a tela de progressão, na ordem de `GOALS`.
pub const SHORT: [&str; GOALS.len()] = ["Pegar um tronco", "Fazer uma bancada", "Picareta de madeira", "Picareta de pedra",
    "Fazer uma fornalha", "Assar uma comida", "Dormir no sofá", "Fundir ferro", "Fazer um pão", "Fazer um baú",
    "Vara de pesca", "Armadura completa", "Achar diamante", "Picareta de diamante"];
/// (nível, fração até o próximo) no momento em que a tela abriu.
pub static LEVEL: Mutex<(u32, f32)> = Mutex::new((0, 0.0));

/// O que a tela de melhorias mostra (os botões não enxergam o `Game`).
pub static UI: Mutex<Progress> = Mutex::new(Progress { talents: [0; 5], best: 0, done: 0, spawn: None });

impl Progress {
    /// 1 ponto a cada 2 níveis.
    pub fn points(&self) -> u32 { (self.best / 2).saturating_sub(self.talents.iter().map(|&t| t as u32).sum()) }
    pub fn buy(&mut self, k: usize) -> bool {
        if k >= 5 || self.points() == 0 || self.talents[k] >= RANKS { return false }
        self.talents[k] += 1; true
    }
    pub fn next(&self) -> Option<&'static str> { (0..GOALS.len()).find(|&k| self.done >> k & 1 == 0).map(|k| GOALS[k].0) }
    pub fn to_text(&self) -> String {
        let t = self.talents;
        let mut s = format!("t {} {} {} {} {}\nb {}\ng {}\n", t[0], t[1], t[2], t[3], t[4], self.best, self.done);
        if let Some(p) = self.spawn { s += &format!("s {} {} {}\n", p.x, p.y, p.z) }
        s
    }
    pub fn from_text(text: &str) -> Self {
        let mut p = Self::default();
        for l in text.lines() {
            let Some((k, r)) = l.split_once(' ') else { continue };
            let v: Vec<i64> = r.split(' ').filter_map(|x| x.parse().ok()).collect();
            match (k, v.len()) {
                ("t", 5) => p.talents = std::array::from_fn(|i| v[i].clamp(0, RANKS as i64) as u8),
                ("b", 1) => p.best = v[0].clamp(0, 10_000) as u32,
                ("g", 1) => p.done = v[0] as u32,
                ("s", 3) => p.spawn = Some(BlockPos::new(v[0] as i32, v[1] as i32, v[2] as i32)),
                _ => {}
            }
        }
        p
    }
}

pub fn is_sofa(id: u16) -> bool { (SOFA0..SOFA0 + 4).contains(&id) }

fn met(k: usize, has: &dyn Fn(&dyn Fn(u16) -> bool) -> bool, worn: usize) -> bool {
    let tool = |mat: u16| ITEM0 + mat * 5 + 1;
    let pick = |mat: u16| has(&|i| i == tool(mat) || i == ENCH0 + (tool(mat) - ITEM0));
    match k {
        0 => has(&|i| is_log(i)), 1 => has(&|i| i == CRAFT_TABLE), 2 => pick(0), 3 => pick(1), 4 => has(&|i| i == FURNACE),
        5 => has(&|i| (MEAT0 + CUTS_N..MEAT0 + 2 * CUTS_N).contains(&i) || [COOKED_CHICKEN, COOKED_MUTTON, COOKED_HORSE, COOKED_CAVY, COOKED_DUCK, COOKED_FISH].contains(&i)),
        7 => has(&|i| i == IRON_INGOT), 8 => has(&|i| i == BREAD), 9 => has(&|i| i == CHEST), 10 => has(&|i| i == FISHING_ROD),
        11 => worn == 4, 12 => has(&|i| i == DIAMOND || i == DIAMOND_ORE), 13 => pick(4),
        _ => false,   // 6: dormir (em `sleep`)
    }
}

impl Game {
    fn complete(&mut self, k: usize) {
        if self.prog.done >> k & 1 != 0 { return }
        self.prog.done |= 1 << k;
        let (name, xp) = GOALS[k];
        self.player.vit.xp += xp;
        self.print(0x80FF80FF, format!("Objetivo: {name} (+{xp} XP)"));
        if let Some(n) = self.prog.next() { self.print(0xAAAAAAFF, format!("Próximo: {n}")) }
    }
    /// Uma vez por segundo: objetivos pelo inventário e pontos pelo nível. No criativo nada conta.
    pub(crate) fn tick_progress(&mut self) {
        self.player.vit.perk = self.prog.talents;
        if self.player.creative || self.ticks % 20 != 0 { return }
        for k in 0..GOALS.len() {
            let inv = &self.player.hotbar.inv;
            let has = |f: &dyn Fn(u16) -> bool| inv.s[..=crate::inv::OFF].iter().chain([&inv.off, &inv.cursor]).any(|s| !s.is_empty() && f(s.id));
            let worn = (0..4).filter(|&a| !inv.s[crate::inv::ARMOR + a].is_empty()).count();
            if met(k, &has, worn) { self.complete(k) }
        }
        let level = xp_level(self.player.vit.xp).0;
        if level > self.prog.best {
            let before = self.prog.points();
            self.prog.best = level;
            if self.prog.points() > before { self.print(0xFFD060FF, "Ponto de melhoria! Pausa > Melhorias (ou /melhorias)".into()) }
        }
    }
    pub(crate) fn open_perks(&mut self) {
        *UI.lock().unwrap() = self.prog;
        self.menu = menu::PERKS;
    }
    pub(crate) fn open_progress(&mut self) {
        *UI.lock().unwrap() = self.prog;
        *LEVEL.lock().unwrap() = xp_level(self.player.vit.xp);
        self.menu = menu::PROGRESS;
    }
    pub(crate) fn buy_perk(&mut self, k: usize) {
        if self.player.creative || !self.prog.buy(k) { return }
        self.player.vit.perk = self.prog.talents;
        *UI.lock().unwrap() = self.prog;
        self.world.unsaved = true;
    }
    /// Botão direito no sofá: marca o renascimento; à noite, pula para a manhã.
    pub(crate) fn sleep(&mut self, at: BlockPos) {
        self.prog.spawn = Some(at);
        self.world.unsaved = true;
        if !crate::zombie::night(self.world.time) { self.print(0xAAAAAAFF, "Ponto de renascimento marcado. Só dá para dormir à noite.".into()); return }
        if self.guest() { self.print(0xAAAAAAFF, "Ponto marcado. Só o anfitrião faz amanhecer.".into()); return }
        let p = self.player.pos;
        if self.zombies.iter().any(|z| (z.body.pos[0] - p[0]).hypot(z.body.pos[2] - p[2]) < 8.0) { self.print(0xFF5555FF, "Há monstros por perto.".into()); return }
        self.world.time = (self.world.time / 24000 + 1) * 24000;
        self.story.skip_night();   // dormir não conta como sobreviver à noite
        self.zombies.clear();
        self.print(0xFFD060FF, "Bom dia! Ponto de renascimento marcado.".into());
        if !self.player.creative { self.complete(6) }
    }
}
