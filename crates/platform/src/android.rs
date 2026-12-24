//! Android em Rust puro via NativeActivity (sem Java/Kotlin). O SO chama `ANativeActivity_onCreate`
//! (gerado por `android_entry!`); o jogo roda numa thread própria e conversa com os callbacks por `SH`.
//! Janela: ANativeWindow com OpenGL ES 2 (EGL), Vulkan ou software, 480 linhas na proporção da tela, escalado pelo compositor). Entrada: AInputQueue.
//! Layouts conferidos contra ndk-sys 0.6 / native_activity.h. Build: cargo-apk (ver docs/PORTING.md).
use super::{gl_wanted, keys, Event, Platform};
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

/// Botões: (rótulo, x, y, raio, ação). x negativo = a partir da direita; y negativo = a partir de baixo;
/// x em `MID` +- n = a partir do centro. Coordenadas do buffer (480 linhas).
#[derive(Clone, Copy, PartialEq)] enum Act { Key(u32), Toggle(u32), Mouse(u8), Scroll(i32) }
const MID: i32 = 10000;
const GAME: [(&str, i32, i32, i32, Act); 10] = [
    ("PULA", -62, -76, 40, Act::Key(keys::SPACE)), ("QUEBRA", -158, -62, 36, Act::Mouse(0)),
    ("COLOCA", -62, -176, 36, Act::Mouse(1)), ("AGACHA", -154, -150, 30, Act::Toggle(keys::SHIFT)),
    ("MENU", -34, 34, 26, Act::Key(keys::ESC)), ("INV", -94, 34, 26, Act::Key(69)), ("CAM", -154, 34, 26, Act::Key(116)),
    ("<", MID - 34, 34, 24, Act::Scroll(1)), (">", MID + 34, 34, 24, Act::Scroll(-1)),
    ("SOLTA", -214, 34, 26, Act::Key(81)),
];
const UI: [(&str, i32, i32, i32, Act); 1] = [("X", -30, 30, 24, Act::Key(keys::ESC))];
const STICK: (i32, i32, i32) = (100, -118, 68);
const WASD: [u32; 4] = [87, 65, 83, 68];
fn place(x: i32, y: i32, fb: (u32, u32)) -> (f32, f32) {
    let (w, h) = (fb.0 as i32, fb.1 as i32);
    let x = if x > MID / 2 { w / 2 + x - MID } else if x < 0 { w + x } else { x };
    (x as f32, if y < 0 { (h + y) as f32 } else { y as f32 })
}

