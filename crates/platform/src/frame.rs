//! Moldura própria (sem a do sistema): medidas e teste de clique, comuns a X11 e Win32.
//! A janela externa desenha barra e bordas; o jogo renderiza numa janela filha.
pub const BAR: i32 = 32;
pub const EDGE: i32 = 4;
pub const BTN: i32 = 46;

/// `Resize` usa a numeração do _NET_WM_MOVERESIZE: 0 = canto sup. esq., em sentido horário até 7 = esquerda.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hit { Resize(u32), Move, Min, Max, Close, Game }

pub fn hit(x: i32, y: i32, w: i32, h: i32) -> Hit {
    let (l, r, t, b) = (x < EDGE, x >= w - EDGE, y < EDGE, y >= h - EDGE);
    let c = EDGE * 3;   // cantos mais fáceis de pegar
    if (t && x < c) || (l && y < c) { return Hit::Resize(0) }
    if (t && x >= w - c) || (r && y < c) { return Hit::Resize(2) }
    if (b && x >= w - c) || (r && y >= h - c) { return Hit::Resize(4) }
    if (b && x < c) || (l && y >= h - c) { return Hit::Resize(6) }
    if t { return Hit::Resize(1) }
    if r { return Hit::Resize(3) }
    if b { return Hit::Resize(5) }
    if l { return Hit::Resize(7) }
    if y >= BAR { return Hit::Game }
    match (w - x - 1) / BTN { 0 => Hit::Close, 1 => Hit::Max, 2 => Hit::Min, _ => Hit::Move }
}
