//! Telão multiplayer (`/tv`), no estilo WebDisplays: o anfitrião roda o navegador ou o vídeo e transmite a imagem
//! e o som (porta do jogo + 1); quem assiste não precisa instalar nada e, se liberado, clica e digita na tela.
use crate::tvsrc::{self, packet, Packet, Source, PACKET};
use crate::{jpeg, Game};
use rc_gfx::{Batch, Pipeline, Vertex};
use rc_platform::{keys, Event};
use rc_core::BlockPos;
use std::net::TcpListener;
use std::sync::mpsc;
use std::time::Duration;

type Image = (usize, usize, Vec<u32>);
/// Base no centro (x, y, z), direção 0..3, largura e altura em blocos.
#[derive(Clone, Copy, PartialEq)]
struct Screen { pos: [f32; 3], dir: f32, w: f32, h: f32 }
impl Screen {
    fn data(&self) -> Vec<u8> { [self.pos[0], self.pos[1], self.pos[2], self.dir, self.w, self.h].iter().flat_map(|v| v.to_le_bytes()).collect() }
    fn parse(d: &[u8]) -> Option<Screen> {
        if d.len() != 24 { return None }
        let v: [f32; 6] = std::array::from_fn(|i| f32::from_le_bytes([d[i * 4], d[i * 4 + 1], d[i * 4 + 2], d[i * 4 + 3]]));
        (v.iter().all(|x| x.is_finite()) && (1.0..=32.0).contains(&v[4]) && (1.0..=32.0).contains(&v[5])).then(|| Screen { pos: [v[0], v[1], v[2]], dir: v[3], w: v[4], h: v[5] })
    }
}

#[derive(Default)]
pub struct Tv {
    screen: Option<Screen>,
    frame: Image,
    source: Option<Source>,
    decoder: Option<(mpsc::SyncSender<Packet>, mpsc::Receiver<Image>)>,
    /// JPEG mais novo à espera do decodificador, e o último (para quem entra depois)
    pending: Option<Packet>,
    last: Option<Packet>,
    textured: bool,
    host: bool,
    listener: Option<TcpListener>,
    clients: Vec<mpsc::SyncSender<Packet>>,
    inbox: Option<(mpsc::Sender<Packet>, mpsc::Receiver<Packet>)>,
    /// convidados podem clicar, digitar e trocar de página
    open: bool,
    web: bool,
    typing: bool,
    /// andamento do vídeo (posição, duração, parado) e o tick em que chegou
    info: Option<(f32, f32, bool, u64)>,
    /// blocos da parede-tela e o id deles (quebrou = desliga)
    wall: (Vec<BlockPos>, u16),
    /// bloco Telão que manda na tela, e a direção dela
    anchor: Option<(BlockPos, u8)>,
    volume: Option<u32>,
    /// Alcance de exibição em blocos (`/tv distancia`); além dele nada é decodificado nem desenhado.
    range: Option<u32>,
    far: bool,
    epoch: u8,
}

/// JPEG custa alguns ms por quadro: decodifica fora do laço do jogo.
fn decoder() -> (mpsc::SyncSender<Packet>, mpsc::Receiver<Image>) {
    let ((tx, jobs), (done, rx)) = (mpsc::sync_channel::<Packet>(1), mpsc::sync_channel(1));
    std::thread::spawn(move || for p in jobs { if let Some(i) = jpeg::decode(&p[1..]) { if done.send(i).is_err() { break } } });
    (tx, rx)
}
/// Direção (x, z) para dentro da tela; `dir` segue o yaw em passos de 90°.
fn forward(dir: f32) -> [f32; 2] { match dir as i32 & 3 { 0 => [0.0, 1.0], 1 => [-1.0, 0.0], 2 => [0.0, -1.0], _ => [1.0, 0.0] } }
fn web_url(u: &str) -> bool { (u.starts_with("http://") || u.starts_with("https://")) && u.len() < 400 }

