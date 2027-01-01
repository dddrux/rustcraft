//! Ferramentas de construção: "Forma" (criativo: um clique coloca a forma inteira) e o World Edit (`//set` etc.).
use rc_core::BlockPos;
use rc_world::World;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub const SHAPES: [&str; 5] = ["Bloco", "Fileira", "Parede", "Chão", "Quadrado"];
pub const SIZES: [i32; 6] = [3, 5, 7, 9, 13, 17];
static SHAPE: AtomicUsize = AtomicUsize::new(0);
static SIZE: AtomicUsize = AtomicUsize::new(1);

pub fn next_shape() { SHAPE.store((SHAPE.load(Relaxed) + 1) % SHAPES.len(), Relaxed) }
pub fn next_size() { SIZE.store((SIZE.load(Relaxed) + 1) % SIZES.len(), Relaxed) }
pub fn shape_label() -> String { format!("Forma: {}", SHAPES[SHAPE.load(Relaxed)]) }
pub fn size_label() -> String { format!("Tamanho: {}", SIZES[SIZE.load(Relaxed)]) }

/// Direção cardeal do olhar, em blocos.
pub fn facing(yaw: f32) -> (i32, i32) {
    let (x, z) = (-yaw.sin(), yaw.cos());
    if x.abs() > z.abs() { (x.signum() as i32, 0) } else { (0, z.signum() as i32) }
}

/// Deslocamentos da forma a partir do bloco clicado: a fileira segue o olhar; a parede fica atravessada.
pub fn cells(shape: usize, n: i32, (fx, fz): (i32, i32)) -> Vec<[i32; 3]> {
    let (rx, rz) = (-fz, fx);
    let h = n / 2;
    let mut v = vec![];
    match shape {
        1 => for i in 0..n { v.push([fx * i, 0, fz * i]) },
        2 => for i in -h..=h { for y in 0..n { v.push([rx * i, y, rz * i]) } },
        3 | 4 => for x in -h..=h { for z in -h..=h { if shape == 3 || x.abs() == h || z.abs() == h { v.push([x, 0, z]) } } },
        _ => v.push([0, 0, 0]),
    }
    v
}

/// Repete o bloco recém-colocado na forma escolhida, só onde está vazio.
pub fn stamp(w: &mut World, at: BlockPos, id: u16, yaw: f32) {
    let shape = SHAPE.load(Relaxed);
    if shape == 0 { return }
    for [x, y, z] in cells(shape, SIZES[SIZE.load(Relaxed)], facing(yaw)) {
        let p = BlockPos::new(at.x + x, at.y + y, at.z + z);
        if w.loaded(p) && w.get(p) == 0 { w.set(p, id) }
    }
}

#[cfg(test)]
mod testes {
    #[test] fn formas() {
        assert_eq!(super::cells(1, 5, (1, 0)).len(), 5);
        assert_eq!(super::cells(2, 3, (0, 1)).len(), 9);
        assert_eq!(super::cells(3, 5, (1, 0)).len(), 25);
        assert_eq!(super::cells(4, 5, (1, 0)).len(), 16);
    }
}
