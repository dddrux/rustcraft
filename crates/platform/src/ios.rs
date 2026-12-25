//! iOS em Rust puro: UIKit pelo runtime Objective-C, ciclo de vida por UIScene (ver `ios/Info.plist`).
//! A thread principal fica no `UIApplicationMain`; o jogo roda em outra, desenha por software e
//! entrega cada quadro como `CGImage` na camada da view. Só aparelho arm64.
use super::{touch::Touches, Event, Platform};
use std::{ffi::{c_char, c_void}, sync::{atomic::{AtomicBool, AtomicPtr, Ordering::SeqCst}, Mutex}, time::{Duration, Instant}};

const FBH: u32 = 480;
type Id = *mut c_void;
type Sel = *const c_void;
#[repr(C)] #[derive(Clone, Copy)] struct Point { x: f64, y: f64 }
#[repr(C)] #[derive(Clone, Copy)] struct Rect { x: f64, y: f64, w: f64, h: f64 }

#[link(name = "objc")] extern "C" {
    fn objc_getClass(n: *const u8) -> Id;
    fn sel_registerName(n: *const u8) -> Sel;
    fn objc_msgSend();
    fn objc_msgSendSuper();
    fn objc_allocateClassPair(sup: Id, n: *const u8, extra: usize) -> Id;
    fn class_addMethod(c: Id, s: Sel, imp: *const c_void, types: *const u8) -> bool;
    fn objc_registerClassPair(c: Id);
    fn objc_autoreleasePoolPush() -> Id;
    fn objc_autoreleasePoolPop(p: Id);
}
#[link(name = "Foundation", kind = "framework")] extern "C" {}
#[link(name = "UIKit", kind = "framework")] extern "C" { fn UIApplicationMain(argc: i32, argv: *mut *mut c_char, principal: Id, delegate: Id) -> i32; }
#[link(name = "CoreGraphics", kind = "framework")] extern "C" {
    fn CGColorSpaceCreateDeviceRGB() -> Id;
    fn CGColorSpaceRelease(s: Id);
    fn CGDataProviderCreateWithData(info: Id, data: *const c_void, size: usize, release: extern "C" fn(Id, *const c_void, usize)) -> Id;
    fn CGDataProviderRelease(p: Id);
    fn CGImageCreate(w: usize, h: usize, bpc: usize, bpp: usize, stride: usize, space: Id, info: u32, provider: Id, decode: *const f64, interpolate: bool, intent: i32) -> Id;
    fn CGImageRelease(i: Id);
}
extern "C" {   // libdispatch (libSystem)
    static _dispatch_main_q: u8;
    fn dispatch_async_f(q: *const c_void, ctx: Id, work: extern "C" fn(Id));
}

/// `objc_msgSend` com a assinatura exata (em arm64 não pode ser chamado como variádico).
macro_rules! msg { ($o:expr, $s:literal -> $r:ty $(, $a:expr => $t:ty)*) => {{
    let f: unsafe extern "C" fn(Id, Sel $(, $t)*) -> $r = std::mem::transmute(objc_msgSend as *const c_void);
    f($o, sel_registerName(concat!($s, "\0").as_ptr()) $(, $a)*)
}} }
unsafe fn class(n: &str) -> Id { objc_getClass(n.as_ptr()) }
unsafe fn nsstr(s: &str) -> Id { msg!(class("NSString\0"), "stringWithUTF8String:" -> Id, s.as_ptr() => *const u8) }

struct Shared { layer: usize, screen: (f64, f64), fb: (u32, u32), events: Vec<Event>, touches: Vec<(usize, u8, f32, f32)> }
static SH: Mutex<Shared> = Mutex::new(Shared { layer: 0, screen: (854.0, 480.0), fb: (854, FBH), events: Vec::new(), touches: Vec::new() });
fn sh() -> std::sync::MutexGuard<'static, Shared> { SH.lock().unwrap_or_else(|e| e.into_inner()) }
static MAIN: Mutex<Option<fn(&mut dyn Platform)>> = Mutex::new(None);
static BUSY: AtomicBool = AtomicBool::new(false);   // há um quadro na fila da thread principal

