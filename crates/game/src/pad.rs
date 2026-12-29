//! Gamepad -> os mesmos eventos de teclado/mouse que o jogo já entende.
//! Jogo: analógicos andam/olham, A pula, B agacha, X inventário, Y solta, LB/RB hotbar, RT quebra, LT usa,
//! Start pausa, Back câmera, L3 corre. Menus/inventário: analógico ou direcional move o ponteiro, A clica, X botão direito, B volta,
//! LB/RB ou analógico direito rolam.
use rc_platform::{gamepad::PadState, Event};

const DEAD: f32 = 0.25;
const ESC: u32 = 27;

#[derive(Default)]
pub struct PadMap { held: Vec<Event> }

impl PadMap {
    /// `keys` = teclas atuais (`binds`), `cur` = ponteiro, `size` = tela, `dt` = segundos do quadro.
    pub fn events(&mut self, s: PadState, play: bool, keys: [u32; 10], cur: (f32, f32), size: (u32, u32), dt: f32) -> Vec<Event> {
        let b = |n: u32| s.buttons & (1 << n) != 0;
        let ax = |i: usize| { let v: f32 = s.axes[i]; if v.abs() < DEAD { 0.0 } else { v.signum() * (v.abs() - DEAD) / (1.0 - DEAD) } };
        let key = |code| Event::Key { code, down: true };
        let btn = |btn| Event::Button { btn, down: true };
        let mut now = Vec::new();
        let mut add = |on: bool, e: Event| if on { now.push(e) };
        add(b(7), key(ESC));
        if play {
            add(ax(1) < -0.2, key(keys[0])); add(ax(1) > 0.2, key(keys[1])); add(ax(0) < -0.2, key(keys[2])); add(ax(0) > 0.2, key(keys[3]));
            add(b(0), key(keys[4])); add(b(1), key(keys[5])); add(b(2), key(keys[6])); add(b(3), key(keys[7])); add(b(6), key(keys[8]));
            add(b(9), key(17));
            add(s.axes[5] > 0.0, btn(0)); add(s.axes[2] > 0.0, btn(1));
            add(b(4), Event::Scroll(1)); add(b(5), Event::Scroll(-1));
        } else {
            add(b(0), btn(0)); add(b(2), btn(1)); add(b(1), key(ESC));
            // LB/RB ou analógico direito: rolam catálogo, receitas e listas (1 passo por toque)
            add(b(4) || ax(4) < -0.5, Event::Scroll(1)); add(b(5) || ax(4) > 0.5, Event::Scroll(-1));
        }
        let mut out = Vec::new();
        // ponteiro primeiro, para o clique cair no lugar certo
        let (x, y) = if play { (ax(3), ax(4)) } else { ((ax(0) + ax(6)).clamp(-1.0, 1.0), (ax(1) + ax(7)).clamp(-1.0, 1.0)) };
        if x != 0.0 || y != 0.0 {
            if play { out.push(Event::MouseMove { dx: x * x.abs() * 900.0 * dt, dy: y * y.abs() * 700.0 * dt }) }
            else {
                let v = size.1 as f32 * dt;
                out.push(Event::MousePos { x: (cur.0 + x * v).clamp(0.0, size.0 as f32 - 1.0), y: (cur.1 + y * v).clamp(0.0, size.1 as f32 - 1.0) });
            }
        }
        for &e in &self.held {
            if !now.contains(&e) {
                match e { Event::Key { code, .. } => out.push(Event::Key { code, down: false }), Event::Button { btn, .. } => out.push(Event::Button { btn, down: false }), _ => {} }
            }
        }
        for &e in &now { if !self.held.contains(&e) { out.push(e) } }
        self.held = now;
        out
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn lb_rb_e_analogico_direito_rolam_no_inventario_um_passo_por_toque() {
        let mut m = PadMap::default();
        let mut run = |buttons: u32, ry: f32| { let mut s = PadState::default(); s.buttons = buttons; s.axes[4] = ry; m.events(s, false, [0; 10], (0.0, 0.0), (854, 480), 0.05) };
        assert_eq!(run(1 << 5, 0.0), vec![Event::Scroll(-1)]);
        assert_eq!(run(1 << 5, 0.0), vec![]);
        run(0, 0.0);
        assert_eq!(run(1 << 4, 0.0), vec![Event::Scroll(1)]);
        run(0, 0.0);
        assert_eq!(run(0, 1.0), vec![Event::Scroll(-1)]);
    }
}
