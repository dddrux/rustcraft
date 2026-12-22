//! IA de mobs no modelo vanilla (GoalSelector), otimizada:
//! - goals só reavaliam a cada N ticks (`interval`), como o `shouldExecute` espaçado da 1.12
//! - mobs longe do jogador dormem (LOD de IA) — ver `Mob::active`.
use rc_world::Chunk;

pub struct Ctx<'a> { pub world: &'a Chunk, pub tick: u64 }

pub trait Goal {
    fn priority(&self) -> u8;                 // menor = mais importante
    fn interval(&self) -> u8 { 1 }            // reavaliar a cada N ticks
    fn can_start(&mut self, c: &Ctx) -> bool;
    fn tick(&mut self, c: &Ctx);
    fn running(&self) -> bool;
}

#[derive(Default)]
pub struct GoalSelector { goals: Vec<Box<dyn Goal>>, current: Option<usize> }
impl GoalSelector {
    pub fn add(&mut self, g: Box<dyn Goal>) { self.goals.push(g); self.goals.sort_by_key(|g| g.priority()); }
    pub fn tick(&mut self, c: &Ctx) {
        // Preempção: um goal de prioridade maior pode interromper o atual.
        for (i, g) in self.goals.iter_mut().enumerate() {
            if self.current.is_some_and(|k| k < i) { break }          // atual é mais prioritário
            if c.tick % g.interval() as u64 == 0 && self.current != Some(i) && g.can_start(c) { self.current = Some(i); break }
        }
        if let Some(i) = self.current {
            self.goals[i].tick(c);
            if !self.goals[i].running() { self.current = None }
        }
    }
}

#[cfg(test)] mod t { use super::*;
    struct Wander(u8); impl Goal for Wander {
        fn priority(&self) -> u8 { 5 } fn can_start(&mut self, _: &Ctx) -> bool { self.0 = 3; true }
        fn tick(&mut self, _: &Ctx) { self.0 -= 1 } fn running(&self) -> bool { self.0 > 0 } }
    #[test] fn runs_and_stops() {
        let w = Chunk::default(); let mut s = GoalSelector::default(); s.add(Box::new(Wander(0)));
        for t in 0..10 { s.tick(&Ctx { world: &w, tick: t }) }
    } }
