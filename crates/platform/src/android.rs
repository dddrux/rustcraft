//! Android em Rust puro via NativeActivity (sem Java/Kotlin). O SO chama `ANativeActivity_onCreate`
//! (gerado por `android_entry!`); o jogo roda numa thread própria e conversa com os callbacks por `SH`.
//! Janela: ANativeWindow (software, buffer fixo 854x480 escalado pelo compositor). Entrada: AInputQueue.
//! Layouts conferidos contra ndk-sys 0.6 / native_activity.h. Build: cargo-apk (ver docs/PORTING.md).
use super::{keys, Event, Platform};
use std::{ffi::{c_char, c_int, c_void, CString}, io, sync::Mutex, time::Instant};

pub const FB: (u32, u32) = (854, 480);
type P = *mut c_void;
#[repr(C)] struct Callbacks { on_start: usize, on_resume: usize, on_save: usize, on_pause: usize, on_stop: usize, on_destroy: usize, on_focus: usize,
    on_win_created: usize, on_win_resized: usize, on_win_redraw: usize, on_win_destroyed: usize, on_input_created: usize, on_input_destroyed: usize,
    on_content_rect: usize, on_config: usize, on_low_mem: usize }
#[repr(C)] struct Activity { callbacks: *mut Callbacks, vm: P, env: P, clazz: P, internal: *const c_char, external: *const c_char, sdk: i32, instance: P, assets: P, obb: *const c_char }
#[repr(C)] struct WinBuf { w: i32, h: i32, stride: i32, format: i32, bits: *mut c_void, reserved: [u32; 6] }

#[link(name = "android")] extern "C" {
    fn ANativeActivity_finish(a: *mut Activity);
    fn ANativeWindow_setBuffersGeometry(w: P, width: i32, height: i32, format: i32) -> i32;
    fn ANativeWindow_lock(w: P, out: *mut WinBuf, dirty: P) -> i32;
    fn ANativeWindow_unlockAndPost(w: P) -> i32;
    fn ALooper_prepare(opts: c_int) -> P;
    fn ALooper_pollAll(timeout_ms: c_int, fd: *mut c_int, ev: *mut c_int, data: *mut P) -> c_int;
    fn AInputQueue_attachLooper(q: P, looper: P, ident: c_int, cb: P, data: P);
    fn AInputQueue_detachLooper(q: P);
    fn AInputQueue_getEvent(q: P, ev: *mut P) -> i32;
    fn AInputQueue_preDispatchEvent(q: P, ev: P) -> i32;
    fn AInputQueue_finishEvent(q: P, ev: P, handled: c_int);
    fn AInputEvent_getType(ev: P) -> i32;
    fn AKeyEvent_getKeyCode(ev: P) -> i32;
    fn AKeyEvent_getAction(ev: P) -> i32;
    fn AMotionEvent_getAction(ev: P) -> i32;
    fn AMotionEvent_getX(ev: P, i: usize) -> f32;
    fn AMotionEvent_getY(ev: P, i: usize) -> f32;
    fn AAssetManager_open(m: P, name: *const c_char, mode: c_int) -> P;
    fn AAsset_getLength(a: P) -> i64;
    fn AAsset_read(a: P, buf: *mut c_void, n: usize) -> c_int;
    fn AAsset_close(a: P);
}

/// Estado compartilhado UI-thread <-> thread do jogo. Todos os ponteiros como usize (0 = ausente).
struct Shared { window: usize, queue: usize, queue_new: bool, assets: usize, events: Vec<Event> }
static SH: Mutex<Shared> = Mutex::new(Shared { window: 0, queue: 0, queue_new: false, assets: 0, events: Vec::new() });
fn sh() -> std::sync::MutexGuard<'static, Shared> { SH.lock().unwrap_or_else(|e| e.into_inner()) }

extern "C" fn win_created(_: *mut Activity, w: P) {
    unsafe { ANativeWindow_setBuffersGeometry(w, FB.0 as i32, FB.1 as i32, 1) };   // 1 = RGBA_8888
    let mut s = sh(); s.window = w as usize; s.events.push(Event::Resize { w: FB.0, h: FB.1 });
}
extern "C" fn win_destroyed(_: *mut Activity, _: P) { sh().window = 0 }            // o Mutex espera um blit em curso terminar
extern "C" fn input_created(_: *mut Activity, q: P) { let mut s = sh(); s.queue = q as usize; s.queue_new = true }
extern "C" fn input_destroyed(_: *mut Activity, q: P) { unsafe { AInputQueue_detachLooper(q) }; let mut s = sh(); s.queue = 0; s.queue_new = false }
extern "C" fn destroyed(_: *mut Activity) { sh().events.push(Event::Quit) }

/// Chamado por `android_entry!` (UI thread): registra callbacks e dispara a thread do jogo.
pub unsafe fn start(act: P, main: fn(&mut dyn Platform)) {
    let a = act as *mut Activity;
    let cb = &mut *(*a).callbacks;
    cb.on_win_created = win_created as *const () as usize; cb.on_win_destroyed = win_destroyed as *const () as usize;
    cb.on_input_created = input_created as *const () as usize; cb.on_input_destroyed = input_destroyed as *const () as usize; cb.on_destroy = destroyed as *const () as usize;
    sh().assets = (*a).assets as usize;
    let a = a as usize;
    std::thread::spawn(move || { let mut p = Android::new(); main(&mut p); unsafe { ANativeActivity_finish(a as *mut Activity) } });
}

