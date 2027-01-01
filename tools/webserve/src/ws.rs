//! WebSocket mínimo (só std) e repasse do multiplayer: 1 anfitrião, vários convidados.
//! Anfitrião recebe/envia `[tipo, id, dados]` (0 dados, 1 entrou, 2 saiu); convidado, só os dados.
use std::{collections::HashMap, io::{self, Read, Write}, net::TcpStream, sync::{mpsc, Mutex}};

type Tx = mpsc::Sender<Vec<u8>>;
#[derive(Default)]
pub struct Room { host: Option<Tx>, guests: HashMap<u8, Tx> }
#[allow(dead_code)]
impl Room {
    pub fn hosted(&self) -> bool { self.host.is_some() }
    // usados quando o anfitrião é o próprio jogo (crates/game/src/webhost.rs), e não um navegador
    pub fn attach(&mut self, host: Tx) { self.host = Some(host) }
    pub fn send(&self, id: u8, d: Vec<u8>) { if let Some(g) = self.guests.get(&id) { let _ = g.send(d); } }
    pub fn kick(&mut self, id: u8) { self.guests.remove(&id); }
}

fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let mut m = data.to_vec(); m.push(0x80);
    while m.len() % 64 != 56 { m.push(0) }
    m.extend((data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks(64) {
        let mut w = [0u32; 80];
        for i in 0..80 { w[i] = if i < 16 { u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]) } else { (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1) } }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &x) in w.iter().enumerate() {
            let (f, k) = match i / 20 { 0 => ((b & c) | (!b & d), 0x5A827999), 1 => (b ^ c ^ d, 0x6ED9EBA1), 2 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC), _ => (b ^ c ^ d, 0xCA62C1D6) };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(x);
            e = d; d = c; c = b.rotate_left(30); b = a; a = t;
        }
        for (h, v) in h.iter_mut().zip([a, b, c, d, e]) { *h = h.wrapping_add(v) }
    }
    let mut out = [0; 20];
    for i in 0..5 { out[i * 4..i * 4 + 4].copy_from_slice(&h[i].to_be_bytes()) }
    out
}
fn base64(d: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    d.chunks(3).flat_map(|c| {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        (0..4).map(move |i| if i <= c.len() { T[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' })
    }).collect()
}
fn read_frame(r: &mut impl Read) -> io::Result<(u8, Vec<u8>)> {
    let mut h = [0; 2]; r.read_exact(&mut h)?;
    let mut n = (h[1] & 127) as u64;
    if n == 126 { let mut b = [0; 2]; r.read_exact(&mut b)?; n = u16::from_be_bytes(b) as u64 }
    else if n == 127 { let mut b = [0; 8]; r.read_exact(&mut b)?; n = u64::from_be_bytes(b) }
    if n > 8 << 20 || h[1] & 128 == 0 { return Err(io::ErrorKind::InvalidData.into()) }
    let mut mask = [0; 4]; r.read_exact(&mut mask)?;
    let mut d = vec![0; n as usize]; r.read_exact(&mut d)?;
    for (i, b) in d.iter_mut().enumerate() { *b ^= mask[i % 4] }
    Ok((h[0] & 15, d))
}
fn write_frame(w: &mut impl Write, d: &[u8]) -> io::Result<()> {
    let mut f = vec![0x82];
    match d.len() { n if n < 126 => f.push(n as u8), n if n < 65536 => { f.push(126); f.extend((n as u16).to_be_bytes()) } n => { f.push(127); f.extend((n as u64).to_be_bytes()) } }
    f.extend(d); w.write_all(&f)
}

pub fn serve(mut s: TcpStream, mut r: impl Read, key: &str, host: bool, room: &Mutex<Room>) -> io::Result<()> {
    let accept = base64(&sha1(format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11").as_bytes()));
    write!(s, "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n")?;
    s.set_read_timeout(None)?; s.set_nodelay(true)?;
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let mut out = s.try_clone()?;
    // canal fechado (saiu ou o anfitrião caiu) -> derruba o socket
    std::thread::spawn(move || { while let Ok(mut d) = rx.recv() { if !host { while d.len() < 1 << 16 { let Ok(m) = rx.try_recv() else { break }; d.extend(m) } }   // convidado é fluxo: junta o atrasado num quadro
        if write_frame(&mut out, &d).is_err() { break } } let _ = out.shutdown(std::net::Shutdown::Both); });
    let id = {
        let mut g = room.lock().unwrap();
        if host { if g.host.is_some() { return Ok(()) } g.host = Some(tx); 0 }
        else {
            let Some(h) = g.host.clone() else { return Ok(()) };
            let Some(id) = (1..=255u8).find(|i| !g.guests.contains_key(i)) else { return Ok(()) };
            let _ = h.send(vec![1, id]); g.guests.insert(id, tx); id
        }
    };
    while let Ok((op, d)) = read_frame(&mut r) {
        if op == 8 { break }
        if op > 2 { continue }
        let mut g = room.lock().unwrap();
        if !host { if let Some(h) = &g.host { let mut m = vec![0, id]; m.extend(d); let _ = h.send(m); } }
        else if d.len() >= 2 {
            if d[0] == 2 { g.guests.remove(&d[1]); } else if let Some(t) = g.guests.get(&d[1]) { let _ = t.send(d[2..].to_vec()); }
        }
    }
    let mut g = room.lock().unwrap();
    if host { *g = Room::default() } else { g.guests.remove(&id); if let Some(h) = &g.host { let _ = h.send(vec![2, id]); } }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn handshake() { assert_eq!(super::base64(&super::sha1(b"dGhlIHNhbXBsZSBub25jZQ==258EAFA5-E914-47DA-95CA-C5AB0DC85B11")), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="); }
}