/// Fora dos botões: arrastar = olhar · toque curto = colocar · segurar parado = quebrar.
/// Com a câmera solta (menus, inventário) o dedo é o ponteiro.
#[derive(Clone, Copy, PartialEq)] enum Role { Stick, Btn(Act), Look, Pointer }
struct Touch { id: i32, role: Role, x: f32, y: f32, t0: f64, dist: f32, hold: bool }
pub struct Android { t0: Instant, looper: P, touches: Vec<Touch>, out: Vec<Event>, grabbed: bool, wasd: [bool; 4], stick: (f32, f32), toggled: bool, egl: Option<Egl>, vk_gen: u32 }
impl Android {
    fn new() -> Self { Android { t0: Instant::now(), looper: unsafe { ALooper_prepare(1) }, touches: vec![], out: vec![], grabbed: false, wasd: [false; 4], stick: (0.0, 0.0), toggled: false, egl: None, vk_gen: 0 } }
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
    fn set_wasd(&mut self, want: [bool; 4]) {
        for i in 0..4 { if want[i] != self.wasd[i] { self.out.push(Event::Key { code: WASD[i], down: want[i] }) } }
        self.wasd = want;
    }
    fn move_stick(&mut self, x: f32, y: f32, fb: (u32, u32)) {
        let (cx, cy) = place(STICK.0, STICK.1, fb);
        let (mut dx, mut dy, r) = (x - cx, y - cy, STICK.2 as f32);
        let len = (dx * dx + dy * dy).sqrt();
        if len > r { dx *= r / len; dy *= r / len }
        self.stick = (dx, dy);
        let z = r * 0.35;   // zona morta; diagonais ligam duas teclas
        self.set_wasd([dy < -z, dx < -z, dy > z, dx > z]);
    }
    fn down(&mut self, id: i32, x: f32, y: f32, fb: (u32, u32)) {
        let hit = |b: &&(&str, i32, i32, i32, Act)| { let (bx, by) = place(b.1, b.2, fb); (x - bx).hypot(y - by) <= b.3 as f32 * 1.15 };
        let buttons: &[(&str, i32, i32, i32, Act)] = if self.grabbed { &GAME } else { &UI };
        let role = if let Some(b) = buttons.iter().find(hit) {
            match b.4 {
                Act::Key(code) => self.out.push(Event::Key { code, down: true }),
                Act::Toggle(code) => { self.toggled = !self.toggled; self.out.push(Event::Key { code, down: self.toggled }) }
                Act::Mouse(btn) => self.out.push(Event::Button { btn, down: true }),
                Act::Scroll(d) => self.out.push(Event::Scroll(d)),
            }
            Role::Btn(b.4)
        } else if !self.grabbed {
            if self.touches.iter().any(|t| t.role == Role::Pointer) { return }
            self.out.push(Event::MousePos { x, y }); self.out.push(Event::Button { btn: 0, down: true });
            Role::Pointer
        } else if x < fb.0 as f32 * 0.4 && y > fb.1 as f32 * 0.4 && !self.touches.iter().any(|t| t.role == Role::Stick) {
            self.move_stick(x, y, fb); Role::Stick
        } else { Role::Look };
        self.touches.push(Touch { id, role, x, y, t0: self.t(), dist: 0.0, hold: false });
    }
    fn moved(&mut self, id: i32, x: f32, y: f32, fb: (u32, u32)) {
        let Some(t) = self.touches.iter_mut().find(|t| t.id == id) else { return };
        let (dx, dy, role) = (x - t.x, y - t.y, t.role); t.x = x; t.y = y; t.dist += dx.abs() + dy.abs();
        if dx == 0.0 && dy == 0.0 { return }
        match role {
            Role::Stick => self.move_stick(x, y, fb),
            Role::Pointer => self.out.push(Event::MousePos { x, y }),
            _ => if self.grabbed { self.out.push(Event::MouseMove { dx: dx * 1.5, dy: dy * 1.5 }) },
        }
    }
    fn up(&mut self, i: usize, cancel: bool) {
        let t = self.touches.remove(i);
        match t.role {
            Role::Stick => { self.set_wasd([false; 4]); self.stick = (0.0, 0.0) }
            Role::Btn(Act::Key(code)) => self.out.push(Event::Key { code, down: false }),
            Role::Btn(Act::Mouse(btn)) => self.out.push(Event::Button { btn, down: false }),
            Role::Btn(_) => {}
            Role::Pointer => self.out.push(Event::Button { btn: 0, down: false }),
            Role::Look => {
                if t.hold { self.out.push(Event::Button { btn: 0, down: false }) }
                else if !cancel && t.dist < 12.0 && self.t() - t.t0 < 0.25 { for d in [true, false] { self.out.push(Event::Button { btn: 1, down: d }) } }
            }
        }
    }
    /// Retorna "tratado" (false deixa o SO cuidar, ex.: teclas de volume).
    fn input(&mut self, ev: P) -> bool {
        let (screen, fb) = { let s = sh(); (s.screen, s.fb) };
        unsafe {
            if AInputEvent_getType(ev) == 1 {
                let code = keys::from_android(AKeyEvent_getKeyCode(ev));
                if code == 0 { return false }
                self.out.push(Event::Key { code, down: AKeyEvent_getAction(ev) == 0 }); return true;
            }
            let at = |i: usize| (AMotionEvent_getPointerId(ev, i), AMotionEvent_getX(ev, i) * fb.0 as f32 / screen.0, AMotionEvent_getY(ev, i) * fb.1 as f32 / screen.1);
            let action = AMotionEvent_getAction(ev);
            let index = ((action >> 8) & 0xff) as usize;
            match action & 0xff {
                0 | 5 => { let (id, x, y) = at(index); self.down(id, x, y, fb) }
                2 => for i in 0..AMotionEvent_getPointerCount(ev) { let (id, x, y) = at(i); self.moved(id, x, y, fb) },
                1 | 6 => { let id = at(index).0; if let Some(i) = self.touches.iter().position(|t| t.id == id) { self.up(i, false) } }
                3 => while !self.touches.is_empty() { self.up(0, true) },
                _ => {}
            }
            true
        }
    }
    /// Controles como retângulos (o jogo desenha com o backend ativo).
    fn controls(&self, c: &mut Canvas, fb: (u32, u32)) {
        let buttons: &[(&str, i32, i32, i32, Act)] = if self.grabbed { &GAME } else { &UI };
        for b in buttons {
            let (x, y) = place(b.1, b.2, fb);
            let on = self.touches.iter().any(|t| t.role == Role::Btn(b.4)) || (self.toggled && matches!(b.4, Act::Toggle(_)));
            c.disc(x, y, b.3 as f32, if on { 150 } else { 80 });
            c.text(b.0, x, y);
        }
        if self.grabbed {
            let (x, y) = place(STICK.0, STICK.1, fb);
            c.disc(x, y, STICK.2 as f32, 60);
            c.disc(x + self.stick.0, y + self.stick.1, 28.0, 140);
        }
    }
}

