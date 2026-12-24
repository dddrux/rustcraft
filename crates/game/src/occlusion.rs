//! Occlusion culling por seção 16³ (mesma ideia do "Advanced Cave Culling" do Minecraft, usada pelo Sodium):
//! busca em largura a partir da câmera, só atravessando faces ligadas por ar e nunca voltando numa direção já oposta.
use rc_core::ChunkPos;
use std::collections::{HashMap, VecDeque};

/// Ordem das direções: -x,+x,-y,+y,-z,+z (oposta = d ^ 1).
const STEP: [[i32; 3]; 6] = [[-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];

/// `links(cp)` = ligações das seções do chunk (None = ainda sem malha: deixa passar). Devolve, por chunk, os bits das seções visíveis.
pub fn visible<'a>(cam: [f32; 3], radius: i32, links: impl Fn(ChunkPos) -> Option<&'a [u64]>) -> Option<HashMap<ChunkPos, u16>> {
    let start = cam.map(|v| (v / 16.0).floor() as i32);
    if !(0..16).contains(&start[1]) { return None }   // câmera fora do mundo: não descarta nada
    let mut seen: HashMap<ChunkPos, u16> = HashMap::new();
    seen.insert(ChunkPos { x: start[0], z: start[2] }, 1 << start[1]);
    let mut q = VecDeque::from([(start, 6usize, 0u8)]);   // (seção, face de entrada, direções já usadas)
    while let Some((p, from, used)) = q.pop_front() {
        let open = links(ChunkPos { x: p[0], z: p[2] }).and_then(|l| l.get(p[1] as usize).copied()).unwrap_or(u64::MAX);
        for d in 0..6 {
            if used >> (d ^ 1) & 1 == 1 || (from < 6 && open >> (from * 6 + d) & 1 == 0) { continue }
            let n: [i32; 3] = std::array::from_fn(|i| p[i] + STEP[d][i]);
            if !(0..16).contains(&n[1]) || (n[0] - start[0]).abs() > radius || (n[2] - start[2]).abs() > radius { continue }
            let m = seen.entry(ChunkPos { x: n[0], z: n[2] }).or_insert(0);
            if *m >> n[1] & 1 == 1 { continue }
            *m |= 1 << n[1];
            q.push_back((n, d ^ 1, used | 1 << d));
        }
    }
    Some(seen)
}

/// true se a caixa (com 1 bloco de folga, para não "piscar" na borda) toca alguma seção visível.
pub fn box_visible(seen: &HashMap<ChunkPos, u16>, lo: [f32; 3], hi: [f32; 3]) -> bool {
    let a = lo.map(|v| ((v - 1.0) / 16.0).floor() as i32);
    let b = hi.map(|v| ((v + 1.0) / 16.0).floor() as i32);
    if a[1] < 0 || b[1] > 15 { return true }   // fora da altura do mundo: não arrisca
    (a[0]..=b[0]).any(|x| (a[2]..=b[2]).any(|z| seen.get(&ChunkPos { x, z }).is_some_and(|m| (a[1]..=b[1]).any(|y| m >> y & 1 == 1))))
}
