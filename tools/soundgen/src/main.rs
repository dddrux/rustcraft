//! Gera todos os sons do jogo em assets/generated/sounds/*.wav (rodado pelo build.sh).
use rc_audio::synth::{hit, wav};
fn main() {
    // (nome, freq, ruído, decay) — materiais do Minecraft, sintetizados do zero.
    let sounds = [("step_stone", 90., 0.8, 0.06), ("step_grass", 140., 0.95, 0.05), ("break_stone", 70., 0.7, 0.15),
                  ("step_wood", 200., 0.5, 0.07), ("click", 800., 0.1, 0.02)];
    std::fs::create_dir_all("assets/generated/sounds").unwrap();
    for (i, (n, f, no, d)) in sounds.iter().enumerate() {
        std::fs::write(format!("assets/generated/sounds/{n}.wav"), wav(&hit(*f, *no, *d, i as u32 + 1))).unwrap();
    }
    println!("{} sons gerados", sounds.len());
}
