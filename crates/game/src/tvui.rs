//! Bloco Telão: blocos juntos num plano viram uma tela só (tamanho adaptável, até 16x9) e o botão direito
//! abre o seletor de arquivos do vídeo. Os controles ficam na própria tela (controle remoto).
use crate::{files, menu, Game};
use rc_core::BlockPos;

/// Maior retângulo cheio que contém a origem (15 para cada lado, 8 para cima e baixo; no máximo 16x9).
fn rect(has: impl Fn(i32, i32) -> bool) -> (i32, i32, i32, i32) {
    let (mut best, mut area) = ((0, 0, 0, 0), 1);
    let full = |x: i32, y0: i32, y1: i32| (y0..=y1).all(|y| has(x, y));
    for y0 in (-8..=0).rev() {
        if !has(0, y0) { break }
        for y1 in 0..=8.min(y0 + 8) {
            if !full(0, y0, y1) { break }
            let (mut x0, mut x1) = (0, 0);
            while x0 > -15 && full(x0 - 1, y0, y1) { x0 -= 1 }
            while x1 < 15 && x1 - x0 < 15 && full(x1 + 1, y0, y1) { x1 += 1 }
            x0 = x0.max(x1 - 15);
            let a = (x1 - x0 + 1) * (y1 - y0 + 1);
            if a > area { (best, area) = ((x0, x1, y0, y1), a) }
        }
    }
    best
}

impl Game {
    /// (base no centro, largura, altura) da tela que passa pelo bloco `a`, virada para `dir`.
    pub(crate) fn telao_shape(&self, a: BlockPos, dir: u8) -> ([f32; 3], f32, f32) {
        let f: [i32; 2] = match dir & 3 { 0 => [0, 1], 1 => [-1, 0], 2 => [0, -1], _ => [1, 0] };
        let right = [-f[1], f[0]];
        let (x0, x1, y0, y1) = rect(|x, y| self.world.get(BlockPos::new(a.x + right[0] * x, a.y + y, a.z + right[1] * x)) == rc_world::block::TELAO);
        let mid = (x0 + x1) as f32 / 2.0;
        let pos = [a.x as f32 + 0.5 + right[0] as f32 * mid - f[0] as f32 * 0.505, (a.y + y0) as f32, a.z as f32 + 0.5 + right[1] as f32 * mid - f[1] as f32 * 0.505];
        (pos, (x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32)
    }
    /// Botão direito num bloco Telão: a tela passa para ele e abre o seletor de arquivos do vídeo.
    pub(crate) fn telao_open(&mut self, a: BlockPos, face: [i32; 3]) {
        if self.guest() { self.print(0xff5555ff, "Só o anfitrião escolhe o vídeo".into()); return }
        let dir = match (face[0], face[2]) { (0, -1) => 0, (1, 0) => 1, (0, 1) => 2, (-1, 0) => 3, _ => ((self.player.yaw / std::f32::consts::FRAC_PI_2).round() as i32).rem_euclid(4) as u8 };
        self.tv_anchor(a, dir);
        files::open(menu::TV, files::VIDEOS);
        self.menu = menu::TV;
        self.attack = false;
        self.keys = [false; 256];
        self.cur = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0);
    }
    pub(crate) fn telao_play(&mut self, arg: String) {
        self.menu = 0;
        if let Err(e) = self.tv_command(&arg) { self.print(0xff5555ff, e) }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tela_cresce_com_os_blocos() {
        assert_eq!(super::rect(|x, y| x == 0 && y == 0), (0, 0, 0, 0));
        assert_eq!(super::rect(|x, y| (-1..=2).contains(&x) && (0..=1).contains(&y)), (-1, 2, 0, 1));
        // bloco sobrando não estraga o retângulo
        assert_eq!(super::rect(|x, y| (0..4).contains(&x) && (0..3).contains(&y) || (x, y) == (4, 0)), (0, 3, 0, 2));
        let (x0, x1, y0, y1) = super::rect(|_, _| true);
        assert_eq!((x1 - x0 + 1, y1 - y0 + 1), (16, 9));
    }
}
