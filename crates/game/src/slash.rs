//! Golpes de espada: chaves do item em 1ª pessoa e poses de corpo inteiro em 3ª (estilo Hytale / Better Combat).

/// Repouso -> preparo -> corte rápido -> volta, com `t` = progresso do golpe 0..1.
pub fn key<const N: usize>(rest: [f32; N], wind: [f32; N], end: [f32; N], t: f32) -> [f32; N] {
    let soft = |k: f32| k * k * (3.0 - 2.0 * k);
    let (a, b, k) = if t < 0.25 { (rest, wind, soft(t / 0.25)) }
        else if t < 0.6 { (wind, end, 1.0 - (1.0 - (t - 0.25) / 0.35).powi(3)) }
        else { (end, rest, soft(((t - 0.6) / 0.4).min(1.0))) };
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}
/// 1ª pessoa: [x, y, z, giro x, giro y, giro z] do item.
pub fn first(combo: u8, t: f32) -> [f32; 6] {
    let (wind, end) = match combo {
        1 => ([0.15, 0.15, 0.0, 10.0, -30.0, -35.0], [-0.8, -0.1, -0.15, -70.0, 50.0, 45.0]),
        2 => ([-0.55, 0.1, -0.1, -20.0, 55.0, 60.0], [0.25, -0.15, -0.1, -60.0, -35.0, -50.0]),
        _ => ([-0.15, 0.4, 0.05, 45.0, 0.0, 5.0], [-0.3, -0.35, -0.25, -105.0, 10.0, 15.0]),
    };
    key([0.0; 6], wind, end, t)
}
/// Pose de corpo inteiro: [braço dir x,y,z, cotovelo, braço esq x,y,z, cotovelo,
/// giro do tronco, inclinação, coxa dir, coxa esq, joelho dir, joelho esq, pulso (graus), salto].
pub type Pose = [f32; 16];
/// Guarda: arma à frente, joelhos soltos, um pé adiante.
pub const GUARD: Pose = [-0.55, 0.15, 0.2, -0.9,  -0.4, -0.15, -0.25, -0.9,  0.2, 0.08,  0.2, -0.22, 0.2, 0.25,  20.0, 0.0];
/// Preparo e fim de cada golpe: 1 = corte da direita, 2 = revés, 3 = salto com machadada.
const KEYS: [[Pose; 2]; 3] = [
    [[-1.55, 1.5, 0.35, -0.7,  -1.1, -0.3, -0.5, -0.8,  0.85, -0.05,  0.35, -0.25, 0.35, 0.3,  35.0, 0.0],
     [-1.35, -0.95, 0.1, -0.15,  0.5, 0.0, -0.7, -0.4,  -0.8, 0.3,  0.45, -0.75, 0.15, 0.75,  80.0, 0.0]],
    [[-1.4, -1.15, 0.0, -1.0,  0.3, 0.0, -0.5, -0.5,  -0.85, 0.12,  -0.2, 0.3, 0.35, 0.3,  35.0, 0.0],
     [-1.5, 1.35, 0.35, -0.1,  -0.9, -0.2, -0.3, -0.9,  0.8, 0.22,  -0.75, 0.45, 0.75, 0.15,  80.0, 0.0]],
    [[-3.05, -0.15, 0.15, -0.9,  -2.8, 0.3, -0.15, -0.9,  0.25, -0.3,  -0.5, 0.25, 1.2, 1.1,  0.0, 1.0],
     [-0.5, -0.15, 0.1, -0.1,  -0.45, 0.35, -0.1, -0.2,  -0.15, 0.65,  -0.95, 0.55, 1.15, 0.5,  75.0, 0.0]],
];
fn soft(k: f32) -> f32 { let k = k.clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }
/// Pose do golpe em `t` (0..1) e o quanto ela pesa sobre a pose normal.
pub fn pose(combo: u8, t: f32) -> (Pose, f32) {
    let [wind, end] = KEYS[(combo.clamp(1, 3) - 1) as usize];
    // preparo longo, corte explosivo (com leve passada do ponto) e um instante parado no fim
    let k = ((t - 0.3) / 0.25).clamp(0.0, 1.0);
    let k = 1.0 - (1.0 - k).powi(3) + (k * std::f32::consts::PI).sin() * 0.08;
    let p = std::array::from_fn(|i| wind[i] + (end[i] - wind[i]) * k);
    (p, soft(t / 0.22) * (1.0 - soft((t - 0.72) / 0.28)))
}
