//! Governador de desempenho: mantém o FPS alvo com tudo no máximo. Se o FPS cai, tira primeiro o que menos se nota
//! (chunks mais distantes), depois mipmap e por fim MSAA; quando sobra folga, devolve na ordem inversa.
//! Histerese: precisa de 2 medições ruins (1 s) para piorar e 8 boas (4 s) para melhorar; um nível que acabou de falhar fica 20 s travado.
pub const MAX: u8 = 5;
/// Fração da distância de desenho por nível (nível 3 também tira o mipmap, 4 o MSAA — ver o GL).
pub const FRAC: [f32; 6] = [1.0, 0.8, 0.65, 0.65, 0.65, 0.5];

#[derive(Default)]
pub struct Gov { pub lvl: u8, bad: u8, good: u8, cool: [f64; 6] }

impl Gov {
    /// `fps` medido, `target` desejado, `now` em segundos. Devolve o nível novo.
    pub fn update(&mut self, fps: f32, target: f32, now: f64) -> u8 {
        if fps < target * 0.92 {
            self.good = 0; self.bad += 1;
            if self.bad >= 2 && self.lvl < MAX { self.cool[self.lvl as usize] = now + 20.0; self.lvl += 1; self.bad = 0 }
        } else if fps > target * 1.4 {
            self.bad = 0; self.good += 1;
            if self.good >= 8 && self.lvl > 0 && now >= self.cool[self.lvl as usize - 1] { self.lvl -= 1; self.good = 0 }
        } else { self.bad = 0; self.good = 0 }
        self.lvl
    }
}

#[cfg(test)] mod t { use super::*;
    #[test] fn sobe_e_desce_com_histerese() {
        let mut g = Gov::default();
        assert_eq!(g.update(30.0, 60.0, 0.0), 0); assert_eq!(g.update(30.0, 60.0, 0.5), 1);   // 2 ruins = 1 nível
        for k in 0..20 { g.update(30.0, 60.0, 1.0 + k as f64 * 0.5); } assert_eq!(g.lvl, MAX);   // trava no máximo
        for k in 0..7 { assert_eq!(g.update(200.0, 60.0, 100.0 + k as f64), MAX) }
        assert_eq!(g.update(200.0, 60.0, 108.0), MAX - 1);   // 8 boas = 1 nível de volta
        let mut h = Gov::default(); h.update(30.0, 60.0, 0.0); h.update(30.0, 60.0, 0.5);   // nível 1, travado até 20.5 s
        for k in 0..10 { h.update(200.0, 60.0, 1.0 + k as f64); } assert_eq!(h.lvl, 1);
        for k in 0..8 { h.update(200.0, 60.0, 30.0 + k as f64); } assert_eq!(h.lvl, 0);
    }
}
