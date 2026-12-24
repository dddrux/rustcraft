//! Servidor protocolo 340 (1.12.2): por enquanto só responde à lista de servidores (status e ping).
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

fn read_varint(r: &mut impl Read) -> io::Result<usize> {
    let mut v = 0;
    for i in 0..5 {
        let mut b = [0];
        r.read_exact(&mut b)?;
        v |= ((b[0] & 127) as usize) << (7 * i);
        if b[0] < 128 { return Ok(v) }
    }
    Err(io::ErrorKind::InvalidData.into())
}
fn varint(out: &mut Vec<u8>, mut v: usize) {
    while v >= 128 { out.push(v as u8 | 128); v >>= 7 }
    out.push(v as u8);
}
fn packet(s: &mut impl Read) -> io::Result<Vec<u8>> {
    let n = read_varint(s)?;
    if n == 0 || n > 1024 { return Err(io::ErrorKind::InvalidData.into()) }
    let mut p = vec![0; n];
    s.read_exact(&mut p)?;
    Ok(p)
}
fn send(s: &mut impl Write, body: &[u8]) -> io::Result<()> {
    let mut p = Vec::new();
    varint(&mut p, body.len());
    p.extend_from_slice(body);
    s.write_all(&p)
}
/// Handshake: estado 1 = status; 2 = login, que por enquanto recusa com um aviso.
fn serve(s: &mut (impl Read + Write)) -> io::Result<()> {
    let hello = packet(s)?;
    if hello[0] != 0 { return Ok(()) }
    if hello.last() == Some(&2) {
        packet(s)?;   // Login Start
        let json = br#"{"text":"Rustcraft: entrar no mundo ainda nao e suportado"}"#;
        let mut b = vec![0];
        varint(&mut b, json.len());
        b.extend_from_slice(json);
        return send(s, &b);
    }
    if hello.last() != Some(&1) { return Ok(()) }
    loop {
        let p = packet(s)?;
        match p[0] {
            0 => {
                let json = r#"{"version":{"name":"1.12.2","protocol":340},"players":{"max":8,"online":0},"description":{"text":"Rustcraft"}}"#;
                let mut b = vec![0];
                varint(&mut b, json.len());
                b.extend_from_slice(json.as_bytes());
                send(s, &b)?;
            }
            1 => return send(s, &p),   // pong: devolve o mesmo pacote
            _ => return Ok(()),
        }
    }
}
fn client(mut s: TcpStream) -> io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(10)))?;
    serve(&mut s)
}
fn main() -> io::Result<()> {
    let port = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(25565u16);
    let l = TcpListener::bind(("0.0.0.0", port))?;
    println!("rustcraft server: status 1.12.2 (protocolo 340) na porta {port}");
    for s in l.incoming() { std::thread::spawn(move || s.and_then(client)); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Pipe(io::Cursor<Vec<u8>>, Vec<u8>);
    impl Read for Pipe { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { self.0.read(b) } }
    impl Write for Pipe {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.1.write(b) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    #[test] fn login_recusa_com_aviso() {
        let mut p = Pipe(io::Cursor::new(vec![7, 0, 212, 2, 0, 0x63, 0xDD, 2, 3, 0, 1, b'a']), vec![]);
        serve(&mut p).unwrap();
        assert!(String::from_utf8_lossy(&p.1).contains("ainda nao"));
    }
    #[test] fn status_e_ping() {
        let input = vec![6, 0, 212, 2, 0, 0, 0, /* fim */ 1, 0, 9, 1, 1, 2, 3, 4, 5, 6, 7, 8];
        let mut input = input;
        input.splice(0..7, [7, 0, 212, 2, 0, 0x63, 0xDD, 1]);   // handshake: 340, host vazio, porta, status
        let mut p = Pipe(io::Cursor::new(input), vec![]);
        serve(&mut p).unwrap();
        assert!(String::from_utf8_lossy(&p.1).contains("\"protocol\":340"));
        assert!(p.1.ends_with(&[9, 1, 1, 2, 3, 4, 5, 6, 7, 8]));
    }
}
