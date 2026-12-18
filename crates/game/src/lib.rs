//! Loop principal: lógica a 20 TPS fixo (acumulador), render desbloqueado.
pub mod hud;
pub mod player;
use player::Player;
use rc_core::TICK_SECS;
use rc_modapi::{Mod, Registries};
use rc_platform::{Event, Platform};
use rc_world::World;

pub struct Game { pub ticks: u64, pub blocks: rc_world::Blocks, pub world: World, pub player: Player, attack: bool, size: (u32, u32) }

impl Game {
    /// Entrada instantânea: só 3x3 chunks planos; o resto carrega em background (TODO(patch)).
    pub fn new(mods: &[Box<dyn Mod>]) -> Self {
        let mut blocks = rc_world::block::vanilla();
        for m in mods { m.init(&mut Registries { blocks: &mut blocks }) }
        Self { ticks: 0, blocks, world: World::flat(1), player: Player::default(), attack: false, size: (854, 480) }
    }
    pub fn block_count(&self) -> usize { self.blocks.len() }

    /// Traduz entrada em ações. Retorna true ao sair.
    pub fn handle(&mut self, e: Event) -> bool {
        match e {
            Event::Quit => return true,
            Event::Button { btn: 0, down } => self.attack = down,
            Event::Button { btn: 1, down: true } => { self.player.place(&mut self.world); }
            Event::Key { code: c @ 49..=57, down: true } => self.player.hotbar.select((c - 49) as usize),
            Event::Scroll(d) => self.player.hotbar.scroll(d),
            Event::MouseMove { dx, dy } => self.player.look(dx, dy),
            Event::Resize { w, h } => self.size = (w, h),
            _ => {}
        }
        false
    }
    pub fn tick(&mut self) { self.ticks += 1; self.player.tick_break(&mut self.world, &self.blocks, self.attack); }

    pub fn run(&mut self, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) {
        let (mut last, mut acc) = (p.now(), 0.0);
        'main: loop {
            for e in p.poll() { if self.handle(e) { break 'main } }
            let now = p.now(); acc += (now - last).min(0.25); last = now;   // clamp evita "espiral da morte"
            while acc >= TICK_SECS { self.tick(); acc -= TICK_SECS }
            let mut list = rc_gfx::DrawList::default();
            // TODO(patch): mesher do mundo antes do HUD.
            list.batches.push(hud::hud(self.size.0, self.size.1, self.player.hotbar.sel, &self.player.hotbar.slots));
            gfx.render(&list);
            p.present();
        }
    }
}
