//! Multiplayer LAN/ZeroTier: UDP descobre mundos, TCP (mesma porta) sincroniza blocos e posições.
use std::io::{Read, Write};
use std::net::SocketAddr;
#[cfg(not(target_arch = "wasm32"))] use std::net::{TcpListener, TcpStream, UdpSocket};
#[cfg(target_arch = "wasm32")] use crate::net_web::{TcpListener, TcpStream, UdpSocket};
use std::sync::Mutex;

/// Estado que o menu mostra: porta digitada, mundos achados e aviso.
pub struct Ui { pub creative: bool, pub flat: bool, pub worlds: Vec<(String, std::path::PathBuf, u32)>, pub sel: Option<usize>, pub scroll: usize, pub field: [crate::edit::Field; 3], pub focus: usize, pub lan: bool, pub port: crate::edit::Field, pub found: Vec<(String, SocketAddr)>, pub msg: String }
pub static UI: Mutex<Ui> = Mutex::new(Ui { creative: false, flat: false, worlds: Vec::new(), sel: None, scroll: 0, field: [crate::edit::Field::new(), crate::edit::Field::new(), crate::edit::Field::new()], focus: 9, lan: false, port: crate::edit::Field::new(), found: Vec::new(), msg: String::new() });

/// Porta de 5 dígitos (10000..=65535); vazio = 25565.
pub fn port() -> Option<u16> {
    let p = &UI.lock().unwrap().port;
    if p.is_empty() { Some(25565) } else { p.parse().ok().filter(|&n| n >= 10000) }
}
/// Broadcast das interfaces ZeroTier (`zt*`, via `ip`) + broadcast geral.
fn broadcasts() -> Vec<String> {
    let out = std::process::Command::new("ip").args(["-4", "-o", "addr"]).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let mut v: Vec<String> = out.lines().filter(|l| l.split_whitespace().nth(1).is_some_and(|n| n.starts_with("zt")))
        .filter_map(|l| l.split_whitespace().skip_while(|&w| w != "brd").nth(1).map(String::from)).collect();
    v.push("255.255.255.255".into()); v
}
pub struct Finder(UdpSocket, u16, std::cell::Cell<std::time::Instant>);
impl Finder {
    pub fn new(port: u16) -> std::io::Result<Self> {
        let s = UdpSocket::bind("0.0.0.0:0")?; s.set_broadcast(true)?; s.set_nonblocking(true)?;
        let f = Self(s, port, std::cell::Cell::new(std::time::Instant::now()));
        f.ask();
        Ok(f)
    }
    /// Pergunta ao próprio PC (127.0.0.1) e à rede.
    fn ask(&self) {
        let _ = self.0.send_to(b"RC?", ("127.0.0.1", self.1));
        for a in broadcasts() { let _ = self.0.send_to(b"RC?", (a.as_str(), self.1)); }
    }
    pub fn poll(&self) {
        // repete a cada 2 s: acha também quem abriu para LAN depois desta tela
        if self.2.get().elapsed().as_secs() >= 2 { self.2.set(std::time::Instant::now()); self.ask() }
        let mut b = [0u8; 64];
        while let Ok((n, a)) = self.0.recv_from(&mut b) {
            if n < 3 || &b[..3] != b"RC!" { continue }
            let name: String = String::from_utf8_lossy(&b[3..n]).chars().filter(|c| !c.is_control()).take(16).collect();
            let mut ui = UI.lock().unwrap();
            if ui.found.len() < 16 && !ui.found.iter().any(|f| f.1 == a || (f.0 == name && f.1.port() == a.port() && (f.1.ip().is_loopback() || a.ip().is_loopback()))) { ui.found.push((name, a)) }
        }
    }
}
pub struct Peer { pub id: u32, s: TcpStream, rx: Vec<u8>, tx: Vec<u8>, pub dead: bool, /// cai depois de entregar o que falta
    pub kick: bool }