/// Gera o ponto de entrada que o SO procura na .so: `rc_platform::android_entry!(minha_fn);`
#[macro_export] macro_rules! android_entry { ($f:path) => {
    #[no_mangle] pub unsafe extern "C" fn ANativeActivity_onCreate(a: *mut core::ffi::c_void, _s: *mut core::ffi::c_void, _n: usize) { $crate::android::start(a, $f) }
} }

/// Toque: arrastar = olhar · toque curto = botão direito (colocar) · segurar parado = botão esquerdo (quebrar).
struct Touch { x: f32, y: f32, t0: f64, dist: f32, hold: bool }
pub struct Android { t0: Instant, looper: P, touch: Option<Touch>, out: Vec<Event> }
impl Android {
    fn new() -> Self { Android { t0: Instant::now(), looper: unsafe { ALooper_prepare(1) }, touch: None, out: vec![] } }
    fn t(&self) -> f64 { self.t0.elapsed().as_secs_f64() }
    /// Retorna "tratado" (false deixa o SO cuidar, ex.: teclas de volume).
    fn input(&mut self, ev: P) -> bool {
        unsafe {
            if AInputEvent_getType(ev) == 1 {
                let code = keys::from_android(AKeyEvent_getKeyCode(ev));
                if code == 0 { return false }
                self.out.push(Event::Key { code, down: AKeyEvent_getAction(ev) == 0 }); return true;
            }
            let (x, y, now) = (AMotionEvent_getX(ev, 0), AMotionEvent_getY(ev, 0), self.t());
            match AMotionEvent_getAction(ev) & 0xff {
                0 => self.touch = Some(Touch { x, y, t0: now, dist: 0.0, hold: false }),
                2 => if let Some(t) = &mut self.touch {
                    let (dx, dy) = (x - t.x, y - t.y); t.dist += dx.abs() + dy.abs(); t.x = x; t.y = y;
                    self.out.push(Event::MouseMove { dx, dy });
                },
                1 | 3 => if let Some(t) = self.touch.take() {
                    if t.hold { self.out.push(Event::Button { btn: 0, down: false }) }
                    else if t.dist < 20.0 && now - t.t0 < 0.25 { for d in [true, false] { self.out.push(Event::Button { btn: 1, down: d }) } }
                },
                _ => {}
            }
            true
        }
    }
}
impl Platform for Android {
    fn poll(&mut self) -> Vec<Event> {
        let q = { let mut s = sh(); if s.queue_new { s.queue_new = false; unsafe { AInputQueue_attachLooper(s.queue as P, self.looper, 3, std::ptr::null_mut(), std::ptr::null_mut()) } } s.queue };
        unsafe {
            ALooper_pollAll(0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
            while q != 0 {
                let mut ev: P = std::ptr::null_mut();
                if AInputQueue_getEvent(q as P, &mut ev) < 0 { break }
                if AInputQueue_preDispatchEvent(q as P, ev) != 0 { continue }
                let handled = self.input(ev);
                AInputQueue_finishEvent(q as P, ev, handled as c_int);
            }
        }
        let now = self.t();
        if let Some(t) = &mut self.touch { if !t.hold && t.dist < 20.0 && now - t.t0 > 0.3 { t.hold = true; self.out.push(Event::Button { btn: 0, down: true }) } }
        let mut v = std::mem::take(&mut sh().events); v.append(&mut self.out); v
    }
    fn now(&self) -> f64 { self.t() }
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) {
        if px.len() < (w * h) as usize { return }
        let s = sh(); if s.window == 0 { return }
        unsafe {
            let mut b: WinBuf = std::mem::zeroed();
            if ANativeWindow_lock(s.window as P, &mut b, std::ptr::null_mut()) < 0 { return }
            let dst = std::slice::from_raw_parts_mut(b.bits as *mut u32, (b.stride * b.h) as usize);
            for y in 0..h.min(b.h as u32) as usize {
                for x in 0..w.min(b.w as u32) as usize {
                    let p = px[y * w as usize + x];                        // 0xAARRGGBB -> bytes R,G,B,A (RGBA_8888)
                    dst[y * b.stride as usize + x] = (p & 0xff00_ff00) | ((p & 0xff) << 16) | ((p >> 16) & 0xff);
                }
            }
            ANativeWindow_unlockAndPost(s.window as P);
        }
    }
    /// Arquivo normal primeiro; senão, asset do APK.
    fn read(&self, p: &str) -> io::Result<Vec<u8>> {
        if let Ok(b) = std::fs::read(p) { return Ok(b) }
        let (m, name) = (sh().assets, CString::new(p).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?);
        unsafe {
            let a = AAssetManager_open(m as P, name.as_ptr(), 3);          // 3 = AASSET_MODE_BUFFER
            if a.is_null() { return Err(io::Error::new(io::ErrorKind::NotFound, p.to_string())) }
            let mut v = vec![0u8; AAsset_getLength(a) as usize];
            let n = AAsset_read(a, v.as_mut_ptr() as *mut c_void, v.len()); AAsset_close(a);
            if n < 0 { return Err(io::Error::new(io::ErrorKind::Other, "AAsset_read")) }
            v.truncate(n as usize); Ok(v)
        }
    }
}
