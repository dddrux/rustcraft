//! Gera texturas 16x16 procedurais em assets/minecraft/textures/blocks/*.png (PNG sem compressão, sem libs).
use rc_audio::synth::Noise;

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
/// PNG RGB 8 bits com deflate "stored" (válido e trivial).
fn png(w: u32, h: u32, rgb: &[u8]) -> Vec<u8> {
    let mut raw = vec![];
    for row in rgb.chunks(w as usize * 3) { raw.push(0); raw.extend(row) }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521 }
    let n = raw.len() as u16;
    let mut z = vec![0x78, 0x01, 1]; z.extend(n.to_le_bytes()); z.extend((!n).to_le_bytes()); z.extend(&raw);
    z.extend(((b << 16) | a).to_be_bytes());
    let mut o = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut ihdr = vec![]; ihdr.extend(w.to_be_bytes()); ihdr.extend(h.to_be_bytes()); ihdr.extend([8, 2, 0, 0, 0]);
    chunk(&mut o, b"IHDR", &ihdr); chunk(&mut o, b"IDAT", &z); chunk(&mut o, b"IEND", &[]);
    o
}
fn main() {
    // (nome, cor base RGB, variação de ruído)
    let tex = [("stone", [125, 125, 125], 18), ("dirt", [134, 96, 67], 16), ("grass_top", [93, 156, 60], 14),
               ("cobblestone", [110, 110, 110], 30), ("planks_oak", [156, 127, 78], 10), ("bedrock", [60, 60, 60], 28)];
    std::fs::create_dir_all("assets/minecraft/textures/blocks").unwrap();
    for (i, (n, c, v)) in tex.iter().enumerate() {
        let mut r = Noise::new(i as u32 + 7);
        let px: Vec<u8> = (0..256).flat_map(|_| { let d = (r.next() * *v as f32) as i32; c.map(|x| (x + d).clamp(0, 255) as u8) }).collect();
        std::fs::write(format!("assets/minecraft/textures/blocks/{n}.png"), png(16, 16, &px)).unwrap();
    }
    println!("{} texturas geradas", tex.len());
}
