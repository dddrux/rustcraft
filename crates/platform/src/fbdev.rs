//! Console Linux / Ferrix: `/dev/fb0` (mmap, 32 bpp) + `/dev/input/event0` (teclado) e `event1` (mouse). Sem libc crate: só `extern "C"` da libc que o std já liga.
use super::{keys::*, Event, Platform};
use std::{ffi::c_void, fs::{File, OpenOptions}, io::{self, Read}, os::{fd::AsRawFd, unix::fs::OpenOptionsExt}, time::Instant};

extern "C" {
    fn mmap(a: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut c_void;
    fn ioctl(fd: i32, req: u32, arg: *mut u8) -> i32;
}
const O_NONBLOCK: i32 = 0o4000;
const EV_KEY: u16 = 1; const EV_REL: u16 = 2; const EV_ABS: u16 = 3;

pub struct Fb { _f: File, map: *mut u32, fw: usize, fh: usize, pitch: usize, kb: Option<File>, ms: Option<File>, t0: Instant, abs: [Option<i32>; 2], down: [bool; 3], alt: bool, first: bool, smooth: bool }
// O ponteiro só é usado pela thread do jogo.
unsafe impl Send for Fb {}

fn nb(p: &str) -> Option<File> { OpenOptions::new().read(true).custom_flags(O_NONBLOCK).open(p).ok() }

/// Linux KEY_* -> código neutro (`keys`). 0 = ignorar.
fn key(c: u16) -> u32 {
    match c {
        1 => ESC, 2..=10 => 49 + (c - 2) as u32, 11 => 48, 14 => BACKSPACE, 15 => TAB, 28 => ENTER, 57 => SPACE, 52 | 83 => 190,
        16..=25 => b"QWERTYUIOP"[(c - 16) as usize] as u32, 30..=38 => b"ASDFGHJKL"[(c - 30) as usize] as u32, 44..=50 => b"ZXCVBNM"[(c - 44) as usize] as u32,
        29 | 97 => CTRL, 42 | 54 => SHIFT, 56 | 100 => ALT, 59..=68 => F1 + (c - 59) as u32, 87 => F1 + 10, 88 => F1 + 11,
        103 => UP, 105 => LEFT, 106 => RIGHT, 108 => DOWN, 111 => DELETE, 102 => HOME, 107 => END, _ => 0,
    }
}

impl Fb {
    pub fn open() -> io::Result<Self> {
        let f = OpenOptions::new().read(true).write(true).open("/dev/fb0")?;
        let fd = f.as_raw_fd();
        let (mut v, mut x) = ([0u8; 160], [0u8; 80]);
        let u = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as usize;
        unsafe { if ioctl(fd, 0x4600, v.as_mut_ptr()) < 0 || ioctl(fd, 0x4602, x.as_mut_ptr()) < 0 { return Err(io::Error::new(io::ErrorKind::Other, "ioctl fb")) } }
        let (fw, fh, bpp, pitch) = (u(&v, 0), u(&v, 4), u(&v, 24), u(&x, 44));
        if bpp != 32 { return Err(io::Error::new(io::ErrorKind::Unsupported, format!("fb {bpp} bpp (precisa 32)"))) }
        let m = unsafe { mmap(std::ptr::null_mut(), pitch * fh, 3, 1, fd, 0) };
        if m as isize == -1 || m.is_null() { return Err(io::Error::new(io::ErrorKind::Other, "mmap fb")) }
        unsafe { std::ptr::write_bytes(m as *mut u32, 0, pitch / 4 * fh) }   // limpa o desktop: as faixas pretas da escala ficam realmente pretas
        // 1ª execução (marcador na pasta do app): perfil leve para o HP 2133 (render em 1/3 da tela, alcance 4, 1 thread). Depois, o menu do jogo manda.
        if std::fs::metadata(".ferrix-tuned").is_err() {
            let mut st = rc_core::settings::get(); st.scale = 3; st.view = 4; st.threads = 1; rc_core::settings::set(st);
            let _ = std::fs::write(".ferrix-tuned", "scale:3 view:4 threads:1\n");
        }
        Ok(Self { _f: f, map: m as *mut u32, fw, fh, pitch: pitch / 4, kb: nb("/dev/input/event0"), ms: nb("/dev/input/event1"), t0: Instant::now(), abs: [None; 2], down: [false; 3], alt: false, first: true, smooth: std::fs::metadata(".ferrix-nosmooth").is_err() })
    }
}

fn drain(f: &mut File, out: &mut Vec<[u8; 16]>) {
    let mut b = [0u8; 16 * 32];
    while let Ok(n) = f.read(&mut b) { if n < 16 { break } for c in b[..n - n % 16].chunks_exact(16) { out.push(c.try_into().unwrap()) } }
}

impl Platform for Fb {
    fn poll(&mut self) -> Vec<Event> {
        let (mut raw, mut ev) = (vec![], vec![]);
        if self.first { self.first = false; ev.push(Event::Resize { w: self.fw as u32, h: self.fh as u32 }) }   // o jogo renderiza em fb/scale e amplia
        if let Some(f) = self.kb.as_mut() { drain(f, &mut raw) }
        if let Some(f) = self.ms.as_mut() { drain(f, &mut raw) }
        let (mut dx, mut dy) = (0f32, 0f32);
        for e in raw {
            let (ty, code, val) = (u16::from_le_bytes([e[8], e[9]]), u16::from_le_bytes([e[10], e[11]]), i32::from_le_bytes([e[12], e[13], e[14], e[15]]));
            match (ty, code) {
                (EV_KEY, 0x110..=0x112) => { let b = (code - 0x110) as usize; let d = val != 0; if self.down[b] != d { self.down[b] = d; ev.push(Event::Button { btn: b as u8, down: d }) } }
                (EV_KEY, c) => { if c == 56 || c == 100 { self.alt = val != 0 } if c == 62 && val == 1 && self.alt { ev.push(Event::Quit) }   // Alt+F4 sai
                    let k = key(c); if k != 0 && val != 2 { ev.push(Event::Key { code: k, down: val != 0 }) } }
                (EV_REL, 0) => dx += val as f32, (EV_REL, 1) => dy += val as f32,
                (EV_REL, 8) => ev.push(Event::Scroll(val.signum())),
                // mouse absoluto (vmmouse do QEMU, 0..65535): vira delta em pixels da tela
                (EV_ABS, a @ 0..=1) => { let i = a as usize; if let Some(o) = self.abs[i] { let d = (val - o) as f32 * if i == 0 { self.fw } else { self.fh } as f32 / 65535.0; if i == 0 { dx += d } else { dy += d } } self.abs[i] = Some(val) }
                _ => {}
            }
        }
        if dx != 0.0 || dy != 0.0 { ev.insert(0, Event::MouseMove { dx, dy }) }
        ev
    }
    fn now(&self) -> f64 { self.t0.elapsed().as_secs_f64() }
    /// Escala por vizinho mais próximo, mantendo a proporção e centralizando.
    fn blit(&mut self, w: u32, h: u32, argb: &[u32]) {
        let (w, h) = (w as usize, h as usize);
        if w == 0 || h == 0 || argb.len() < w * h { return }
        let s = (self.fw * 256 / w).min(self.fh * 256 / h).max(1);
        let (dw, dh) = ((w * s / 256).min(self.fw), (h * s / 256).min(self.fh));
        let (ox, oy) = ((self.fw - dw) / 2, (self.fh - dh) / 2);
        let row = |m: &mut Self, y: usize| unsafe { std::slice::from_raw_parts_mut(m.map.add((oy + y) * m.pitch + ox), dw) };
        if s == 256 { for y in 0..dh { let d = row(self, y); d.copy_from_slice(&argb[y * w..y * w + dw]) } return }   // 1:1: só cópia de linhas
        if s % 256 == 0 {   // escala inteira (perfil leve do Ferrix: 3x): bilinear em inteiros, linha pronta em RAM e cópia sequencial para o fb
            let (k, smooth) = (s / 256, self.smooth);
            upscale(argb, w, h, k, dw, dh, smooth, &mut |y, r| row(self, y).copy_from_slice(r));
            return
        }
        // escala: monta cada linha de origem uma vez numa linha comum (RAM) e copia sequencial para o fb (que é lento para ler/gravar em pontos soltos)
        let xs: Vec<usize> = (0..dw).map(|x| (x * 256 / s).min(w - 1)).collect();
        let (mut tmp, mut last) = (vec![0u32; dw], usize::MAX);
        for y in 0..dh {
            let sy = (y * 256 / s).min(h - 1);
            if sy != last { let src = &argb[sy * w..][..w]; for (d, &x) in tmp.iter_mut().zip(&xs) { *d = src[x] } last = sy }
            row(self, y).copy_from_slice(&tmp);
        }
    }
}

/// Mistura packed 0x00RRGGBB: a*(256-t)/256 + b*t/256 (2 multiplicações para 3 canais, sem estouro).
#[inline(always)] fn lerp(a: u32, b: u32, t: u32) -> u32 {
    let (rb, g) = (((a & 0xFF00FF) * (256 - t) + (b & 0xFF00FF) * t) >> 8 & 0xFF00FF, ((a & 0xFF00) * (256 - t) + (b & 0xFF00) * t) >> 8 & 0xFF00);
    0xFF00_0000 | rb | g
}

