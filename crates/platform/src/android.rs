//! Android em Rust puro via NativeActivity (sem Java/Kotlin). O SO chama `ANativeActivity_onCreate`
//! (gerado por `android_entry!`); o jogo roda numa thread própria e conversa com os callbacks por `SH`.
//! Janela: ANativeWindow com OpenGL ES 2 (EGL), Vulkan ou software, 480 linhas na proporção da tela, escalado pelo compositor). Entrada: AInputQueue.
//! Layouts conferidos contra ndk-sys 0.6 / native_activity.h. Build: cargo-apk (ver docs/PORTING.md).
use super::{gl_wanted, keys, touch::Touches, Event, Platform};
use std::{ffi::{c_char, c_int, c_void, CString}, io, sync::Mutex, time::Instant};

const FBH: u32 = 480;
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
    fn ANativeWindow_getWidth(w: P) -> i32;
    fn ANativeWindow_getHeight(w: P) -> i32;
    fn AMotionEvent_getPointerCount(ev: P) -> usize;
    fn AMotionEvent_getPointerId(ev: P, i: usize) -> i32;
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
    fn AKeyEvent_getMetaState(ev: P) -> i32;
    fn AMotionEvent_getAction(ev: P) -> i32;
    fn AMotionEvent_getX(ev: P, i: usize) -> f32;
    fn AMotionEvent_getY(ev: P, i: usize) -> f32;
    fn AAssetManager_open(m: P, name: *const c_char, mode: c_int) -> P;
    fn AAsset_getLength(a: P) -> i64;
    fn AAsset_read(a: P, buf: *mut c_void, n: usize) -> c_int;
    fn AAsset_close(a: P);
}

#[link(name = "EGL")] extern "C" {
    fn eglGetDisplay(d: P) -> P;
    fn eglInitialize(d: P, major: *mut i32, minor: *mut i32) -> u32;
    fn eglChooseConfig(d: P, attribs: *const i32, out: *mut P, n: i32, got: *mut i32) -> u32;
    fn eglGetConfigAttrib(d: P, c: P, attr: i32, v: *mut i32) -> u32;
    fn eglCreateContext(d: P, c: P, share: P, attribs: *const i32) -> P;
    fn eglCreateWindowSurface(d: P, c: P, win: P, attribs: *const i32) -> P;
    fn eglMakeCurrent(d: P, draw: P, read: P, ctx: P) -> u32;
    fn eglDestroySurface(d: P, s: P) -> u32;
    fn eglDestroyContext(d: P, c: P) -> u32;
    fn eglSwapBuffers(d: P, s: P) -> u32;
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
}
#[link(name = "dl")] extern "C" { fn dlopen(f: *const c_char, flag: c_int) -> P; fn dlsym(h: P, s: *const c_char) -> *const c_void; }

/// Contexto OpenGL ES 2; a superfície é refeita quando o Android recria a janela (o contexto e as texturas ficam).
struct Egl { dpy: P, cfg: P, ctx: P, surf: P, format: i32, gen: u32, lib: P }
impl Egl {
    unsafe fn new() -> Option<Egl> {
        let null = std::ptr::null_mut();
        let dpy = eglGetDisplay(null);
        if dpy.is_null() || eglInitialize(dpy, std::ptr::null_mut(), std::ptr::null_mut()) == 0 { return None }
        let (mut cfg, mut n) = (null, 0);
        for depth in [24, 16] {
            // renderizável ES2, janela, RGB 8 bits, profundidade
            let at = [0x3040, 4, 0x3033, 4, 0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3025, depth, 0x3038];
            if eglChooseConfig(dpy, at.as_ptr(), &mut cfg, 1, &mut n) != 0 && n > 0 { break }
        }
        if n == 0 { return None }
        let mut format = 0; eglGetConfigAttrib(dpy, cfg, 0x302E, &mut format);
        let ctx = eglCreateContext(dpy, cfg, null, [0x3098, 2, 0x3038].as_ptr());
        if ctx.is_null() { return None }
        Some(Egl { dpy, cfg, ctx, surf: null, format, gen: 0, lib: dlopen(b"libGLESv2.so\0".as_ptr() as *const c_char, 2) })
    }
    unsafe fn drop_surface(&mut self) {
        if self.surf.is_null() { return }
        let null = std::ptr::null_mut();
        eglMakeCurrent(self.dpy, null, null, null); eglDestroySurface(self.dpy, self.surf); self.surf = null;
    }
    unsafe fn sync(&mut self) {
        let s = sh();   // segura o Mutex: a janela não some no meio
        if s.window == 0 || s.gen == self.gen { return }
        self.drop_surface(); self.gen = s.gen;
        ANativeWindow_setBuffersGeometry(s.window as P, s.fb.0 as i32, s.fb.1 as i32, self.format);
        let surf = eglCreateWindowSurface(self.dpy, self.cfg, s.window as P, std::ptr::null());
        if !surf.is_null() && eglMakeCurrent(self.dpy, surf, surf, self.ctx) != 0 { self.surf = surf }
    }
}

