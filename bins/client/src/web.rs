//! Porta navegador (wasm32-wasip1 + asyncify): o JS entrega eventos; `present` devolve o controle ao navegador.
use rc_platform::{touch::Touches, Event, Platform};

#[link(wasm_import_module = "env")]
extern "C" {
    fn js_poll(ev: *mut f32) -> i32;
    fn js_now() -> f64;
    fn js_blit(w: u32, h: u32, p: *const u32);
    fn js_grab(on: u32);
    fn js_gl() -> i32;
}

struct Web { t: Touches, fb: (u32, u32) }
impl Platform for Web {
    fn poll(&mut self) -> Vec<Event> {
        let (mut e, mut out, now) = ([0f32; 5], vec![], unsafe { js_now() });
        while unsafe { js_poll(e.as_mut_ptr()) } != 0 {
            let [k, a, b, x, y] = e;
            match k as u32 {
                2 => out.push(Event::Key { code: a as u32, down: b != 0.0 }),
                3 => out.push(Event::MouseMove { dx: x, dy: y }),
                4 => out.push(Event::Button { btn: a as u8, down: b != 0.0 }),
                5 => out.push(Event::Scroll(a as i32)),
                6 => { self.fb = (a as u32, b as u32); out.push(Event::Resize { w: a as u32, h: b as u32 }) }
                7 => { if a == 0.0 { self.t.cancel_all() } out.push(Event::Focus(a != 0.0)) }
                8 => out.push(Event::MousePos { x, y }),
                9 => if let Some(c) = char::from_u32(a as u32) { out.push(Event::Char(c)) },
                10 => self.t.down(a as usize, x, y, self.fb, now),
                11 => self.t.moved(a as usize, x, y, self.fb),
                12 => self.t.up(a as usize, b != 0.0, now),
                _ => {}
            }
        }
        self.t.tick(now);
        out.append(&mut self.t.out);
        out
    }
    fn now(&self) -> f64 { unsafe { js_now() } }
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) { unsafe { js_blit(w, h, px.as_ptr()) } }
    fn grab(&mut self, on: bool) { unsafe { js_grab(on as u32) } self.t.grab(on) }
    fn has_cursor(&self) -> bool { true }
    fn gl_ready(&self) -> bool { unsafe { js_gl() != 0 } }
    fn overlay(&mut self) -> Vec<([f32; 4], u32)> { if unsafe { js_touch() } != 0 { self.t.overlay(self.fb) } else { Vec::new() } }
}
#[link(wasm_import_module = "env")]
extern "C" { fn js_touch() -> i32; }

struct App { web: Web, game: rc_game::Game, gfx: Box<dyn rc_gfx::Backend>, st: rc_game::Loop }
thread_local!(static APP: std::cell::RefCell<Option<App>> = const { std::cell::RefCell::new(None) });

#[no_mangle]
pub extern "C" fn web_init() {
    std::panic::set_hook(Box::new(|i| eprintln!("{i}")));
    let mut web = Web { t: Touches::default(), fb: (854, 480) };
    let ld = |_: &str| std::ptr::null();
    let mut gfx = rc_gfx::create(854, 480, if web.gl_ready() { Some(&ld) } else { None });
    let mut game = rc_game::Game::new(&[Box::new(rc_modapi::Example)]);
    game.root = Some(".".into());
    let st = game.start(&mut web, gfx.as_mut());
    APP.with(|a| *a.borrow_mut() = Some(App { web, game, gfx, st }));
}
#[no_mangle]
pub extern "C" fn web_frame() -> i32 {
    APP.with(|a| a.borrow_mut().as_mut().map_or(0, |a| a.game.step(&mut a.st, &mut a.web, a.gfx.as_mut()) as i32))
}
#[no_mangle]
pub extern "C" fn web_mode() -> i32 { APP.with(|a| a.borrow().as_ref().map_or(-1, |a| a.game.mode())) }
#[no_mangle]
pub extern "C" fn web_typing() -> i32 { APP.with(|a| a.borrow().as_ref().map_or(-1, |a| a.game.typing())) }
#[no_mangle]
pub extern "C" fn web_toggle_mode() { APP.with(|a| if let Some(a) = a.borrow_mut().as_mut() { a.game.toggle_mode() }) }
#[no_mangle]
pub extern "C" fn web_save() { APP.with(|a| if let Some(a) = a.borrow_mut().as_mut() { a.game.save() }) }

/// A std do wasip1 desta distro referencia pthread: sem threads, todos falham (nunca são chamados pelo jogo).
#[cfg(feature = "pthread-stubs")]
mod sem_threads {
    #[no_mangle] extern "C" fn pthread_attr_init(_: usize) -> i32 { 0 }
    #[no_mangle] extern "C" fn pthread_attr_destroy(_: usize) -> i32 { 0 }
    #[no_mangle] extern "C" fn pthread_attr_setstacksize(_: usize, _: usize) -> i32 { 0 }
    #[no_mangle] extern "C" fn pthread_create(_: usize, _: usize, _: usize, _: usize) -> i32 { 6 }
    #[no_mangle] extern "C" fn pthread_detach(_: usize) -> i32 { 0 }
    #[no_mangle] extern "C" fn pthread_join(_: usize, _: usize) -> i32 { 0 }
}