/// Amplia k vezes (inteiro). `smooth` = bilinear (horizontal 1x por linha de origem, vertical por linha de saída); senão replica pixels.
/// Custo extra só na saída: ~6 operações inteiras por pixel, sem divisão nem float (o Ferrix roda i586).
fn upscale(src: &[u32], w: usize, h: usize, k: usize, dw: usize, dh: usize, smooth: bool, out: &mut dyn FnMut(usize, &[u32])) {
    let (mut h0, mut h1, mut mix) = (vec![0u32; w * k], vec![0u32; w * k], vec![0u32; dw]);
    let hor = |sy: usize, o: &mut [u32]| {
        let r = &src[sy * w..][..w];
        for x in 0..w {
            let (a, b) = (r[x], r[(x + 1).min(w - 1)]);
            for j in 0..k { o[x * k + j] = if smooth { lerp(a, b, (j * 256 / k) as u32) } else { a } }
        }
    };
    hor(0, &mut h0);
    for sy in 0..h.min(dh.div_ceil(k)) {
        if smooth { hor((sy + 1).min(h - 1), &mut h1) }
        for r in 0..k {
            let y = sy * k + r; if y >= dh { break }
            if !smooth || r == 0 { out(y, &h0[..dw]) } else { let t = (r * 256 / k) as u32; for ((m, &a), &b) in mix.iter_mut().zip(&h0).zip(&h1) { *m = lerp(a, b, t) } out(y, &mix) }
        }
        if smooth { std::mem::swap(&mut h0, &mut h1) } else if sy + 1 < h { hor(sy + 1, &mut h0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upscale_basico() {
        // cor constante continua constante; degradê vira degradê monótono; sem suavização = replicação exata
        let c = vec![0xFF336699u32; 4 * 3]; let mut n = 0;
        upscale(&c, 4, 3, 3, 12, 9, true, &mut |_, r| { n += 1; assert!(r.iter().all(|&p| p == 0xFF336699)) }); assert_eq!(n, 9);
        let g: Vec<u32> = (0..4 * 2).map(|i| 0xFF000000 | ((i % 4) * 60) as u32 * 0x010101).collect();
        upscale(&g, 4, 2, 3, 12, 6, true, &mut |_, r| assert!(r.windows(2).all(|p| p[0] & 255 <= p[1] & 255)));
        let mut rows = vec![]; upscale(&g, 4, 2, 3, 12, 6, false, &mut |y, r| rows.push((y, r.to_vec())));
        assert_eq!(rows[0].1[..3], [g[0]; 3]); assert_eq!(rows[5].1[9..], [g[7]; 3]);
    }
}
