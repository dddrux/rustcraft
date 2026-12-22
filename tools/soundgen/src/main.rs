//! Gera todos os sons do jogo em assets/minecraft/sounds/*.wav (rodado pelo build.sh).
use rc_audio::synth::{hit, wav};
fn main() {
    // (nome, freq, ruído, decay) — materiais do Minecraft, sintetizados do zero.
    let sounds = [("step/stone1", 90., 0.8, 0.06), ("step/grass1", 140., 0.95, 0.05), ("dig/stone1", 70., 0.7, 0.15),
                  ("step/wood1", 200., 0.5, 0.07), ("random/click", 800., 0.1, 0.02)];
    for d in ["step", "dig", "random"] { std::fs::create_dir_all(format!("assets/minecraft/sounds/{d}")).unwrap() }
    for (i, (n, f, no, d)) in sounds.iter().enumerate() {
        std::fs::write(format!("assets/minecraft/sounds/{n}.wav"), wav(&hit(*f, *no, *d, i as u32 + 1))).unwrap();
    }
    println!("{} sons gerados", sounds.len());
}
