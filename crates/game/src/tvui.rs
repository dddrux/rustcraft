//! Bloco Telão: blocos juntos num plano viram uma tela só (tamanho adaptável, até 16x9) e o botão direito
//! abre a tela gráfica de escolha do vídeo.
use crate::{edit::Field, files, menu, Game};
use rc_core::BlockPos;
use rc_platform::Event;
use std::sync::Mutex;

const ROWS: usize = 4;
const FILE: usize = 60;
const MORE: usize = 70;
const VIDEO: usize = 71;
const SITE: usize = 72;
const PAUSE: usize = 73;
const STOP: usize = 74;
const CLOSE: usize = 75;
pub(crate) const LINK: usize = 76;
const BROWSE: usize = 77;

#[derive(Default)]
struct Ui { files: Vec<String>, page: usize, link: Field }
static UI: Mutex<Ui> = Mutex::new(Ui { files: Vec::new(), page: 0, link: Field::new() });

/// Vídeos da pasta `videos/` do jogo e da pasta de vídeos do usuário.
fn list() -> Vec<String> {
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    let mut out: Vec<String> = ["videos".into(), format!("{home}/Vídeos"), format!("{home}/Videos")].iter()
        .filter_map(|d| std::fs::read_dir(d).ok()).flat_map(|d| d.flatten()).map(|f| f.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| files::VIDEOS.contains(&e.to_ascii_lowercase().as_str())))
        .filter_map(|p| p.to_str().map(String::from)).collect();
    out.sort();
    out
}

/// Nome curto para caber no botão (o fim, quando `tail`).
fn short(s: &str, tail: bool) -> String {
    let n = s.chars().count();
    if n <= 34 { s.into() } else if tail { format!("...{}", s.chars().skip(n - 34).collect::<String>()) } else { format!("{}...", s.chars().take(34).collect::<String>()) }
}

pub(crate) fn buttons(b: &dyn Fn(usize, f32, f32, f32, String) -> menu::Btn) -> Vec<menu::Btn> {
    let u = UI.lock().unwrap();
    let mut v: Vec<menu::Btn> = u.files.iter().skip(u.page * ROWS).take(ROWS).enumerate()
        .map(|(i, f)| b(FILE + i, 40.0, 30.0 + i as f32 * 22.0, 240.0, short(f.rsplit(['/', '\\']).next().unwrap_or(f), false))).collect();
    if u.files.len() > ROWS { v.push(b(MORE, 40.0, 118.0, 118.0, "Mais vídeos...".into())) }
    v.push(b(BROWSE, 162.0, 118.0, 118.0, "Arquivos...".into()));
    // com texto, o rótulo fica vazio: `draw_link` desenha por cima (seleção e cursor)
    let link = if u.link.is_empty() { "Digite o link aqui".into() } else { String::new() };
    v.push(b(LINK, 40.0, 144.0, 240.0, link));
    v.push(b(VIDEO, 40.0, 168.0, 118.0, "Tocar vídeo".into()));
    v.push(b(SITE, 162.0, 168.0, 118.0, "Abrir site".into()));
    v.push(b(PAUSE, 40.0, 194.0, 78.0, "Pausar".into()));
    v.push(b(STOP, 121.0, 194.0, 78.0, "Desligar".into()));
    v.push(b(CLOSE, 202.0, 194.0, 78.0, "Fechar".into()));
    v
}

pub(crate) fn draw_link(b: &mut rc_gfx::Batch, k: &menu::Btn, s: f32, caret: bool) {
    let u = UI.lock().unwrap();
    if !u.link.is_empty() { u.link.draw(b, k.x + 4.0 * s, k.y + 6.0 * s, s, k.w - 8.0 * s, 0xFFFFFFFF, caret) }
}

/// Maior retângulo cheio que contém a origem (15 para cada lado, 8 para cima e baixo; no máximo 16x9).
fn rect(has: impl Fn(i32, i32) -> bool) -> (i32, i32, i32, i32) {
    let (mut best, mut area) = ((0, 0, 0, 0), 1);
    let full = |x: i32, y0: i32, y1: i32| (y0..=y1).all(|y| has(x, y));
    for y0 in (-8..=0).rev() {
        if !has(0, y0) { break }
        for y1 in 0..=8.min(y0 + 8) {
            if !full(0, y0, y1) { break }
            let (mut x0, mut x1) = (0, 0);
            while x0 > -15 && full(x0 - 1, y0, y1) { x0 -= 1 }
            while x1 < 15 && x1 - x0 < 15 && full(x1 + 1, y0, y1) { x1 += 1 }
            x0 = x0.max(x1 - 15);
            let a = (x1 - x0 + 1) * (y1 - y0 + 1);
            if a > area { (best, area) = ((x0, x1, y0, y1), a) }
        }
    }
    best
}

