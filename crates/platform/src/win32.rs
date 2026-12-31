//! Janela Win32 em Rust puro: FFI declarada à mão (user32/gdi32/kernel32), sem crates.
//! Código neutro de tecla = Virtual-Key, então a tradução é direta.
use super::{frame::{self, Hit, BAR, BTN, EDGE}, gamepad::{Pad, PadState}, Event, Platform};
use std::{cell::{Cell, RefCell}, ffi::c_void, io, time::Instant};

type Hwnd = isize;
#[repr(C)] struct WndClass { style: u32, proc_: unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize, cls_extra: i32, wnd_extra: i32,
    inst: isize, icon: isize, cursor: isize, bg: isize, menu: *const u16, name: *const u16 }
#[repr(C)] struct Msg { hwnd: Hwnd, msg: u32, wp: usize, lp: isize, time: u32, pt: [i32; 2] }
#[repr(C)] struct Rect { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] struct BmiHeader { size: u32, w: i32, h: i32, planes: u16, bpp: u16, comp: u32, size_img: u32, xppm: i32, yppm: i32, used: u32, important: u32 }

#[link(name = "user32")] extern "system" {
    fn RegisterClassW(c: *const WndClass) -> u16;
    fn LoadIconW(inst: isize, id: usize) -> isize;
    fn CreateWindowExW(ex: u32, cls: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Hwnd, menu: isize, inst: isize, param: *mut c_void) -> Hwnd;
    fn DefWindowProcW(h: Hwnd, m: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, h: Hwnd, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(m: *const Msg) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn GetDC(h: Hwnd) -> isize;
    fn ReleaseDC(h: Hwnd, dc: isize) -> i32;
    fn DestroyWindow(h: Hwnd) -> i32;
    fn LoadCursorW(inst: isize, name: usize) -> isize;
    fn SetWindowLongW(h: Hwnd, i: i32, v: i32) -> i32;
    fn SetWindowPos(h: Hwnd, after: Hwnd, x: i32, y: i32, w: i32, h2: i32, flags: u32) -> i32;
    fn GetSystemMetrics(i: i32) -> i32;
    fn GetParent(h: Hwnd) -> Hwnd;
    fn GetWindow(h: Hwnd, cmd: u32) -> Hwnd;
    fn GetClientRect(h: Hwnd, r: *mut Rect) -> i32;
    fn GetWindowRect(h: Hwnd, r: *mut Rect) -> i32;
    fn ScreenToClient(h: Hwnd, p: *mut [i32; 2]) -> i32;
    fn MoveWindow(h: Hwnd, x: i32, y: i32, w: i32, h2: i32, repaint: i32) -> i32;
    fn InvalidateRect(h: Hwnd, r: *const Rect, erase: i32) -> i32;
    fn BeginPaint(h: Hwnd, ps: *mut [u64; 16]) -> isize;
    fn EndPaint(h: Hwnd, ps: *const [u64; 16]) -> i32;
    fn FillRect(dc: isize, r: *const Rect, brush: isize) -> i32;
    fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
    fn IsZoomed(h: Hwnd) -> i32;
    fn GetCursorPos(p: *mut [i32; 2]) -> i32;
    fn SetCursorPos(x: i32, y: i32) -> i32;
    fn ClipCursor(r: *const Rect) -> i32;
    fn ClientToScreen(h: Hwnd, p: *mut [i32; 2]) -> i32;
    fn ShowCursor(show: i32) -> i32;
    fn SetCursor(cursor: isize) -> isize;
    fn SystemParametersInfoW(action: u32, p: u32, data: *mut c_void, ini: u32) -> i32;
    fn GetForegroundWindow() -> Hwnd;
}
#[link(name = "gdi32")] extern "system" {
    fn GetStockObject(i: i32) -> isize;
    fn SelectObject(dc: isize, o: isize) -> isize;
    fn SetDCBrushColor(dc: isize, c: u32) -> u32;
    fn SetDCPenColor(dc: isize, c: u32) -> u32;
    fn MoveToEx(dc: isize, x: i32, y: i32, old: *mut c_void) -> i32;
    fn LineTo(dc: isize, x: i32, y: i32) -> i32;
    fn SetDIBitsToDevice(dc: isize, x: i32, y: i32, w: u32, h: u32, xs: i32, ys: i32, start: u32, lines: u32, bits: *const c_void, bmi: *const BmiHeader, usage: u32) -> i32;
}
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(name: *const u16) -> isize; fn LoadLibraryA(n: *const u8) -> isize; fn GetProcAddress(m: isize, n: *const u8) -> *const c_void; }
// OpenGL (WGL): contexto legado 2.1+ na própria janela; funções >1.1 por wglGetProcAddress, 1.1 direto da opengl32.dll
#[repr(C)] struct Pfd { size: u16, ver: u16, flags: u32, ptype: u8, color: u8, bits: [u8; 8], accum: [u8; 5], depth: u8, stencil: u8, aux: u8, layer: u8, res: u8, lm: u32, vm: u32, dm: u32 }
#[link(name = "gdi32")] extern "system" { fn ChoosePixelFormat(dc: isize, p: *const Pfd) -> i32; fn SetPixelFormat(dc: isize, f: i32, p: *const Pfd) -> i32; fn SwapBuffers(dc: isize) -> i32; }
#[link(name = "opengl32")] extern "system" { fn wglCreateContext(dc: isize) -> isize; fn wglMakeCurrent(dc: isize, rc: isize) -> i32; fn wglDeleteContext(rc: isize) -> i32; fn wglGetProcAddress(n: *const u8) -> *const c_void; }
fn wgl_init(hwnd: Hwnd) -> Option<(isize, isize, isize)> { unsafe {
    let dc = GetDC(hwnd); if dc == 0 { return None }   // DC mantido (sem ReleaseDC) enquanto a janela existir
    let pfd = Pfd { size: 40, ver: 1, flags: 0x25, ptype: 0, color: 32, bits: [0; 8], accum: [0; 5], depth: 24, stencil: 0, aux: 0, layer: 0, res: 0, lm: 0, vm: 0, dm: 0 };   // DRAW_TO_WINDOW|SUPPORT_OPENGL|DOUBLEBUFFER
    let f = ChoosePixelFormat(dc, &pfd); if f == 0 || SetPixelFormat(dc, f, &pfd) == 0 { return None }
    let rc = wglCreateContext(dc); if rc == 0 || wglMakeCurrent(dc, rc) == 0 { return None }
    { let n = rc_core::settings::get().vsync as i32;   // Options → VSync
        let p = wglGetProcAddress(b"wglSwapIntervalEXT\0".as_ptr()); if !p.is_null() { std::mem::transmute::<_, unsafe extern "system" fn(i32) -> i32>(p)(n); }
    }
    Some((dc, rc, LoadLibraryA(b"opengl32.dll\0".as_ptr())))
} }