#[derive(Default)] struct Canvas(Vec<([f32; 4], u32)>);
impl Canvas {
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: u32) { if x1 > x0 { self.0.push(([x0, y0, x1, y1], c)) } }
    fn disc(&mut self, cx: f32, cy: f32, r: f32, a: u32) {
        let mut y = -r;
        while y < r {
            let m = y + 1.5;
            let out = (r * r - m * m).max(0.0).sqrt();
            let inn = ((r - 2.0) * (r - 2.0) - m * m).max(0.0).sqrt();
            let (y0, y1) = (cy + y, cy + y + 3.0);
            if inn > 0.0 {
                self.rect(cx - inn, y0, cx + inn, y1, a);                                  // miolo escuro
                self.rect(cx - out, y0, cx - inn, y1, 0xffff_ff00 | a); self.rect(cx + inn, y0, cx + out, y1, 0xffff_ff00 | a);   // borda
            } else { self.rect(cx - out, y0, cx + out, y1, 0xffff_ff00 | a) }
            y += 3.0;
        }
    }
    fn text(&mut self, s: &str, cx: f32, cy: f32) {
        const K: i32 = 2;
        let mut x0 = cx as i32 - (s.len() as i32 * 4 - 1) * K / 2;
        for ch in s.bytes() {
            let g: u16 = match ch {   // fonte 3x5, linha de cima nos bits altos
                b'A' => 0o25755, b'B' => 0o65656, b'C' => 0o34443, b'E' => 0o74647, b'G' => 0o34553, b'H' => 0o55755,
                b'I' => 0o72227, b'L' => 0o44447, b'M' => 0o57755, b'N' => 0o65555, b'O' => 0o25552, b'P' => 0o65644,
                b'Q' => 0o25563, b'R' => 0o65655, b'S' => 0o34216, b'T' => 0o72222, b'U' => 0o55557, b'V' => 0o55552,
                b'X' => 0o55255, b'<' => 0o12421, b'>' => 0o42124, _ => 0,
            };
            for row in 0..5 { for col in 0..3 { if g >> (14 - row * 3 - col) & 1 == 1 {
                let (x, y) = ((x0 + col * K) as f32, (cy as i32 - 5 + row * K) as f32);
                self.rect(x, y, x + K as f32, y + K as f32, 0xffff_ffe6);
            } } }
            x0 += 4 * K;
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
        if self.grabbed {
            for t in &mut self.touches {
                if t.role == Role::Look && !t.hold && t.dist < 12.0 && now - t.t0 > 0.3 { t.hold = true; self.out.push(Event::Button { btn: 0, down: true }) }
            }
        }
        if sh().window == 0 { std::thread::sleep(std::time::Duration::from_millis(50)) }   // em segundo plano: não gasta bateria
        let mut v = std::mem::take(&mut sh().events); v.append(&mut self.out); v
    }
    fn grab(&mut self, on: bool) {
        while !self.touches.is_empty() { self.up(0, true) }
        if self.toggled { self.toggled = false; self.out.push(Event::Key { code: keys::SHIFT, down: false }) }
        self.grabbed = on;
    }
    fn has_cursor(&self) -> bool { true }
    fn overlay(&mut self) -> Vec<([f32; 4], u32)> {
        let fb = sh().fb; let mut c = Canvas::default(); self.controls(&mut c, fb); c.0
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