impl Tv {
    fn send(&mut self, p: &Packet) {
        // cliente lento perde quadros (continua em dia com os outros); só sai quem desconectou
        self.clients.retain(|c| !matches!(c.try_send(p.clone()), Err(mpsc::TrySendError::Disconnected(_))));
    }
    fn accept(&mut self) {
        let Some(l) = &self.listener else { return };
        while let Ok((mut s, _)) = l.accept() {
            if self.clients.len() >= 8 || s.set_nonblocking(false).is_err() || s.set_nodelay(true).is_err() { continue }
            let _ = s.set_write_timeout(Some(Duration::from_secs(5)));
            let Ok(mut up) = s.try_clone() else { continue };
            let (tx, rx) = mpsc::sync_channel::<Packet>(12);
            if let Some(sc) = self.screen { let _ = tx.try_send(packet(b'S', &sc.data())); }
            if let Some(v) = &self.last { let _ = tx.try_send(v.clone()); }
            std::thread::spawn(move || for p in rx { if tvsrc::write(&mut s, &p).is_err() { break } });
            let inbox = self.inbox.get_or_insert_with(mpsc::channel).0.clone();
            std::thread::spawn(move || while let Some(p) = tvsrc::read(&mut up, 512) { if inbox.send(std::sync::Arc::new(p)).is_err() { break } });
            self.clients.push(tx);
        }
    }
    fn clear_image(&mut self) { self.frame = Default::default(); self.decoder = None; self.pending = None; self.last = None; self.info = None; }
    fn off(&mut self) {
        self.source = None; self.screen = None; self.typing = false; self.wall = Default::default(); self.anchor = None;
        self.clear_image();
        self.send(&packet(b'O', &[]));
    }
}

