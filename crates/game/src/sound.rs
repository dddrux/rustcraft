//! Sons do jogo: passos, cavar, quebrar, colocar e clique de menu.
use rc_audio::{output::{material, Material, Output}, synth};
use rc_world::block::*;
use std::sync::Arc;

pub struct Sounds { out: Output, mats: Vec<Arc<Vec<i16>>>, turn: std::cell::Cell<u32>, last: std::cell::Cell<u32>, click: Arc<Vec<i16>>, walked: f32 }

const VAR: u32 = 4;

#[derive(Clone, Copy)]
pub enum Kind { Step, Dig, Break, Place }

impl Sounds {
    pub fn open() -> Option<Self> {
        // 5 materiais × (curto, longo) × VAR variações
        let mut mats = vec![];
        for m in [Material::Stone, Material::Grass, Material::Wood, Material::Sand, Material::Gravel] {
            for long in [false, true] { for v in 0..VAR { mats.push(Arc::new(material(m, long, 7 + v + m as u32 * 31 + long as u32 * 101))) } }
        }
        // clique de menu: estalo curto e amadeirado
        let click = synth::hit(1150.0, 0.12, 0.007, 3);
        Some(Self { out: Output::open()?, mats, turn: Default::default(), last: Default::default(), click: Arc::new(click), walked: 0.0 })
    }
    pub fn block(&self, id: u16, kind: Kind) {
        if id == AIR { return }
        let m = match id { PLANKS | LOG => 2, SAND => 3, GRAVEL | DIRT => 4, GRASS | LEAVES => 1, i if is_plant(i) => 1, _ => 0 };
        let (long, v) = match kind { Kind::Step => (false, 0.22), Kind::Dig => (false, 0.35), Kind::Break => (true, 0.85), Kind::Place => (true, 0.6) };
        // variação sorteada (nunca a mesma duas vezes seguidas)
        let t = self.turn.get().wrapping_mul(1664525).wrapping_add(1013904223);
        self.turn.set(t);
        let pick = (self.last.get() + 1 + (t >> 16) % (VAR - 1)) % VAR;
        self.last.set(pick);
        self.out.play(&self.mats[(m * 2 + long as usize) * VAR as usize + pick as usize], v);
    }
    /// Soma o que andou no chão; a cada 1,6 bloco é um passo.
    pub fn walk(&mut self, dist: f32) -> bool {
        self.walked += dist;
        if self.walked < 1.6 { return false }
        self.walked = 0.0; true
    }
    pub fn click(&self) { self.out.play(&self.click, 0.5) }
}
