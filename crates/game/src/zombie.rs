//! Zumbis: pessoas transformadas. Aparecem à noite, perseguem o jogador e somem de dia.
use crate::{anim::Anim, player::Player, skin::Skin, skingen};
use crate::path;
use rc_world::{Blocks, World};

/// Ticks para um zumbi sair da terra.
pub const RISE: u8 = 50;

pub struct Zombie { /// ticks que faltam para terminar de sair do chão
    pub rise: u8, /// gente transformada: cada um com a roupa que tinha
    pub skin: &'static Skin, pub body: Player, pub anim: Anim, pub hp: i32, cd: u8, route: Vec<path::Cell>, age: u8, /// convidado: posição dita pelo anfitrião
    pub remote: Option<[f32; 3]> }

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
        Self { rise: 0, skin: &skins[(pos[0].abs() + pos[2].abs()) as usize % skins.len()], body, anim, hp: 5, cd: 0, route: Vec::new(), age: 0, remote: None }
    }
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
        // rota refeita a cada segundo; com a reta livre vai direto
        let goal = [at[0].floor() as i32, (at[1] + 0.1).floor() as i32, at[2].floor() as i32];
        self.age = self.age.saturating_sub(1);
        if !chase || path::straight(w, bl, p, goal) { self.route.clear() }
        else if self.age == 0 && self.body.ground {
            self.route = path::find(w, bl, [p[0].floor() as i32, (p[1] + 0.1).floor() as i32, p[2].floor() as i32], [at[0], at[2]], 0.8);
            self.age = 20;
        }
        while self.route.first().is_some_and(|c| (c[0] as f32 + 0.5 - p[0]).hypot(c[2] as f32 + 0.5 - p[2]) < 0.35 && (c[1] as f32 - p[1]).abs() < 1.1) { self.route.remove(0); }
        let (tx, tz) = self.route.first().map_or((at[0], at[2]), |c| (c[0] as f32 + 0.5, c[2] as f32 + 0.5));
        self.body.yaw = (p[0] - tx).atan2(tz - p[2]);
        self.cd = self.cd.saturating_sub(1);
        let mut k = [false; 256];
        k[87] = chase;
        k[32] = chase && (self.body.wet || self.body.ground && path::hop(w, bl, p, self.body.yaw));
        self.body.tick_move(w, bl, &k);
        if self.body.ground { for i in [0, 2] { self.body.vel[i] *= 0.75 } }   // arrasta os pés (no ar não, senão não sobe o degrau)
        self.anim.tick(&self.body, false);
        let bite = self.cd == 0 && d < 1.3 && (at[1] - self.body.pos[1]).abs() < 1.5;
        if bite { self.cd = 20; self.anim.punch() }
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
        self.body.vel = [x / d * 0.6, 0.3, z / d * 0.6];
        self.hp -= 1;
        self.hp <= 0
    }
}

/// Linha `Z total i x y z yaw` (anfitrião → convidado); `Z 0` limpa.
pub fn net_lines(list: &[Zombie]) -> Vec<String> {
    if list.is_empty() { return vec!["Z 0".into()] }
    list.iter().enumerate().map(|(i, z)| { let mut p = z.body.pos; p[1] -= z.sunk(); format!("Z {} {i} {} {} {} {}", list.len(), p[0], p[1], p[2], z.body.yaw) }).collect()
}
pub fn apply_net(list: &mut Vec<Zombie>, w: &[&str]) {
    let Some(n) = w.get(1).and_then(|v| v.parse::<usize>().ok()) else { return };
    list.truncate(n);
    let [_, _, i, x, y, z, yaw] = w else { return };
    let f: Vec<f32> = [x, y, z, yaw].iter().filter_map(|v| v.parse().ok()).filter(|v: &f32| v.is_finite()).collect();
    let Ok(i) = i.parse::<usize>() else { return };
    if f.len() != 4 || i >= n || i > list.len() { return }
    let at = [f[0], f[1], f[2]];
    if i == list.len() { list.push(Zombie::new(at)) }
    (list[i].remote, list[i].body.yaw) = (Some(at), f[3]);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn morte_tomba_de_costas() {
        let head = [0.0, 1.8, 0.0];
        assert!((death_pose(head, [0.0; 3], 0.0, 0.0)[1] - 1.8).abs() < 1e-4);
        let p = death_pose(head, [0.0; 3], 0.0, 20.0); // yaw 0 olha para +z
        assert!(p[2] < -1.7 && p[1] < 0.2, "{p:?}");
    }
}
