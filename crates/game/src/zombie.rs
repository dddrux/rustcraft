//! Zumbis: pessoas transformadas. Aparecem à noite, perseguem o jogador e somem de dia.
use crate::{anim::Anim, player::Player, skin::Skin, skingen};
use crate::path;
use rc_core::BlockPos;
use rc_world::{block::{is_door, is_leaves, DOOR0}, Blocks, World};

/// Ticks para um zumbi sair da terra.
pub const RISE: u8 = 50;

pub struct Zombie { /// ticks que faltam para terminar de sair do chão
    pub rise: u8, /// gente transformada: cada um com a roupa que tinha
    pub skin: &'static Skin, pub body: Player, pub anim: Anim, pub hp: i32, cd: u8, route: Vec<path::Cell>, age: u8, /// convidado: posição dita pelo anfitrião
    pub remote: Option<[f32; 3]>,
    /// 0 comum, 1 corredor, 2 brutamontes.
    pub kind: u8, /// ticks enfurecido: levou golpe ou ouviu um dos seus apanhar
    pub rage: u16, lunge: u8, /// por que lado cerca a presa (-2..=2)
    side: i8, /// onde a presa estava no tick anterior (para cortar caminho)
    prey: Option<[f32; 2]>,
    /// bloco no caminho (porta fechada ou folhas) que está sendo esmurrado
    bash: u8, /// terminou de arrombar: o jogo abre a porta / tira a folha
    pub broke: Option<BlockPos>, mark: [f32; 2], still: u8, detour: u8 }

/// Duração da animação de morte, em ticks (1,5 s).
pub const DEATH: u8 = 30;

/// Zumbi já morto: só animação (não morde, não leva golpe, não conta no limite).
pub struct Fallen { pub z: Zombie, pub t: u8 }

/// Pose de morte aplicada a um vértice: tomba de costas girando nos pés, quica e afunda na terra.
/// `t` em ticks desde a morte.
pub fn death_pose(v: [f32; 3], feet: [f32; 3], yaw: f32, t: f32) -> [f32; 3] {
    let fall = (t / 14.0).min(1.0);
    let bounce = if (14.0..20.0).contains(&t) { ((t - 14.0) / 6.0 * std::f32::consts::PI).sin() * 0.12 } else { 0.0 };
    let (s, c) = (fall * fall * std::f32::consts::FRAC_PI_2 - bounce).sin_cos();
    let back = [yaw.sin(), -yaw.cos()];
    let (x, h, z) = (v[0] - feet[0], v[1] - feet[1], v[2] - feet[2]);
    let a = x * back[0] + z * back[1];
    let d = a * c + h * s - a;
    let sink = ((t - 20.0) / (DEATH as f32 - 20.0)).clamp(0.0, 1.0) * 0.6;
    [v[0] + d * back[0], feet[1] + h * c - a * s + 0.14 * s - sink, v[2] + d * back[1]]
}

pub fn night(time: u64) -> bool { (13000..23000).contains(&(time % 24000)) }

