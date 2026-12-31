//! Gamepad no Windows por XInput (DLL carregada em tempo de execução), no mesmo layout xpad do Linux.
//! O caminho `/dev/input/jsN` é lido como "o N-ésimo controle conectado", para o jogo não precisar saber o SO.
use std::ffi::c_void;

/// Eixos em -1..1 (0 LX, 1 LY, 2 LT, 3 RX, 4 RY, 5 RT, 6/7 direcional) e botões em bits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PadState { pub axes: [f32; 8], pub buttons: u32 }

#[repr(C)] #[derive(Clone, Copy, Default)] struct XGamepad { buttons: u16, lt: u8, rt: u8, lx: i16, ly: i16, rx: i16, ry: i16 }
#[repr(C)] #[derive(Default)] struct XState { packet: u32, pad: XGamepad }
type GetState = unsafe extern "system" fn(u32, *mut XState) -> u32;

#[link(name = "kernel32")] extern "system" { fn LoadLibraryA(n: *const u8) -> isize; fn GetProcAddress(m: isize, n: *const u8) -> *const c_void; }

fn get_state() -> Option<GetState> {
    static F: std::sync::OnceLock<Option<GetState>> = std::sync::OnceLock::new();
    *F.get_or_init(|| ["xinput1_4.dll\0", "xinput1_3.dll\0", "xinput9_1_0.dll\0"].iter().find_map(|dll| unsafe {
        let m = LoadLibraryA(dll.as_ptr()); if m == 0 { return None }
        let p = GetProcAddress(m, b"XInputGetState\0".as_ptr());
        (!p.is_null()).then(|| std::mem::transmute::<*const c_void, GetState>(p))
    }))
}
fn read(slot: u32) -> Option<XGamepad> {
    let (f, mut s) = (get_state()?, XState::default());
    (unsafe { f(slot, &mut s) } == 0).then_some(s.pad)
}
/// Vaga (0..4) do N-ésimo controle conectado.
fn nth(n: usize) -> Option<u32> { (0..4).filter(|&i| read(i).is_some()).nth(n) }
fn index(path: &str) -> Option<usize> { path.strip_prefix("/dev/input/js")?.parse().ok() }
pub fn exists(path: &str) -> bool { index(path).and_then(nth).is_some() }

fn convert(g: XGamepad) -> PadState {
    let stick = |v: i16| (v as f32 / 32767.0).max(-1.0);
    let trigger = |v: u8| v as f32 / 127.5 - 1.0;   // solto = -1, como no Linux
    let b = |m: u16| g.buttons & m != 0;
    let dir = |neg: u16, pos: u16| (b(pos) as i32 - b(neg) as i32) as f32;
    // Y do XInput é positivo para cima; no Linux, para baixo.
    let axes = [stick(g.lx), -stick(g.ly), trigger(g.lt), stick(g.rx), -stick(g.ry), trigger(g.rt), dir(0x4, 0x8), dir(0x1, 0x2)];
    // Ordem xpad: A B X Y LB RB Back Start (Guide) L3 R3
    let map = [(0x1000, 0), (0x2000, 1), (0x4000, 2), (0x8000, 3), (0x100, 4), (0x200, 5), (0x20, 6), (0x10, 7), (0x40, 9), (0x80, 10)];
    PadState { axes, buttons: map.iter().filter(|(m, _)| b(*m)).fold(0, |a, (_, n)| a | 1 << n) }
}

#[derive(Default)]
pub struct Pad { index: Option<usize>, slot: Option<u32>, wait: u32 }

impl Pad {
    pub fn open(path: &str) -> Self {
        let index = index(path);
        Pad { index, slot: index.and_then(nth), wait: 0 }
    }
    /// Estado atual; `None` = sem controle (procura de novo a cada ~60 chamadas: vaga vazia é lenta no XInput).
    pub fn poll(&mut self) -> Option<PadState> {
        let n = self.index?;
        if self.slot.is_none() {
            self.wait += 1;
            if self.wait < 60 { return None }
            self.wait = 0;
            self.slot = nth(n);
        }
        let g = read(self.slot?);
        if g.is_none() { self.slot = None }
        g.map(convert)
    }
}
