//! "Abrir para LAN" também serve a versão web: o amigo sem o jogo abre http://IP:8080 no navegador e entra no mesmo mundo.
//! A página, o wasm e os assets saem por HTTP; o WebSocket `/join` vira uma conexão TCP comum com o próprio anfitrião.
use std::{fs, io::{BufRead, BufReader, Read, Write}, net::{Shutdown, TcpListener, TcpStream, UdpSocket}, path::Path};
use std::{collections::HashMap, sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc, Mutex, OnceLock}};

#[path = "../../../tools/webserve/src/ws.rs"]
#[allow(dead_code)]
mod ws;

const HTML: &[u8] = include_bytes!("../../../web/index.html");
const JS: &[u8] = include_bytes!("../../../web/rc.js");
/// O build.sh deixa o wasm dentro dos assets: assim ele vai junto no Windows, no Linux e no APK.
const WASM: [&str; 2] = ["assets/web/game.wasm", "target/wasm32-wasip1/release/rc_client.wasm"];

pub struct Web { pub url: String, port: u16, stop: Arc<AtomicBool> }
impl Drop for Web {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = TcpStream::connect(("127.0.0.1", self.port));   // acorda o accept
    }
}

pub fn start(game: u16) -> Result<Web, String> {
    let wasm = *WASM.iter().find(|p| Path::new(p).exists()).ok_or("sem assets/web/game.wasm")?;
    let l = (8080..8090).find_map(|p| TcpListener::bind(("0.0.0.0", p)).ok()).ok_or("portas 8080-8089 ocupadas")?;
    let port = l.local_addr().map_err(|e| e.to_string())?.port();
    // o "connect" de UDP não envia nada, só escolhe a interface de saída
    let ip = UdpSocket::bind("0.0.0.0:0").and_then(|u| { u.connect("192.168.0.1:9")?; u.local_addr() }).map(|a| a.ip().to_string()).unwrap_or("IP-DESTE-PC".into());
    let stop = Arc::new(AtomicBool::new(false));
    let (room, assets, quit) = (bridge(game), Arc::new(OnceLock::new()), stop.clone());
    std::thread::spawn(move || for s in l.incoming().flatten() {
        if quit.load(Ordering::SeqCst) { break }
        let (room, assets) = (room.clone(), assets.clone());
        std::thread::spawn(move || serve(s, wasm, &assets, &room));
    });
    Ok(Web { url: format!("http://{ip}:{port}"), port, stop })
}

/// Faz o papel do "anfitrião" da sala WebSocket: cada convidado ganha um TCP até o jogo.
fn bridge(game: u16) -> Arc<Mutex<ws::Room>> {
    let room = Arc::new(Mutex::new(ws::Room::default()));
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    room.lock().unwrap().attach(tx);
    let back = Arc::downgrade(&room);
    std::thread::spawn(move || {
        let mut links: HashMap<u8, TcpStream> = HashMap::new();
        for m in rx {
            let [kind, id, data @ ..] = &m[..] else { continue };
            let (kind, id) = (*kind, *id);
            if kind == 1 {
                let Ok((s, mut r)) = TcpStream::connect(("127.0.0.1", game)).and_then(|s| Ok((s.try_clone()?, s))) else {
                    if let Some(g) = back.upgrade() { g.lock().unwrap().kick(id) }
                    continue;
                };
                let _ = s.set_nodelay(true);   // sem isso as posições do convidado web ficam represadas
                links.insert(id, s);
                let back = back.clone();
                std::thread::spawn(move || {
                    let mut b = [0u8; 16384];
                    while let Ok(n @ 1..) = r.read(&mut b) {
                        let Some(g) = back.upgrade() else { return };
                        g.lock().unwrap().send(id, b[..n].to_vec());
                    }
                    if let Some(g) = back.upgrade() { g.lock().unwrap().kick(id) }
                });
            } else if kind == 2 {
                if let Some(s) = links.remove(&id) { let _ = s.shutdown(Shutdown::Both); }
            } else if let Some(s) = links.get_mut(&id) { let _ = s.write_all(data); }
        }
    });
    room
}