/// Enfileira os toques (fase: 0 início, 1 movimento, 2 fim, 3 cancelado) em coordenadas do buffer.
unsafe fn touches(view: Id, set: Id, phase: u8) {
    let all = msg!(set, "allObjects" -> Id);
    for i in 0..msg!(all, "count" -> usize) {
        let t = msg!(all, "objectAtIndex:" -> Id, i => usize);
        let p = msg!(t, "locationInView:" -> Point, view => Id);
        let mut s = sh();
        let (x, y) = (p.x * s.fb.0 as f64 / s.screen.0, p.y * s.fb.1 as f64 / s.screen.1);
        s.touches.push((t as usize, phase, x as f32, y as f32));
    }
}
extern "C" fn began(v: Id, _: Sel, set: Id, _: Id) { unsafe { touches(v, set, 0) } }
extern "C" fn moved(v: Id, _: Sel, set: Id, _: Id) { unsafe { touches(v, set, 1) } }
extern "C" fn ended(v: Id, _: Sel, set: Id, _: Id) { unsafe { touches(v, set, 2) } }
extern "C" fn cancelled(v: Id, _: Sel, set: Id, _: Id) { unsafe { touches(v, set, 3) } }
extern "C" fn layout(view: Id, sel: Sel) {
    #[repr(C)] struct Super { obj: Id, class: Id }
    unsafe {
        let sup: unsafe extern "C" fn(*const Super, Sel) = std::mem::transmute(objc_msgSendSuper as *const c_void);
        sup(&Super { obj: view, class: class("UIView\0") }, sel);
        let b = msg!(view, "bounds" -> Rect);
        if b.w <= 0.0 || b.h <= 0.0 { return }
        let (w, h) = (b.w.max(b.h), b.w.min(b.h));   // sempre paisagem
        let fb = (((FBH as f64 * w / h) as u32) & !1, FBH);
        let mut s = sh(); s.screen = (w, h);
        if s.fb != fb || s.layer == 0 { s.fb = fb; s.events.push(Event::Resize { w: fb.0, h: fb.1 }) }
        s.layer = msg!(view, "layer" -> Id) as usize;
    }
}
extern "C" fn active(_: Id, _: Sel, _: Id) { sh().events.push(Event::Focus(true)) }
extern "C" fn inactive(_: Id, _: Sel, _: Id) { sh().events.push(Event::Focus(false)) }

/// A cena conectou: cria janela + view em tela cheia e dispara a thread do jogo (uma vez).
extern "C" fn connect(this: Id, _: Sel, scene: Id, _: Id, _: Id) {
    unsafe {
        let win = msg!(msg!(class("UIWindow\0"), "alloc" -> Id), "initWithWindowScene:" -> Id, scene => Id);
        let vc = msg!(msg!(class("UIViewController\0"), "alloc" -> Id), "init" -> Id);
        let b = msg!(msg!(class("UIScreen\0"), "mainScreen" -> Id), "bounds" -> Rect);
        let view = msg!(msg!(class("RCView\0"), "alloc" -> Id), "initWithFrame:" -> Id, b => Rect);
        msg!(view, "setMultipleTouchEnabled:" -> (), true => bool);
        msg!(msg!(view, "layer" -> Id), "setMagnificationFilter:" -> (), nsstr("nearest\0") => Id);
        msg!(vc, "setView:" -> (), view => Id);
        msg!(win, "setRootViewController:" -> (), vc => Id);
        msg!(this, "setWindow:" -> (), win => Id);
        msg!(win, "makeKeyAndVisible" -> ());
    }
    if let Some(main) = MAIN.lock().unwrap().take() {
        std::thread::spawn(move || { enter_sandbox(); main(&mut Ios::new()); std::process::exit(0) });
    }
}
extern "C" fn window(_: Id, _: Sel) -> Id { WINDOW.load(SeqCst) }
extern "C" fn set_window(_: Id, _: Sel, w: Id) { WINDOW.store(unsafe { msg!(w, "retain" -> Id) }, SeqCst) }
static WINDOW: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

/// O bundle é só leitura: trabalha em Documents (saves, options.txt) com links para os dados do app.
fn enter_sandbox() {
    let Some(home) = std::env::var_os("HOME") else { return };
    let docs = std::path::Path::new(&home).join("Documents");
    let _ = std::fs::create_dir_all(&docs);
    if std::env::set_current_dir(&docs).is_err() { return }
    let Ok(exe) = std::env::current_exe() else { return };
    for d in ["assets", "mods"] {   // o caminho do bundle muda a cada instalação: refaz o link
        let _ = std::fs::remove_file(d);
        if let Some(src) = exe.parent().map(|p| p.join(d)).filter(|p| p.exists()) { let _ = std::os::unix::fs::symlink(src, d); }
    }
}

