//! Zumbis: pessoas transformadas. Aparecem à noite, perseguem o jogador e somem de dia.
use crate::{anim::Anim, player::Player, skin::Skin, skingen};
use rc_world::{Blocks, World};

pub struct Zombie { /// gente transformada: cada um com a roupa que tinha
    pub skin: &'static Skin, pub body: Player, pub anim: Anim, pub hp: i32, cd: u8, /// convidado: posição dita pelo anfitrião
    pub remote: Option<[f32; 3]> }

pub fn night(time: u64) -> bool { (13000..23000).contains(&(time % 24000)) }

impl Zombie {
    pub fn new(pos: [f32; 3]) -> Self {
        let mut body = Player::default();
        (body.pos, body.prev) = (pos, pos);
        let anim = Anim::new(&body);
        static SKINS: std::sync::OnceLock<Vec<Skin>> = std::sync::OnceLock::new();
        let skins = SKINS.get_or_init(|| (0..6).map(|i| Skin::from_pixels(skingen::generate(i % 2 == 0, i * 7919 + 3))).collect());
        Self { skin: &skins[(pos[0].abs() + pos[2].abs()) as usize % skins.len()], body, anim, hp: 5, cd: 0, remote: None }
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
    /// 1 tick: anda até `at` (pulando degraus). true = mordeu.
    pub fn tick(&mut self, w: &World, bl: &Blocks, at: [f32; 3]) -> bool {
        let p = self.body.pos;
        let (x, z) = (at[0] - p[0], at[2] - p[2]);
        let d = x.hypot(z);
        self.body.yaw = (-x).atan2(z);
        self.cd = self.cd.saturating_sub(1);
        let mut k = [false; 256];
        k[87] = d > 0.9 && d < 40.0;
        // parado contra um degrau: pula
        k[32] = k[87] && self.body.ground && (p[0] - self.body.prev[0]).hypot(p[2] - self.body.prev[2]) < 0.02;
        self.body.tick_move(w, bl, &k);
        for i in [0, 2] { self.body.vel[i] *= 0.75 }   // arrasta os pés
        self.anim.tick(&self.body, false);
        let bite = self.cd == 0 && d < 1.3 && (at[1] - self.body.pos[1]).abs() < 1.5;
        if bite { self.cd = 20; self.anim.punch() }
        bite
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
    list.iter().enumerate().map(|(i, z)| { let p = z.body.pos; format!("Z {} {i} {} {} {} {}", list.len(), p[0], p[1], p[2], z.body.yaw) }).collect()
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