/// Fila de eventos preenchida pela WndProc (a janela vive numa só thread).
#[derive(Default)] struct Q { grab: bool, /// controle em uso: esconde o ponteiro do sistema (o jogo desenha o dele)
    pad: bool, ev: Vec<Event> }
thread_local! { static Q: RefCell<Q> = RefCell::new(Q::default()); }

// WS_POPUP | THICKFRAME | SYSMENU | MIN/MAXIMIZEBOX | VISIBLE | CLIPCHILDREN: sem barra do sistema, com Snap e animações
const STYLE: u32 = 0x8000_0000 | 0x000F_0000 | 0x1000_0000 | 0x0200_0000;
thread_local! { static FS: Cell<bool> = const { Cell::new(false) }; }
/// Botão da moldura sob o ponteiro: 0 fechar, 1 maximizar, 2 minimizar, 3 nenhum.
thread_local! { static HOVER: Cell<i32> = const { Cell::new(3) }; }

/// Posiciona a janela do jogo (`child`) dentro da moldura.
unsafe fn layout(top: Hwnd, child: Hwnd) {
    let mut r = Rect { l: 0, t: 0, r: 0, b: 0 }; GetClientRect(top, &mut r);
    let (e, t) = if FS.get() { (0, 0) } else { (EDGE, BAR) };
    if r.r > 2 * e && r.b > t + e { MoveWindow(child, e, t, r.r - 2 * e, r.b - t - e, 1); }
}
unsafe fn paint(h: Hwnd) {
    let mut ps = [0u64; 16]; let dc = BeginPaint(h, &mut ps);
    let mut r = Rect { l: 0, t: 0, r: 0, b: 0 }; GetClientRect(h, &mut r);
    let brush = GetStockObject(18);   // DC_BRUSH (cores em 0x00BBGGRR)
    SetDCBrushColor(dc, 0x181818); FillRect(dc, &r, brush);
    SetDCBrushColor(dc, 0x0f0b0b); FillRect(dc, &Rect { l: 0, t: 0, r: r.r, b: BAR }, brush);
    SetDCBrushColor(dc, 0x3a3333); FillRect(dc, &Rect { l: 0, t: BAR - 2, r: r.r, b: BAR }, brush);
    for (bgr, d) in [(0x4a4545, 2), (0xa0a0a0, 0)] {   // título na fonte do jogo, com sombra
        SetDCBrushColor(dc, bgr);
        for [x, y, w, h] in frame::title(r.r) { FillRect(dc, &Rect { l: x + d, t: y + d, r: x + w + d, b: y + h + d }, brush); }
    }
    let hover = HOVER.get();   // botão sob o ponteiro acende (fechar em vermelho)
    if hover < 3 {
        SetDCBrushColor(dc, if hover == 0 { 0x1c2bc4 } else { 0x2a2626 });
        FillRect(dc, &Rect { l: r.r - BTN * (hover + 1), t: 0, r: r.r - BTN * hover, b: BAR - 2 }, brush);
    }
    SelectObject(dc, GetStockObject(19)); SetDCPenColor(dc, 0xc8c8c8);   // DC_PEN
    let line = |a: i32, b: i32, c: i32, d: i32| { MoveToEx(dc, a, b, std::ptr::null_mut()); LineTo(dc, c, d); };
    let (cy, mid) = (BAR / 2, |i: i32| r.r - BTN * i - BTN / 2);
    let (m, x, c) = (mid(2), mid(1), mid(0));
    line(m - 5, cy, m + 6, cy); line(m - 5, cy + 1, m + 6, cy + 1);
    line(x - 4, cy - 4, x + 4, cy - 4); line(x + 4, cy - 4, x + 4, cy + 4); line(x + 4, cy + 4, x - 4, cy + 4); line(x - 4, cy + 4, x - 4, cy - 4);
    line(c - 4, cy - 5, c + 7, cy + 6); line(c - 4, cy + 5, c + 7, cy - 6);
    line(x - 5, cy - 5, x + 5, cy - 5); line(x + 5, cy - 5, x + 5, cy + 5); line(x + 5, cy + 5, x - 5, cy + 5); line(x - 5, cy + 5, x - 5, cy - 5);
    line(c - 5, cy - 5, c + 6, cy + 6); line(c - 5, cy + 5, c + 6, cy - 6);
    EndPaint(h, &ps);
}
/// Mensagens só da janela externa (moldura). `None` = segue o tratamento comum.
unsafe fn frame_proc(h: Hwnd, m: u32, w: usize, l: isize) -> Option<isize> {
    let hit = |x: i32, y: i32| { let mut r = Rect { l: 0, t: 0, r: 0, b: 0 }; GetClientRect(h, &mut r); frame::hit(x, y, r.r, r.b) };
    match m {
        0x0083 if w != 0 => {   // WM_NCCALCSIZE: área cliente = janela toda
            if IsZoomed(h) != 0 && !FS.get() {   // maximizada passa da tela pela espessura da borda
                let r = &mut *(l as *mut Rect);
                let (x, y) = (GetSystemMetrics(32) + GetSystemMetrics(92), GetSystemMetrics(33) + GetSystemMetrics(92));
                r.l += x; r.r -= x; r.t += y; r.b -= y;
            }
            Some(0)
        }
        0x0084 => {   // WM_NCHITTEST
            if FS.get() { return Some(1) }
            let mut p = [lo(l), hi(l)]; ScreenToClient(h, &mut p);
            Some(match hit(p[0], p[1]) {
                Hit::Move => 2,   // HTCAPTION: arrastar, duplo clique e Snap nativos
                Hit::Resize(d) if IsZoomed(h) == 0 => [13, 12, 14, 11, 17, 15, 16, 10][d as usize],
                Hit::Resize(_) => 2,
                _ => 1,
            })
        }
        0x000F => { paint(h); Some(0) }   // WM_PAINT
        0x0202 => {   // clique nos botões
            match hit(lo(l), hi(l)) {
                Hit::Close => Q.with(|q| q.borrow_mut().ev.push(Event::Quit)),
                Hit::Min => { ShowWindow(h, 6); }
                Hit::Max => { ShowWindow(h, if IsZoomed(h) != 0 { 9 } else { 3 }); }
                _ => {}
            }
            Some(0)
        }
        0x0201 | 0x0204 | 0x0205 | 0x0207 | 0x0208 | 0x0200 | 0x020B => Some(0),   // mouse na moldura não vai ao jogo
        0x0005 => {   // WM_SIZE: reposiciona a filha (que gera o Resize)
            let child = GetWindow(h, 5);
            if w != 1 && child != 0 { layout(h, child); InvalidateRect(h, std::ptr::null(), 0); }
            Some(0)
        }
        _ => None,
    }
}
fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
fn lo(l: isize) -> i32 { (l & 0xffff) as u16 as i16 as i32 }
fn hi(l: isize) -> i32 { ((l >> 16) & 0xffff) as u16 as i16 as i32 }

