#!/usr/bin/env bash
# Pingos e vento reais. Precisa do chuva.sh aplicado; rode na raiz.
set -euo pipefail
grep -q 'fn drip' crates/game/src/sound.rs && { echo 'já aplicado'; exit 0; }
[ "$(grep -vF 'map_or(-1, |y| y as i16)' crates/game/src/sound.rs | sha256sum | cut -c1-64)" = fb586e0552b9a22dccabae6fd71f75906a8da2dd33f145827704e1486cf218b1 ] || { echo 'crates/game/src/sound.rs diferente do esperado; nada foi alterado'; exit 1; }
[ "$(grep -vF 'map_or(-1, |y| y as i16)' crates/game/src/weather.rs | sha256sum | cut -c1-64)" = bb521d5392726392a04a407d048b7feb875536b8e182b1349fe9afd17da7f11b ] || { echo 'crates/game/src/weather.rs diferente do esperado; nada foi alterado'; exit 1; }
t=$(mktemp)
cat > "$t" <<'RC_FIM'
    }
    /// Pingo gravado isolado, com tom e lado sorteados por `seed`.
    pub fn drip(&self, gain: f32, seed: u32) {
        let src = &self.drips[(seed >> 8) as usize % 3];
        let rate = 0.8 + (seed >> 16 & 255) as f32 / 255.0 * 0.6;
        let v: Arc<Vec<i16>> = Arc::new((0..(src.len() as f32 / rate) as usize).filter_map(|i| src.get((i as f32 * rate) as usize).copied()).collect());
        let (g, pan) = (gain * Self::vol(), (seed >> 24) as f32 / 255.0 * 1.6 - 0.8);
        self.out.play_lr(&v, g * (1.0 - pan.max(0.0)), g * (1.0 + pan.min(0.0)));
RC_FIM
sed -i "138r $t" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
    pub fn rain(&self, light: f32, heavy: f32, wind: f32, cut: f32) {
        for (i, g) in [light, heavy, wind].into_iter().enumerate() {
RC_FIM
sed -i -e "126r $t" -e "125,126d" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
        Some(Self { rain, drips, thunder, herd, hen, out: Output::open()?, mats, turn: Default::default(), last: Default::default(), click })
RC_FIM
sed -i -e "57r $t" -e "57,57d" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
        let rain = [rec!("chuva_leve"), rec!("chuva_forte"), rec!("vento")];
        let drips = [rec!("pingo1"), rec!("pingo2"), rec!("pingo3")];
RC_FIM
sed -i -e "55r $t" -e "55,55d" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
pub struct Sounds { out: Output, mats: Vec<Vec<Arc<Vec<i16>>>>, turn: std::cell::Cell<u32>, last: std::cell::Cell<u32>, click: Arc<Vec<i16>>, hen: [Vec<Arc<Vec<i16>>>; 2], herd: [[Vec<Arc<Vec<i16>>>; 2]; 2], rain: [Arc<Vec<i16>>; 3], drips: [Arc<Vec<i16>>; 3], thunder: [Arc<Vec<i16>>; 3] }
RC_FIM
sed -i -e "6r $t" -e "6,6d" crates/game/src/sound.rs
sed -i '293,293d' crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
            let gale = if w.sky == Sky::Storm { w.wet * k * 0.55 } else { 0.0 };
            if !cfg!(target_arch = "wasm32") || t % 21 == 0 { s.rain(wet * light, wet * heavy, gale, cut) }
        }
        // pingos soltos por perto: muitos a céu aberto, poucos sob um teto baixo, nenhum no fundo
        if w.wet > 0.2 && !self.snowing() {
            let gap = match self.roof() { None if w.sky == Sky::Storm => 2, None => 3, Some(h) if h < 8.0 => 9, _ => 0 };
            let r = (t.wrapping_mul(2_654_435_761) ^ t >> 3).wrapping_mul(0x9E37_79B9);
            if gap != 0 && t % gap == 0 { s.drip(w.wet * (0.12 + (r & 255) as f32 / 255.0 * 0.3), r) }
RC_FIM
sed -i -e "283r $t" -e "282,283d" crates/game/src/weather.rs
rm -f "$t"
find crates bins tools -name '*.rs' -exec touch {} +
echo "ok: agora rode ./run.sh"
