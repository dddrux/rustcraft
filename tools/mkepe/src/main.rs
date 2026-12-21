//! Cria um instalador `.epe` do Ferrix OS.
//! Uso: `cargo run -p rc-mkepe -- NOME VERSAO PASTA_OU_BINARIO [-o saida.epe] [--exec bin/app]`
use std::{fs, io, path::Path};

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,
        0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,
        0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,
        0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
    let mut h: [u32; 8] = [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19];
    let mut m = data.to_vec();
    m.push(0x80);
    while m.len() % 64 != 56 { m.push(0) }
    m.extend((data.len() as u64 * 8).to_be_bytes());
    for block in m.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 { w[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap()) }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let [a, b, c, d, e, f, g, hh] = v;
            let t1 = hh.wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25)).wrapping_add((e & f) ^ (!e & g)).wrapping_add(K[i]).wrapping_add(w[i]);
            let t2 = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22)).wrapping_add((a & b) ^ (a & c) ^ (b & c));
            v = [t1.wrapping_add(t2), a, b, c, d.wrapping_add(t1), e, f, g];
        }
        for (x, y) in h.iter_mut().zip(v) { *x = x.wrapping_add(y) }
    }
    let mut out = [0; 32];
    for (o, x) in out.chunks_mut(4).zip(h) { o.copy_from_slice(&x.to_be_bytes()) }
    out
}

type Entry = (String, u16, Vec<u8>);

fn walk(root: &Path, dir: &Path, out: &mut Vec<Entry>) -> io::Result<()> {
    for e in fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() { walk(root, &p, out)?; continue }
        #[cfg(unix)] let x = { use std::os::unix::fs::PermissionsExt; fs::metadata(&p)?.permissions().mode() & 0o111 != 0 };
        #[cfg(not(unix))] let x = false;
        let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        out.push((rel, if x { 0o755 } else { 0o644 }, fs::read(&p)?));
    }
    Ok(())
}

fn build(name: &str, ver: &str, files: &[Entry], exec: &str) -> Vec<u8> {
    let mut body = vec![];
    for (p, mode, d) in files {
        body.extend((p.len() as u16).to_le_bytes()); body.extend(mode.to_le_bytes()); body.extend((d.len() as u32).to_le_bytes());
        body.extend(p.as_bytes()); body.extend(d);
    }
    let mut h = [0u8; 128];
    h[..4].copy_from_slice(b"EPE1");
    h[4..6].copy_from_slice(&1u16.to_le_bytes());
    h[6..8].copy_from_slice(&(!exec.is_empty() as u16).to_le_bytes());
    h[8..12].copy_from_slice(&(files.len() as u32).to_le_bytes());
    h[12..16].copy_from_slice(&(body.len() as u32).to_le_bytes());
    h[16..48].copy_from_slice(&sha256(&body));
    for (off, s, max) in [(48, name, 24), (72, ver, 16), (88, exec, 32)] {
        let n = s.len().min(max - 1);
        h[off..off + n].copy_from_slice(&s.as_bytes()[..n]);
    }
    [&h[..], &body].concat()
}

fn main() -> io::Result<()> {
    let (mut pos, mut out, mut exec) = (vec![], None, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() { "-o" => out = args.next(), "--exec" => exec = args.next(), _ => pos.push(a) }
    }
    let [name, ver, src] = &pos[..] else { eprintln!("uso: rc-mkepe NOME VERSAO PASTA_OU_BINARIO [-o saida.epe] [--exec bin/app]"); std::process::exit(2) };
    let src = Path::new(src);
    let mut files = vec![];
    if src.is_dir() {
        walk(src, src, &mut files)?;
        files.sort();
        exec = exec.or_else(|| files.iter().find(|f| f.0.rsplit('/').next() == Some(name)).or_else(|| files.iter().find(|f| f.1 & 0o111 != 0)).map(|f| f.0.clone()));
    } else {
        let p = format!("bin/{name}");
        files.push((p.clone(), 0o755, fs::read(src)?));
        exec = Some(p);
    }
    if files.is_empty() { eprintln!("nada para empacotar"); std::process::exit(1) }
    let (out, exec) = (out.unwrap_or_else(|| format!("{name}.epe")), exec.unwrap_or_default());
    let data = build(name, ver, &files, &exec);
    fs::write(&out, &data)?;
    println!("{out}: {} arquivo(s), {} bytes, exec={exec}", files.len(), data.len());
    Ok(())
}

#[cfg(test)] mod t { use super::*;
    #[test] fn sha_abc() { assert_eq!(sha256(b"abc")[..4], [0xba, 0x78, 0x16, 0xbf]); } }
