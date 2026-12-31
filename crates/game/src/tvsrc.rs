//! Fontes do telão, cada uma em sua thread: vídeo (ffmpeg), navegador (Chrome/Edge pelo DevTools) e rede (convidado).
//! Pacotes `[tipo, dados]`, iguais aos da rede: V=JPEG, A=som (s16le mono 22050), E=erro, S=tela, O=desliga.
//! Entrada: P=pausa, M=clique, W=rolagem, T=texto, K=tecla, U=endereço, B=voltar, R=recarregar.
use std::io::{BufRead, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Child, Command, Stdio};
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub type Packet = Arc<Vec<u8>>;
pub const PACKET: usize = 512 * 1024;
pub const CHUNK: usize = 1470;   // 1/30 s de som

pub fn packet(kind: u8, data: &[u8]) -> Packet { let mut p = Vec::with_capacity(1 + data.len()); p.push(kind); p.extend_from_slice(data); Arc::new(p) }

pub struct Source { pub rx: mpsc::Receiver<Packet>, input: Option<mpsc::Sender<Packet>>, thread: Option<JoinHandle<()>> }
impl Source {
    pub fn send(&self, p: Packet) { if let Some(i) = &self.input { let _ = i.send(p); } }
}
impl Drop for Source {
    fn drop(&mut self) {
        self.input = None;
        // espera a thread fechar o navegador/ffmpeg (ela pode estar presa no envio: esvazia a fila)
        if let Some(t) = self.thread.take() { while !t.is_finished() { while self.rx.try_recv().is_ok() {} std::thread::sleep(Duration::from_millis(5)) } }
    }
}
struct Kill(Child);
impl Drop for Kill { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }

fn quiet(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut c = Command::new(program);
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)] { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }   // sem janela de console
    c
}
/// Programa indicado pela variável, ao lado do jogo ou no PATH.
fn tool(var: &str, name: &str) -> std::ffi::OsString {
    if let Some(p) = std::env::var_os(var) { return p }
    // Android: o executável é o do sistema; o FFmpeg do APK fica ao lado da nossa biblioteca, como lib<nome>.so
    #[cfg(target_os = "android")]
    if let Some(p) = std::fs::read_to_string("/proc/self/maps").ok().and_then(|m| {
        let lib = m.lines().find_map(|l| l.find('/').map(|i| &l[i..]).filter(|p| p.ends_with("/librc_client.so")))?;
        Some(std::path::Path::new(lib).with_file_name(format!("lib{name}.so"))).filter(|p| p.is_file())
    }) { return p.into() }
    let near = std::env::current_exe().ok().map(|e| e.with_file_name(format!("{name}{}", std::env::consts::EXE_SUFFIX)));
    near.filter(|p| p.is_file()).map_or_else(|| name.into(), Into::into)
}
fn ffmpeg(input: &[&str], output: &[&str]) -> std::io::Result<Kill> {
    quiet(tool("RC_FFMPEG", "ffmpeg")).args(["-nostdin", "-v", "quiet"]).args(input).args(output).arg("-").spawn().map(Kill)
}
/// Acrescenta a `out` o próximo JPEG do fluxo (termina em FF D9; dentro dos dados FF sempre vem seguido de 00).
fn next_jpeg(r: &mut impl Read, pending: &mut Vec<u8>, out: &mut Vec<u8>) -> bool {
    let mut from = 0;
    loop {
        if let Some(i) = pending.get(from..).and_then(|p| p.windows(2).position(|w| w == [0xFF, 0xD9])) {
            out.extend(pending.drain(..from + i + 2));
            return out.len() <= PACKET;
        }
        from = pending.len().saturating_sub(1);
        let mut b = [0u8; 16384];
        match r.read(&mut b) { Ok(k) if k > 0 && pending.len() < PACKET => pending.extend_from_slice(&b[..k]), _ => return false }
    }
}