unsafe extern "system" fn wndproc(h: Hwnd, m: u32, w: usize, l: isize) -> isize {
    if GetParent(h) == 0 { if let Some(r) = frame_proc(h, m, w, l) { return r } }
    let mut out = None;
    if matches!(m, 0x0201 | 0x0204) { Q.with(|q| { let mut q = q.borrow_mut(); if !q.grab { q.ev.push(Event::MousePos { x: lo(l) as f32, y: hi(l) as f32 }) } }) }
    match m {
        0x0020 if lo(l) == 1 && Q.with(|q| q.borrow().pad) => { SetCursor(0); return 1 }         // WM_SETCURSOR
        0x0010 => out = Some(Event::Quit),                                                    // WM_CLOSE (destruímos no Drop)
        0x0005 if w != 1 && lo(l) > 0 && hi(l) > 0 => out = Some(Event::Resize { w: lo(l) as u32, h: hi(l) as u32 }), // WM_SIZE (1 = minimizada)
        0x0007 => out = Some(Event::Focus(true)),                                             // WM_SETFOCUS
        0x0008 => out = Some(Event::Focus(false)),                                            // WM_KILLFOCUS (também ao minimizar)
        0x0102 => out = char::from_u32(w as u32).filter(|c| !c.is_control()).map(Event::Char),
        0x0100 | 0x0104 if (l >> 30) & 1 == 0 || matches!(w, 8 | 37 | 39 | 46) => out = key(w, true),                          // KEYDOWN/SYSKEYDOWN (ignora auto-repeat)
        0x0101 | 0x0105 => out = key(w, false),
        0x0201 => out = Some(Event::Button { btn: 0, down: true }),  0x0202 => out = Some(Event::Button { btn: 0, down: false }),
        0x0204 => out = Some(Event::Button { btn: 1, down: true }),  0x0205 => out = Some(Event::Button { btn: 1, down: false }),
        0x0207 => out = Some(Event::Button { btn: 2, down: true }),  0x0208 => out = Some(Event::Button { btn: 2, down: false }),
        0x020A => out = Some(Event::Scroll(hi(w as isize) / 120)),                            // WM_MOUSEWHEEL (+ = para cima)
        0x0200 => Q.with(|q| { let mut q = q.borrow_mut();                                    // WM_MOUSEMOVE (preso: deltas vêm do poll)
            if !q.grab { q.ev.push(Event::MousePos { x: lo(l) as f32, y: hi(l) as f32 }) } }),
        _ => {}
    }
    match out { Some(e) => { Q.with(|q| q.borrow_mut().ev.push(e)); 0 } None if m == 0x0200 => 0, None => DefWindowProcW(h, m, w, l) }
}
fn key(vk: usize, down: bool) -> Option<Event> {
    let code = if (96..=105).contains(&vk) { vk as u32 - 48 } else { vk as u32 };               // keypad 0-9 -> dígitos
    Some(Event::Key { code, down })
}