impl Game {
    /// (base no centro, largura, altura) da tela que passa pelo bloco `a`, virada para `dir`.
    pub(crate) fn telao_shape(&self, a: BlockPos, dir: u8) -> ([f32; 3], f32, f32) {
        let f: [i32; 2] = match dir & 3 { 0 => [0, 1], 1 => [-1, 0], 2 => [0, -1], _ => [1, 0] };
        let right = [-f[1], f[0]];
        let (x0, x1, y0, y1) = rect(|x, y| self.world.get(BlockPos::new(a.x + right[0] * x, a.y + y, a.z + right[1] * x)) == rc_world::block::TELAO);
        let mid = (x0 + x1) as f32 / 2.0;
        let pos = [a.x as f32 + 0.5 + right[0] as f32 * mid - f[0] as f32 * 0.505, (a.y + y0) as f32, a.z as f32 + 0.5 + right[1] as f32 * mid - f[1] as f32 * 0.505];
        (pos, (x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32)
    }
    /// Botão direito num bloco Telão: a tela passa para ele e abre a escolha de vídeo.
    pub(crate) fn telao_open(&mut self, a: BlockPos, face: [i32; 3]) {
        if !self.guest() {
            let dir = match (face[0], face[2]) { (0, -1) => 0, (1, 0) => 1, (0, 1) => 2, (-1, 0) => 3, _ => ((self.player.yaw / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as u8 };
            self.tv_anchor(a, dir);
        }
        *UI.lock().unwrap() = Ui { files: if self.guest() { vec![] } else { list() }, ..Default::default() };
        self.menu = menu::TV;
        self.attack = false;
        self.keys = [false; 256];
        self.cur = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0);
    }
    pub(crate) fn telao_play(&mut self, arg: String) {
        self.menu = 0;
        if let Err(e) = self.tv_command(&arg) { self.print(0xff5555ff, e) }
    }
    pub(crate) fn tvui_input(&mut self, e: Event) {
        match e {
            Event::MouseMove { dx, dy } => self.cur = ((self.cur.0 + dx).clamp(0.0, self.size.0 as f32), (self.cur.1 + dy).clamp(0.0, self.size.1 as f32)),
            Event::MousePos { x, y } => self.cur = (x, y),
            Event::Resize { w, h } => self.size = (w, h),
            Event::Char(_) | Event::Key { down: true, .. } => { let (sh, ct) = (self.keys[16], self.keys[17]); UI.lock().unwrap().link.input(e, sh, ct, 390, |_| true); }
            Event::Button { btn: 0, down: true } => {
                let Some(i) = menu::hit(menu::TV, &rc_core::settings::get(), self.size.0, self.size.1, self.cur.0, self.cur.1) else { return };
                if let Some(s) = &self.sounds { s.click() }
                let (link, file) = {
                    let mut u = UI.lock().unwrap();
                    if i == MORE { u.page = (u.page + 1) % u.files.len().div_ceil(ROWS).max(1) }
                    (u.link.trim().to_string(), (FILE..FILE + ROWS).contains(&i).then(|| u.files.get(u.page * ROWS + i - FILE).cloned()).flatten())
                };
                match i {
                    VIDEO if !link.is_empty() => self.telao_play(format!("video {link}")),
                    SITE if !link.is_empty() => self.telao_play(link),
                    PAUSE => self.telao_play("pausar".into()),
                    STOP => self.telao_play("parar".into()),
                    CLOSE => self.menu = 0,
                    BROWSE if self.guest() => { self.menu = 0; self.print(0xff5555ff, "Só o anfitrião escolhe arquivos".into()) }
                    BROWSE => files::open(menu::TV, files::VIDEOS),
                    _ => if let Some(f) = file { self.telao_play(f) }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tela_cresce_com_os_blocos() {
        assert_eq!(super::rect(|x, y| x == 0 && y == 0), (0, 0, 0, 0));
        assert_eq!(super::rect(|x, y| (-1..=2).contains(&x) && (0..=1).contains(&y)), (-1, 2, 0, 1));
        // bloco sobrando não estraga o retângulo
        assert_eq!(super::rect(|x, y| (0..4).contains(&x) && (0..3).contains(&y) || (x, y) == (4, 0)), (0, 3, 0, 2));
        let (x0, x1, y0, y1) = super::rect(|_, _| true);
        assert_eq!((x1 - x0 + 1, y1 - y0 + 1), (16, 9));
    }
}