impl Peer {
    fn new(id: u32, s: TcpStream) -> std::io::Result<Self> { s.set_nonblocking(true)?; s.set_nodelay(true)?; Ok(Self { id, s, rx: vec![], tx: vec![], dead: false, kick: false }) }
    pub fn ip(&self) -> Option<std::net::IpAddr> { self.s.peer_addr().ok().map(|a| a.ip()) }
    pub fn send(&mut self, line: &str) {
        self.tx.extend_from_slice(line.as_bytes()); self.tx.push(b'\n');
        if self.tx.len() > 4 << 20 { self.dead = true }
    }
    fn pump(&mut self, out: &mut Vec<(u32, String)>) {
        while !self.tx.is_empty() {
            match self.s.write(&self.tx) { Ok(n) if n > 0 => { self.tx.drain(..n); } Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break, _ => { self.dead = true; break } }
        }
        if self.kick && self.tx.is_empty() { self.dead = true }
        let mut b = [0u8; 4096];
        for _ in 0..64 {
            match self.s.read(&mut b) { Ok(n) if n > 0 => self.rx.extend_from_slice(&b[..n]), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break, _ => { self.dead = true; break } }
        }
        let mut start = 0;   // um só `drain` no fim: a entrada no mundo manda milhares de linhas
        while let Some(i) = self.rx[start..].iter().position(|&c| c == b'\n') {
            out.push((self.id, String::from_utf8_lossy(&self.rx[start..start + i]).into_owned()));
            start += i + 1;
        }
        self.rx.drain(..start);
        if self.rx.len() > 256 { self.dead = true }
    }
}
pub struct Net { #[cfg(not(target_arch = "wasm32"))] pub web: Option<crate::webhost::Web>, host: Option<(TcpListener, UdpSocket)>, pub peers: Vec<Peer>, next: u32 }
impl Net {
    pub fn host(port: u16) -> std::io::Result<Self> {
        let (t, u) = (TcpListener::bind(("0.0.0.0", port))?, UdpSocket::bind(("0.0.0.0", port))?);
        t.set_nonblocking(true)?; u.set_nonblocking(true)?;
        Ok(Self { #[cfg(not(target_arch = "wasm32"))] web: None, host: Some((t, u)), peers: vec![], next: 1 })
    }
    pub fn join(a: SocketAddr) -> std::io::Result<Self> {
        let s = TcpStream::connect_timeout(&a, std::time::Duration::from_secs(3))?;
        Ok(Self { #[cfg(not(target_arch = "wasm32"))] web: None, host: None, peers: vec![Peer::new(0, s)?], next: 1 })
    }
    pub fn is_host(&self) -> bool { self.host.is_some() }
    /// Anfitrião: onde escuta. Convidado: endereço do anfitrião.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn addr(&self) -> Option<SocketAddr> { match &self.host { Some(h) => h.0.local_addr().ok(), None => self.peers.first()?.s.peer_addr().ok() } }
    #[cfg(target_arch = "wasm32")]
    pub fn addr(&self) -> Option<SocketAddr> { None }
    /// Responde descoberta e aceita conexões (até 8); devolve os ids novos.
    pub fn accept(&mut self) -> Vec<u32> {
        let mut new = vec![];
        let Some((t, u)) = &self.host else { return new };
        let mut b = [0u8; 8];
        let name = std::env::var("USER").unwrap_or_else(|_| "Mundo".into());
        while let Ok((n, a)) = u.recv_from(&mut b) { if &b[..n] == b"RC?" { let _ = u.send_to(format!("RC!{name}").as_bytes(), a); } }
        while let Ok((s, _)) = t.accept() {
            if self.peers.len() >= 8 { continue }
            if s.peer_addr().is_ok_and(|a| !a.ip().is_loopback() && banned().iter().any(|b| b.1 == a.ip().to_string())) { continue }
            if let Ok(p) = Peer::new(self.next, s) { new.push(p.id); self.peers.push(p); self.next += 1 }
        }
        new
    }
    pub fn send(&mut self, line: &str, except: Option<u32>) { for p in &mut self.peers { if Some(p.id) != except { p.send(line) } } }
    pub fn send_to(&mut self, id: u32, line: &str) { for p in &mut self.peers { if p.id == id { p.send(line) } } }
    /// Envia/recebe; devolve (linhas, ids que caíram).
    pub fn pump(&mut self) -> (Vec<(u32, String)>, Vec<u32>) {
        let mut out = vec![];
        for p in &mut self.peers { p.pump(&mut out) }
        let gone = self.peers.iter().filter(|p| p.dead).map(|p| p.id).collect();
        self.peers.retain(|p| !p.dead);
        (out, gone)
    }
}

/// Banidos (`banidos.txt`): uma linha "apelido ip".
pub fn banned() -> Vec<(String, String)> {
    std::fs::read_to_string("banidos.txt").unwrap_or_default().lines().filter_map(|l| l.split_once(' ').map(|(n, ip)| (n.to_string(), ip.to_string()))).collect()
}
pub fn save_banned(v: &[(String, String)]) -> std::io::Result<()> {
    std::fs::write("banidos.txt", v.iter().map(|(n, ip)| format!("{n} {ip}\n")).collect::<String>())
}
