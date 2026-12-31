//! Códigos de tecla neutros = Virtual-Key do Windows (letras/dígitos = ASCII maiúsculo).
//! Cada porta só traduz o seu código nativo para estes; o jogo nunca vê códigos de SO.
pub const BACKSPACE: u32 = 8; pub const TAB: u32 = 9; pub const ENTER: u32 = 13;
pub const SHIFT: u32 = 16; pub const CTRL: u32 = 17; pub const ALT: u32 = 18; pub const ESC: u32 = 27; pub const SPACE: u32 = 32;
pub const LEFT: u32 = 37; pub const UP: u32 = 38; pub const RIGHT: u32 = 39; pub const DOWN: u32 = 40; pub const DELETE: u32 = 46;
pub const F1: u32 = 112;
pub const END: u32 = 35; pub const HOME: u32 = 36;

/// keysym X11 -> código neutro (0 = ignorar).
pub fn from_keysym(s: u32) -> u32 {
    match s {
        0x30..=0x39 | 0x41..=0x5a | 0x20 => s,                 // dígitos, A-Z, espaço
        0x61..=0x7a => s - 32,                                 // a-z -> A-Z
        0x2c | 0x2e | 0xffac | 0xffae => 190,                  // ponto/vírgula (endereço IP)
        0xffb0..=0xffb9 => s - 0xffb0 + 0x30,                  // keypad 0-9
        0xff08 => BACKSPACE, 0xff09 => TAB, 0xff0d => ENTER, 0xff1b => ESC, 0xffff => DELETE,
        0xffe1 | 0xffe2 => SHIFT, 0xffe3 | 0xffe4 => CTRL, 0xffe9 | 0xffea => ALT,
        0xff51 => LEFT, 0xff52 => UP, 0xff53 => RIGHT, 0xff54 => DOWN,
        0xff50 => HOME, 0xff57 => END,
        0xffbe..=0xffc9 => F1 + (s - 0xffbe),                  // F1-F12
        _ => 0,
    }
}

/// Caractere digitado por um AKEYCODE_* (teclado físico no Android; layout US).
pub fn android_char(c: i32, shift: bool) -> Option<char> {
    let pick = |a: char, b: char| Some(if shift { b } else { a });
    match c {
        29..=54 => { let l = (b'a' + (c - 29) as u8) as char; pick(l, l.to_ascii_uppercase()) }
        7..=16 => pick((b'0' + (c - 7) as u8) as char, b")!@#$%^&*("[(c - 7) as usize] as char),
        62 => Some(' '), 55 => pick(',', '<'), 56 => pick('.', '>'), 76 => pick('/', '?'), 69 => pick('-', '_'), 70 => pick('=', '+'), 74 => pick(';', ':'), 75 => pick('\'', '"'),
        _ => None,
    }
}

/// AKEYCODE_* do Android -> código neutro (0 = ignorar).
pub fn from_android(c: i32) -> u32 {
    match c {
        7..=16 => 48 + (c - 7) as u32,                         // 0-9
        29..=54 => 65 + (c - 29) as u32,                       // A-Z
        62 => SPACE, 66 => ENTER, 67 => BACKSPACE, 61 => TAB, 112 => DELETE, 4 | 111 => ESC,
        19 => UP, 20 => DOWN, 21 => LEFT, 22 => RIGHT, 122 => HOME, 123 => END,
        59 | 60 => SHIFT, 113 | 114 => CTRL, 57 | 58 => ALT,
        131..=142 => F1 + (c - 131) as u32,
        _ => 0,
    }
}
