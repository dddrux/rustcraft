//! X11 do zero: protocolo binário direto pelo socket Unix. Sem libX11, sem xcb, sem crates.
//! Usado: handshake+MIT-MAGIC-COOKIE, CreateWindow, MapWindow, ChangeProperty, InternAtom,
//! GetKeyboardMapping, CreateGC, PutImage (em tiras) e os eventos Key/Button/Motion/Configure/ClientMessage.
//! Ref.: X Window System Protocol (X11R7.7), cap. 8-9 (conexão/codificação).
use super::{frame::{self, Hit, BAR, BTN, EDGE}, keys, Event, Platform};
use std::{io::{self, ErrorKind, Read, Write}, os::unix::net::UnixStream, time::{Duration, Instant}};

fn err<T>(m: impl Into<String>) -> io::Result<T> { Err(io::Error::new(ErrorKind::Other, m.into())) }
const fn pad(n: usize) -> usize { (4 - n % 4) % 4 }
fn u16le(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
fn u32le(b: &[u8], o: usize) -> u32 { u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
fn i16le(b: &[u8], o: usize) -> i32 { u16le(b, o) as i16 as i32 }

/// ":0", ":1.0", "unix:2" -> número do display. (Display remoto/TCP não é suportado.)
pub fn parse_display(s: &str) -> Option<u32> {
    let r = s.strip_prefix("unix:").or_else(|| s.strip_prefix(':'))?;
    r.split('.').next()?.parse().ok()
}

/// Procura o cookie MIT-MAGIC-COOKIE-1 num arquivo ~/.Xauthority (big-endian: família, addr, número, nome, dados).
pub fn find_cookie(xa: &[u8], host: &str, display: u32) -> Option<Vec<u8>> {
    let (mut i, num) = (0, display.to_string());
    let rd = |i: &mut usize| -> Option<&[u8]> {
        let n = u16::from_be_bytes([*xa.get(*i)?, *xa.get(*i + 1)?]) as usize; *i += 2;
        let s = xa.get(*i..*i + n)?; *i += n; Some(s)
    };
    while i + 2 <= xa.len() {
        let fam = u16::from_be_bytes([xa[i], xa[i + 1]]); i += 2;
        let (addr, number, name, data) = (rd(&mut i)?, rd(&mut i)?, rd(&mut i)?, rd(&mut i)?);
        let host_ok = fam == 0xffff || (fam == 256 && addr == host.as_bytes());   // wild | Local
        if host_ok && (number.is_empty() || number == num.as_bytes()) && name == b"MIT-MAGIC-COOKIE-1" { return Some(data.to_vec()) }
    }
    None
}

extern "C" { fn shmget(k: i32, s: usize, f: i32) -> i32; fn shmat(i: i32, a: *const u8, f: i32) -> *mut u8; fn shmdt(a: *const u8) -> i32; fn shmctl(i: i32, c: i32, b: *mut u8) -> i32; }

enum Msg { Reply(Vec<u8>), Error(u8), Event([u8; 32]), Generic(Vec<u8>) }

/// Conexão: buffer de leitura próprio, socket não-bloqueante após o handshake.
struct Conn { s: UnixStream, buf: Vec<u8> }
impl Conn {
    fn send(&mut self, mut b: &[u8]) -> io::Result<()> {
        while !b.is_empty() {
            match self.s.write(b) {
                Ok(n) => b = &b[n..],
                Err(e) if e.kind() == ErrorKind::WouldBlock => std::thread::sleep(Duration::from_micros(200)),
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
    /// Lê o que houver (ou espera, se `wait`). `None` = servidor fechou; `Some(n)` = bytes novos (0 = nada pronto).
    fn fill(&mut self, wait: bool) -> io::Result<Option<usize>> {
        let mut tmp = [0u8; 16384];
        loop {
            match self.s.read(&mut tmp) {
                Ok(0) => return Ok(None),
                Ok(n) => { self.buf.extend_from_slice(&tmp[..n]); return Ok(Some(n)) }
                Err(e) if e.kind() == ErrorKind::WouldBlock => { if !wait { return Ok(Some(0)) } std::thread::sleep(Duration::from_micros(200)) }
                Err(e) if e.kind() == ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
    }
    /// Extrai a próxima mensagem completa do buffer (resposta = 32 + 4*len bytes).
    fn next(&mut self) -> Option<Msg> {
        if self.buf.len() < 32 { return None }
        let extra = if self.buf[0] == 1 || self.buf[0] & 0x7f == 35 { u32le(&self.buf, 4) as usize * 4 } else { 0 };
        if self.buf.len() < 32 + extra { return None }
        let m: Vec<u8> = self.buf.drain(..32 + extra).collect();
        Some(match m[0] { 1 => Msg::Reply(m), 0 => Msg::Error(m[1]), 35 => Msg::Generic(m), _ => Msg::Event(m[..32].try_into().unwrap()) })
    }
    /// Espera a resposta de um pedido; eventos que chegarem no meio vão para `ev`.
    fn reply(&mut self, ev: &mut Vec<[u8; 32]>) -> io::Result<Vec<u8>> {
        loop {
            match self.next() {
                Some(Msg::Reply(r)) => return Ok(r),
                Some(Msg::Error(c)) => return err(format!("X11: erro de protocolo (código {c})")),
                Some(Msg::Event(e)) => ev.push(e),
                Some(Msg::Generic(_)) => {}
                None => if self.fill(true)?.is_none() { return err("X11: servidor fechou a conexão") },
            }
        }
    }
    fn req(&mut self, op: u8, data: u8, body: &[u8]) -> io::Result<()> {
        debug_assert!(body.len() % 4 == 0);
        let mut r = vec![op, data]; r.extend(((body.len() / 4 + 1) as u16).to_le_bytes()); r.extend_from_slice(body);
        self.send(&r)
    }
}

/// SendEvent(ClientMessage _NET_WM_STATE) para a janela raiz: o gerenciador de janelas liga/desliga a tela cheia (EWMH). 44 bytes.
pub fn fullscreen_req(root: u32, win: u32, state: u32, fs: u32, on: bool) -> Vec<u8> {
    let mut e = vec![33u8, 32, 0, 0]; for v in [win, state, on as u32, fs, 0, 1, 0] { e.extend(v.to_le_bytes()) }
    let mut r = vec![25u8, 0, 11, 0]; for v in [root, 0x0018_0000u32] { r.extend(v.to_le_bytes()) } r.extend(e); r
}

pub struct X11 {
    c: Conn, win: u32, gc: u32, depth: u8, msb: bool, max_req: usize,
    wm_delete: u32, root: u32, net: (u32, u32), min_kc: u8, keymap: Vec<u32>, shiftmap: Vec<u32>,
    grab: bool, focused: bool, xi_major: u8, shm_major: u8, base: u32, seg_ptr: *mut u8, seg_len: usize, retry: bool, warping: u8, t0: Instant, last: Option<(i32, i32)>, size: (u32, u32), pending: Vec<Event>, early: Vec<[u8; 32]>,
    gl: Option<super::glx::Glx>,
    pad: crate::gamepad::Pad, pad_used: bool, top: u32, outer: (u32, u32), fs: bool, hover: Option<Hit>, click: u32, screen: (u16, u16),   // moldura própria (`top` = janela externa; `win` = área do jogo)
}

impl X11 {
    pub fn open(title: &str, w: u32, h: u32) -> io::Result<Self> {
        let disp = std::env::var("DISPLAY").or_else(|_| err("DISPLAY não definido"))?;
        let n = parse_display(&disp).map_or_else(|| err(format!("DISPLAY '{disp}' não suportado (só local)")), Ok)?;
        let s = UnixStream::connect(format!("/tmp/.X11-unix/X{n}"))?;
        let mut c = Conn { s, buf: vec![] };

        // --- handshake: 'l' (little-endian), versão 11.0, autorização opcional ---
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
        let xa = std::env::var("XAUTHORITY").ok().or_else(|| std::env::var("HOME").ok().map(|h| format!("{h}/.Xauthority")));
        let cookie = xa.and_then(|p| std::fs::read(p).ok()).and_then(|b| find_cookie(&b, host.trim(), n)).unwrap_or_default();
        let name: &[u8] = if cookie.is_empty() { b"" } else { b"MIT-MAGIC-COOKIE-1" };
        let mut r = vec![b'l', 0, 11, 0, 0, 0];
        r.extend((name.len() as u16).to_le_bytes()); r.extend((cookie.len() as u16).to_le_bytes()); r.extend([0, 0]);
        r.extend(name); r.resize(r.len() + pad(name.len()), 0); r.extend(&cookie); r.resize(r.len() + pad(cookie.len()), 0);
        c.send(&r)?;
        let mut head = [0u8; 8]; c.s.set_nonblocking(false)?; c.s.read_exact(&mut head)?;
        let mut d = vec![0u8; u16le(&head, 6) as usize * 4]; c.s.read_exact(&mut d)?;
        if head[0] != 1 { return err(format!("X11 recusou a conexão: {}", String::from_utf8_lossy(&d[..(head[1] as usize).min(d.len())]))) }
        c.s.set_nonblocking(true)?;

        // --- setup: ids, formatos de pixel e 1ª tela ---
        let (base, mask) = (u32le(&d, 4), u32le(&d, 8));
        let (vlen, max_req, nfmt, order) = (u16le(&d, 16) as usize, u16le(&d, 18) as usize, d[21] as usize, d[22]);
        let (min_kc, max_kc) = (d[26], d[27]);
        let fmts = 32 + vlen + pad(vlen);
        let sc = fmts + nfmt * 8;
        let (root, depth) = (u32le(&d, sc), d[sc + 38]);
        let bpp = (0..nfmt).map(|i| &d[fmts + i * 8..]).find(|f| f[0] == depth).map_or(0, |f| f[1]);
        if bpp != 32 { return err(format!("X11: profundidade {depth}/{bpp}bpp não suportada (precisa 24/32)")) }
        if mask < 4 { return err("X11: máscara de ids inválida") }
        let (win, gc) = (base | 1, base | 2);
        let glx = if super::gl_wanted() { super::glx::Glx::probe().filter(|g| g.depth == depth) } else { None };   // sem GLX/GL: janela comum + soft

        let mut x = X11 { pad: crate::gamepad::Pad::open("/dev/input/js0"), pad_used: false, c, win, gc, depth, msb: order == 1, max_req, wm_delete: 0, root, net: (0, 0), min_kc, keymap: vec![], shiftmap: vec![],
            grab: false, focused: true, xi_major: 0, shm_major: 0, base, seg_ptr: std::ptr::null_mut(), seg_len: 0, retry: false, warping: 0, t0: Instant::now(), last: None, size: (w, h), pending: vec![Event::Resize { w, h }], early: vec![], gl: None,
            top: base | 8, outer: (w + 2 * EDGE as u32, h + (BAR + EDGE) as u32), fs: false, hover: None, click: 0, screen: (u16le(&d, sc + 20), u16le(&d, sc + 22)) };

        // --- moldura: janela externa sem decoração do sistema; o jogo vai numa filha ---
        let top = x.top;
        let mut b = vec![]; for v in [top, root] { b.extend(v.to_le_bytes()) }
        for v in [0i16, 0, x.outer.0 as i16, x.outer.1 as i16, 0, 1] { b.extend(v.to_le_bytes()) }
        // BackPixel, EventMask: Key±, Button±, Exposure, StructureNotify, FocusChange
        for v in [0u32, 0x2 | 0x800, 0x181818, 1 | 2 | 4 | 8 | 0x20 | 0x40 | 0x8000 | 0x20000 | 0x200000] { b.extend(v.to_le_bytes()) }
        x.c.req(1, 0, &b)?;
        let mut b = vec![]; for v in [base | 9, top, 0] { b.extend(v.to_le_bytes()) }
        x.c.req(55, 0, &b)?;                                                         // GC da barra

        // --- janela do jogo + GC ---
        let ev_mask: u32 = 1 | 2 | 4 | 8 | 0x40 | 0x8000 | 0x20000;   // Key±, Button±, PointerMotion, Exposure, StructureNotify (foco: só na externa)
        let mut b = vec![]; for v in [win, top] { b.extend(v.to_le_bytes()) }
        for v in [EDGE as i16, BAR as i16, w as i16, h as i16, 0, 1] { b.extend(v.to_le_bytes()) }   // x y w h borda classe=InputOutput
        if let Some(g) = &glx {   // visual do GLX: precisa de colormap e borda próprios (BackPixel, BorderPixel, EventMask, Colormap)
            let mut cm = vec![]; for v in [base | 7, root, g.visual] { cm.extend(v.to_le_bytes()) }
            x.c.req(78, 0, &cm)?;                                                    // CreateColormap
            for v in [g.visual, 0x2 | 0x8 | 0x800 | 0x2000, 0, 0, ev_mask, base | 7] { b.extend(v.to_le_bytes()) }
        } else { for v in [0u32, 0x2 | 0x800, 0, ev_mask] { b.extend(v.to_le_bytes()) } }   // visual=CopyFromParent, máscara, BackPixel=0, eventos
        x.c.req(1, 0, &b)?;                                                          // depth 0 = CopyFromParent
        let mut b = vec![]; for v in [gc, win, 0] { b.extend(v.to_le_bytes()) }
        x.c.req(55, 0, &b)?;                                                         // CreateGC
        let mut b = vec![]; for v in [base | 3, win] { b.extend(v.to_le_bytes()) } for v in [1u16, 1] { b.extend(v.to_le_bytes()) }
        x.c.req(53, 1, &b)?;                                                         // CreatePixmap 1x1 depth 1
        let mut b = vec![]; for v in [base | 5, base | 3, 0] { b.extend(v.to_le_bytes()) }
        x.c.req(55, 0, &b)?;                                                         // GC do pixmap 1-bit
        let mut b = vec![]; for v in [base | 3, base | 5] { b.extend(v.to_le_bytes()) } for v in [1u16, 1, 0, 0] { b.extend(v.to_le_bytes()) } b.extend([0, 1, 0, 0, 0, 0, 0, 0]);
        x.c.req(72, 1, &b)?;                                                         // PutImage XYBitmap 1x1 = 0 (transparente)
        let mut b = vec![]; for v in [base | 4, base | 3, base | 3] { b.extend(v.to_le_bytes()) } b.extend([0u8; 16]);
        x.c.req(93, 0, &b)?;                                                         // CreateCursor (1px: "invisível")
        x.prop(39, 31, 8, title.as_bytes())?;                                        // WM_NAME (STRING)
        let (protocols, delete) = (x.atom("WM_PROTOCOLS")?, x.atom("WM_DELETE_WINDOW")?);
        x.wm_delete = delete;
        x.net = (x.atom("_NET_WM_STATE")?, x.atom("_NET_WM_STATE_FULLSCREEN")?);
        let (p, d) = (protocols, delete.to_le_bytes()); x.prop(p, 4, 32, &d)?;       // WM_PROTOCOLS = [WM_DELETE_WINDOW]
        let mut b = vec![]; b.extend(win.to_le_bytes()); x.c.req(8, 0, &b)?;         // MapWindow (filha)
        let motif = x.atom("_MOTIF_WM_HINTS")?;
        let hints: Vec<u8> = [2u32, 0, 0, 0, 0].iter().flat_map(|v| v.to_le_bytes()).collect();   // decorações = 0
        x.prop(motif, motif, 32, &hints)?;
        x.c.req(8, 0, &top.to_le_bytes())?;                                          // MapWindow (externa)

        // --- teclado: keycode -> keysym (coluna 0) ---
        let count = max_kc - min_kc + 1;
        x.c.req(101, 0, &[min_kc, count, 0, 0])?;
        let r = x.c.reply(&mut x.early)?;
        let kspk = (r[1] as usize).max(1);
        x.keymap = (0..count as usize).map(|i| u32le(&r, 32 + i * kspk * 4)).collect();   // só a coluna 0 (sem shift)
        x.shiftmap = (0..count as usize).map(|i| u32le(&r, 32 + (i * kspk + 1.min(kspk - 1)) * 4)).collect();
        if let Some(mut g) = glx { if g.make_current(win as std::ffi::c_ulong) { x.gl = Some(g) } }   // já houve round-trips após CreateWindow
        // XInput2: movimento bruto do mouse (funciona em X11 puro e XWayland; sem depender de warp)
        if let Some(m) = x.ext("XInputExtension") {
            if x.c.req(m, 47, &[2, 0, 0, 0]).is_ok() && x.c.reply(&mut x.early).is_ok() {
                let mut b = vec![]; b.extend(root.to_le_bytes()); b.extend([1u8, 0, 0, 0, 1, 0, 1, 0, 0, 0, 2, 0]);   // 1 máscara, device 1 (mestres), RawMotion
                if x.c.req(m, 46, &b).is_ok() { x.xi_major = m }
            }
        }
        // MIT-SHM: o framebuffer vai por memória compartilhada em vez de passar pelo socket
        if !x.msb && std::env::var_os("RC_NOSHM").is_none() { if let Some(m) = x.ext("MIT-SHM") { x.shm_major = m } }
        x.c.s.flush()?;
        Ok(x)
    }

    /// GrabPointer: o ponteiro fica confinado à janela (não escapa mais), cursor invisível.
    fn xgrab(&mut self) {
        let mut b = vec![]; b.extend(self.win.to_le_bytes()); b.extend(0x4cu16.to_le_bytes()); b.extend([1u8, 1]);
        for v in [self.win, self.win_cursor(), 0] { b.extend(v.to_le_bytes()) }
        let _ = self.c.req(26, 1, &b);
    }
    fn center_i16(&self) -> (i32, i32) { self.center() }
    fn center(&self) -> (i32, i32) { ((self.size.0 / 2) as i32, (self.size.1 / 2) as i32) }
    fn win_cursor(&self) -> u32 { (self.win & !1) | 4 }
    /// WarpPointer para o centro da janela (mouse-look sem limite de tela).
    fn warp(&mut self) {
        let (cx, cy) = self.center();
        let mut b = vec![]; b.extend(0u32.to_le_bytes()); b.extend(self.win.to_le_bytes());
        for v in [0i16, 0, 0, 0, cx as i16, cy as i16] { b.extend(v.to_le_bytes()) }
        let _ = self.c.req(41, 0, &b);
        self.last = Some((cx, cy)); self.warping = 3;
    }
    /// Ajusta a janela do jogo dentro da moldura (tela cheia = ocupa tudo).
    fn layout(&mut self) {
        let (e, t) = if self.fs { (0, 0) } else { (EDGE as u32, BAR as u32) };
        let mut b = self.win.to_le_bytes().to_vec(); b.extend([0x0f, 0, 0, 0]);   // x, y, largura, altura
        for v in [e, t, self.outer.0.saturating_sub(2 * e).max(1), self.outer.1.saturating_sub(t + e).max(1)] { b.extend(v.to_le_bytes()) }
        let _ = self.c.req(12, 0, &b);
    }
    fn color(&mut self, rgb: u32) {
        let mut b = vec![]; for v in [self.base | 9, 0x4 | 0x8, rgb, 0x202020] { b.extend(v.to_le_bytes()) }
        let _ = self.c.req(56, 0, &b);
    }
    fn shapes(&mut self, op: u8, v: &[i16]) {   // 66 = segmentos, 67 = contorno, 70 = retângulo cheio
        let mut b = vec![]; for n in [self.top, self.base | 9] { b.extend(n.to_le_bytes()) } for n in v { b.extend(n.to_le_bytes()) }
        let _ = self.c.req(op, 0, &b);
    }
    fn draw_bar(&mut self) {
        if self.fs { return }
        let (w, bar, btn) = (self.outer.0 as i16, BAR as i16, BTN as i16);
        self.color(0x0b0b0f); self.shapes(70, &[0, 0, w, bar]);
        self.color(0x33333a); self.shapes(70, &[0, bar - 2, w, 2]);
        // título na fonte do jogo, com sombra
        for (rgb, d) in [(0x45454a, 2), (0xa0a0a0, 0)] {
            let art: Vec<i16> = frame::title(w as i32).flat_map(|[x, y, rw, rh]| [x + d, y + d, rw, rh].map(|v| v as i16)).collect();
            self.color(rgb); if !art.is_empty() { self.shapes(70, &art) }
        }
        // botão sob o ponteiro acende (fechar em vermelho)
        if let Some(h) = self.hover {
            let i = match h { Hit::Close => 0, Hit::Max => 1, _ => 2 };
            self.color(if h == Hit::Close { 0xc42b1c } else { 0x26262a });
            self.shapes(70, &[w - btn * (i + 1), 0, btn, bar - 2]);
        }
        let (cy, mid) = (bar / 2, |i: i16| w - btn * i - btn / 2);
        let (m, x, c) = (mid(2), mid(1), mid(0));
        self.color(if self.hover.is_some() { 0xffffff } else { 0xc8c8c8 });
        for d in 0..2 {   // traço de 2 px, como no launcher
            self.shapes(66, &[m - 5, cy + d, m + 5, cy + d]);
            self.shapes(67, &[x - 5 + d, cy - 5 + d, 10 - 2 * d, 10 - 2 * d]);
            self.shapes(66, &[c - 5 + d, cy - 5, c + 5 + d, cy + 5, c - 5 + d, cy + 5, c + 5 + d, cy - 5]);
        }
    }
    /// ClientMessage à raiz: é assim que se pede algo ao gerenciador de janelas.
    fn wm(&mut self, name: &str, data: [u32; 5]) {
        let Ok(ty) = self.atom(name) else { return };
        let mut r = vec![25u8, 0, 11, 0]; for v in [self.root, 0x0018_0000] { r.extend(v.to_le_bytes()) }
        r.extend([33, 32, 0, 0]); for v in [self.top, ty] { r.extend(v.to_le_bytes()) } for v in data { r.extend(v.to_le_bytes()) }
        let _ = self.c.send(&r);
    }
    fn maximize(&mut self) {
        let (Ok(v), Ok(h)) = (self.atom("_NET_WM_STATE_MAXIMIZED_VERT"), self.atom("_NET_WM_STATE_MAXIMIZED_HORZ")) else { return };
        self.wm("_NET_WM_STATE", [2, v, h, 1, 0]);   // 2 = alternar
    }
    /// Clique esquerdo na moldura. Devolve `true` se for para fechar.
    fn frame_click(&mut self, e: &[u8; 32]) -> bool {
        if self.fs { return false }
        let h = frame::hit(i16le(e, 24), i16le(e, 26), self.outer.0 as i32, self.outer.1 as i32);
        let time = u32le(e, 4);
        let dir = match h { Hit::Resize(d) => d, Hit::Move => 8, _ => 9 };
        match h {
            Hit::Close => return true,
            Hit::Min => self.wm("WM_CHANGE_STATE", [3, 0, 0, 0, 0]),   // IconicState
            Hit::Max => self.maximize(),
            Hit::Move if time.wrapping_sub(self.click) < 400 => self.maximize(),   // duplo clique
            _ if dir < 9 => {
                let _ = self.c.req(27, 0, &[0u8; 4]);   // solta o grab implícito do botão
                self.wm("_NET_WM_MOVERESIZE", [i16le(e, 20) as u32, i16le(e, 22) as u32, dir, 1, 1]);
            }
            _ => {}
        }
        self.click = time;
        false
    }
    /// Realce dos botões da moldura; redesenha só quando muda.
    fn set_hover(&mut self, h: Option<Hit>) {
        let h = h.filter(|h| matches!(h, Hit::Min | Hit::Max | Hit::Close));
        if h != self.hover { self.hover = h; self.draw_bar() }
    }
    fn ext(&mut self, name: &str) -> Option<u8> {
        let mut b = (name.len() as u16).to_le_bytes().to_vec(); b.extend([0, 0]); b.extend(name.as_bytes()); b.resize(4 + name.len() + pad(name.len()), 0);
        self.c.req(98, 0, &b).ok()?;
        let r = self.c.reply(&mut self.early).ok()?;
        if r[8] != 0 { Some(r[9]) } else { None }
    }
    /// XIRawEvent -> (dx, dy) em unidades do dispositivo.
    fn raw_delta(&self, g: &[u8]) -> Option<(f32, f32)> {
        if self.xi_major == 0 || g[1] != self.xi_major || g.len() < 32 || u16le(g, 8) != 17 { return None }
        let ml = u16le(g, 22) as usize * 4;
        if g.len() < 32 + ml { return None }
        let bit = |i: usize| i / 8 < ml && g[32 + i / 8] >> (i % 8) & 1 == 1;
        let val = |n: usize| { let o = 32 + ml + n * 8; if g.len() < o + 8 { 0.0 } else { i32::from_le_bytes([g[o], g[o + 1], g[o + 2], g[o + 3]]) as f32 + u32le(g, o + 4) as f32 / 4294967296.0 } };
        let dx = if bit(0) { val(0) } else { 0.0 };
        let dy = if bit(1) { val(bit(0) as usize) } else { 0.0 };
        Some((dx, dy))
    }
    fn shm_setup(&mut self, len: usize) -> bool {
        let seg = self.base | 6;
        unsafe {
            if !self.seg_ptr.is_null() { let _ = self.c.req(self.shm_major, 2, &seg.to_le_bytes()); shmdt(self.seg_ptr); self.seg_ptr = std::ptr::null_mut(); self.seg_len = 0 }
            let id = shmget(0, len, 0o1600);
            if id < 0 { return false }
            let p = shmat(id, std::ptr::null(), 0);
            if p as isize == -1 { shmctl(id, 0, std::ptr::null_mut()); return false }
            let mut b = seg.to_le_bytes().to_vec(); b.extend((id as u32).to_le_bytes()); b.extend([1, 0, 0, 0]);
            let ok = self.c.req(self.shm_major, 1, &b).is_ok() && self.atom("WM_NAME").is_ok();   // ida e volta: o servidor já anexou
            shmctl(id, 0, std::ptr::null_mut());
            if !ok { shmdt(p); return false }
            self.seg_ptr = p; self.seg_len = len; true
        }
    }
    fn shm_put(&mut self, w: u32, h: u32, px: &[u32]) -> bool {
        let len = (w * h * 4) as usize;
        if self.seg_len != len && !self.shm_setup(len) { self.shm_major = 0; return false }
        unsafe { std::ptr::copy_nonoverlapping(px.as_ptr() as *const u8, self.seg_ptr, len) }
        let mut b = vec![]; for v in [self.win, self.gc] { b.extend(v.to_le_bytes()) }
        for v in [w as u16, h as u16, 0, 0, w as u16, h as u16, 0, 0] { b.extend(v.to_le_bytes()) }
        b.extend([self.depth, 2, 0, 0]); b.extend((self.base | 6).to_le_bytes()); b.extend(0u32.to_le_bytes());
        self.c.req(self.shm_major, 3, &b).is_ok()
    }
    fn atom(&mut self, name: &str) -> io::Result<u32> {
        let mut b = (name.len() as u16).to_le_bytes().to_vec(); b.extend([0, 0]); b.extend(name.as_bytes()); b.resize(4 + name.len() + pad(name.len()), 0);
        self.c.req(16, 0, &b)?;
        Ok(u32le(&self.c.reply(&mut self.early)?, 8))
    }
    /// ChangeProperty(Replace) na janela. `fmt` = 8|32.
    fn prop(&mut self, prop: u32, ty: u32, fmt: u8, data: &[u8]) -> io::Result<()> {
        let mut b = vec![]; for v in [self.top, prop, ty] { b.extend(v.to_le_bytes()) }
        b.extend([fmt, 0, 0, 0]); b.extend(((data.len() * 8 / fmt as usize) as u32).to_le_bytes());
        b.extend(data); b.resize(b.len() + pad(data.len()), 0);
        self.c.req(18, 0, &b)
    }
}

impl Platform for X11 {
    fn windowed(&self) -> bool { true }
    fn poll(&mut self) -> Vec<Event> {
        let mut raw = std::mem::take(&mut self.early);
        let mut open = true;
        let (mut mdx, mut mdy) = (0f32, 0f32);
        loop { match self.c.fill(false) { Ok(Some(0)) => break, Ok(Some(_)) => {} _ => { open = false; break } } }
        while let Some(m) = self.c.next() { match m { Msg::Event(e) => raw.push(e), Msg::Error(c) => if std::env::var_os("RC_X11_DEBUG").is_some() { eprintln!("X11 erro de protocolo: código {c}") }, Msg::Reply(r) => if r[1] != 0 { self.retry = true }, Msg::Generic(g) => if let Some((dx, dy)) = self.raw_delta(&g) { mdx += dx; mdy += dy } } }
        let mut out = std::mem::take(&mut self.pending);
        if !open { out.push(Event::Quit) }
        let mut i = 0;
        while i < raw.len() {
            let e = raw[i]; i += 1;
            let (ty, det) = (e[0] & 0x7f, e[1]);
            match ty {
                2 | 3 => {
                    // auto-repeat do X = KeyRelease seguido de KeyPress (mesmo tempo/tecla): descarta o par.
                    // (nas teclas de edição só o release é descartado, para segurar e repetir)
                    let sym = self.keymap.get(det.wrapping_sub(self.min_kc) as usize).copied().unwrap_or(0);
                    if ty == 3 && raw.get(i).is_some_and(|n| n[0] & 0x7f == 2 && n[1] == det && n[4..8] == e[4..8]) { if !matches!(sym, 0xff08 | 0xffff | 0xff51 | 0xff53) { i += 1 } continue }
                    let code = keys::from_keysym(sym);
                    if code != 0 { out.push(Event::Key { code, down: ty == 2 }) }
                    // texto digitado (chat): coluna com Shift; Caps Lock vale para letras; teclas mortas viram o sinal
                    if ty == 2 && e[28] & 4 == 0 {
                        let k = det.wrapping_sub(self.min_kc) as usize;
                        let letter = (0x61..=0x7a).contains(&sym);
                        let up = (e[28] & 1 != 0) != (letter && e[28] & 2 != 0);
                        let mut t = if up { self.shiftmap.get(k).copied().filter(|&v| v != 0).unwrap_or(sym) } else { sym };
                        if up && letter { t = sym - 32 }
                        let c = match t { 0x20..=0x7e | 0xa0..=0xff => char::from_u32(t), 0xffb0..=0xffb9 => char::from_u32(t - 0xffb0 + 0x30), 0xffaf => Some('/'), 0xffad => Some('-'), 0xffae | 0xffac => Some('.'),
                            0xfe50 => Some('`'), 0xfe51 => Some('\''), 0xfe52 => Some('^'), 0xfe53 => Some('~'), _ => None };
                        if let Some(c) = c { out.push(Event::Char(c)) }
                    }
                }
                4 | 5 if u32le(&e, 12) == self.top => { if ty == 4 && det == 1 && self.frame_click(&e) { out.push(Event::Quit) } }
                4 | 5 => {
                    if ty == 4 && det < 4 && !self.grab { out.push(Event::MousePos { x: i16le(&e, 24) as f32, y: i16le(&e, 26) as f32 }) }
                    let down = ty == 4;
                    match det { 1 => out.push(Event::Button { btn: 0, down }), 3 => out.push(Event::Button { btn: 1, down }), 2 => out.push(Event::Button { btn: 2, down }),
                                4 if down => out.push(Event::Scroll(1)), 5 if down => out.push(Event::Scroll(-1)), _ => {} }
                }
                6 if u32le(&e, 12) == self.top => self.set_hover(Some(frame::hit(i16le(&e, 24), i16le(&e, 26), self.outer.0 as i32, self.outer.1 as i32))),
                8 if u32le(&e, 12) == self.top => self.set_hover(None),   // LeaveNotify
                6 => {
                    let p = (i16le(&e, 24), i16le(&e, 26));
                    if self.warping > 0 {   // descarta eventos antigos até o eco do warp (cursor no centro)
                        if p == self.center_i16() { self.warping = 0 }
                    } else if let Some(l) = self.last { if self.grab && self.xi_major == 0 { out.push(Event::MouseMove { dx: (p.0 - l.0) as f32, dy: (p.1 - l.1) as f32 }) } }
                    self.last = Some(p);
                    if !self.grab { out.push(Event::MousePos { x: p.0 as f32, y: p.1 as f32 }) }
                }
                // FocusIn/FocusOut; ignora os gerados por grab/ungrab de teclado (modo 1/2) e os só de ponteiro (detalhe 5+)
                9 | 10 if !matches!(e[8], 1 | 2) && det < 5 => { self.focused = ty == 9; out.push(Event::Focus(self.focused)) }
                12 if u32le(&e, 4) == self.top => self.draw_bar(),   // Expose
                22 if u32le(&e, 4) == self.top => {  // ConfigureNotify da externa
                    let s = (u16le(&e, 20) as u32, u16le(&e, 22) as u32);
                    if s != self.outer { self.outer = s; self.layout(); self.draw_bar() }
                }
                22 => {  // ConfigureNotify
                    let s = (u16le(&e, 20) as u32, u16le(&e, 22) as u32);
                    if s != self.size && s.0 > 0 && s.1 > 0 { self.size = s; out.push(Event::Resize { w: s.0, h: s.1 }) }
                }
                33 if u32le(&e, 12) == self.wm_delete => out.push(Event::Quit),
                _ => {}
            }
        }
        if self.grab && (mdx != 0.0 || mdy != 0.0) { out.push(Event::MouseMove { dx: mdx, dy: mdy }) }
        if self.grab && self.retry { self.retry = false; self.xgrab() }
        if self.warping > 0 && self.last == Some(self.center()) { self.warping -= 1 }
        if self.grab && self.xi_major == 0 && self.warping == 0 && self.last != Some(self.center()) { self.warp() }
        out
    }
    fn split(&mut self, half: Option<u8>, pad: &str) {
        self.pad = crate::gamepad::Pad::open(pad);
        let (w, h) = (self.screen.0 as u32, self.screen.1 as u32);
        let (x, w) = match half { Some(k) => (w / 2 * k as u32, w / 2), None => (0, w) };
        // ConfigureWindow (x, y, largura, altura) na moldura; o gerenciador de janelas pode ajustar
        let mut b = vec![]; for v in [self.top, 0xF, x, 0, w, h.saturating_sub(48)] { b.extend(v.to_le_bytes()) }
        let _ = self.c.req(12, 0, &b); let _ = self.c.s.flush();
    }
    fn fullscreen(&mut self, on: bool) {
        self.fs = on;
        let r = fullscreen_req(self.root, self.top, self.net.0, self.net.1, on);
        let _ = self.c.send(&r); self.layout(); let _ = self.c.s.flush();
    }
    fn grab(&mut self, on: bool) {
        self.grab = on; self.last = None;
        let mut b = vec![]; for v in [self.win, 0x4000, if on { self.win_cursor() } else { 0 }] { b.extend(v.to_le_bytes()) }
        let _ = self.c.req(2, 0, &b);
        if on { self.xgrab(); if self.xi_major == 0 { self.warp() } } else {
            let _ = self.c.req(27, 0, &[0u8; 4]);   // UngrabPointer
            if self.focused { self.warp() }   // o ponteiro reaparece no centro, onde o menu espera
            self.warping = 0;
        }
    }
    #[cfg(target_os = "linux")]
    fn gamepad(&mut self) -> Option<crate::gamepad::PadState> {
        let s = self.pad.poll();
        if s.is_some_and(|s| s.buttons != 0 || s.axes[0].abs() > 0.5 || s.axes[1].abs() > 0.5) { self.pad_used = true }
        s
    }
    fn has_cursor(&self) -> bool { !self.pad_used }   // usando o controle, o jogo desenha o ponteiro
    fn now(&self) -> f64 { self.t0.elapsed().as_secs_f64() }

    /// PutImage ZPixmap em tiras (o pedido tem tamanho máximo `max_req`).
    fn blit(&mut self, w: u32, h: u32, px: &[u32]) {
        if w == 0 || px.len() < (w * h) as usize { return }
        if self.shm_major != 0 && self.shm_put(w, h, px) { return }
        let row = w as usize * 4;
        let rows = ((self.max_req * 4).saturating_sub(24) / row).max(1) as u32;
        let mut y = 0;
        while y < h {
            let n = rows.min(h - y);
            let mut b = Vec::with_capacity(24 + n as usize * row);
            for v in [self.win, self.gc] { b.extend(v.to_le_bytes()) }
            b.extend((w as u16).to_le_bytes()); b.extend((n as u16).to_le_bytes());
            b.extend(0i16.to_le_bytes()); b.extend((y as i16).to_le_bytes()); b.extend([0, self.depth, 0, 0]);
            let src = &px[(y * w) as usize..((y + n) * w) as usize];
            if !self.msb && cfg!(target_endian = "little") { b.extend_from_slice(unsafe { std::slice::from_raw_parts(src.as_ptr() as *const u8, src.len() * 4) }) }
            else { for p in src { b.extend(if self.msb { p.to_be_bytes() } else { p.to_le_bytes() }) } }
            if self.c.req(72, 2, &b).is_err() { return }
            y += n;
        }
    }
    fn vk_exts(&self) -> &'static [&'static str] { &["VK_KHR_surface", "VK_KHR_xcb_surface"] }
    fn vk_surface(&mut self, i: usize, g: *const std::ffi::c_void) -> u64 { let _ = self.c.s.flush(); super::vkx::xcb_surface(i, g, self.win) }
    fn gl_ready(&self) -> bool { self.gl.is_some() }
    fn gl_proc(&self, n: &str) -> *const std::ffi::c_void { self.gl.as_ref().map_or(std::ptr::null(), |g| g.proc(n)) }
    fn present(&mut self) { if let Some(g) = &self.gl { g.swap() } let _ = self.c.s.flush(); }
}

impl Drop for X11 {
    fn drop(&mut self) { let w = self.top.to_le_bytes(); let _ = self.c.req(4, 0, &w); let _ = self.c.s.flush(); }
}