pub struct Win32 { top: Hwnd, saved: [i32; 4], hwnd: Hwnd, t0: Instant, held: bool, gl: Option<(isize, isize, isize)>, pad: Pad, pad_used: bool }
impl Win32 {
    /// `w`×`h` é a área do jogo (a moldura própria é somada em volta).
    pub fn open(title: &str, w: u32, h: u32) -> io::Result<Self> {
        unsafe {
            let inst = GetModuleHandleW(std::ptr::null());
            let cls = wide("RcWindow");
            let wc = WndClass { style: 0, proc_: wndproc, cls_extra: 0, wnd_extra: 0, inst, icon: LoadIconW(inst, 1),   // recurso 1: ver bins/client/build.rs
                 cursor: LoadCursorW(0, 32512), bg: 0, menu: std::ptr::null(), name: cls.as_ptr() };
            RegisterClassW(&wc);                                    // falha se já registrada: inofensivo
            let t = wide(title);
            let top = CreateWindowExW(0, cls.as_ptr(), t.as_ptr(), STYLE, 100, 100, w as i32 + 2 * EDGE, h as i32 + BAR + EDGE, 0, 0, inst, std::ptr::null_mut());
            if top == 0 { return Err(io::Error::last_os_error()) }
            SetWindowPos(top, 0, 0, 0, 0, 0, 0x27);   // FRAMECHANGED: reaplica o NCCALCSIZE
            // WS_CHILD | VISIBLE | CLIPSIBLINGS | CLIPCHILDREN
            let hwnd = CreateWindowExW(0, cls.as_ptr(), t.as_ptr(), 0x5600_0000, EDGE, BAR, w as i32, h as i32, top, 0, inst, std::ptr::null_mut());
            if hwnd == 0 { return Err(io::Error::last_os_error()) }
            Q.with(|q| q.borrow_mut().ev.push(Event::Resize { w, h }));
            let gl = if super::gl_wanted() { wgl_init(hwnd) } else { None };   // falhou/RC_GFX=soft: janela comum + soft
            Ok(Self { top, saved: [0; 4], hwnd, t0: Instant::now(), held: false, gl, pad: Pad::open("/dev/input/js0"), pad_used: false })
        }
    }
}
impl Win32 {
    fn hover(&mut self) { unsafe {
        let mut p = [0, 0];
        let mut r = Rect { l: 0, t: 0, r: 0, b: 0 }; GetClientRect(self.top, &mut r);
        let mut now = 3;
        if !FS.get() && GetForegroundWindow() == self.top && GetCursorPos(&mut p) != 0 && ScreenToClient(self.top, &mut p) != 0 && p[0] >= 0 && p[0] < r.r && p[1] >= 0 {
            now = match frame::hit(p[0], p[1], r.r, r.b) { Hit::Close => 0, Hit::Max => 1, Hit::Min => 2, _ => 3 };
        }
        if now != HOVER.replace(now) { InvalidateRect(self.top, std::ptr::null(), 0); }
    } }
    /// Mouse preso: cursor oculto, confinado à área do jogo e devolvido ao centro a cada quadro.
    /// Solta sozinho quando a janela perde o primeiro plano.
    fn mouse_look(&mut self) { unsafe {
        let on = Q.with(|q| q.borrow().grab) && GetForegroundWindow() == self.top;
        let was = self.held;
        if on != was { self.held = on; ShowCursor(!on as i32); if !on { ClipCursor(std::ptr::null()); } }
        if !on { return }
        let mut r = Rect { l: 0, t: 0, r: 0, b: 0 }; GetClientRect(self.hwnd, &mut r);
        let mut o = [0, 0]; ClientToScreen(self.hwnd, &mut o);
        ClipCursor(&Rect { l: o[0], t: o[1], r: o[0] + r.r, b: o[1] + r.b });
        let c = [o[0] + r.r / 2, o[1] + r.b / 2];
        let mut p = [0, 0];
        if was && GetCursorPos(&mut p) != 0 && p != c {
            Q.with(|q| q.borrow_mut().ev.push(Event::MouseMove { dx: (p[0] - c[0]) as f32, dy: (p[1] - c[1]) as f32 }));
        }
        SetCursorPos(c[0], c[1]);
    } }
}
impl Platform for Win32 {
    fn windowed(&self) -> bool { true }
    fn poll(&mut self) -> Vec<Event> {
        unsafe { let mut m: Msg = std::mem::zeroed(); while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
        self.mouse_look();
        self.hover();
        Q.with(|q| std::mem::take(&mut q.borrow_mut().ev))
    }
    fn grab(&mut self, on: bool) { Q.with(|q| { let mut q = q.borrow_mut(); q.grab = on }); self.mouse_look() }
    fn has_cursor(&self) -> bool { !self.pad_used }
    fn gamepad(&mut self) -> Option<PadState> {
        let s = self.pad.poll();
        if s.is_some_and(|s| s.buttons != 0 || s.axes[0].abs() > 0.5 || s.axes[1].abs() > 0.5) { self.pad_used = true; Q.with(|q| q.borrow_mut().pad = true) }
        s
    }
    fn split(&mut self, half: Option<u8>, pad: &str) { unsafe {
        self.pad = Pad::open(pad);
        let mut r = Rect { l: 0, t: 0, r: 0, b: 0 };
        if SystemParametersInfoW(0x30, 0, &mut r as *mut Rect as *mut c_void, 0) == 0 { return }   // área de trabalho (sem a barra de tarefas)
        if IsZoomed(self.top) != 0 { ShowWindow(self.top, 9); }
        let w = r.r - r.l;
        let (x, w) = match half { Some(k) => (r.l + w / 2 * k as i32, w / 2), None => (r.l, w) };
        SetWindowPos(self.top, 0, x, r.t, w, r.b - r.t, 0x14);   // NOZORDER | NOACTIVATE
    } }
    fn fullscreen(&mut self, on: bool) { unsafe {   // cobre o monitor / volta ao retângulo anterior
        if on == FS.get() { return }
        FS.set(on);
        if on {
            let mut r = Rect { l: 0, t: 0, r: 0, b: 0 }; GetWindowRect(self.top, &mut r); self.saved = [r.l, r.t, r.r - r.l, r.b - r.t];
            SetWindowLongW(self.top, -16, 0x9200_0000u32 as i32); SetWindowPos(self.top, 0, 0, 0, GetSystemMetrics(0), GetSystemMetrics(1), 0x60);
        } else {
            let [x, y, w, h] = self.saved;
            SetWindowLongW(self.top, -16, STYLE as i32); SetWindowPos(self.top, 0, x, y, w, h, 0x60);
        }
        layout(self.top, self.hwnd);
    } }
    fn vk_exts(&self) -> &'static [&'static str] { &["VK_KHR_surface", "VK_KHR_win32_surface"] }
    fn vk_surface(&mut self, i: usize, g: *const c_void) -> u64 { unsafe {   // vkCreateWin32SurfaceKHR(instance, {sType, pNext, flags, hinstance, hwnd})
        let f = std::mem::transmute::<_, unsafe extern "system" fn(usize, *const u8) -> *const c_void>(g)(i, b"vkCreateWin32SurfaceKHR\0".as_ptr()); if f.is_null() { return 0 }
        let info: [usize; 5] = [1000009000, 0, 0, GetModuleHandleW(std::ptr::null()) as usize, self.hwnd as usize]; let mut out = 0u64;
        if std::mem::transmute::<_, unsafe extern "system" fn(usize, *const usize, *const c_void, *mut u64) -> i32>(f)(i, info.as_ptr(), std::ptr::null(), &mut out) == 0 { out } else { 0 }
    } }
    fn gl_ready(&self) -> bool { self.gl.is_some() }
    fn gl_proc(&self, n: &str) -> *const c_void {
        let Some((_, _, lib)) = self.gl else { return std::ptr::null() };
        let c = format!("{n}\0"); let p = unsafe { wglGetProcAddress(c.as_ptr()) };
        if (p as usize) > 3 && p as usize != usize::MAX { p } else { unsafe { GetProcAddress(lib, c.as_ptr()) } }
    }
    fn present(&mut self) { if let Some((dc, _, _)) = self.gl { unsafe { SwapBuffers(dc); } } }
    fn now(&self) -> f64 { self.t0.elapsed().as_secs_f64() }
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) {
        if px.len() < (w * h) as usize || w == 0 { return }
        // DIB 32 bpp BI_RGB, altura negativa = top-down; 0xAARRGGBB little-endian já é BGRA.
        let bi = BmiHeader { size: 40, w: w as i32, h: -(h as i32), planes: 1, bpp: 32, comp: 0, size_img: 0, xppm: 0, yppm: 0, used: 0, important: 0 };
        unsafe { let dc = GetDC(self.hwnd); SetDIBitsToDevice(dc, 0, 0, w, h, 0, 0, 0, h, px.as_ptr() as *const c_void, &bi, 0); ReleaseDC(self.hwnd, dc); }
    }
}
impl Drop for Win32 { fn drop(&mut self) { unsafe { if self.held { ShowCursor(1); ClipCursor(std::ptr::null()); } if let Some((_, rc, _)) = self.gl { wglMakeCurrent(0, 0); wglDeleteContext(rc); } DestroyWindow(self.top); } } }
