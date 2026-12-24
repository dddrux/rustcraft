//! Controles remapeáveis: `/tecla <ação> <tecla>`, salvos em `teclas.txt`. O jogo continua lendo os códigos padrão.
const NAMES: [&str; 10] = ["frente", "tras", "esquerda", "direita", "pular", "agachar", "inventario", "soltar", "camera", "gesto"];
const DEF: [u32; 10] = [87, 83, 65, 68, 32, 16, 69, 81, 116, 66];

const LABELS: [&str; 10] = ["Frente", "Trás", "Esquerda", "Direita", "Pular", "Agachar", "Inventário", "Soltar", "Câmera", "Gesto"];
/// Ids dos botões da tela de controles.
pub const KEY0: usize = 50; pub const RESET: usize = 60;
/// O que a tela de controles mostra: teclas atuais e a ação esperando uma tecla.
pub static SCREEN: std::sync::Mutex<([u32; 10], Option<usize>)> = std::sync::Mutex::new((DEF, None));
pub fn button_label(id: usize) -> String {
    if id == RESET { return "Restaurar teclas".into() }
    let (keys, wait) = *SCREEN.lock().unwrap();
    let i = id - KEY0;
    format!("{}: {}", LABELS[i], if wait == Some(i) { "> ? <".into() } else { key_name(keys[i]) })
}
pub fn key_name(c: u32) -> String {
    match c {
        32 => "Espaço".into(), 16 => "Shift".into(), 17 => "Ctrl".into(), 18 => "Alt".into(), 9 => "Tab".into(),
        38 => "Cima".into(), 40 => "Baixo".into(), 37 => "Seta esq.".into(), 39 => "Seta dir.".into(), 116 => "F5".into(),
        c => char::from_u32(c).map_or_else(|| c.to_string(), |c| c.to_string()),
    }
}
#[derive(Clone, Copy)] pub struct Binds(pub [u32; 10]);
impl Default for Binds { fn default() -> Self { Binds(DEF) } }
/// Nome de tecla: letra, dígito, espaco, shift, ctrl, alt ou as setas.
pub fn key_code(s: &str) -> Option<u32> {
    match s.to_ascii_lowercase().as_str() {
        "espaco" => Some(32), "shift" => Some(16), "ctrl" => Some(17), "alt" => Some(18), "tab" => Some(9),
        "cima" => Some(38), "baixo" => Some(40), "setaesq" => Some(37), "setadir" => Some(39), "f5" => Some(116),
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => Some(k.to_ascii_uppercase().as_bytes()[0] as u32),
        _ => None,
    }
}
impl Binds {
    /// Tecla física -> código que o jogo entende (0 = a tecla padrão dessa ação agora não faz nada).
    pub fn translate(&self, code: u32) -> u32 {
        if let Some(i) = self.0.iter().position(|&k| k == code) { DEF[i] } else if DEF.contains(&code) { 0 } else { code }
    }
    /// Liga `action` a `key`; se outra ação usava a tecla, as duas trocam.
    pub fn set(&mut self, action: &str, key: &str) -> bool {
        let (Some(i), Some(k)) = (NAMES.iter().position(|&n| n == action), key_code(key)) else { return false };
        self.bind(i, k)
    }
    /// Como `set`, pelo índice da ação e código da tecla (tela de controles).
    pub fn bind(&mut self, i: usize, k: u32) -> bool {
        let known = [9, 16, 17, 18, 32, 37, 38, 39, 40, 116].contains(&k) || (48..=57).contains(&k) || (65..=90).contains(&k);
        if !known { return false }
        // teclas fixas do jogo (hotbar 1-9, chat T, criativo F4 etc.) não podem ser tomadas
        if (49..=57).contains(&k) || k == b'T' as u32 { return false }
        if let Some(j) = self.0.iter().position(|&x| x == k) { self.0[j] = self.0[i] }
        self.0[i] = k; true
    }
    pub fn to_text(&self) -> String { self.0.iter().map(|k| format!("{k}\n")).collect() }
    pub fn from_text(t: &str) -> Self {
        let v: Vec<u32> = t.lines().filter_map(|l| l.trim().parse().ok()).collect();
        <[u32; 10]>::try_from(v).map_or_else(|_| Self::default(), Binds)
    }
}