impl Game {
    /// Parede lisa de um mesmo bloco (2x2 até 16x9) na mira vira a tela; senão, telão solto 7 blocos à frente.
    fn tv_place(&self) -> (Screen, Vec<BlockPos>, u16) {
        if let Some(h) = self.player.target(&self.world) {
            let n = [h.prev.x - h.pos.x, h.prev.y - h.pos.y, h.prev.z - h.pos.z];
            if n[1] == 0 {
                let dir = match (n[0], n[2]) { (0, -1) => 0, (1, 0) => 1, (0, 1) => 2, _ => 3 };
                let f = forward(dir as f32);
                let right = [-f[1] as i32, f[0] as i32];
                let id = self.world.get(h.pos);
                let at = |x: i32, y: i32| BlockPos::new(h.pos.x + right[0] * x, h.pos.y + y, h.pos.z + right[1] * x);
                let (mut cells, mut i) = (vec![(0i32, 0i32)], 0);
                while i < cells.len() && cells.len() <= 144 {
                    let (x, y) = cells[i];
                    for c in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] { if !cells.contains(&c) && self.world.get(at(c.0, c.1)) == id { cells.push(c) } }
                    i += 1;
                }
                let range = |v: fn(&(i32, i32)) -> i32| (cells.iter().map(v).min().unwrap_or(0), cells.iter().map(v).max().unwrap_or(0));
                let ((x0, x1), (y0, y1)) = (range(|c| c.0), range(|c| c.1));
                let (w, hh) = (x1 - x0 + 1, y1 - y0 + 1);
                if (2..=16).contains(&w) && (2..=9).contains(&hh) && cells.len() == (w * hh) as usize {
                    let mid = (x0 + x1) as f32 / 2.0;
                    let pos = [h.pos.x as f32 + 0.5 + right[0] as f32 * mid - f[0] * 0.505, (h.pos.y + y0) as f32, h.pos.z as f32 + 0.5 + right[1] as f32 * mid - f[1] * 0.505];
                    return (Screen { pos, dir: dir as f32, w: w as f32, h: hh as f32 }, cells.iter().map(|c| at(c.0, c.1)).collect(), id);
                }
            }
        }
        let dir = ((self.player.yaw / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as f32;
        let (f, p) = (forward(dir), self.player.pos);
        (Screen { pos: [p[0] + f[0] * 7.0, p[1].floor() + 1.0, p[2] + f[1] * 7.0], dir, w: 8.0, h: 4.5 }, vec![], 0)
    }
    /// A tela passa para o bloco Telão `a`.
    pub(crate) fn tv_anchor(&mut self, a: BlockPos, dir: u8) {
        self.tv.anchor = Some((a, dir));
        self.tv.wall = (vec![a], rc_world::block::TELAO);
        self.tv_resize();
    }
    fn tv_resize(&mut self) {
        let Some((a, dir)) = self.tv.anchor else { return };
        if !self.world.loaded(a) || self.world.get(a) != rc_world::block::TELAO { return }
        let (pos, w, h) = self.telao_shape(a, dir);
        let s = Screen { pos, dir: dir as f32, w, h };
        if self.tv.screen != Some(s) { self.tv.screen = Some(s); self.tv.send(&packet(b'S', &s.data())); }
    }
    /// Ponto da tela na mira: (x, y) em blocos a partir do canto de baixo à esquerda.
    fn tv_hit(&self) -> Option<(f32, f32)> {
        let s = self.tv.screen?;
        let (eye, d, f) = (self.player.eye(), self.player.dir(), forward(s.dir));
        let into = d[0] * f[0] + d[2] * f[1];
        let t = ((s.pos[0] - eye[0]) * f[0] + (s.pos[2] - eye[2]) * f[1]) / into;
        if !(into > 0.05 && t > 0.0 && t < 24.0) { return None }
        let hit: [f32; 3] = std::array::from_fn(|i| eye[i] + d[i] * t);
        let (x, y) = ((hit[0] - s.pos[0]) * -f[1] + (hit[2] - s.pos[2]) * f[0] + s.w / 2.0, hit[1] - s.pos[1]);
        ((0.0..=s.w).contains(&x) && (0.0..=s.h).contains(&y)).then_some((x, y))
    }
    /// Ponto da imagem na mira, em 0..65535.
    fn tv_aim(&self) -> Option<[u16; 2]> {
        let s = self.tv.screen?;
        let (x, y) = self.tv_hit()?;
        let (u, v) = (x / s.w, 1.0 - y / s.h);
        // a imagem guarda a proporção dentro da tela
        let (iw, ih) = self.tv_fit(s);
        let (u, v) = ((u - 0.5) * s.w / iw + 0.5, (v - 0.5) * s.h / ih + 0.5);
        ((0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v)).then(|| [(u * 65535.0) as u16, (v * 65535.0) as u16])
    }
    /// Borda do próprio bloco que fica à mostra em volta da imagem (0 = telão solto, sem blocos atrás).
    fn tv_bezel(&self, s: Screen) -> f32 {
        let f = forward(s.dir);
        let back = BlockPos::new((s.pos[0] + f[0] * 0.3).floor() as i32, (s.pos[1] + 0.5).floor() as i32, (s.pos[2] + f[1] * 0.3).floor() as i32);
        // com largura par o centro cai na divisa: olha um pouco para o lado
        let side = BlockPos::new((s.pos[0] + f[0] * 0.3 - f[1] * 0.25).floor() as i32, back.y, (s.pos[2] + f[1] * 0.3 + f[0] * 0.25).floor() as i32);
        if self.world.get(back) != 0 || self.world.get(side) != 0 { 1.0 / 16.0 } else { 0.0 }
    }
    /// Afastamento da face do bloco: cresce com a distância para a profundidade não "brigar" (triângulos pretos).
    fn tv_lift(&self, s: Screen) -> f32 {
        let d = (self.player.pos[0] - s.pos[0]).hypot(self.player.pos[2] - s.pos[2]);
        (d * 0.002).clamp(0.01, 0.1)
    }
    fn tv_fit(&self, s: Screen) -> (f32, f32) {
        let (w, h, e) = (self.tv.frame.0, self.tv.frame.1, 2.0 * self.tv_bezel(s));
        if w == 0 || h == 0 { return (s.w - e, s.h - e) }
        let k = ((s.w - e) / w as f32).min((s.h - e) / h as f32);
        (w as f32 * k, h as f32 * k)
    }
    /// Entrada local: o anfitrião aplica direto; o convidado manda ao anfitrião.
    fn tv_act(&mut self, p: Packet) {
        if let Some(s) = &self.tv.source { s.send(p) }
    }
    /// true = o evento era para o telão.
    pub(crate) fn tv_input(&mut self, e: Event) -> bool {
        // apertar o controle anima a mão, com ou sem telão ligado
        if matches!(e, Event::Button { btn: 1, down: true }) && self.player.hotbar.held() == rc_world::block::REMOTE { self.anim.press_t = 8 }
        if self.tv.screen.is_none() { self.tv.typing = false; return false }
        if self.tv.typing {
            let (shift, ctrl) = (self.keys[16], self.keys[17]);
            let mods = if ctrl { 2 } else { 0 } | if shift { 8 } else { 0 };   // bits do CDP
            match e {
                Event::Key { code: keys::ESC, down: true } => { self.tv.typing = false; self.print(0xffffffff, "Teclado solto".into()) }
                Event::Key { code: 86, down: true } if ctrl => { let t = crate::edit::clipboard(); if !t.is_empty() { self.tv_act(packet(b'T', t.as_bytes())) } }
                Event::Key { code: c @ (keys::BACKSPACE | keys::TAB | keys::ENTER | keys::DELETE | keys::END | keys::HOME | keys::LEFT..=keys::DOWN), down: true } => self.tv_act(packet(b'K', &[c as u8, mods])),
                Event::Key { code: 65, down: true } if ctrl => self.tv_act(packet(b'K', &[65, mods])),
                Event::Char(c) if !c.is_control() && !ctrl => self.tv_act(packet(b'T', c.to_string().as_bytes())),
                Event::Key { .. } | Event::Char(_) => {}
                _ => return self.tv_click(e),
            }
            self.keys = [false; 256];
            (self.keys[16], self.keys[17]) = (shift, ctrl);
            return true;
        }
        if let Event::Key { code: 75, down: true } = e {   // K: teclado na tela
            if self.tv_aim().is_some() {
                self.tv.typing = true;
                self.keys = [false; 256];
                self.print(0xffffffff, "Digitando no telão (Esc sai)".into());
                return true;
            }
        }
        self.tv_click(e)
    }
    fn tv_click(&mut self, e: Event) -> bool {
        if !matches!(e, Event::Button { btn: 1, down: true } | Event::Scroll(_)) { return false }
        // com o bloco Telão na mão o clique coloca blocos; agachado (ou em vídeo de um Telão) abre a escolha
        let right = matches!(e, Event::Button { .. });
        if right && self.tv_remote() {
            if let Some(at) = self.tv_hit() { self.tv_control(at); return true }
        }
        if right && (self.player.hotbar.held() == rc_world::block::TELAO || self.tv.anchor.is_some() && (self.player.sneak || !self.tv.web)) { return false }
        let Some([x, y]) = self.tv_aim() else { return false };
        let mut d = [x.to_le_bytes(), y.to_le_bytes()].concat();
        match e {
            Event::Scroll(n) => { if !self.tv.web && !self.guest() { return false } d.push(n.clamp(-1, 1) as i8 as u8); self.tv_act(packet(b'W', &d)) }
            _ if !self.tv.web && !self.guest() => self.tv_act(packet(b'P', &[])),   // vídeo: clique pausa
            _ => self.tv_act(packet(b'M', &d)),
        }
        true
    }
    /// Controle remoto na mão e um vídeo (não um site) tocando: os controles aparecem na tela.
    fn tv_remote(&self) -> bool { self.player.hotbar.held() == rc_world::block::REMOTE && self.tv.info.is_some_and(|i| self.ticks.saturating_sub(i.3) < 40) }
    /// Clique na tela com o controle: barra salta, botões voltam/avançam 10 s, o resto pausa.
    fn tv_control(&mut self, (x, y): (f32, f32)) {
        let (Some(s), Some((pos, dur, paused, at))) = (self.tv.screen, self.tv.info) else { return };
        let [back, _, ahead, bar] = controls(s.w, s.h, self.tv_bezel(s));
        let in_ = |r: [f32; 4]| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3];
        let to = if in_(back) { Some(pos - 10.0) } else if in_(ahead) { Some(pos + 10.0) } else if in_(bar) && dur > 0.0 { Some((x - bar[0]) / (bar[2] - bar[0]) * dur) } else { None };
        match to {
            Some(t) => {
                let t = t.clamp(0.0, if dur > 0.0 { dur } else { f32::MAX });
                self.tv.info = Some((t, dur, paused, at));   // cliques seguidos somam
                self.tv_act(packet(b'J', &t.to_le_bytes()));
            }
            None => self.tv_act(packet(b'P', &[])),
        }
    }
    /// Barra de andamento e botões desenhados sobre a imagem.
    fn tv_controls(&self) -> Option<Batch> {
        if !self.tv_remote() { return None }
        let (s, (pos, dur, paused, _)) = (self.tv.screen?, self.tv.info?);
        let f = forward(s.dir);
        let right = [-f[1], f[0]];
        let base = self.tv_lift(s);
        if (self.player.pos[0] - s.pos[0]) * f[0] + (self.player.pos[2] - s.pos[2]) * f[1] >= 0.0 { return None }
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Translucent, vertices: vec![], indices: vec![], id: 0 };
        // pontos no plano da tela, em sentido anti-horário (3 pontos = repete o último)
        let mut poly = |c: [(f32, f32); 4], lift: f32, rgba: u32| {
            let n = b.vertices.len() as u32;
            for (x, y) in c { b.vertices.push(Vertex { pos: [s.pos[0] + right[0] * (x - s.w / 2.0) - f[0] * (base + lift), s.pos[1] + y, s.pos[2] + right[1] * (x - s.w / 2.0) - f[1] * (base + lift)], uv: [0; 2], rgba, tile: 0 }) }
            b.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        };
        let rect = |r: [f32; 4]| [(r[0], r[1]), (r[2], r[1]), (r[2], r[3]), (r[0], r[3])];
        let [back, play, ahead, bar] = controls(s.w, s.h, self.tv_bezel(s));
        let aim = self.tv_hit();
        for r in [back, play, ahead] {
            let hov = aim.is_some_and(|(x, y)| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]);
            poly(rect(r), 0.012, if hov { 0x5060a0fe } else { 0x202028fe });
        }
        let k = if dur > 0.0 { (pos / dur).clamp(0.0, 1.0) } else { 0.0 };
        let thin = (bar[3] - bar[1]) * 0.3;
        let mid = (bar[1] + bar[3]) / 2.0;
        let x = bar[0] + (bar[2] - bar[0]) * k;
        poly(rect([bar[0], mid - thin / 2.0, bar[2], mid + thin / 2.0]), 0.012, 0x505058fe);
        poly(rect([bar[0], mid - thin / 2.0, x, mid + thin / 2.0]), 0.014, 0xe03030fe);
        poly(rect([x - thin * 0.6, mid - thin, x + thin * 0.6, mid + thin]), 0.016, 0xfffffffe);
        // ícones: triângulo para a direita/esquerda dentro de um quadrado de lado 1
        let white = 0xfffffffe;
        let mut tri = |r: [f32; 4], x0: f32, x1: f32, left: bool| {
            let (w, h) = (r[2] - r[0], r[3] - r[1]);
            let p = |u: f32, v: f32| (r[0] + u * w, r[1] + v * h);
            let c = if left { [p(x1, 0.25), p(x1, 0.75), p(x0, 0.5), p(x0, 0.5)] } else { [p(x0, 0.25), p(x1, 0.5), p(x0, 0.75), p(x0, 0.75)] };
            poly(c, 0.016, white);
        };
        tri(back, 0.18, 0.5, true); tri(back, 0.5, 0.82, true);
        tri(ahead, 0.18, 0.5, false); tri(ahead, 0.5, 0.82, false);
        if paused { tri(play, 0.3, 0.75, false) } else {
            let w = play[2] - play[0];
            for u in [0.3, 0.56] { poly(rect([play[0] + u * w, play[1] + (play[3] - play[1]) * 0.25, play[0] + (u + 0.14) * w, play[1] + (play[3] - play[1]) * 0.75]), 0.016, white) }
        }
        Some(b)
    }
    /// Tempo "1:05 / 3:20" embaixo da mira enquanto o controle está apontado para a tela.
    pub(crate) fn tv_time(&self) -> Option<String> {
        if !self.tv_remote() || self.tv_hit().is_none() { return None }
        let (pos, dur, ..) = self.tv.info?;
        let t = |s: f32| format!("{}:{:02}", s as u32 / 60, s as u32 % 60);
        Some(if dur > 0.0 { format!("{} / {}", t(pos), t(dur)) } else { t(pos) })
    }
    pub(crate) fn tv_batch(&self) -> Option<Vec<Batch>> {
        if self.tv.far { return None }
        let mut v = self.tv_image()?;
        v.extend(self.tv_controls());
        Some(v)
    }
    pub(crate) fn tv_command(&mut self, arg: &str) -> Result<(), String> {
        let (word, rest) = arg.split_once(' ').unwrap_or((arg, ""));
        let rest = rest.trim();
        if word == "volume" {
            self.tv.volume = Some(rest.parse::<u32>().map_err(|_| "Use /tv volume 0-100")?.min(100));
            return Ok(());
        }
        if word == "distancia" {
            self.tv.range = Some(rest.parse::<u32>().map_err(|_| "Use /tv distancia 16-256")?.clamp(16, 256));
            return Ok(());
        }
        match word {
            "" => return Err("Use /tv <site|arquivo> | video <link> | pausar | parar | voltar | recarregar | digitar <texto> | enter | liberar | trancar | volume <0-100> | distancia <16-256>".into()),
            "parar" | "liberar" | "trancar" if self.guest() => return Err("Só o anfitrião pode".into()),
            "parar" => self.tv.off(),
            "liberar" | "trancar" => { self.tv.open = word == "liberar"; self.print(0xffffffff, format!("Telão {}", if self.tv.open { "liberado para todos" } else { "só o anfitrião controla" })) }
            "pausar" => self.tv_act(packet(b'P', &[])),
            "voltar" => self.tv_act(packet(b'B', &[])),
            "recarregar" => self.tv_act(packet(b'R', &[])),
            "enter" => self.tv_act(packet(b'K', &[keys::ENTER as u8, 0])),
            "digitar" => self.tv_act(packet(b'T', rest.as_bytes())),
            _ => {
                let video = word == "video" && !rest.is_empty();
                let mut input = if video { rest } else { arg }.trim_matches('"').to_string();
                let path = [input.clone(), format!("videos/{input}")].into_iter().find(|p| std::path::Path::new(p).is_file());
                let ext = input.split('?').next().unwrap_or("").rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                let media = matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "avi" | "mov" | "m4v" | "m3u8" | "ts" | "mp3" | "ogg");
                if path.is_none() && !input.contains("://") {
                    if !input.contains('.') || input.contains(' ') || media { return Err(format!("Arquivo ou site não encontrado: {input}")) }
                    input = format!("https://{input}");
                }
                if self.guest() {
                    if !web_url(&input) || video { return Err("Convidado só abre sites (e com o telão liberado)".into()) }
                    self.tv_act(packet(b'U', input.as_bytes()));
                    return Ok(());
                }
                if path.is_none() && !web_url(&input) { return Err("Só endereços http(s)".into()) }
                // navegador já aberto: só troca de página (mantém login e cookies)
                if self.tv.web && self.tv.source.is_some() && path.is_none() && !media && !video {
                    self.tv_act(packet(b'U', input.as_bytes()));
                    return Ok(());
                }
                let (screen, wall, id) = match self.tv.screen { Some(s) => (s, std::mem::take(&mut self.tv.wall.0), self.tv.wall.1), None => self.tv_place() };
                self.tv.source = None;   // fecha o anterior antes (mesmo perfil do navegador)
                self.tv.clear_image();
                let web = path.is_none() && !media && !video;
                self.tv.source = Some(if web {
                    let w = 854.min((720.0 * screen.w / screen.h) as u32);
                    tvsrc::browser(input, (w, (w as f32 * screen.h / screen.w) as u32))
                } else { tvsrc::video(path.unwrap_or(input), video) });
                (self.tv.screen, self.tv.wall, self.tv.web, self.tv.host) = (Some(screen), (wall, id), web, true);
                self.tv.send(&packet(b'S', &screen.data()));
                self.print(0xffffffff, if web { "Abrindo o navegador. Botão direito clica, K digita" } else { "Telão ligado. Botão direito pausa" }.into());
            }
        }
        Ok(())
    }
    /// Uma vez por quadro: rede, fila de imagem e som.
    pub(crate) fn tv_update(&mut self) {
        if cfg!(target_arch = "wasm32") { return }
        let guest = self.guest();
        // saiu do mundo, ou trocou entre anfitrião e convidado: desliga tudo
        if self.title || (guest && self.tv.host) || (!guest && !self.tv.host && self.tv.source.is_some()) {
            self.tv = Tv { volume: self.tv.volume, range: self.tv.range, ..Default::default() };
            if self.title { return }
        }
        match &self.net {
            Some(n) if guest => if self.tv.source.is_none() { if let Some(mut a) = n.addr() { a.set_port(a.port().wrapping_add(1)); self.tv.source = Some(tvsrc::receive(a)); self.tv.web = true } },
            Some(n) if self.tv.listener.is_none() && self.tv.host => if let Some(a) = n.addr() {
                match TcpListener::bind(("0.0.0.0", a.port().wrapping_add(1))).and_then(|l| l.set_nonblocking(true).map(|_| l)) {
                    Ok(l) => self.tv.listener = Some(l),
                    Err(e) => { self.tv.host = false; self.tv.off(); self.print(0xff5555ff, format!("telão: porta {} indisponível ({e})", a.port().wrapping_add(1))) }
                }
            },
            None => { self.tv.listener = None; self.tv.clients.clear(); }
            _ => {}
        }
        self.tv.accept();
        if !guest && self.ticks % 5 == 0 { self.tv_resize() }
        // parede-tela quebrada
        if self.tv.wall.0.iter().any(|&b| self.world.loaded(b) && self.world.get(b) != self.tv.wall.1) { self.tv.off() }
        // pedidos dos convidados: só com o telão liberado, e endereço só http(s)
        while let Some(p) = self.tv.inbox.as_ref().and_then(|i| i.1.try_recv().ok()) {
            if self.tv.open && p.first().is_some_and(|k| b"PJMWTKUBR".contains(k)) && (p[0] != b'U' || web_url(&String::from_utf8_lossy(&p[1..]))) && (self.tv.web || p[0] == b'P' || p[0] == b'M' || p[0] == b'J') {
                let p = if !self.tv.web && p[0] == b'M' { packet(b'P', &[]) } else { p };
                self.tv_act(p);
            }
        }
        let p = self.player.pos;
        for _ in 0..32 {
            let Some(src) = &self.tv.source else { break };
            let pk = match src.rx.try_recv() { Ok(pk) => pk, Err(mpsc::TryRecvError::Empty) => break, Err(_) => { self.tv.source = None; break } };
            match pk.first() {
                Some(b'V') if pk.len() > 1 && pk.len() <= PACKET => { self.tv.send(&pk); self.tv.last = Some(pk.clone()); self.tv.pending = Some(pk) }
                Some(b'I') if pk.len() == 11 => {
                    self.tv.send(&pk);
                    // pause/avanço: descarta o som já enfileirado e repete o quadro para quem o perdeu
                    if pk[10] != self.tv.epoch {
                        self.tv.epoch = pk[10];
                        if let Some(snd) = &self.sounds { snd.stream(vec![], 0.0) }
                    }
                    if pk[9] != 0 && !guest { if let Some(v) = self.tv.last.clone() { self.tv.send(&v) } }
                    let n = |i: usize| f32::from_le_bytes([pk[i], pk[i + 1], pk[i + 2], pk[i + 3]]);
                    self.tv.info = Some((n(1), n(5), pk[9] != 0, self.ticks));
                }
                Some(b'A') if pk.len() > 1 => {
                    self.tv.send(&pk);
                    if let (Some(s), Some(snd)) = (self.tv.screen, &self.sounds) {
                        let d = (0..3).map(|i| (p[i] - s.pos[i]) * (p[i] - s.pos[i])).sum::<f32>().sqrt();
                        let vol = ((40.0 - d) / 30.0).clamp(0.0, 1.0) * self.tv.volume.unwrap_or(100) as f32 / 100.0;
                        snd.stream(pk[1..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect(), vol);
                    }
                }
                Some(b'E') if !guest => self.print(0xffffffff, format!("telão: {}", String::from_utf8_lossy(&pk[1..]))),
                Some(b'S') if guest => if let Some(s) = Screen::parse(&pk[1..]) { if self.tv.screen != Some(s) { self.tv.screen = Some(s); self.tv.clear_image() } },
                Some(b'O') if guest => { self.tv.screen = None; self.tv.clear_image() }
                _ => {}
            }
        }
        let far = self.tv.screen.is_some_and(|s| (p[0] - s.pos[0]).hypot(p[2] - s.pos[2]).hypot(p[1] - s.pos[1] - s.h / 2.0) > self.tv.range.unwrap_or(64) as f32);
        if self.tv.far && !far { self.tv.pending = self.tv.last.clone() }   // voltou: mostra o quadro atual
        self.tv.far = far;
        if far { self.tv.pending = None }
        if let Some(pk) = self.tv.pending.take() {
            if let Err(mpsc::TrySendError::Full(pk)) = self.tv.decoder.get_or_insert_with(decoder).0.try_send(pk) { self.tv.pending = Some(pk) }
        }
    }
    /// Entrega o quadro novo (se houver) ao renderizador.
    pub(crate) fn tv_upload(&mut self, gfx: &mut dyn rc_gfx::Backend) {
        let Some(img) = self.tv.decoder.as_ref().and_then(|d| d.1.try_iter().last()) else { return };
        self.tv.textured = gfx.video(img.0 as u32, img.1 as u32, &img.2);
        self.tv.frame = img;
    }
    /// Imagem sobre os blocos (telão solto ganha moldura própria). Sem textura (Vulkan): quadrados coloridos, 160 de largura.
    fn tv_image(&self) -> Option<Vec<Batch>> {
        let s = self.tv.screen?;
        let f = forward(s.dir);
        let right = [-f[1], f[0]];
        let base = self.tv_lift(s);
        // (x, y) no plano da tela, a partir do canto de baixo; `lift` = quanto à frente
        let at = |x: f32, y: f32, lift: f32| [s.pos[0] + right[0] * (x - s.w / 2.0) - f[0] * (lift + if lift < 0.0 { 0.0 } else { base }), s.pos[1] + y, s.pos[2] + right[1] * (x - s.w / 2.0) - f[1] * (lift + if lift < 0.0 { 0.0 } else { base })];
        let batch = |pipeline| Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline, vertices: vec![], indices: vec![], id: 0 };
        let quad = |b: &mut Batch, c: [[f32; 3]; 4], uv: [[u16; 2]; 4], rgba: u32, tile: u16| {
            let n = b.vertices.len() as u32;
            for (pos, uv) in c.into_iter().zip(uv) { b.vertices.push(Vertex { pos, uv, rgba, tile }) }
            b.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
        };
        let rect = |b: &mut Batch, x0: f32, y0: f32, x1: f32, y1: f32, lift: f32, rgba: u32| quad(b, [at(x0, y0, lift), at(x1, y0, lift), at(x1, y1, lift), at(x0, y1, lift)], [[0; 2]; 4], rgba, 0);
        let mut flat = batch(Pipeline::Translucent);   // alfa 254: o soft testa a profundidade
        let front = (self.player.pos[0] - s.pos[0]) * f[0] + (self.player.pos[2] - s.pos[2]) * f[1] < 0.0;
        let e = self.tv_bezel(s);
        if !front {
            // em blocos, quem forma o verso são eles
            if e == 0.0 { rect(&mut flat, s.w + 0.2, -0.2, -0.2, s.h + 0.2, 0.0, 0x181818fe) }
            return Some(vec![flat]);
        }
        if e == 0.0 { rect(&mut flat, -0.2, -0.2, s.w + 0.2, s.h + 0.2, -0.02, 0x181818fe) }
        let (w, h, px) = (self.tv.frame.0, self.tv.frame.1, &self.tv.frame.2);
        let (iw, ih) = self.tv_fit(s);
        let (x0, y0) = ((s.w - iw) / 2.0, (s.h - ih) / 2.0);
        if px.is_empty() {
            rect(&mut flat, e, e, s.w - e, s.h - e, 0.0, 0x050505fe);
        } else if self.tv.textured {
            // só as sobras da proporção são pintadas: fundo preto atrás da imagem causava os triângulos
            for r in [[e, e, s.w - e, y0], [e, y0 + ih, s.w - e, s.h - e], [e, y0, x0, y0 + ih], [x0 + iw, y0, s.w - e, y0 + ih]] {
                if r[2] - r[0] > 0.001 && r[3] - r[1] > 0.001 { rect(&mut flat, r[0], r[1], r[2], r[3], 0.0, 0x050505fe) }
            }
            let mut image = batch(Pipeline::Opaque);
            quad(&mut image, [at(x0, y0, 0.005), at(x0 + iw, y0, 0.005), at(x0 + iw, y0 + ih, 0.005), at(x0, y0 + ih, 0.005)], [[0, 4096], [4096, 4096], [4096, 0], [0, 0]], 0xffffffff, rc_gfx::VIDEO);
            return Some(vec![image, flat]);
        } else {
            // só as sobras da proporção são pintadas: fundo preto atrás da imagem causava os triângulos
            for r in [[e, e, s.w - e, y0], [e, y0 + ih, s.w - e, s.h - e], [e, y0, x0, y0 + ih], [x0 + iw, y0, s.w - e, y0 + ih]] {
                if r[2] - r[0] > 0.001 && r[3] - r[1] > 0.001 { rect(&mut flat, r[0], r[1], r[2], r[3], 0.0, 0x050505fe) }
            }
            let step = w.div_ceil(160);
            let (cols, rows) = (w / step, h / step);
            for row in 0..rows {
                let c = |x: usize| px[row * step * w + x * step];
                let (top, ph, pw) = (y0 + ih - row as f32 * ih / rows as f32, ih / rows as f32, iw / cols as f32);
                let mut x = 0;
                while x < cols {
                    let (k, start) = (c(x), x);
                    while x < cols && c(x) == k { x += 1 }   // funde pixels iguais: menos triângulos
                    rect(&mut flat, x0 + start as f32 * pw, top - ph, x0 + x as f32 * pw, top, 0.005, k.swap_bytes() & !255 | 254);
                }
            }
        }
        Some(vec![flat])
    }
}

/// Retângulos [x0, y0, x1, y1] na tela w×h: voltar, play/pausa, avançar e barra de andamento.
fn controls(w: f32, h: f32, e: f32) -> [[f32; 4]; 4] {
    let b = ((h - 2.0 * e) * 0.16).min((w - 2.0 * e) / 5.0).min(0.9);
    let button = |i: f32| { let x = w / 2.0 + i * b * 1.35 - b / 2.0; [x, e + b * 0.25, x + b, e + b * 1.25] };
    [button(-1.0), button(0.0), button(1.0), [e + b * 0.3, e + b * 1.4, w - e - b * 0.3, e + b * 1.9]]
}