/// Todos os assets num arquivo só: [u16 n][caminho][u32 n][dados]. Música vai vazia (o navegador baixa ao tocar).
fn pack(dir: &Path, out: &mut Vec<u8>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        let name = p.to_string_lossy().replace('\\', "/");
        if p.is_dir() { if name != "assets/web" { pack(&p, out) } continue }
        let data = if name.starts_with("assets/music/") { vec![] } else { fs::read(&p).unwrap_or_default() };
        out.extend((name.len() as u16).to_le_bytes()); out.extend(name.as_bytes());
        out.extend((data.len() as u32).to_le_bytes()); out.extend(data);
    }
}

fn serve(mut s: TcpStream, wasm: &str, assets: &OnceLock<Vec<u8>>, room: &Mutex<ws::Room>) -> std::io::Result<()> {
    s.set_read_timeout(Some(std::time::Duration::from_secs(10)))?;
    let mut r = BufReader::new(s.try_clone()?);
    let mut line = String::new(); r.read_line(&mut line)?;
    let path = line.split_whitespace().nth(1).unwrap_or("/").split('?').next().unwrap_or("/").to_string();
    let (mut h, mut key) = (String::new(), None);
    while r.read_line(&mut h)? > 2 {
        if let Some((n, v)) = h.split_once(':') { if n.eq_ignore_ascii_case("sec-websocket-key") { key = Some(v.trim().to_string()) } }
        h.clear()
    }
    if let (Some(k), "/join") = (&key, path.as_str()) { return ws::serve(s, r, k, false, room) }
    let owned;
    let (body, kind): (Option<&[u8]>, &str) = match path.as_str() {
        "/hosted" => (Some(b"1"), "text/plain"),
        "/" => (Some(HTML), "text/html; charset=utf-8"),
        "/rc.js" => (Some(JS), "text/javascript"),
        "/game.wasm" => { owned = fs::read(wasm).ok(); (owned.as_deref(), "application/wasm") }
        "/assets.pack" => (Some(assets.get_or_init(|| { let mut v = vec![]; pack(Path::new("assets"), &mut v); v })), "application/octet-stream"),
        p if p.starts_with("/assets/music/") && !p.contains("..") => { owned = fs::read(&p[1..]).ok(); (owned.as_deref(), "audio/ogg") }
        _ => (None, "text/plain"),
    };
    let (status, body) = match body { Some(b) => ("200 OK", b), None => ("404 Not Found", b"404".as_slice()) };
    write!(s, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n", body.len())?;
    s.write_all(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Convidado web: /join vira TCP até o jogo, ida e volta, e a queda do jogo derruba o navegador.
    #[test]
    fn ponte_websocket_tcp() {
        let game = TcpListener::bind("127.0.0.1:0").unwrap();
        let room = bridge(game.local_addr().unwrap().port());
        let web = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = web.local_addr().unwrap();
        std::thread::spawn(move || { let _ = serve(web.accept().unwrap().0, "", &OnceLock::new(), &room); });
        let mut c = TcpStream::connect(addr).unwrap();
        c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
        write!(c, "GET /join HTTP/1.1\r\nSec-WebSocket-Key: x\r\n\r\n").unwrap();
        let mut head = vec![]; let mut b = [0u8];
        while !head.ends_with(b"\r\n\r\n") { c.read_exact(&mut b).unwrap(); head.push(b[0]) }
        assert!(head.starts_with(b"HTTP/1.1 101"));
        let mut g = game.accept().unwrap().0;
        c.write_all(&[0x82, 0x82, 0, 0, 0, 0, b'o', b'i']).unwrap();   // quadro binário mascarado
        let mut got = [0u8; 2]; g.read_exact(&mut got).unwrap(); assert_eq!(&got, b"oi");
        g.write_all(b"ok").unwrap();
        let mut f = [0u8; 4]; c.read_exact(&mut f).unwrap(); assert_eq!(f, [0x82, 2, b'o', b'k']);
        drop(g);
        assert_eq!(c.read(&mut b).unwrap(), 0);
    }
}