impl Zombie {
    pub fn new(pos: [f32; 3]) -> Self {
        let mut body = Player::default();
        (body.pos, body.prev) = (pos, pos);
        let anim = Anim::new(&body);
        static SKINS: std::sync::OnceLock<Vec<Skin>> = std::sync::OnceLock::new();
        let skins = SKINS.get_or_init(|| (0..6).map(|i| Skin::from_pixels(skingen::generate(i % 2 == 0, i * 7919 + 3))).collect());
        Self { rise: 0, skin: &skins[(pos[0].abs() + pos[2].abs()) as usize % skins.len()], body, anim, hp: 5, cd: 0, route: Vec::new(), age: 0, remote: None, kind: 0, rage: 0, lunge: 30, side: ((pos[0] * 7.0 + pos[2] * 13.0).abs() as u32 % 5) as i8 - 2, prey: None, bash: 0, broke: None, mark: [pos[0], pos[2]], still: 0, detour: 0 }
    }
    /// Sorteia o tipo ao nascer: corredor (1 em 4, frágil) ou brutamontes (1 em 8, resiste e bate forte).
    pub fn set_kind(&mut self, seed: u32) {
        self.kind = match (seed >> 5) % 8 { 0 | 1 => 1, 2 => 2, _ => 0 };
        self.hp = [6, 4, 14][self.kind as usize];
        self.side = (seed % 5) as i8 - 2;
    }
    pub fn damage(&self) -> i32 { [3, 2, 6][self.kind as usize % 3] }
    pub fn size(&self) -> f32 { if self.kind == 2 { 1.18 } else { 1.0 } }
    /// Convidado: só segue o anfitrião.
    pub fn follow(&mut self) {
        self.body.prev = self.body.pos;
        if let Some(t) = self.remote { for a in 0..3 { self.body.pos[a] += (t[a] - self.body.pos[a]) * 0.5 } }
        // sem física no convidado: sem isto o corpo ficava para sempre na pose de queda
        let dy = self.body.pos[1] - self.body.prev[1];
        (self.body.vel[1], self.body.ground) = (dy, dy.abs() < 0.2);
        self.anim.tick(&self.body, false);
    }
    /// 1 tick: anda até `at`, contornando paredes e subindo degraus. true = mordeu.
    pub fn tick(&mut self, w: &World, bl: &Blocks, at: [f32; 3]) -> bool {
        if self.rise > 0 {   // cavando: não anda nem morde, só se vira para a presa
            self.rise -= 1;
            (self.body.prev, self.body.vel, self.body.ground) = (self.body.pos, [0.0; 3], true);
            self.body.yaw = (self.body.pos[0] - at[0]).atan2(at[2] - self.body.pos[2]);
            if self.rise % 12 == 0 { self.anim.punch() }
            self.anim.tick(&self.body, false);
            return false
        }
        let p = self.body.pos;
        let (x, z) = (at[0] - p[0], at[2] - p[2]);
        let d = x.hypot(z);
        let chase = d > 0.9 && d < 40.0;
        let k3 = self.kind as usize % 3;
        (self.age, self.cd, self.lunge, self.rage) = (self.age.saturating_sub(1), self.cd.saturating_sub(1), self.lunge.saturating_sub(1), self.rage.saturating_sub(1));
        let hunting = self.rage > 0 || d < 9.0;
        // para onde a presa está indo
        let run = self.prey.map_or([0.0; 2], |q| [at[0] - q[0], at[2] - q[1]]);
        let run = if run[0].hypot(run[1]) < 0.5 { run } else { [0.0; 2] };
        self.prey = Some([at[0], at[2]]);
        // rota refeita a cada segundo; com a reta livre vai direto
        let goal = [at[0].floor() as i32, (at[1] + 0.1).floor() as i32, at[2].floor() as i32];
        let clear = path::straight(w, bl, p, goal);
        if !chase || clear { self.route.clear() }
        else if self.age == 0 && self.body.ground {
            self.route = path::find_within(5000, w, bl, [p[0].floor() as i32, (p[1] + 0.1).floor() as i32, p[2].floor() as i32], [at[0], at[2]], 0.8);
            self.age = if self.rage > 0 { 10 } else { 20 };
        }
        // corta caminho: vai direto ao ponto mais adiante que já dá para alcançar em linha reta
        if let Some(i) = (1..self.route.len().min(5)).rev().find(|&i| path::straight(w, bl, p, self.route[i])) { self.route.drain(..i); }
        while self.route.first().is_some_and(|c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) < 0.35 && (c[1] as f32 - p[1]).abs() < 1.1) { self.route.remove(0); }
        // caminho livre: corta a frente e, em bando, cerca pelos lados
        let (tx, tz) = if let Some(c) = self.route.first() { (c[0] as f32 + 0.5, c[2] as f32 + 0.5) }
            else if clear && d > 3.0 {
                let lead = (d * 1.5).min(10.0);
                let flank = if d < 16.0 { self.side as f32 * (d * 0.18).min(2.0) } else { 0.0 };
                let aim = (at[0] + run[0] * lead - z / d * flank, at[2] + run[1] * lead + x / d * flank);
                // só cerca se o ponto escolhido for alcançável (nada de dar com a cara na parede ou cair)
                if path::straight(w, bl, p, [aim.0.floor() as i32, goal[1], aim.1.floor() as i32]) { aim } else { (at[0], at[2]) }
            } else { (at[0], at[2]) };
        self.body.yaw = (p[0] - tx).atan2(tz - p[2]);
        let mut k = [false; 256];
        k[87] = chase;
        k[32] = chase && (self.body.wet || self.body.ground && path::hop(w, bl, p, self.body.yaw));
        // presa no alto (coluna, telhado): escala a parede atrás dela
        if at[1] - p[1] > 1.4 && d < 2.5 && path::wall(w, bl, p, self.body.yaw) { self.body.vel[1] = 0.18; }
        // bote: salta em cima quando está quase ao alcance
        if self.kind != 2 && self.lunge == 0 && self.body.ground && clear && d > 1.7 && d < 3.8 {
            (self.body.vel[0], self.body.vel[1], self.body.vel[2]) = (x / d * 0.42, 0.34, z / d * 0.42);
            self.lunge = if self.kind == 1 { 35 } else { 70 };
            self.anim.punch();
        }
        // porta fechada ou folhagem na frente: arromba
        let (fx, fz) = (-self.body.yaw.sin(), self.body.yaw.cos());
        let y = (p[1] + 0.1).floor() as i32;
        let barrier = [y, y + 1].iter().map(|&h| BlockPos::new((p[0] + fx * 0.65).floor() as i32, h, (p[2] + fz * 0.65).floor() as i32))
            .find(|&c| { let id = w.get(c); is_door(id) && (id - DOOR0) & 4 == 0 || is_leaves(id) });
        match barrier.filter(|_| chase) {
            Some(c) => {
                self.bash += 1;
                if self.bash % 10 == 1 { self.anim.punch() }
                let need = if is_door(w.get(c)) { 60 } else { 20 };
                if self.bash >= need { (self.broke, self.bash) = (Some(c), 0) }
                k[32] = false;
            }
            None => self.bash = 0,
        }
        // empacado: desvia para um lado e refaz a rota
        self.still += 1;
        if self.still >= 30 {
            if chase && d > 2.0 && self.bash == 0 && (p[0] - self.mark[0]).hypot(p[2] - self.mark[1]) < 0.5 { (self.detour, self.age, self.side) = (18, 0, if self.side > 0 { -2 } else { 2 }); }
            (self.still, self.mark) = (0, [p[0], p[2]]);
        }
        if self.detour > 0 {
            self.detour -= 1;
            self.body.yaw += if self.side > 0 { 1.4 } else { -1.4 };
            k[32] = self.body.wet || self.body.ground && path::hop(w, bl, p, self.body.yaw);
        }
        self.body.tick_move(w, bl, &k);
        // arrasta os pés (no ar não, senão não sobe o degrau); farejando a presa, dispara
        if self.body.ground { let drag = if hunting { [0.92, 1.0, 0.8] } else { [0.75, 0.9, 0.7] }[k3]; for i in [0, 2] { self.body.vel[i] *= drag } }
        self.anim.tick(&self.body, false);
        let bite = self.cd == 0 && d < 1.3 * self.size() && (at[1] - self.body.pos[1]).abs() < 1.5;
        if bite { self.cd = [20, 14, 30][k3]; self.anim.punch() }
        bite
    }
    /// Quanto do corpo ainda está enterrado (blocos), com arrancos.
    pub fn sunk(&self) -> f32 {
        let k = self.rise as f32 / RISE as f32;
        k * 1.85 + (self.rise as f32 * 0.9).sin().abs() * 0.08 * k.min(1.0 - k) * 2.0
    }
    /// Golpe vindo de `from`: empurra e tira 1 de vida. true = morreu.
    pub fn hit(&mut self, from: [f32; 3]) -> bool {
        let (x, z) = (self.body.pos[0] - from[0], self.body.pos[2] - from[2]);
        let d = x.hypot(z).max(0.1);
        let push = [0.6, 0.7, 0.22][self.kind as usize % 3];
        self.body.vel = [x / d * push, push * 0.5, z / d * push];
        (self.rage, self.lunge) = (240, self.lunge.max(12));
        self.hp -= 1;
        self.hp <= 0
    }
}

