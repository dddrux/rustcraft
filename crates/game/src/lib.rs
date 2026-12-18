//! Loop principal: lógica a 20 TPS fixo (acumulador), render desbloqueado.
pub mod hud;
pub mod mesh;
pub mod player;
use player::Player;
use rc_core::{ChunkPos, TICK_SECS};
use rc_gfx::{Batch, DrawList};
use rc_modapi::{Mod, Registries};
use rc_platform::{Event, Platform};
use rc_world::World;

pub struct Game { pub ticks: u64, pub blocks: rc_world::Blocks, pub world: World, pub player: Player, attack: bool, size: (u32, u32), keys: [bool; 256], grab: bool, mk: Vec<ChunkPos>, meshes: Vec<Batch>, debug: bool, fps: f32, tris: usize }
const SEED: u32 = 1337;

impl Game {
    /// Entrada instantânea: só 3x3 chunks planos; o resto carrega em background (TODO(patch)).
    pub fn new(mods: &[Box<dyn Mod>]) -> Self {
        let mut blocks = rc_world::block::vanilla();
        for m in mods { m.init(&mut Registries { blocks: &mut blocks }) }
        let mut player = Player::default();
        player.pos = [0.5, World::height(SEED, 0, 0) as f32 + 2.0, 0.5];
        Self { ticks: 0, blocks, world: World::terrain(4, SEED), player, attack: false, size: (854, 480), keys: [false; 256], grab: false, mk: vec![], meshes: vec![], debug: false, fps: 0.0, tris: 0 }
    }
    pub fn block_count(&self) -> usize { self.blocks.len() }

    /// Traduz entrada em ações. Retorna true ao sair.
    pub fn handle(&mut self, e: Event) -> bool {
        if let Event::Key { code, down } = e { if code < 256 { self.keys[code as usize] = down } }
        match e {
            Event::Quit => return true,
            Event::Button { btn: 0, down } => self.attack = down,
            Event::Button { btn: 1, down: true } => { self.player.place(&mut self.world); }
            Event::Key { code: c @ 49..=57, down: true } => self.player.hotbar.select((c - 49) as usize),
            Event::Key { code: 70, down: true } => self.player.flying = !self.player.flying,
            Event::Key { code: 114, down: true } => self.debug = !self.debug,   // F3
            Event::Scroll(d) => self.player.hotbar.scroll(d),
            Event::MouseMove { dx, dy } => if self.grab { self.player.look(dx, dy) },
            Event::Resize { w, h } => self.size = (w, h),
            _ => {}
        }
        false
    }
    pub fn tick(&mut self) { self.ticks += 1; self.player.tick_break(&mut self.world, &self.blocks, self.attack); }

    /// Refaz a malha dos chunks alterados e desenha mundo + HUD.
    pub fn frame(&mut self, gfx: &mut dyn rc_gfx::Backend) {
        for cp in self.world.take_dirty() {
            let b = mesh::chunk(&self.world, &self.blocks, cp);
            match self.mk.iter().position(|&k| k == cp) { Some(i) => self.meshes[i] = b, None => { self.mk.push(cp); self.meshes.push(b) } }
        }
        let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
        let (e, f, (sy, cy)) = (self.player.eye(), self.player.dir(), (self.player.yaw.sin(), self.player.yaw.cos()));
        let (mut vis, mut bs) = (vec![], vec![]);
        for (i, cp) in self.mk.iter().enumerate() {   // descarta chunks atrás/ao lado da câmera
            let v = [cp.x as f32 * 16.0 + 8.0 - e[0], 24.0 - e[1], cp.z as f32 * 16.0 + 8.0 - e[2]];
            let (d, s) = (v[0] * f[0] + v[1] * f[1] + v[2] * f[2], (-v[0] * cy - v[2] * sy).abs());
            if d > -30.0 && s < d * 1.4 + 30.0 { vis.push(i); bs.push(std::mem::replace(&mut self.meshes[i], Batch { pipeline: rc_gfx::Pipeline::Opaque, vertices: vec![], indices: vec![] })) }
        }
        bs.push(hud::hud(self.size.0, self.size.1, self.player.hotbar.sel, &self.player.hotbar.slots));
        if self.debug {
            let (p, c) = (self.player.pos, self.player.pos.map(|v| (v / 16.0).floor() as i32));
            let look = self.player.target(&self.world).map_or("-".to_string(), |h| format!("{} {} {} ID: {}", h.pos.x, h.pos.y, h.pos.z, self.world.get(h.pos)));
            let l = [format!("FPS: {:.0}", self.fps), format!("XYZ: {:.2} / {:.2} / {:.2}", p[0], p[1], p[2]), format!("CHUNK: {} {}", c[0], c[2]),
                format!("YAW: {:.1} PITCH: {:.1}", self.player.yaw.to_degrees().rem_euclid(360.0), self.player.pitch.to_degrees()), format!("LOOK: {look}"),
                format!("TRIS: {} CHUNKS: {}/{}", self.tris, vis.len(), self.mk.len()), format!("GROUND: {} FLY: {}", self.player.ground as u8, self.player.flying as u8), format!("TICKS: {}", self.ticks)];
            bs.push(hud::debug(self.size.1, &l));
        }
        let mut list = DrawList { view_proj: self.player.view_proj(aspect), batches: bs };
        self.tris = gfx.render(&list);
        for _ in 0..1 + self.debug as usize { list.batches.pop(); }
        for (i, b) in vis.into_iter().zip(list.batches) { self.meshes[i] = b }
    }

    pub fn run(&mut self, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) {
        self.grab = true; p.grab(true);
        let (mut last, mut acc) = (p.now(), 0.0);
        let mut pacc = 0.0f64;
        let cap = std::env::var("RC_FPS").ok().and_then(|v| v.parse::<f64>().ok()).filter(|&c| c > 0.0);   // FPS ilimitado; RC_FPS=N limita
        let mut fr = (p.now(), 0u32);
        'main: loop {
            for e in p.poll() {
                if let Event::Resize { w, h } = e { if w > 0 && h > 0 { gfx.resize(w, h) } }
                match e {   // ESC solta o mouse; clique esquerdo captura de novo
                    Event::Key { code: 27, down: true } => { self.grab = !self.grab; p.grab(self.grab); continue }
                    Event::Button { btn: 0, down: true } if !self.grab => { self.grab = true; p.grab(true); continue }
                    _ => {}
                }
                if self.handle(e) { break 'main }
            }
            let now = p.now(); let dt = (now - last).min(0.25); acc += dt; last = now;   // clamp evita "espiral da morte"
            pacc += dt;   // física em passo fixo (1/120 s): mesma velocidade com qualquer FPS
            for _ in 0..24 { if pacc < 1.0 / 120.0 { break } self.player.update(&self.world, &self.blocks, &self.keys, 1.0 / 120.0); pacc -= 1.0 / 120.0 }
            pacc = pacc.min(1.0 / 120.0);
            while acc >= TICK_SECS { self.tick(); acc -= TICK_SECS }
            self.frame(gfx);
            fr.1 += 1; if now - fr.0 >= 0.5 { self.fps = fr.1 as f32 / (now - fr.0) as f32; fr = (now, 0) }
            if let Some((w, h, px)) = gfx.framebuffer() { p.blit(w, h, px) }
            p.present();
            if let Some(c) = cap { let el = p.now() - now; if el < 1.0 / c { std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / c - el)) } }
        }
    }
}
