//! Servidor HTTP da LAN para a versão web (só std). Uso: cargo run --release -p webserve [porta]
use std::{fs, io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream, UdpSocket}, path::Path, sync::Mutex};

mod ws;

const HTML: &[u8] = include_bytes!("../../../web/index.html");
const JS: &[u8] = include_bytes!("../../../web/rc.js");
const WASM: &str = "target/wasm32-wasip1/release/rc_client.wasm";

/// Todos os assets num arquivo só: [u16 n][caminho][u32 n][dados]. Música vai vazia (o navegador baixa ao tocar).
fn pack(dir: &Path, out: &mut Vec<u8>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() { pack(&p, out); continue }
        let name = p.to_string_lossy().replace('\\', "/");
        let data = if name.starts_with("assets/music/") { vec![] } else { fs::read(&p).unwrap_or_default() };
        out.extend((name.len() as u16).to_le_bytes()); out.extend(name.as_bytes());
        out.extend((data.len() as u32).to_le_bytes()); out.extend(data);
    }
}

fn serve(mut s: TcpStream, assets: &[u8], room: &Mutex<ws::Room>) -> std::io::Result<()> {
    s.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut line = String::new(); r.read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let (mut h, mut key) = (String::new(), None);
    while r.read_line(&mut h)? > 2 {
        if let Some((n, v)) = h.split_once(':') { if n.eq_ignore_ascii_case("sec-websocket-key") { key = Some(v.trim().to_string()) } }
        h.clear()
    }
    if let (Some(k), "/host" | "/join") = (&key, path.as_str()) { return ws::serve(s, r, k, path == "/host", room) }
    let (body, kind): (Option<std::borrow::Cow<[u8]>>, &str) = match path.as_str() {
        "/hosted" => (Some(if room.lock().unwrap().hosted() { b"1" } else { b"0" }.as_slice().into()), "text/plain"),
        "/" => (Some(HTML.into()), "text/html; charset=utf-8"),
        "/rc.js" => (Some(JS.into()), "text/javascript"),
        "/game.wasm" => (fs::read(WASM).ok().map(Into::into), "application/wasm"),
        "/assets.pack" => (Some(assets.into()), "application/octet-stream"),
        p if p.starts_with("/assets/music/") && !p.contains("..") => (fs::read(&p[1..]).ok().map(Into::into), "audio/ogg"),
        _ => (None, "text/plain"),
    };
    let (status, body) = match body { Some(b) => ("200 OK", b), None => ("404 Not Found", b"404".as_slice().into()) };
    write!(s, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n", body.len())?;
    s.write_all(&body)
}

fn main() -> std::io::Result<()> {
    let port: u16 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(8080);
    let mut assets = vec![]; pack(Path::new("assets"), &mut assets);
    if !Path::new(WASM).exists() { eprintln!("falta {WASM}: rode ./scripts/web.sh") }
    let l = TcpListener::bind(("0.0.0.0", port))?;
    // IP da LAN: o "connect" de UDP não envia nada, só escolhe a interface de saída.
    let ip = UdpSocket::bind("0.0.0.0:0").and_then(|u| { u.connect("192.168.0.1:9")?; u.local_addr() }).map(|a| a.ip().to_string()).unwrap_or("IP-DESTE-PC".into());
    println!("neste PC:   http://localhost:{port}\nnos celulares (mesmo Wi-Fi): http://{ip}:{port}");
    let assets = std::sync::Arc::new(assets);
    let room = std::sync::Arc::new(Mutex::new(ws::Room::default()));
    for s in l.incoming().flatten() { let (a, g) = (assets.clone(), room.clone()); std::thread::spawn(move || serve(s, &a, &g)); }
    Ok(())
}