/// Estado compartilhado UI-thread <-> thread do jogo. Todos os ponteiros como usize (0 = ausente).
struct Shared { window: usize, queue: usize, queue_new: bool, assets: usize, screen: (f32, f32), fb: (u32, u32), gen: u32, events: Vec<Event> }
static SH: Mutex<Shared> = Mutex::new(Shared { window: 0, queue: 0, queue_new: false, assets: 0, screen: (854.0, 480.0), fb: (854, FBH), gen: 0, events: Vec::new() });
fn sh() -> std::sync::MutexGuard<'static, Shared> { SH.lock().unwrap_or_else(|e| e.into_inner()) }

extern "C" fn win_created(_: *mut Activity, w: P) {
    let (a, b) = unsafe { (ANativeWindow_getWidth(w), ANativeWindow_getHeight(w)) };   // tamanho real, antes de mudar o buffer
    let (sw, hh) = (a.max(b).max(1) as f32, a.min(b).max(1) as f32);                  // sempre paisagem
    let fw = ((FBH as f32 * sw / hh) as u32) & !1;
    unsafe { ANativeWindow_setBuffersGeometry(w, fw as i32, FBH as i32, 1) };   // 1 = RGBA_8888
    let mut s = sh(); s.window = w as usize; s.screen = (sw, hh); s.fb = (fw, FBH); s.gen += 1;
    s.events.push(Event::Resize { w: fw, h: FBH }); s.events.push(Event::Focus(true));
}
extern "C" fn win_destroyed(_: *mut Activity, _: P) { let mut s = sh(); s.window = 0; s.events.push(Event::Focus(false)) }   // o Mutex espera um blit em curso terminar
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
    super::jni::init((*a).vm, (*a).clazz);
    let dir = std::ffi::CStr::from_ptr((*a).internal).to_string_lossy().into_owned();
    let a = a as usize;
    std::thread::spawn(move || { let mut p = Android::new(); extract(&p, std::path::Path::new(&dir)); p.init_gfx(); main(&mut p); p.close_gfx(); unsafe { ANativeActivity_finish(a as *mut Activity) } });
}

/// Gera o ponto de entrada que o SO procura na .so: `rc_platform::android_entry!(minha_fn);`
#[macro_export] macro_rules! android_entry { ($f:path) => {
    #[no_mangle] pub unsafe extern "C" fn ANativeActivity_onCreate(a: *mut core::ffi::c_void, _s: *mut core::ffi::c_void, _n: usize) { $crate::android::start(a, $f) }
} }

/// O jogo lê arquivos com `std::fs` e grava saves relativos: copia os assets do APK para a pasta privada
/// do app (só quando `filelist.txt` muda) e entra nela.
fn extract(p: &Android, dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(dir);
    if std::env::set_current_dir(dir).is_err() { return }
    let Ok(list) = p.asset("filelist.txt") else { return };
    if std::fs::read("filelist.txt").is_ok_and(|old| old == list) { return }
    let mut ok = true;
    for f in String::from_utf8_lossy(&list).lines().filter(|l| !l.starts_with('#')) {
        let f = std::path::Path::new(f);
        if let Some(d) = f.parent() { let _ = std::fs::create_dir_all(d); }
        ok &= f.to_str().and_then(|n| p.asset(n).ok()).is_some_and(|b| std::fs::write(f, b).is_ok());
    }
    if ok { let _ = std::fs::write("filelist.txt", list); }
}

