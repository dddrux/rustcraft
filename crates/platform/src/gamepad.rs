//! Gamepad pela API joystick do Linux (`/dev/input/js0`), sem dependências. Layout xpad (Xbox e compatíveis).
use std::{fs::File, io::Read, os::unix::fs::OpenOptionsExt};

/// Eixos em -1..1 (0 LX, 1 LY, 2 LT, 3 RX, 4 RY, 5 RT, 6/7 direcional) e botões em bits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState { pub axes: [f32; 8], pub buttons: u32 }

pub fn exists(path: &str) -> bool { std::path::Path::new(path).exists() }

#[derive(Default)]
pub struct Pad { file: Option<File>, state: PadState, wait: u32, path: String }

impl Pad {
    pub fn open(path: &str) -> Self {
        let mut p = Pad { path: path.into(), ..Pad::default() };
        p.file = std::fs::OpenOptions::new().read(true).custom_flags(0o4000 /* O_NONBLOCK */).open(path).ok();
        p
    }
    /// Estado atual; `None` = sem controle (tenta reconectar a cada ~60 chamadas).
    pub fn poll(&mut self) -> Option<PadState> {
        if self.file.is_none() {
            self.wait += 1;
            if self.wait < 60 { return None }
            *self = Pad::open(&std::mem::take(&mut self.path));
        }
        let f = self.file.as_mut()?;
        let mut e = [0u8; 8];
        loop {
            match f.read(&mut e) {
                Ok(8) => {
                    let (v, ty, n) = (i16::from_le_bytes([e[4], e[5]]), e[6] & 0x7f, e[7] as usize);
                    if ty == 1 && n < 32 { if v != 0 { self.state.buttons |= 1 << n } else { self.state.buttons &= !(1 << n) } }
                    if ty == 2 && n < 8 { self.state.axes[n] = (v as f32 / 32767.0).max(-1.0) }
                }
                Ok(0) => break,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                _ => { *self = Pad { path: std::mem::take(&mut self.path), ..Pad::default() }; return None }   // desconectado
            }
        }
        Some(self.state)
    }
}
