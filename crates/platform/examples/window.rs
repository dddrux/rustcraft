//! Demo da janela nativa: gradiente animado + eco dos eventos. `cargo run -p rc-platform --example window`
//! Opcional: `RC_FRAMES=N` encerra sozinho após N quadros (CI/teste).
use rc_platform::{native, Event};
fn main() {
    let mut p = native("rc-platform demo", 640, 360).expect("janela");
    let (mut w, mut h) = (640u32, 360u32);
    let max: u64 = std::env::var("RC_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(u64::MAX);
    let mut n = 0u64;
    'l: while n < max {
        for e in p.poll() {
            println!("{e:?}");
            match e { Event::Quit => break 'l, Event::Resize { w: a, h: b } => { w = a; h = b }, _ => {} }
        }
        let t = (p.now() * 60.0) as u32;
        let px: Vec<u32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); 0xff00_0000 | (((x + t) & 255) << 16) | (((y + t / 2) & 255) << 8) | ((x ^ y) & 255) }).collect();
        p.blit(w, h, &px); p.present(); n += 1;
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
}
