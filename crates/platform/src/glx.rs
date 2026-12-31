//! Contexto OpenGL no Linux/BSD via GLX, SEM linkar libGL/libX11 (dlopen em runtime; sem as libs = cai no soft).
//! Janela e entrada continuam no protocolo X11 direto (`x11.rs`); só o contexto usa Xlib, numa 2ª conexão, sobre o mesmo id de janela
//! (por isso a janela nasce com o visual que o GLX escolheu: `probe` antes, `make_current` depois). `RC_VSYNC=0|1` liga/desliga o vsync.
use std::ffi::{c_char, c_int, c_ulong, c_void, CString};

#[link(name = "dl")] extern "C" { fn dlopen(f: *const c_char, flag: c_int) -> *mut c_void; fn dlsym(h: *mut c_void, s: *const c_char) -> *mut c_void; }
#[repr(C)] struct VisualInfo { visual: *mut c_void, id: c_ulong, screen: c_int, depth: c_int }

unsafe fn sym<T: Copy>(h: *mut c_void, n: &str) -> Option<T> { let c = CString::new(n).ok()?; let p = dlsym(h, c.as_ptr()); if p.is_null() { None } else { Some(std::mem::transmute_copy(&p)) } }
unsafe fn open(names: &[&str]) -> Option<*mut c_void> { names.iter().find_map(|n| { let p = dlopen(CString::new(*n).ok()?.as_ptr(), 2); if p.is_null() { None } else { Some(p) } }) }

pub struct Glx { fences: std::cell::Cell<[usize; 2]>,
    dpy: *mut c_void, ctx: *mut c_void, gl: *mut c_void,
    make: unsafe extern "C" fn(*mut c_void, c_ulong, *mut c_void) -> c_int, swap_: unsafe extern "C" fn(*mut c_void, c_ulong),
    getproc: unsafe extern "C" fn(*const u8) -> *const c_void, destroy: unsafe extern "C" fn(*mut c_void, *mut c_void), close: unsafe extern "C" fn(*mut c_void) -> c_int,
    finish: unsafe extern "C" fn(),
    pub visual: u32, pub depth: u8, win: c_ulong,
}

impl Glx {
    /// Abre a 2ª conexão, escolhe o visual (RGBA, duplo buffer, depth 24) e cria o contexto. `None` = sem GLX (libs/driver ausentes).
    pub fn probe() -> Option<Glx> { unsafe {
        let (x, gl) = (open(&["libX11.so.6", "libX11.so"])?, open(&["libGL.so.1", "libGL.so"])?);
        let dpy = sym::<unsafe extern "C" fn(*const c_char) -> *mut c_void>(x, "XOpenDisplay")?(std::ptr::null());
        if dpy.is_null() { return None }
        let (close, free) = (sym(x, "XCloseDisplay")?, sym::<unsafe extern "C" fn(*mut c_void) -> c_int>(x, "XFree")?);
        let screen = sym::<unsafe extern "C" fn(*mut c_void) -> c_int>(x, "XDefaultScreen")?(dpy);
        let choose = sym::<unsafe extern "C" fn(*mut c_void, c_int, *const c_int) -> *mut VisualInfo>(gl, "glXChooseVisual")?;
        // MSAA: tenta as amostras pedidas (GLX_SAMPLE_BUFFERS 100000 / GLX_SAMPLES 100001), depois metade, ... e por fim sem MSAA
        let mut n = rc_core::settings::get().aa as c_int;
        let vi = loop {
            let at: [c_int; 9] = if n > 0 { [4, 12, 24, 5, 100000, 1, 100001, n, 0] } else { [4, 12, 24, 5, 0, 0, 0, 0, 0] };   // GLX_RGBA, GLX_DEPTH_SIZE 24, GLX_DOUBLEBUFFER
            let v = choose(dpy, screen, at.as_ptr());
            if !v.is_null() || n == 0 { break v }
            n = if n > 2 { n / 2 } else { 0 };
        };
        if vi.is_null() { return None }
        let (visual, depth) = ((*vi).id as u32, (*vi).depth as u8);
        let ctx = sym::<unsafe extern "C" fn(*mut c_void, *mut VisualInfo, *mut c_void, c_int) -> *mut c_void>(gl, "glXCreateContext")?(dpy, vi, std::ptr::null_mut(), 1);
        free(vi as *mut c_void);
        if ctx.is_null() { return None }
        Some(Glx { dpy, ctx, gl, make: sym(gl, "glXMakeCurrent")?, swap_: sym(gl, "glXSwapBuffers")?, getproc: sym(gl, "glXGetProcAddressARB")?,
            destroy: sym(gl, "glXDestroyContext")?, finish: sym(gl, "glFinish")?, fences: Default::default(), close, visual, depth, win: 0 })
    } }

    /// Torna o contexto corrente na janela `win` (o servidor já precisa conhecê-la: chame após um round-trip do protocolo).
    pub fn make_current(&mut self, win: c_ulong) -> bool { unsafe {
        if (self.make)(self.dpy, win, self.ctx) == 0 { return false }
        self.win = win;
        { let n = rc_core::settings::get().vsync as c_int;
            if let Some(f) = self.proc_("glXSwapIntervalEXT") { std::mem::transmute::<_, unsafe extern "C" fn(*mut c_void, c_ulong, c_int)>(f)(self.dpy, win, n) }
            else if let Some(f) = self.proc_("glXSwapIntervalSGI") { std::mem::transmute::<_, unsafe extern "C" fn(c_int) -> c_int>(f)(n); }
        }
        true
    } }
    fn proc_(&self, n: &str) -> Option<*const c_void> { let c = CString::new(n).ok()?; let p = unsafe { (self.getproc)(c.as_ptr() as *const u8) }; if p.is_null() { None } else { Some(p) } }
    pub fn proc(&self, n: &str) -> *const c_void { self.proc_(n).unwrap_or_else(|| unsafe { sym::<*const c_void>(self.gl, n).unwrap_or(std::ptr::null()) }) }
    /// Fila de no máximo 2 quadros na GPU (como o "render ahead" do Sodium): a CPU monta o próximo enquanto a GPU desenha,
    /// sem deixar o atraso de entrada crescer. Sem `ARB_sync`, volta ao `glFinish`.
    pub fn swap(&self) { unsafe {
        (self.swap_)(self.dpy, self.win);
        let (Some(fence), Some(wait), Some(del)) = (self.proc_("glFenceSync"), self.proc_("glClientWaitSync"), self.proc_("glDeleteSync")) else { return (self.finish)() };
        let fence = std::mem::transmute::<*const c_void, unsafe extern "C" fn(u32, u32) -> *const c_void>(fence)(0x9117, 0);
        if fence.is_null() { return (self.finish)() }
        let [a, b] = self.fences.get();
        self.fences.set([b, fence as usize]);
        if a != 0 {   // espera (até 1 s) o quadro de 2 atrás
            std::mem::transmute::<*const c_void, unsafe extern "C" fn(*const c_void, u32, u64) -> u32>(wait)(a as *const c_void, 1, 1_000_000_000);
            std::mem::transmute::<*const c_void, unsafe extern "C" fn(*const c_void)>(del)(a as *const c_void);
        }
    } }
}
impl Drop for Glx { fn drop(&mut self) { unsafe {
    if let Some(m) = sym::<unsafe extern "C" fn(*mut c_void, c_ulong, *mut c_void) -> c_int>(self.gl, "glXMakeCurrent") { m(self.dpy, 0, std::ptr::null_mut()); }
    (self.destroy)(self.dpy, self.ctx); (self.close)(self.dpy);
} } }
