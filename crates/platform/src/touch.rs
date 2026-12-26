//! Controles de toque (Android e iOS): joystick, botões e câmera viram `Event`. Coordenadas do buffer.
use super::{keys, Event};

/// Botões: (rótulo, x, y, raio, ação). x negativo = a partir da direita; y negativo = a partir de baixo;
/// x em `MID` +- n = a partir do centro. Coordenadas do buffer (480 linhas).
#[derive(Clone, Copy, PartialEq)] enum Act { Key(u32), Toggle(u32), Mouse(u8), Scroll(i32) }
const MID: i32 = 10000;
const GAME: [(&str, i32, i32, i32, Act); 10] = [
    ("PULA", -62, -76, 40, Act::Key(keys::SPACE)), ("QUEBRA", -158, -62, 36, Act::Mouse(0)),
    ("COLOCA", -62, -176, 36, Act::Mouse(1)), ("AGACHA", -154, -150, 30, Act::Toggle(keys::SHIFT)),
    ("MENU", -34, 34, 26, Act::Key(keys::ESC)), ("INV", -94, 34, 26, Act::Key(69)), ("CAM", -154, 34, 26, Act::Key(116)),
    ("<", MID - 34, 34, 24, Act::Scroll(1)), (">", MID + 34, 34, 24, Act::Scroll(-1)),
    ("SOLTA", -214, 34, 26, Act::Key(81)),
];
const UI: [(&str, i32, i32, i32, Act); 1] = [("X", -30, 30, 24, Act::Key(keys::ESC))];
const STICK: (i32, i32, i32) = (100, -118, 68);
const WASD: [u32; 4] = [87, 65, 83, 68];
fn place(x: i32, y: i32, fb: (u32, u32)) -> (f32, f32) {
    let (w, h) = (fb.0 as i32, fb.1 as i32);
    let x = if x > MID / 2 { w / 2 + x - MID } else if x < 0 { w + x } else { x };
    (x as f32, if y < 0 { (h + y) as f32 } else { y as f32 })
}

/// Fora dos botões: arrastar = olhar · toque curto = colocar · segurar parado = quebrar.
/// Com a câmera solta (menus, inventário) o dedo é o ponteiro.
#[derive(Clone, Copy, PartialEq)] enum Role { Stick, Btn(Act), Look, Pointer }
struct Touch { id: usize, role: Role, x: f32, y: f32, t0: f64, dist: f32, hold: bool }
#[derive(Default)] pub struct Touches { touches: Vec<Touch>, pub out: Vec<Event>, pub grabbed: bool, wasd: [bool; 4], stick: (f32, f32), toggled: bool, center: Option<(f32, f32)>, run: bool }
impl Touches {
    fn set_wasd(&mut self, want: [bool; 4]) {
        for i in 0..4 { if want[i] != self.wasd[i] { self.out.push(Event::Key { code: WASD[i], down: want[i] }) } }
        self.wasd = want;
    }
    fn set_run(&mut self, on: bool) {
        if on != self.run { self.run = on; self.out.push(Event::Key { code: keys::CTRL, down: on }) }
    }
    fn move_stick(&mut self, x: f32, y: f32, fb: (u32, u32)) {
        let (cx, cy) = self.center.unwrap_or_else(|| place(STICK.0, STICK.1, fb));
        let (mut dx, mut dy, r) = (x - cx, y - cy, STICK.2 as f32);
        let len = (dx * dx + dy * dy).sqrt();
        if len > r { dx *= r / len; dy *= r / len }
        self.set_run(dy < -r * 0.92 && len > r * 1.25);   // empurrar além da borda, para a frente
        self.stick = (dx, dy);
        let z = r * 0.35;   // zona morta; diagonais ligam duas teclas
        self.set_wasd([dy < -z, dx < -z, dy > z, dx > z]);
    }
    pub fn down(&mut self, id: usize, x: f32, y: f32, fb: (u32, u32), now: f64) {
        let hit = |b: &&(&str, i32, i32, i32, Act)| { let (bx, by) = place(b.1, b.2, fb); (x - bx).hypot(y - by) <= b.3 as f32 * 1.15 };
        let buttons: &[(&str, i32, i32, i32, Act)] = if self.grabbed { &GAME } else { &UI };
        let role = if let Some(b) = buttons.iter().find(hit) {
            match b.4 {
                Act::Key(code) => self.out.push(Event::Key { code, down: true }),
                Act::Toggle(code) => { self.toggled = !self.toggled; self.out.push(Event::Key { code, down: self.toggled }) }
                Act::Mouse(btn) => self.out.push(Event::Button { btn, down: true }),
                Act::Scroll(d) => self.out.push(Event::Scroll(d)),
            }
            Role::Btn(b.4)
        } else if !self.grabbed {
            if self.touches.iter().any(|t| t.role == Role::Pointer) { return }
            self.out.push(Event::MousePos { x, y }); self.out.push(Event::Button { btn: 0, down: true });
            Role::Pointer
        } else if x < fb.0 as f32 * 0.4 && y > fb.1 as f32 * 0.4 && !self.touches.iter().any(|t| t.role == Role::Stick) {
            self.center = Some((x, y)); self.move_stick(x, y, fb); Role::Stick
        } else { Role::Look };
        self.touches.push(Touch { id, role, x, y, t0: now, dist: 0.0, hold: false });
    }
    pub fn moved(&mut self, id: usize, x: f32, y: f32, fb: (u32, u32)) {
        let Some(t) = self.touches.iter_mut().find(|t| t.id == id) else { return };
        let (dx, dy, role) = (x - t.x, y - t.y, t.role); t.x = x; t.y = y; t.dist += dx.abs() + dy.abs();
        if dx == 0.0 && dy == 0.0 { return }
        match role {
            Role::Stick => self.move_stick(x, y, fb),
            Role::Pointer => self.out.push(Event::MousePos { x, y }),
            _ => if self.grabbed { self.out.push(Event::MouseMove { dx: dx * 1.5, dy: dy * 1.5 }) },
        }
    }
    pub fn up(&mut self, id: usize, cancel: bool, now: f64) {
        let Some(i) = self.touches.iter().position(|t| t.id == id) else { return };
        let t = self.touches.remove(i);
        match t.role {
            Role::Stick => { self.set_wasd([false; 4]); self.set_run(false); self.stick = (0.0, 0.0); self.center = None }
            Role::Btn(Act::Key(code)) => self.out.push(Event::Key { code, down: false }),
            Role::Btn(Act::Mouse(btn)) => self.out.push(Event::Button { btn, down: false }),
            Role::Btn(_) => {}
            Role::Pointer => self.out.push(Event::Button { btn: 0, down: false }),
            Role::Look => {
                if t.hold { self.out.push(Event::Button { btn: 0, down: false }) }
                else if !cancel && t.dist < 12.0 && now - t.t0 < 0.25 { for d in [true, false] { self.out.push(Event::Button { btn: 1, down: d }) } }
            }
        }
    }
    pub fn cancel_all(&mut self) { while let Some(id) = self.touches.first().map(|t| t.id) { self.up(id, true, 0.0) } }
    /// Dedo parado na câmera por 0,3 s segura o botão esquerdo (quebrar).
    pub fn tick(&mut self, now: f64) {
        if !self.grabbed { return }
        for t in &mut self.touches {
            if t.role == Role::Look && !t.hold && t.dist < 12.0 && now - t.t0 > 0.3 { t.hold = true; self.out.push(Event::Button { btn: 0, down: true }) }
        }
    }
    pub fn grab(&mut self, on: bool) {
        self.cancel_all();
        if self.toggled { self.toggled = false; self.out.push(Event::Key { code: keys::SHIFT, down: false }) }
        self.grabbed = on;
    }
    pub fn overlay(&self, fb: (u32, u32)) -> Vec<([f32; 4], u32)> { let mut c = Canvas::default(); self.controls(&mut c, fb); c.0 }
    /// Controles como retângulos (o jogo desenha com o backend ativo).
    fn controls(&self, c: &mut Canvas, fb: (u32, u32)) {
        let buttons: &[(&str, i32, i32, i32, Act)] = if self.grabbed { &GAME } else { &UI };
        for b in buttons {
            let (x, y) = place(b.1, b.2, fb);
            let on = self.touches.iter().any(|t| t.role == Role::Btn(b.4)) || (self.toggled && matches!(b.4, Act::Toggle(_)));
            c.disc(x, y, b.3 as f32, if on { 150 } else { 80 });
            c.text(b.0, x, y);
        }
        if self.grabbed {
            let (x, y) = self.center.unwrap_or_else(|| place(STICK.0, STICK.1, fb));
            c.disc(x, y, STICK.2 as f32, 60);
            c.disc(x + self.stick.0, y + self.stick.1, 28.0, 140);
        }
    }
}

