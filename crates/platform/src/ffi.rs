//! Ponte universal: qualquer sistema (kernel próprio, outro SO, wasm, host em C/Zig...) vira `Platform`
//! entregando só 3 callbacks C. Zero código nosso por SO fora deste arquivo.
use super::{Event, Platform};
use std::ffi::c_void;

/// Evento em formato C. `kind`: 1 Quit · 2 Key(a=code,b=down) · 3 Mouse(x=dx,y=dy) · 4 Button(a=btn,b=down) · 5 Scroll(a) · 6 Resize(a=w,b=h) · 7 Focus(a=0/1) · 8 MousePos(x,y).
#[repr(C)] #[derive(Clone, Copy, Default, Debug)]
pub struct RawEvent { pub kind: u32, pub a: i32, pub b: i32, pub x: f32, pub y: f32 }

/// Tabela de callbacks do host. `user` volta como 1º argumento de todos.
#[repr(C)] #[derive(Clone, Copy)]
pub struct Host {
    pub user: *mut c_void,
    /// Preenche `*ev` e retorna 1; retorna 0 se não há evento.
    pub poll: extern "C" fn(*mut c_void, *mut RawEvent) -> i32,
    /// Segundos monotônicos.
    pub now: extern "C" fn(*mut c_void) -> f64,
    /// Mostra `w*h` pixels 0xAARRGGBB.
    pub blit: extern "C" fn(*mut c_void, u32, u32, *const u32),
}

pub struct Bridge(pub Host);

impl RawEvent {
    pub fn decode(self) -> Option<Event> {
        Some(match self.kind {
            1 => Event::Quit,
            2 => Event::Key { code: self.a as u32, down: self.b != 0 },
            3 => Event::MouseMove { dx: self.x, dy: self.y },
            4 => Event::Button { btn: self.a as u8, down: self.b != 0 },
            5 => Event::Scroll(self.a),
            8 => Event::MousePos { x: self.x, y: self.y },
            7 => Event::Focus(self.a != 0),
            6 => Event::Resize { w: self.a as u32, h: self.b as u32 },
            _ => return None,
        })
    }
}

impl Platform for Bridge {
    fn poll(&mut self) -> Vec<Event> {
        let (h, mut out, mut raw) = (self.0, vec![], RawEvent::default());
        while (h.poll)(h.user, &mut raw) != 0 { out.extend(raw.decode()) }
        out
    }
    fn now(&self) -> f64 { (self.0.now)(self.0.user) }
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) { if px.len() >= (w * h) as usize { (self.0.blit)(self.0.user, w, h, px.as_ptr()) } }
}
