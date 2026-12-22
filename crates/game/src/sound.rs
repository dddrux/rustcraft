//! Sons do jogo: passos, cavar, quebrar, colocar e clique de menu.
use rc_audio::{output::{material, Material, Output}, synth};
use rc_world::block::*;
use std::sync::Arc;

pub struct Sounds { out: Output, mats: [Arc<Vec<i16>>; 4], click: Arc<Vec<i16>>, walked: f32 }

#[derive(Clone, Copy)]
pub enum Kind { Step, Dig, Break, Place }

impl Sounds {
    pub fn open() -> Option<Self> {
        let mats = [Material::Stone, Material::Grass, Material::Wood, Material::Sand].map(|m| Arc::new(material(m, 7 + m as u32 * 31)));
        Some(Self { out: Output::open()?, mats, click: Arc::new(synth::hit(900.0, 0.1, 0.012, 3)), walked: 0.0 })
    }
    pub fn block(&self, id: u16, kind: Kind) {
        if id == AIR { return }
        let m = match id { PLANKS | LOG => 2, SAND | GRAVEL => 3, GRASS | DIRT | LEAVES => 1, i if is_plant(i) => 1, _ => 0 };
        let v = match kind { Kind::Step => 0.25, Kind::Dig => 0.3, Kind::Break => 0.9, Kind::Place => 0.7 };
        self.out.play(&self.mats[m], v);
    }
    /// Soma o que andou no chão; a cada 1,6 bloco é um passo.
    pub fn walk(&mut self, dist: f32) -> bool {
        self.walked += dist;
        if self.walked < 1.6 { return false }
        self.walked = 0.0; true
    }
    pub fn click(&self) { self.out.play(&self.click, 0.5) }
}