/// Ponto de entrada do binário no iOS (não retorna).
pub fn run(main: fn(&mut dyn Platform)) {
    *MAIN.lock().unwrap() = Some(main);
    unsafe {
        let add = |c: Id, s: &str, f: *const c_void, t: &str| { class_addMethod(c, sel_registerName(s.as_ptr()), f, t.as_ptr()); };
        let view = objc_allocateClassPair(class("UIView\0"), "RCView\0".as_ptr(), 0);
        for (s, f) in [("touchesBegan:withEvent:\0", began as *const c_void), ("touchesMoved:withEvent:\0", moved as *const c_void),
                       ("touchesEnded:withEvent:\0", ended as *const c_void), ("touchesCancelled:withEvent:\0", cancelled as *const c_void)] { add(view, s, f, "v@:@@\0") }
        add(view, "layoutSubviews\0", layout as *const c_void, "v@:\0");
        objc_registerClassPair(view);
        let scene = objc_allocateClassPair(class("UIResponder\0"), "RCScene\0".as_ptr(), 0);
        add(scene, "scene:willConnectToSession:options:\0", connect as *const c_void, "v@:@@@\0");
        add(scene, "sceneDidBecomeActive:\0", active as *const c_void, "v@:@\0");
        add(scene, "sceneWillResignActive:\0", inactive as *const c_void, "v@:@\0");
        add(scene, "window\0", window as *const c_void, "@@:\0");
        add(scene, "setWindow:\0", set_window as *const c_void, "v@:@\0");
        objc_registerClassPair(scene);
        let app = objc_allocateClassPair(class("UIResponder\0"), "RCApp\0".as_ptr(), 0);
        objc_registerClassPair(app);
        let pool = objc_autoreleasePoolPush();
        UIApplicationMain(0, std::ptr::null_mut(), std::ptr::null_mut(), nsstr("RCApp\0"));
        objc_autoreleasePoolPop(pool);
    }
}

extern "C" fn free_frame(info: Id, _: *const c_void, _: usize) { drop(unsafe { Box::from_raw(info as *mut Vec<u32>) }) }
/// Na thread principal.
extern "C" fn show(img: Id) {
    let layer = sh().layer as Id;
    unsafe { if !layer.is_null() { msg!(layer, "setContents:" -> (), img => Id) } CGImageRelease(img) }
    BUSY.store(false, SeqCst);
}

struct Ios { t0: Instant, ctl: Touches, last: Instant }
impl Ios { fn new() -> Self { Ios { t0: Instant::now(), ctl: Touches::default(), last: Instant::now() } } }
impl Platform for Ios {
    fn poll(&mut self) -> Vec<Event> {
        let (q, fb, mut ev) = { let mut s = sh(); (std::mem::take(&mut s.touches), s.fb, std::mem::take(&mut s.events)) };
        let now = self.now();
        for (id, phase, x, y) in q {
            match phase { 0 => self.ctl.down(id, x, y, fb, now), 1 => self.ctl.moved(id, x, y, fb), p => self.ctl.up(id, p == 3, now) }
        }
        self.ctl.tick(now);
        ev.append(&mut self.ctl.out); ev
    }
    fn now(&self) -> f64 { self.t0.elapsed().as_secs_f64() }
    fn grab(&mut self, on: bool) { self.ctl.grab(on) }
    fn has_cursor(&self) -> bool { true }
    fn overlay(&mut self) -> Vec<([f32; 4], u32)> { let fb = sh().fb; self.ctl.overlay(fb) }
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) {
        let n = (w * h) as usize;
        if n == 0 || px.len() < n || sh().layer == 0 || BUSY.swap(true, SeqCst) { return }
        let buf = Box::new(px[..n].to_vec());
        let data = buf.as_ptr() as *const c_void;
        unsafe {
            let data_provider = CGDataProviderCreateWithData(Box::into_raw(buf) as Id, data, n * 4, free_frame);
            let space = CGColorSpaceCreateDeviceRGB();
            // 8192 | 6 = 32 bits little-endian, alfa ignorado: 0xAARRGGBB direto
            let img = CGImageCreate(w as usize, h as usize, 8, 32, w as usize * 4, space, 8192 | 6, data_provider, std::ptr::null(), false, 0);
            CGColorSpaceRelease(space); CGDataProviderRelease(data_provider);
            if img.is_null() { BUSY.store(false, SeqCst) } else { dispatch_async_f(&_dispatch_main_q as *const u8 as *const c_void, img, show) }
        }
    }
    /// Segura em ~60 quadros/s (o que a tela mostra) para não gastar bateria.
    fn present(&mut self) {
        let step = Duration::from_micros(16_600);
        if let Some(d) = step.checked_sub(self.last.elapsed()) { std::thread::sleep(d) }
        self.last = Instant::now();
    }
}
