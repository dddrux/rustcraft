#!/usr/bin/env bash
# Chuva e trovões com gravações reais. Rode na raiz do projeto.
set -euo pipefail
d=$(cd "$(dirname "$0")" && pwd)
grep -q 'enum Msg' crates/audio/src/output.rs && { echo 'já aplicado'; exit 0; }
sha256sum -c --quiet <<'S' || { echo "arquivos diferentes do zip enviado; nada foi alterado"; exit 1; }
fef49a9000eb656829af5e2056ebb1433904a9a1710b519bc18b3e077699be8a  crates/audio/src/output.rs
b9dae0c0b12cff3a906960bdca6280f33ce2515ac4d961194abec39c9d0161ba  crates/game/src/sound.rs
4e45b15bad477a213d3f27aadc888b0aed777df1a32e3ddd8b8c95758429053d  crates/game/src/weather.rs
S
t=$(mktemp)
cat > "$t" <<'RC_FIM'
        #[cfg(not(target_arch = "wasm32"))] let _ = self.0.send(Msg::Play(sound.clone(), [left, right])); }
    /// Renova o laço `slot` (0..4). `cut`: 1 = aberto, perto de 0 = abafado.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn ambient(&self, slot: usize, sound: &Arc<Vec<i16>>, gain: f32, cut: f32) { let _ = self.0.send(Msg::Loop(slot, sound.clone(), gain, cut)); }
RC_FIM
sed -i -e "129r $t" -e "129,129d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
                mixer.render(&mut mix);
