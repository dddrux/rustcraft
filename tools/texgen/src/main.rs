//! Gera texturas 16x16 procedurais em assets/minecraft/textures/blocks/*.png (PNG sem compressão, sem libs).

fn crc(d: &[u8]) -> u32 {
    let mut c = !0u32;
    for &b in d { c ^= b as u32; for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 } } }
    !c
}
fn chunk(o: &mut Vec<u8>, t: &[u8; 4], d: &[u8]) {
    o.extend((d.len() as u32).to_be_bytes());
    let mut td = t.to_vec(); td.extend(d);
    o.extend(&td); o.extend(crc(&td).to_be_bytes());
}
/// PNG RGBA 8 bits com deflate "stored" (válido e trivial).
fn png(w: u32, h: u32, rgba: &[u8]) -> Vec<u8> {
    let mut raw = vec![];
    for row in rgba.chunks(w as usize * 4) { raw.push(0); raw.extend(row) }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521 }
    let n = raw.len() as u16;
    let mut z = vec![0x78, 0x01, 1]; z.extend(n.to_le_bytes()); z.extend((!n).to_le_bytes()); z.extend(&raw);
    z.extend(((b << 16) | a).to_be_bytes());
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = vec![]; ihdr.extend(w.to_be_bytes()); ihdr.extend(h.to_be_bytes()); ihdr.extend([8, 6, 0, 0, 0]);
    chunk(&mut o, b"IHDR", &ihdr); chunk(&mut o, b"IDAT", &z); chunk(&mut o, b"IEND", &[]);
    o
}
fn main() {
    // pixel-art 16x16 de rc_gfx::atlas (mesma fonte que o jogo usa em tempo de execução)
    std::fs::create_dir_all("assets/minecraft/textures/blocks").unwrap();
    for n in rc_gfx::atlas::NAMES {
        let px: Vec<u8> = rc_gfx::atlas::base(n).unwrap().iter().flat_map(|c| [(c >> 16) as u8, (c >> 8) as u8, *c as u8, (c >> 24) as u8]).collect();
        std::fs::write(format!("assets/minecraft/textures/blocks/{n}.png"), png(16, 16, &px)).unwrap();
    }
    println!("{} texturas geradas", rc_gfx::atlas::NAMES.len());
}
