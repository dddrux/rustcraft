//! Loop principal: lógica a 20 TPS fixo (acumulador), render desbloqueado.
use rc_core::{TICK_SECS};
use rc_modapi::{Mod, Registries};
use rc_platform::{Event, Platform};

pub struct Game { pub ticks: u64, blocks: rc_world::Blocks }

impl Game {
    /// Entrada instantânea: nada de I/O pesado aqui; mundo/texturas carregam em background depois do 1º frame.
    pub fn new(mods: &[Box<dyn Mod>]) -> Self {
        let mut blocks = rc_world::block::vanilla();
        for m in mods { m.init(&mut Registries { blocks: &mut blocks }) }
        Self { ticks: 0, blocks }
    }
    pub fn block_count(&self) -> usize { self.blocks.len() }

    pub fn run(&mut self, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) {
        let (mut last, mut acc) = (p.now(), 0.0);
        'main: loop {
            for e in p.poll() { if e == Event::Quit { break 'main } }
            let now = p.now(); acc += (now - last).min(0.25); last = now;   // clamp evita "espiral da morte"
            while acc >= TICK_SECS { self.ticks += 1; acc -= TICK_SECS }
            gfx.render(&rc_gfx::DrawList::default());
            p.present();
        }
    }
}