RC_FIM
sed -i -e "111r $t" -e "110,111d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
                    match rx.try_recv() { Ok(m) => mixer.take(m), Err(mpsc::TryRecvError::Empty) => break, Err(_) => break 'run }
RC_FIM
sed -i -e "107r $t" -e "107,107d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
            let mut mixer = Mixer::default();
RC_FIM
sed -i -e "103r $t" -e "103,103d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
        let (tx, rx) = mpsc::channel::<Msg>();
RC_FIM
sed -i -e "100r $t" -e "100,100d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
                mixer.render(&mut mix);
RC_FIM
sed -i -e "79r $t" -e "78,79d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
                if paused() { mixer = Mixer::default(); std::thread::sleep(std::time::Duration::from_millis(50)); continue }
RC_FIM
sed -i -e "76r $t" -e "76,76d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
                    match rx.try_recv() { Ok(m) => mixer.take(m), Err(mpsc::TryRecvError::Empty) => break, Err(_) => break 'run }
RC_FIM
sed -i -e "74r $t" -e "74,74d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
            let mut mixer = Mixer::default();
RC_FIM
sed -i -e "71r $t" -e "71,71d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
        let (tx, rx) = mpsc::channel::<Msg>();
RC_FIM
sed -i -e "68r $t" -e "68,68d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
enum Msg { Play(Arc<Vec<i16>>, [f32; 2]), Loop(usize, Arc<Vec<i16>>, f32, f32) }

/// Som ambiente em laço: ganho e abafamento deslizam até o alvo; sem renovação, some sozinho.
struct Amb { data: Arc<Vec<i16>>, at: usize, gain: f32, goal: f32, cut: f32, cut_goal: f32, low: [f32; 2], ttl: u32 }
#[derive(Default)]
struct Mixer { voices: Vec<(Arc<Vec<i16>>, usize, [f32; 2])>, amb: [Option<Amb>; 4] }
impl Mixer {
    fn take(&mut self, m: Msg) {
        match m {
            Msg::Play(s, v) => if self.voices.len() < 16 { self.voices.push((s, 0, v)) },
            Msg::Loop(i, data, goal, cut) => {
                if i >= self.amb.len() || data.is_empty() { return }
                let a = self.amb[i].get_or_insert_with(|| Amb { data, at: 0, gain: 0.0, goal, cut, cut_goal: cut, low: [0.0; 2], ttl: 0 });
                (a.goal, a.cut_goal, a.ttl) = (goal, cut, RATE as u32 / 2);
            }
        }
    }
    /// Soma as vozes e os laços em `mix` (estéreo intercalado).
    fn render(&mut self, mix: &mut [f32]) {
        let n = mix.len() / 2;
        for (s, at, v) in &mut self.voices { for (m, x) in mix.chunks_exact_mut(2).zip(&s[*at..]) { m[0] += *x as f32 * v[0]; m[1] += *x as f32 * v[1] } *at = (*at + n).min(s.len()) }
        self.voices.retain(|v| v.1 < v.0.len());
        for a in self.amb.iter_mut().flatten() {
            if a.ttl == 0 { a.goal = 0.0 }
            a.ttl = a.ttl.saturating_sub(n as u32);
            if a.goal == 0.0 && a.gain < 0.001 { a.gain = 0.0; continue }
            let len = a.data.len();
            for m in mix.chunks_exact_mut(2) {
                a.gain += (a.goal - a.gain) * 0.0002;
                a.cut += (a.cut_goal - a.cut) * 0.0004;
                // o ouvido direito lê meia volta adiante: a chuva fica larga, não no meio da cabeça
                for (ear, off) in [0, len / 2].into_iter().enumerate() {
                    a.low[ear] += a.cut * (a.data[(a.at + off) % len] as f32 - a.low[ear]);
                    m[ear] += a.low[ear] * a.gain;
                }
                a.at = (a.at + 1) % len;
            }
        }
    }
}

pub struct Output(mpsc::Sender<Msg>);
RC_FIM
sed -i -e "58r $t" -e "58,58d" crates/audio/src/output.rs
cat > "$t" <<'RC_FIM'
    /// Chuva gravada em laço (leve + temporal). Chamar a cada poucos ticks; `cut` < 1 abafa.
    pub fn rain(&self, light: f32, heavy: f32, cut: f32) {
        for (i, g) in [light, heavy].into_iter().enumerate() {
            let g = g * Self::vol();
            #[cfg(not(target_arch = "wasm32"))] self.out.ambient(i, &self.rain[i], g, cut);
            // navegador: sem mixer próprio, toca trechos de 1,2 s com as pontas cruzadas
            #[cfg(target_arch = "wasm32")] {
                let _ = cut;
                let s = &self.rain[i];
                let t = self.turn.get().wrapping_add(26_460) % (s.len() - 26_460).max(1) as u32;
                if i == 1 { self.turn.set(t) }
                let v: Vec<i16> = s.iter().skip(t as usize).take(26_460).enumerate().map(|(k, &x)| (x as f32 * (k.min(26_459 - k) as f32 / 4410.0).min(1.0)) as i16).collect();
                if g > 0.0 { self.out.play(&Arc::new(v), g) }
            }
        }
    }
    /// Trovão gravado: longe chega mais baixo e grave; `pan` -1..1 = lado do raio; `muffle` = debaixo de teto.
    pub fn thunder(&self, dist: f32, pan: f32, muffle: bool, seed: u32) {
        // perto: o estalo seco; longe: os roncos longos
        let src = &self.thunder[if dist < 14.0 { 0 } else { 1 + seed as usize % 2 }];
        let cut = (1.0 - dist / 55.0).clamp(0.08, 1.0) * if muffle { 0.3 } else { 1.0 };
        let mut low = 0.0f32;
        let v: Arc<Vec<i16>> = Arc::new(src.iter().map(|&x| { low += cut * (x as f32 - low); low as i16 }).collect());
        let g = (1.2 - dist / 60.0).clamp(0.3, 1.0) * Self::vol();
        self.out.play_lr(&v, g * (1.0 - pan.max(0.0)), g * (1.0 + pan.min(0.0)));
    }
RC_FIM
sed -i -e "120r $t" -e "119,120d" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
        let rain = [rec!("chuva_leve"), rec!("chuva_forte")];
        let thunder = [rec!("trovao1"), rec!("trovao2"), rec!("trovao3")];
        Some(Self { rain, thunder, herd, hen, out: Output::open()?, mats, turn: Default::default(), last: Default::default(), click })
RC_FIM
sed -i -e "52r $t" -e "52,52d" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
pub struct Sounds { out: Output, mats: Vec<Vec<Arc<Vec<i16>>>>, turn: std::cell::Cell<u32>, last: std::cell::Cell<u32>, click: Arc<Vec<i16>>, hen: [Vec<Arc<Vec<i16>>>; 2], herd: [[Vec<Arc<Vec<i16>>>; 2]; 2], rain: [Arc<Vec<i16>>; 2], thunder: [Arc<Vec<i16>>; 3] }

/// Gravações reais embutidas no executável (créditos em assets/sounds/weather/CREDITOS.txt).
macro_rules! rec { ($n:literal) => { Arc::new(pcm(include_bytes!(concat!("../../../assets/sounds/weather/", $n, ".wav"))).unwrap_or_default()) } }
RC_FIM
sed -i -e "6r $t" -e "6,6d" crates/game/src/sound.rs
cat > "$t" <<'RC_FIM'
    b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
}
/// Retângulo deitado (respingo).
fn flat(b: &mut Batch, p: [f32; 3], sx: f32, sz: f32, rgba: u32) {
    let q = b.vertices.len() as u32;
    for (x, z) in [(-sx, -sz), (-sx, sz), (sx, sz), (sx, -sz)] { b.vertices.push(rc_gfx::Vertex { pos: [p[0] + x, p[1], p[2] + z], uv: [0, 0], rgba, tile: 0 }) }
    b.indices.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
RC_FIM
sed -i "803r $t" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
/// Risco de chuva: uma lâmina virada para a câmera (`side`), transparente em cima.
fn streak(b: &mut Batch, p: [f32; 3], side: [f32; 2], len: f32, lean: f32, alpha: u32) {
    const W: f32 = 0.008;
    let (q, dx, dz) = (b.vertices.len() as u32, side[0] * W, side[1] * W);
    for (s, up, a) in [(-1.0, 0.0, alpha), (1.0, 0.0, alpha), (1.0, 1.0, 0), (-1.0, 1.0, 0)] {
        b.vertices.push(rc_gfx::Vertex { pos: [p[0] + dx * s + lean * up, p[1] + len * up, p[2] + dz * s], uv: [0, 0], rgba: 0xB4CAEA00 | a.min(255), tile: 0 });
RC_FIM
sed -i -e "802r $t" -e "794,802d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
                let r = 0.03 + age * 0.19;
                for (dx, dz, sx, sz) in [(-r, 0.0, 0.012, r), (r, 0.0, 0.012, r), (0.0, -r, r, 0.012), (0.0, r, r, 0.012)] {
                    flat(&mut glass, [px + dx, top + 0.02, pz + dz], sx, sz, 0xC8DCF800 | a);
                }
                // gotículas que saltam do impacto
                if age < 0.6 {
                    let k = age / 0.6;
                    for j in 0..3 {
                        let ang = (s >> (j * 5) & 31) as f32 * 0.196 + j as f32 * 2.1;
                        let q = [px + ang.cos() * k * 0.22, top + 0.02 + k * (1.0 - k) * 0.5, pz + ang.sin() * k * 0.22];
                        streak(&mut glass, q, side, 0.05, 0.0, (w.wet * (1.0 - k) * 210.0) as u32);
                    }
RC_FIM
sed -i -e "739r $t" -e "737,739d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
                        let a = (w.wet * near * close * (70 + (h >> 20 & 127)) as f32) as u32;
                        streak(&mut glass, [px, y, pz], side, len, -wind * len, a);
RC_FIM
sed -i -e "727r $t" -e "726,727d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
                        let len = if storm { 1.25 } else { 0.8 } * (0.55 + (h >> 16 & 7) as f32 * 0.12);
RC_FIM
sed -i -e "724r $t" -e "724,724d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
                    let speed = if snow { 0.12 } else { (if storm { 1.45 } else { 1.05 }) * (0.75 + (h % 51) as f32 * 0.01) };
RC_FIM
sed -i -e "714r $t" -e "714,714d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
                let (ox, oz) = (x as f32 + 0.5 - e[0], z as f32 + 0.5 - e[2]);
                // em primeira pessoa, pula o que está atrás da câmera
                if self.view == 0 && ox * look[0] + oz * look[2] < -3.0 { continue }
                let away = ox.hypot(oz).max(0.01);
                let side = [-oz / away, ox / away];
                let slot = &w.tops.0[((x & 31) << 5 | (z & 31)) as usize];
                let (tx, tz, at, mut y) = slot.get();
                if (tx, tz) != (x, z) || (self.ticks as u32).wrapping_sub(at) > 5 {
                    y = self.surface(x, z, e[1] as i32 + 16).map_or(-1, |y| y as i16);
                    slot.set((x, z, self.ticks as u32, y));
                }
                let top = (y >= 0).then(|| y as f32 + 1.0);
                let drops = if snow { 1 } else if storm { 4 } else { 3 };
RC_FIM
sed -i -e "711r $t" -e "710,711d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
            let look = self.player.dir();
RC_FIM
sed -i "703r $t" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
        // trovoada distante, sem raio à vista
        if w.sky == Sky::Storm && t % 440 == 220 { s.thunder(75.0, ((t / 440 % 5) as f32 - 2.0) * 0.3, self.roof().is_some(), t / 440) }
RC_FIM
sed -i "265r $t" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
        if t % 3 == 0 {
            // abafado debaixo de teto, quase mudo no fundo de cavernas
            let (cut, k) = match self.roof() { None => (1.0, 1.0), Some(h) if h < 8.0 => (0.14, 0.7), Some(_) => (0.06, 0.25) };
            let wet = if self.snowing() { 0.0 } else { w.wet * k };
            let (light, heavy) = if w.sky == Sky::Storm { (0.35, 0.9) } else { (0.75, 0.12) };
            #[cfg(target_arch = "wasm32")] if t % 21 != 0 { return }
            s.rain(wet * light, wet * heavy, cut);
RC_FIM
sed -i -e "264r $t" -e "261,264d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
        if let Some((t, d, pan)) = w.thunder.take() {
            if t > 1 { w.thunder = Some((t - 1, d, pan)) } else {
                let muffle = self.roof().is_some();
                if let Some(s) = &self.sounds { s.thunder(d, pan, muffle, self.ticks as u32) }
            }
RC_FIM
sed -i -e "148r $t" -e "147,148d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
    /// Lado (-0,8..0,8) de onde vem um som do mundo.
    fn pan_to(&self, at: [f32; 3]) -> f32 {
        let (x, z, yaw) = (at[0] - self.player.pos[0], at[2] - self.player.pos[2], self.player.yaw);
        0.8 * (-yaw.cos() * x - yaw.sin() * z) / x.hypot(z).max(1.0)
    }
    /// Altura do bloco sólido sobre a cabeça, se houver.
    fn roof(&self) -> Option<f32> {
        let p = self.player.pos;
        self.surface(p[0].floor() as i32, p[2].floor() as i32, 255).map(|y| y as f32 - p[1]).filter(|&h| h > 1.5)
    }
RC_FIM
sed -i "139r $t" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
        (self.weather.bolt, self.weather.flash, self.weather.thunder) = (Some((at, 9)), 9, Some(((d / 6.0) as u32 + 2, d, self.pan_to(at))));
RC_FIM
sed -i -e "135r $t" -e "135,135d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
/// Altura do chão por coluna, guardada por alguns ticks (poupa a varredura a cada quadro).
struct Tops(Vec<std::cell::Cell<(i32, i32, u32, i16)>>);
impl Default for Tops { fn default() -> Self { Self(vec![std::cell::Cell::new((i32::MAX, 0, 0, 0)); 1024]) } }
RC_FIM
sed -i "38r $t" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
        Self { sky: Sky::Clear, natural: true, left: 6000, wet: 0.0, frozen: vec![], debris: vec![], flood: vec![], events: vec![], jolt: 0, hot: false, rockets: vec![], blocked: 0, shell: None, mega: None, recoil: 0, reload: 0, rng: 0x9E37_79B9, flash: 0, thunder: None, tops: Default::default(), bolt: None, tornado: None, quake: 0, crack: [0.0; 4], wave: None, showers: 0, meteors: vec![] }
RC_FIM
sed -i -e "36r $t" -e "36,36d" crates/game/src/weather.rs
cat > "$t" <<'RC_FIM'
    mega: Option<([f32; 3], u32)>, recoil: u8, reload: u8, rng: u32, flash: u8, thunder: Option<(u32, f32, f32)>, tops: Tops, bolt: Option<([f32; 3], u8)>,
RC_FIM
sed -i -e "26r $t" -e "26,26d" crates/game/src/weather.rs
rm -f "$t"
mkdir -p assets/sounds/weather
[ "$d" = "$PWD" ] || cp "$d"/assets/sounds/weather/* assets/sounds/weather/
find crates bins tools -name '*.rs' -exec touch {} +
echo "ok: agora rode ./run.sh"