pub struct Android { t0: Instant, looper: P, ctl: Touches, egl: Option<Egl>, vk_gen: u32 }
impl Android {
    fn new() -> Self { Android { t0: Instant::now(), looper: unsafe { ALooper_prepare(1) }, ctl: Touches::default(), egl: None, vk_gen: 0 } }
    fn t(&self) -> f64 { self.t0.elapsed().as_secs_f64() }
    /// Espera a primeira janela e, se a opção Gráficos pedir GL (padrão), cria o contexto. Senão: Vulkan ou software.
    fn init_gfx(&mut self) {
        for _ in 0..500 {
            if sh().window != 0 { break }
            unsafe { ALooper_pollAll(10, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()); }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if gl_wanted() { unsafe { self.egl = Egl::new(); if let Some(e) = &mut self.egl { e.sync() } } }
    }
    fn close_gfx(&mut self) {
        if let Some(mut e) = self.egl.take() { unsafe { e.drop_surface(); eglDestroyContext(e.dpy, e.ctx); } }
    }
    fn asset(&self, p: &str) -> io::Result<Vec<u8>> {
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
    /// Retorna "tratado" (false deixa o SO cuidar, ex.: teclas de volume).
    fn input(&mut self, ev: P) -> bool {
        let (screen, fb) = { let s = sh(); (s.screen, s.fb) };
        unsafe {
            if AInputEvent_getType(ev) == 1 {
                let raw = AKeyEvent_getKeyCode(ev);
                let (code, down) = (keys::from_android(raw), AKeyEvent_getAction(ev) == 0);
                let ch = keys::android_char(raw, AKeyEvent_getMetaState(ev) & 1 != 0).filter(|_| down);
                if code == 0 && ch.is_none() { return false }
                if code != 0 { self.ctl.out.push(Event::Key { code, down }) }
                if let Some(c) = ch { self.ctl.out.push(Event::Char(c)) }
                return true;
            }
            let at = |i: usize| (AMotionEvent_getPointerId(ev, i), AMotionEvent_getX(ev, i) * fb.0 as f32 / screen.0, AMotionEvent_getY(ev, i) * fb.1 as f32 / screen.1);
            let action = AMotionEvent_getAction(ev);
            let index = ((action >> 8) & 0xff) as usize;
            match action & 0xff {
                0 | 5 => { let (id, x, y) = at(index); self.ctl.down(id as usize, x, y, fb, self.t()) }
                2 => for i in 0..AMotionEvent_getPointerCount(ev) { let (id, x, y) = at(i); self.ctl.moved(id as usize, x, y, fb) },
                1 | 6 => { let id = at(index).0; self.ctl.up(id as usize, false, self.t()) }
                3 => self.ctl.cancel_all(),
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
        self.ctl.tick(self.t());
        if sh().window == 0 { std::thread::sleep(std::time::Duration::from_millis(50)) }   // em segundo plano: não gasta bateria
        let mut v = std::mem::take(&mut sh().events); v.append(&mut self.ctl.out); v
    }
    fn grab(&mut self, on: bool) { self.ctl.grab(on) }
    fn has_cursor(&self) -> bool { true }
    fn overlay(&mut self) -> Vec<([f32; 4], u32)> {
        let fb = sh().fb; self.ctl.overlay(fb)
    }
    fn present(&mut self) {
        if let Some(e) = &mut self.egl { unsafe { e.sync(); if !e.surf.is_null() && sh().window != 0 { eglSwapBuffers(e.dpy, e.surf); } } }
    }
    fn gl_ready(&self) -> bool { self.egl.as_ref().is_some_and(|e| !e.surf.is_null()) }
    fn gl_proc(&self, name: &str) -> *const c_void {
        let (Some(e), Ok(n)) = (&self.egl, CString::new(name)) else { return std::ptr::null() };
        let p = if e.lib.is_null() { std::ptr::null() } else { unsafe { dlsym(e.lib, n.as_ptr()) } };
        if p.is_null() { unsafe { eglGetProcAddress(n.as_ptr()) } } else { p }
    }
    fn vk_exts(&self) -> &'static [&'static str] { &["VK_KHR_surface", "VK_KHR_android_surface"] }
    fn vk_surface(&mut self, instance: usize, gipa: *const c_void) -> u64 {
        #[repr(C)] struct Info { st: u32, next: *const c_void, flags: u32, window: usize }
        let s = sh(); if s.window == 0 || gipa.is_null() { return 0 }
        unsafe {
            let gipa: extern "system" fn(usize, *const c_char) -> *const c_void = std::mem::transmute(gipa);
            let f = gipa(instance, b"vkCreateAndroidSurfaceKHR\0".as_ptr() as *const c_char);
            if f.is_null() { return 0 }
            let create: extern "system" fn(usize, *const Info, *const c_void, *mut u64) -> i32 = std::mem::transmute(f);
            let info = Info { st: 1000008000, next: std::ptr::null(), flags: 0, window: s.window };
            let mut surf = 0;
            if create(instance, &info, std::ptr::null(), &mut surf) != 0 { return 0 }
            self.vk_gen = s.gen; surf
        }
    }
    fn surface_changed(&mut self) -> bool { let s = sh(); self.vk_gen != 0 && s.window != 0 && s.gen != self.vk_gen }
    fn now(&self) -> f64 { self.t() }
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) {
        if px.len() < (w * h) as usize { return }
        if let Some(mut e) = self.egl.take() { unsafe { e.drop_surface(); eglDestroyContext(e.dpy, e.ctx); } }
        let s = sh(); if s.window == 0 { return }
        unsafe {
            ANativeWindow_setBuffersGeometry(s.window as P, s.fb.0 as i32, s.fb.1 as i32, 1);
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
        self.asset(p)
    }
}