/// Linha `Z total i x y z yaw` (anfitrião → convidado); `Z 0` limpa.
pub fn net_lines(list: &[Zombie]) -> Vec<String> {
    if list.is_empty() { return vec!["Z 0".into()] }
    list.iter().enumerate().map(|(i, z)| { let mut p = z.body.pos; p[1] -= z.sunk(); format!("Z {} {i} {} {} {} {} {}", list.len(), p[0], p[1], p[2], z.body.yaw, z.kind) }).collect()
}
pub fn apply_net(list: &mut Vec<Zombie>, w: &[&str]) {
    let Some(n) = w.get(1).and_then(|v| v.parse::<usize>().ok()) else { return };
    list.truncate(n);
    let [_, _, i, x, y, z, yaw, kind] = w else { return };
    let f: Vec<f32> = [x, y, z, yaw].iter().filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect();
    let Ok(i) = i.parse::<usize>() else { return };
    if f.len() != 4 || i >= n || i > list.len() { return }
    let at = [f[0], f[1], f[2]];
    if i == list.len() { list.push(Zombie::new(at)) }
    (list[i].remote, list[i].body.yaw, list[i].kind) = (Some(at), f[3], kind.parse::<u8>().map_or(0, |k| k.min(2)));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sobe_atras_de_quem_esta_no_alto() {
        use rc_core::BlockPos;
        let (mut w, bl) = (rc_world::World::flat(2), rc_world::block::vanilla());
        for y in 4..7 { w.set(BlockPos::new(0, y, 4), rc_world::block::PLANKS) }
        let mut z = Zombie::new([0.5, 4.0, 1.5]);
        assert!((0..400).any(|_| z.tick(&w, &bl, [0.5, 7.0, 4.5])), "{:?}", z.body.pos);
    }
    #[test]
    fn arromba_porta_fechada() {
        let (mut w, bl) = (rc_world::World::flat(2), rc_world::block::vanilla());
        for x in -20..=20 { for y in 4..7 { w.set(BlockPos::new(x, y, 4), rc_world::block::PLANKS) } }
        for (y, id) in [(4, DOOR0), (5, DOOR0 + 8)] { w.set(BlockPos::new(0, y, 4), id) }
        let mut z = Zombie::new([0.5, 4.0, 0.5]);
        assert!((0..600).any(|_| { z.tick(&w, &bl, [0.5, 4.0, 8.5]); if let Some(p) = z.broke.take() { crate::player::toggle_door(&mut w, p) } z.body.pos[2] > 6.0 }), "{:?}", z.body.pos);
    }
    #[test]
    fn morte_tomba_de_costas() {
        let head = [0.0, 1.8, 0.0];
        assert!((death_pose(head, [0.0; 3], 0.0, 0.0)[1] - 1.8).abs() < 1e-4);
        let p = death_pose(head, [0.0; 3], 0.0, 20.0); // yaw 0 olha para +z
        assert!(p[2] < -1.7 && p[1] < 0.2, "{p:?}");
    }
}