/// Vídeo: os dois ffmpeg lidos em passo travado (1 quadro + 1/30 s de som). `page` = link que o yt-dlp resolve antes.
pub fn video(input: String, page: bool) -> Source {
    let (tx, rx) = mpsc::sync_channel::<Packet>(8);
    let (itx, irx) = mpsc::channel::<Packet>();
    let thread = std::thread::spawn(move || {
        let fail = |m: &str| { let _ = tx.send(packet(b'E', m.as_bytes())); };
        let mut input = input;
        if page {
            let out = quiet(tool("RC_YTDLP", "yt-dlp")).args(["--no-playlist", "-g", "-f", "b[height<=480]/b", "--", &input]).output();
            match out.ok().and_then(|o| String::from_utf8(o.stdout).ok()?.lines().next().map(String::from)) { Some(u) => input = u, None => return fail("o yt-dlp não abriu o link (instale o yt-dlp)") }
        }
        // sem `pad`: o quadro sai na proporção do vídeo e a tela se ajusta a ela (barra embutida virava tarja dupla)
        let vf = "fps=30,scale=iw*sar:ih,setsar=1,scale=640:480:force_original_aspect_ratio=decrease,scale=trunc(iw/2)*2:trunc(ih/2)*2";
        let dur = duration(&input);
        let (mut start, mut paused, mut any) = (0.0f32, false, false);
        let mut epoch = 0u8;   // muda a cada pause/avanço: todos descartam o que estava na fila
        // cada volta = um par de ffmpeg a partir de `start` (saltar é reabrir)
        'seek: loop {
            let ss = format!("{start:.2}");
            let video = ffmpeg(&["-ss", &ss, "-i", &input], &["-an", "-vf", vf, "-pix_fmt", "yuvj420p", "-c:v", "mjpeg", "-q:v", "6", "-huffman", "default", "-f", "mjpeg"]);
            let audio = ffmpeg(&["-ss", &ss, "-i", &input], &["-vn", "-ac", "1", "-ar", "22050", "-f", "s16le"]);
            let (Ok(mut video), Ok(mut audio)) = (video, audio) else { return fail("ffmpeg não encontrado. Instale ou coloque ao lado do jogo") };
            let (Some(mut v), Some(mut a)) = (video.0.stdout.take(), audio.0.stdout.take()) else { return };
            let (mut t0, mut n, mut frames, mut pending, mut end, mut told) = (Instant::now(), 0u32, 0u32, Vec::new(), false, Instant::now() - Duration::from_secs(1));
            loop {
                loop {
                    match irx.try_recv() {
                        Ok(p) => match p.first() {
                            Some(b'P') => { paused = !paused; epoch = epoch.wrapping_add(1); told -= Duration::from_secs(1); if end && !paused { start = 0.0; continue 'seek } }
                            Some(b'J') if p.len() == 5 => { start = f32::from_le_bytes([p[1], p[2], p[3], p[4]]).clamp(0.0, (dur - 0.5).max(0.0)); epoch = epoch.wrapping_add(1); continue 'seek }
                            _ => {}
                        },
                        Err(mpsc::TryRecvError::Empty) => break,
                        Err(_) => return,
                    }
                }
                if told.elapsed() >= Duration::from_millis(200) {
                    told = Instant::now();
                    if tx.send(Arc::new(info(start + frames as f32 / 30.0, dur, paused, epoch))).is_err() { return }
                }
                // parado: depois do salto ainda mostra o primeiro quadro
                if end || paused && frames > 0 { std::thread::sleep(Duration::from_millis(30)); (t0, n) = (Instant::now(), 0); continue }
                let mut img = vec![b'V'];
                if !next_jpeg(&mut v, &mut pending, &mut img) {
                    if !any { return fail("o ffmpeg não conseguiu abrir o vídeo") }
                    (end, paused) = (true, true); told -= Duration::from_secs(1); continue   // fim: fica no último quadro
                }
                any = true;
                let mut snd = vec![0u8; 1 + CHUNK];   // vídeo sem som: completa com silêncio
                snd[0] = b'A';
                let mut at = 1;
                while at <= CHUNK { match a.read(&mut snd[at..]) { Ok(k) if k > 0 => at += k, _ => break } }
                if !paused && tx.send(Arc::new(snd)).is_err() { return }
                if tx.send(Arc::new(img)).is_err() { return }
                (n, frames) = (n + 1, frames + 1);
                let due = Duration::from_secs_f64(n as f64 / 30.0);
                match due.checked_sub(t0.elapsed()) {
                    Some(d) => std::thread::sleep(d),
                    None if t0.elapsed() - due > Duration::from_millis(500) => (t0, n) = (Instant::now(), 0),
                    None => {}
                }
            }
        }
    });
    Source { rx, input: Some(itx), thread: Some(thread) }
}

/// Pacote de andamento: posição e duração em segundos (0 = desconhecida) e se está parado.
fn info(pos: f32, dur: f32, paused: bool, epoch: u8) -> Vec<u8> { let mut p = vec![b'I']; p.extend(pos.to_le_bytes()); p.extend(dur.to_le_bytes()); p.push(paused as u8); p.push(epoch); p }

/// Duração lida do cabeçalho que o ffmpeg escreve (`Duration: hh:mm:ss.cc`).
fn duration(input: &str) -> f32 {
    let out = quiet(tool("RC_FFMPEG", "ffmpeg")).args(["-nostdin", "-hide_banner", "-i", input]).stderr(Stdio::piped()).output();
    out.ok().and_then(|o| parse_duration(&String::from_utf8_lossy(&o.stderr))).unwrap_or(0.0)
}
fn parse_duration(text: &str) -> Option<f32> {
    let t = text.split("Duration: ").nth(1)?.split(',').next()?;
    t.split(':').try_fold(0.0f32, |sum, part| Some(sum * 60.0 + part.trim().parse::<f32>().ok()?))
}

/// Convidado: liga no anfitrião, reconecta se cair e manda para lá os cliques e teclas.
pub fn receive(host: SocketAddr) -> Source {
    let (tx, rx) = mpsc::sync_channel::<Packet>(16);
    let (itx, irx) = mpsc::channel::<Packet>();
    std::thread::spawn(move || {
        let irx = Arc::new(std::sync::Mutex::new(irx));
        loop {
            if tx.send(packet(b'.', &[])).is_err() { return }
            if let Ok(mut s) = TcpStream::connect_timeout(&host, Duration::from_secs(3)) {
                let _ = s.set_nodelay(true);
                if let Ok(mut up) = s.try_clone() {
                    let irx = irx.clone();
                    std::thread::spawn(move || {
                        let Ok(irx) = irx.lock() else { return };
                        while let Ok(p) = irx.recv() { if write(&mut up, &p).is_err() { break } }
                        let _ = up.shutdown(std::net::Shutdown::Both);   // telão desligado: solta a leitura também
                    });
                }
                while let Some(p) = read(&mut s, PACKET) { if tx.send(Arc::new(p)).is_err() { return } }
                if tx.send(packet(b'O', &[])).is_err() { return }
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    });
    Source { rx, input: Some(itx), thread: None }
}
/// Tamanho e dados numa escrita só: em duas, o TCP segura a segunda até o ACK (vídeo aos trancos no convidado).
pub fn write(s: &mut impl Write, p: &[u8]) -> std::io::Result<()> { s.write_all(&[&(p.len() as u32).to_le_bytes()[..], p].concat()) }
pub fn read(s: &mut impl Read, max: usize) -> Option<Vec<u8>> {
    let mut len = [0u8; 4];
    s.read_exact(&mut len).ok()?;
    let len = u32::from_le_bytes(len) as usize;
    if len == 0 || len > max { return None }
    let mut p = vec![0u8; len];
    s.read_exact(&mut p).ok()?;
    Some(p)
}

// ───────────── navegador ─────────────

fn browsers() -> Vec<std::ffi::OsString> {
    if let Some(p) = std::env::var_os("RC_BROWSER") { return vec![p] }
    if cfg!(windows) {
        let dirs = ["ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"].iter().filter_map(std::env::var_os);
        dirs.flat_map(|d| [r"Microsoft\Edge\Application\msedge.exe", r"Google\Chrome\Application\chrome.exe"].map(|e| std::path::Path::new(&d).join(e).into_os_string())).collect()
    } else {
        ["chromium", "chromium-browser", "google-chrome", "microsoft-edge", "brave-browser"].map(Into::into).to_vec()
    }
}
/// Saída de som só do navegador (PulseAudio/PipeWire), para o jogo capturar e transmitir. Some ao soltar.
struct Sink(String);
impl Sink {
    fn new() -> Option<Sink> {
        if !cfg!(target_os = "linux") { return None }
        let o = quiet("pactl").args(["load-module", "module-null-sink", "sink_name=rc_tv"]).output().ok().filter(|o| o.status.success())?;
        Some(Sink(String::from_utf8_lossy(&o.stdout).trim().into()))
    }
}
impl Drop for Sink { fn drop(&mut self) { let _ = quiet("pactl").args(["unload-module", &self.0]).status(); } }

/// WebSocket mínimo (só o que o DevTools local usa).
struct Ws { s: TcpStream, buf: Vec<u8>, msg: Vec<u8>, id: u32 }
impl Ws {
    fn open(url: &str) -> Option<Ws> {
        let (addr, path) = url.strip_prefix("ws://")?.split_once('/')?;
        let mut s = TcpStream::connect(addr).ok()?;
        write!(s, "GET /{path} HTTP/1.1\r\nHost: {addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: cnVzdGNyYWZ0LXRlbGFvIQ==\r\nSec-WebSocket-Version: 13\r\n\r\n").ok()?;
        let mut head = vec![];
        let mut b = [0u8];
        while !head.ends_with(b"\r\n\r\n") { if head.len() > 4096 { return None } s.read_exact(&mut b).ok()?; head.push(b[0]) }
        s.set_read_timeout(Some(Duration::from_millis(5))).ok()?;
        head.starts_with(b"HTTP/1.1 101").then_some(Ws { s, buf: vec![], msg: vec![], id: 0 })
    }
    fn frame(&mut self, op: u8, data: &[u8]) -> Option<()> {
        let mut f = vec![0x80 | op];
        match data.len() { n @ 0..=125 => f.push(0x80 | n as u8), n @ 126..=65535 => { f.push(0x80 | 126); f.extend((n as u16).to_be_bytes()) } n => { f.push(0x80 | 127); f.extend((n as u64).to_be_bytes()) } }
        f.extend([0; 4]);   // máscara zero: obrigatória no cliente, sem efeito
        f.extend(data);
        self.s.write_all(&f).ok()
    }
    fn call(&mut self, method: &str, params: &str) -> Option<()> {
        self.id += 1;
        let m = format!("{{\"id\":{},\"method\":\"{method}\",\"params\":{{{params}}}}}", self.id);
        self.frame(1, m.as_bytes())
    }
    /// Lê o que chegou. `None` = conexão caiu.
    fn poll(&mut self) -> Option<Vec<String>> {
        let mut out = vec![];
        let mut b = [0u8; 65536];
        for _ in 0..64 {
            match self.s.read(&mut b) {
                Ok(0) => return None,
                Ok(k) => self.buf.extend_from_slice(&b[..k]),
                Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => break,
                Err(_) => return None,
            }
        }
        loop {
            let d = &self.buf;
            if d.len() < 2 { break }
            let (head, len) = match d[1] & 127 {
                126 if d.len() >= 4 => (4, u16::from_be_bytes([d[2], d[3]]) as usize),
                127 if d.len() >= 10 => (10, u64::from_be_bytes(d[2..10].try_into().ok()?) as usize),
                126 | 127 => break,
                n => (2, n as usize),
            };
            if len > 8 << 20 { return None }
            if d.len() < head + len { break }
            let (fin, op) = (d[0] & 0x80 != 0, d[0] & 15);
            let data: Vec<u8> = self.buf.drain(..head + len).skip(head).collect();
            match op {
                8 => return None,
                9 => self.frame(10, &data)?,
                0..=2 => { self.msg.extend(data); if fin { out.push(String::from_utf8_lossy(&std::mem::take(&mut self.msg)).into_owned()) } }
                _ => {}
            }
        }
        Some(out)
    }
}
/// Valor de `"chave":` numa mensagem do DevTools (texto entre aspas sem escapes, ou número).
fn field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let at = json.find(&format!("\"{key}\":"))? + key.len() + 3;
    let v = json[at..].trim_start();
    match v.strip_prefix('"') { Some(s) => s.split('"').next(), None => v.split(|c| c == ',' || c == '}').next() }
}
fn quote(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() { match c { '"' | '\\' => { o.push('\\'); o.push(c) } c if c.is_control() => {} c => o.push(c) } }
    o.push('"');
    o
}
fn base64(s: &str) -> Vec<u8> {
    let (mut out, mut acc, mut n) = (Vec::with_capacity(s.len() * 3 / 4), 0u32, 0);
    for c in s.bytes() {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => continue };
        acc = acc << 6 | v as u32; n += 6;
        if n >= 8 { n -= 8; out.push((acc >> n) as u8) }
    }
    out
}
fn profile() -> std::path::PathBuf { std::env::temp_dir().join(format!("rustcraft-tv-{}", std::process::id())) }
/// Perfil temporário: cookies e logins do anfitrião não ficam no disco.
struct Profile(std::path::PathBuf);
impl Drop for Profile { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
/// Abre o navegador invisível e devolve o processo e o WebSocket da aba.
fn launch(url: &str, size: (u32, u32), sink: bool) -> Option<(Kill, Ws)> {
    let profile = profile();
    let mut child = browsers().into_iter().find_map(|b| {
        let mut c = quiet(b);
        c.args(["--headless=new", "--remote-debugging-port=0", "--no-first-run", "--hide-scrollbars", "--autoplay-policy=no-user-gesture-required"]);
        c.arg(format!("--user-data-dir={}", profile.display())).arg(format!("--window-size={},{}", size.0, size.1));
        if let Ok(extra) = std::env::var("RC_BROWSER_ARGS") { c.args(extra.split_whitespace()); }
        if sink { c.env("PULSE_SINK", "rc_tv"); }
        c.arg(url).stderr(Stdio::piped()).spawn().ok().map(Kill)
    })?;
    // o navegador anuncia a porta no stderr; outra thread lê até o fim para o cano não encher
    let err = child.0.stderr.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || for line in std::io::BufReader::new(err).split(b'\n').map_while(Result::ok) {
        if let Some(a) = String::from_utf8_lossy(&line).split("DevTools listening on ws://").nth(1) { let _ = tx.send(a.split('/').next().unwrap_or("").to_string()); }
    });
    let addr = rx.recv_timeout(Duration::from_secs(20)).ok()?;
    for _ in 0..100 {
        let mut s = TcpStream::connect(&addr).ok()?;
        s.set_read_timeout(Some(Duration::from_millis(500))).ok()?;
        write!(s, "GET /json/list HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n").ok()?;
        let (mut body, mut b) = (vec![], [0u8; 4096]);
        while let Ok(k @ 1..) = s.read(&mut b) { body.extend_from_slice(&b[..k]) }
        let body = String::from_utf8_lossy(&body);
        let page = body.split('{').skip(1).find(|o| field(o, "type") == Some("page")).and_then(|o| field(o, "webSocketDebuggerUrl"));
        if let Some(ws) = page.and_then(Ws::open) { return Some((child, ws)) }
        std::thread::sleep(Duration::from_millis(100));
    }
    None
}
fn input(ws: &mut Ws, p: &[u8], size: (u32, u32)) -> Option<()> {
    let at = |d: &[u8]| (u16::from_le_bytes([d[0], d[1]]) as u32 * size.0 / 65535, u16::from_le_bytes([d[2], d[3]]) as u32 * size.1 / 65535);
    match p {
        [b'M', d @ ..] if d.len() == 4 => {
            let (x, y) = at(d);
            for (kind, buttons) in [("mouseMoved", 0), ("mousePressed", 1), ("mouseReleased", 0)] {
                ws.call("Input.dispatchMouseEvent", &format!("\"type\":\"{kind}\",\"x\":{x},\"y\":{y},\"button\":\"left\",\"buttons\":{buttons},\"clickCount\":1"))?;
            }
        }
        [b'W', d @ ..] if d.len() == 5 => {
            let (x, y) = at(d);
            ws.call("Input.dispatchMouseEvent", &format!("\"type\":\"mouseWheel\",\"x\":{x},\"y\":{y},\"deltaX\":0,\"deltaY\":{}", -(d[4] as i8 as i32).signum() * 120))?;
        }
        [b'T', t @ ..] => ws.call("Input.insertText", &format!("\"text\":{}", quote(&String::from_utf8_lossy(t))))?,
        [b'K', code, mods] => {
            let (name, text) = match code { 8 => ("Backspace", ""), 9 => ("Tab", ""), 13 => ("Enter", "\\r"), 27 => ("Escape", ""), 35 => ("End", ""), 36 => ("Home", ""), 37 => ("ArrowLeft", ""), 38 => ("ArrowUp", ""), 39 => ("ArrowRight", ""), 40 => ("ArrowDown", ""), 46 => ("Delete", ""), 65 => ("a", ""), _ => return Some(()) };
            // o navegador sem janela não aplica os atalhos de edição sozinho: vão como comandos
            let command = match (code, mods & 2 != 0) { (65, true) => "selectAll", (8, true) => "deleteWordBackward", (46, true) => "deleteWordForward", _ => "" };
            for kind in ["keyDown", "keyUp"] {
                let extra = if kind == "keyDown" && !command.is_empty() { format!(",\"commands\":[\"{command}\"]") } else { String::new() };
                ws.call("Input.dispatchKeyEvent", &format!("\"type\":\"{kind}\",\"key\":\"{name}\",\"code\":\"{name}\",\"modifiers\":{mods},\"windowsVirtualKeyCode\":{code},\"text\":\"{}\"{extra}", if kind == "keyDown" { text } else { "" }))?;
            }
        }
        [b'U', u @ ..] => ws.call("Page.navigate", &format!("\"url\":{}", quote(&String::from_utf8_lossy(u))))?,
        [b'B'] => ws.call("Runtime.evaluate", "\"expression\":\"history.back()\"")?,
        [b'R'] => ws.call("Page.reload", "")?,
        [b'P'] => ws.call("Runtime.evaluate", "\"expression\":\"document.querySelectorAll('video,audio').forEach(v=>v.paused?v.play():v.pause())\"")?,
        _ => {}
    }
    Some(())
}
pub fn browser(url: String, size: (u32, u32)) -> Source {
    let (tx, rx) = mpsc::sync_channel::<Packet>(16);
    let (itx, irx) = mpsc::channel::<Packet>();
    let thread = std::thread::spawn(move || {
        let fail = |m: &str| { let _ = tx.send(packet(b'E', m.as_bytes())); };
        let _profile = Profile(profile());   // apagado depois de fechar o navegador
        let sink = Sink::new();
        let Some((_child, mut ws)) = launch(&url, size, sink.is_some()) else { return fail("não abri o navegador (instale Chrome, Chromium ou Edge)") };
        let audio = sink.as_ref().and_then(|_| ffmpeg(&["-f", "pulse", "-fragment_size", "2940", "-i", "rc_tv.monitor"], &["-ac", "1", "-ar", "22050", "-f", "s16le"]).ok());
        let mut audio = audio;
        if let Some(mut out) = audio.as_mut().and_then(|a| a.0.stdout.take()) {
            let tx = tx.clone();
            std::thread::spawn(move || loop {
                let mut p = vec![0u8; 1 + CHUNK];
                p[0] = b'A';
                if out.read_exact(&mut p[1..]).is_err() { break }
                if p[1..].iter().all(|&b| b == 0) { continue }   // silêncio não gasta rede
                if matches!(tx.try_send(Arc::new(p)), Err(mpsc::TrySendError::Disconnected(_))) { break }
            });
        } else { fail("sem captura do som da página (precisa de Linux com PulseAudio/PipeWire); use /tv video para ouvir") }
        let start = ws.call("Page.enable", "")
            .and_then(|_| ws.call("Emulation.setDeviceMetricsOverride", &format!("\"width\":{},\"height\":{},\"deviceScaleFactor\":1,\"mobile\":false", size.0, size.1)))
            .and_then(|_| ws.call("Page.startScreencast", &format!("\"format\":\"jpeg\",\"quality\":65,\"maxWidth\":{},\"maxHeight\":{},\"everyNthFrame\":1", size.0, size.1)));
        if start.is_none() { return fail("o navegador não respondeu") }
        let mut latest: Option<Packet> = None;
        let mut sent = Instant::now();
        loop {
            loop {
                match irx.try_recv() {
                    Ok(p) => if input(&mut ws, &p, size).is_none() { return fail("o navegador fechou") },
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(_) => return,
                }
            }
            let Some(messages) = ws.poll() else { return fail("o navegador fechou") };
            for m in messages {
                if !m.contains("\"Page.screencastFrame\"") { continue }
                if let Some(data) = field(&m, "data") { latest = Some(packet(b'V', &base64(data))) }
                if let Some(id) = field(&m, "sessionId") { let _ = ws.call("Page.screencastFrameAck", &format!("\"sessionId\":{id}")); }
            }
            // página parada manda um quadro só: guarda até caber na fila
            if sent.elapsed() >= Duration::from_millis(33) {
                if let Some(p) = latest.take() {
                    match tx.try_send(p) { Ok(()) => sent = Instant::now(), Err(mpsc::TrySendError::Full(p)) => latest = Some(p), Err(_) => return }
                }
            }
        }
    });
    Source { rx, input: Some(itx), thread: Some(thread) }
}

#[cfg(test)]
mod tests {
    struct Count(usize, Vec<u8>);
    impl std::io::Write for Count {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0 += 1; self.1.extend_from_slice(b); Ok(b.len()) }
        fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
    }
    #[test]
    fn pacote_vai_numa_escrita_so() {
        let mut c = Count(0, vec![]);
        super::write(&mut c, b"Vabc").unwrap();
        assert_eq!(c.0, 1);
        assert_eq!(super::read(&mut &c.1[..], 16).unwrap(), b"Vabc");
    }
}

#[cfg(test)]
mod testes_tempo {
    #[test] fn le_a_duracao() { assert_eq!(super::parse_duration("  Duration: 00:01:02.50, start: 0"), Some(62.5)); assert_eq!(super::parse_duration("Duration: N/A, x"), None) }
}