#[derive(Default)] struct Canvas(Vec<([f32; 4], u32)>);
impl Canvas {
    fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: u32) { if x1 > x0 { self.0.push(([x0, y0, x1, y1], c)) } }
    fn disc(&mut self, cx: f32, cy: f32, r: f32, a: u32) {
        let mut y = -r;
        while y < r {
            let m = y + 1.5;
            let out = (r * r - m * m).max(0.0).sqrt();
            let inn = ((r - 2.0) * (r - 2.0) - m * m).max(0.0).sqrt();
            let (y0, y1) = (cy + y, cy + y + 3.0);
            if inn > 0.0 {
                self.rect(cx - inn, y0, cx + inn, y1, a);                                  // miolo escuro
                self.rect(cx - out, y0, cx - inn, y1, 0xffff_ff00 | a); self.rect(cx + inn, y0, cx + out, y1, 0xffff_ff00 | a);   // borda
            } else { self.rect(cx - out, y0, cx + out, y1, 0xffff_ff00 | a) }
            y += 3.0;
        }
    }
    fn text(&mut self, s: &str, cx: f32, cy: f32) {
        const K: i32 = 2;
        let mut x0 = cx as i32 - (s.len() as i32 * 4 - 1) * K / 2;
        for ch in s.bytes() {
            let g: u16 = match ch {   // fonte 3x5, linha de cima nos bits altos
                b'A' => 0o25755, b'B' => 0o65656, b'C' => 0o34443, b'E' => 0o74647, b'G' => 0o34553, b'H' => 0o55755,
                b'I' => 0o72227, b'L' => 0o44447, b'M' => 0o57755, b'N' => 0o65555, b'O' => 0o25552, b'P' => 0o65644,
                b'Q' => 0o25563, b'R' => 0o65655, b'S' => 0o34216, b'T' => 0o72222, b'U' => 0o55557, b'V' => 0o55552,
                b'X' => 0o55255, b'<' => 0o12421, b'>' => 0o42124, _ => 0,
            };
            for row in 0..5 { for col in 0..3 { if g >> (14 - row * 3 - col) & 1 == 1 {
                let (x, y) = ((x0 + col * K) as f32, (cy as i32 - 5 + row * K) as f32);
                self.rect(x, y, x + K as f32, y + K as f32, 0xffff_ffe6);
            } } }
            x0 += 4 * K;
        }
    }
}
