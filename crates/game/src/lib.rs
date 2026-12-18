//! Loop principal: lógica a 20 TPS fixo (acumulador), render desbloqueado.
pub mod anim;
pub mod hand;
pub mod hud;
pub mod mesh;
mod mesher;
pub mod model;
pub mod player;
use anim::Anim;
use player::Player;
use rc_core::{ChunkPos, TICK_SECS};
use rc_gfx::{Batch, DrawList};
use rc_modapi::{Mod, Registries};
use rc_platform::{Event, Platform};
use rc_world::World;
use std::time::Duration;

pub struct Game { pub ticks: u64, pub blocks: rc_world::Blocks, pub world: World, pub player: Player, attack: bool, size: (u32, u32), keys: [bool; 256], grab: bool, mk: Vec<ChunkPos>, meshes: Vec<Batch>, debug: bool, fps: f32, tris: usize, alpha: f32,
    pub anim: Anim, pub view: u8, pending: Vec<ChunkPos>, loaded: bool, fs: bool,
    mesher: mesher::Mesher, inflight: std::collections::HashSet<ChunkPos>, redo: std::collections::HashSet<ChunkPos> }
const SEED: u32 = 1337;

impl Game {
    /// Entrada instantânea: só 3x3 chunks planos; o resto carrega em background (TODO(patch)).
    pub fn new(mods: &[Box<dyn Mod>]) -> Self {
        let mut blocks = rc_world::block::vanilla();
        for m in mods { m.init(&mut Registries { blocks: &mut blocks }) }
        let mut player = Player::default();
        player.pos = [0.5, World::height(SEED, 0, 0) as f32 + 2.0, 0.5]; player.prev = player.pos;
        let anim = Anim::new(&player);
        let mesher = mesher::Mesher::new(&blocks, std::thread::available_parallelism().map_or(1, |n| n.get() / 4).clamp(1, 3));   // CPU malha enquanto o render roda
        Self { ticks: 0, blocks, world: World::terrain(4, SEED), player, attack: false, size: (854, 480), keys: [false; 256], grab: false, mk: vec![], meshes: vec![], debug: false, fps: 0.0, tris: 0, alpha: 1.0, anim, view: 0, pending: vec![], loaded: false, fs: false,
            mesher, inflight: Default::default(), redo: Default::default() }
    }
    pub fn block_count(&self) -> usize { self.blocks.len() }

    /// Traduz entrada em ações. Retorna true ao sair.
    pub fn handle(&mut self, e: Event) -> bool {
        if let Event::Key { code, down } = e { if code < 256 { self.keys[code as usize] = down } }
        match e {
            Event::Quit => return true,
            Event::Button { btn: 0, down } => { self.attack = down; if down && self.grab { self.anim.punch() } }
            Event::Button { btn: 1, down: true } => if self.player.place(&mut self.world) { self.anim.punch() },
            Event::Key { code: c @ 49..=57, down: true } => self.player.hotbar.select((c - 49) as usize),
            Event::Key { code: 114, down: true } => self.debug = !self.debug,   // F3
            Event::Key { code: 116, down: true } => self.view = (self.view + 1) % 3,   // F5: 1ª pessoa / 3ª atrás / 3ª frente
            Event::Scroll(d) => self.player.hotbar.scroll(d),
            Event::MouseMove { dx, dy } => if self.grab { self.player.look(dx, dy) },
            Event::Resize { w, h } => self.size = (w, h),
            _ => {}
        }
        false
    }
    pub fn tick(&mut self) {
        self.ticks += 1;
        self.player.tick_move(&self.world, &self.blocks, &self.keys);
        let hit = self.attack && self.grab && self.player.target(&self.world).is_some();
        self.player.tick_break(&mut self.world, &self.blocks, self.attack);
        self.anim.tick(&self.player, hit);
    }
    fn sneaking(&self) -> bool { self.player.sneak }

    /// Câmera (olho, yaw, pitch): 1ª pessoa, ou 3ª pessoa a até 4 blocos, recuada se houver bloco no caminho.
    fn camera(&self) -> ([f32; 3], f32, f32) {
        let p = &self.player;
        if self.view == 0 { return (p.eye(), p.yaw, p.pitch) }
        let (e0, d, s) = (p.eye(), p.dir(), if self.view == 1 { -1.0 } else { 1.0 });
        let at = |k: f32| [e0[0] + d[0] * s * k, e0[1] + d[1] * s * k, e0[2] + d[2] * s * k];
        let mut t = 4.0;
        let mut k = 0.2;
        while k <= 4.0 {
            let q = at(k);
            if self.world.get(rc_core::BlockPos::new(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32)) != 0 { t = (k - 0.2).max(0.1); break }
            k += 0.1;
        }
        (at(t), if self.view == 1 { p.yaw } else { p.yaw + std::f32::consts::PI }, if self.view == 1 { p.pitch } else { -p.pitch })
    }

    /// Refaz a malha dos chunks alterados e desenha mundo + HUD.
    fn put_mesh(&mut self, cp: ChunkPos, b: Batch) {
        match self.mk.iter().position(|&k| k == cp) { Some(i) => self.meshes[i] = b, None => { self.mk.push(cp); self.meshes.push(b) } }
    }
    pub fn frame(&mut self, gfx: &mut dyn rc_gfx::Backend) {
        self.player.set_cam(self.alpha);
        for cp in self.world.take_dirty() { if !self.pending.contains(&cp) { self.pending.push(cp) } }
        let (e, yaw, pitch) = self.camera();
        // mais próximos primeiro (pop pelo fim); carga inicial sem limite, depois no máximo MESH_BUDGET por quadro (pelo menos 1 chunk)
        let dist = |c: &ChunkPos| { let (dx, dz) = (c.x as f32 * 16.0 + 8.0 - e[0], c.z as f32 * 16.0 + 8.0 - e[2]); dx * dx + dz * dz };
        self.pending.sort_unstable_by(|a, b| dist(b).total_cmp(&dist(a)));
        if !self.loaded {   // carga inicial síncrona: o mundo aparece completo no primeiro quadro
            while let Some(cp) = self.pending.pop() { let b = mesh::chunk(&self.world, &self.blocks, cp); self.put_mesh(cp, b) }
        } else {   // depois: threads de CPU malham em paralelo; aqui só instalamos o que ficou pronto e enviamos poucos chunks por quadro
            while let Some((cp, b)) = self.mesher.try_recv() {
                self.inflight.remove(&cp); self.put_mesh(cp, b);
                if self.redo.remove(&cp) && !self.pending.contains(&cp) { self.pending.push(cp) }   // mudou enquanto era malhado
            }
            let mut sent = 0;
            while sent < 4 {
                let Some(cp) = self.pending.pop() else { break };
                if self.inflight.contains(&cp) { self.redo.insert(cp); continue }
                self.mesher.submit(cp, self.world.snapshot(cp)); self.inflight.insert(cp); sent += 1;
            }
        }
        self.loaded = true;
        let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
        let (an, fov) = (self.anim.at(self.alpha), self.player.fov(self.alpha));
        let vp = Player::view_proj_ex(aspect, e, yaw, pitch, fov, [an.walk, an.bob, an.tilt]);   // mundo: balanço + FOV de corrida
        let vph = Player::view_proj_ex(aspect, e, yaw, pitch, 70.0, [0.0; 3]);   // mão: FOV fixo 70, balanço já está na cadeia da mão
        // frustum de verdade (4 lados + atrás da câmera) contra a caixa de cada chunk; visíveis em ordem frente→trás (menos overdraw)
        let add = |a: [f32; 4], b: [f32; 4], k: f32| std::array::from_fn::<f32, 4, _>(|j| a[j] + k * b[j]);
        let pl = [add(vp[3], vp[0], 1.0), add(vp[3], vp[0], -1.0), add(vp[3], vp[1], 1.0), add(vp[3], vp[1], -1.0), vp[3]];
        let mut ord: Vec<(f32, usize)> = vec![];
        for (i, cp) in self.mk.iter().enumerate() {
            let (x0, z0, y1) = (cp.x as f32 * 16.0, cp.z as f32 * 16.0, self.world.chunk_top(*cp) as f32);
            let out = pl.iter().any(|p| p[0] * if p[0] > 0.0 { x0 + 16.0 } else { x0 } + p[1] * if p[1] > 0.0 { y1 } else { 0.0 } + p[2] * if p[2] > 0.0 { z0 + 16.0 } else { z0 } + p[3] < 0.0);
            if !out { let (dx, dz) = (x0 + 8.0 - e[0], z0 + 8.0 - e[2]); ord.push((dx * dx + dz * dz, i)) }
        }
        ord.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let (mut vis, mut bs) = (vec![], vec![]);
        for (_, i) in ord { vis.push(i); bs.push(std::mem::replace(&mut self.meshes[i], Batch { pipeline: rc_gfx::Pipeline::Opaque, vertices: vec![], indices: vec![] })) }
        let nworld = bs.len();
        if self.view == 0 { bs.push(hand::hand(&self.player, &an, self.anim.shown, &self.blocks)) }
        else { bs.push(model::player_with(&self.player, &an, self.sneaking(), self.anim.shown, &self.blocks)) }
        bs.push(hud::hud(self.size.0, self.size.1, self.player.hotbar.sel, &self.player.hotbar.slots));
        if self.debug {
            let (p, c) = (self.player.pos, self.player.pos.map(|v| (v / 16.0).floor() as i32));
            let look = self.player.target(&self.world).map_or("-".to_string(), |h| format!("{} {} {} ID: {}", h.pos.x, h.pos.y, h.pos.z, self.world.get(h.pos)));
            let l = [format!("FPS: {:.0}", self.fps), format!("XYZ: {:.2} / {:.2} / {:.2}", p[0], p[1], p[2]), format!("CHUNK: {} {}", c[0], c[2]),
                format!("YAW: {:.1} PITCH: {:.1}", self.player.yaw.to_degrees().rem_euclid(360.0), self.player.pitch.to_degrees()), format!("LOOK: {look}"),
                format!("TRIS: {} CHUNKS: {}/{}", self.tris, vis.len(), self.mk.len()), format!("GROUND: {} FLY: {}", self.player.ground as u8, self.player.flying as u8), format!("TICKS: {}", self.ticks), format!("ATK: {} GRAB: {} DIG: {}", self.attack as u8, self.grab as u8, self.player.dig().map_or("-".to_string(), |n| n.to_string()))];
            bs.push(hud::debug(self.size.1, &l));
        }
        let mut list = DrawList { view_proj: vp, hand_proj: hand::hand_proj(&vph), batches: bs };
        self.tris = gfx.render(&list);
        list.batches.truncate(nworld);
        for (i, b) in vis.into_iter().zip(list.batches) { self.meshes[i] = b }
    }

    pub fn run(&mut self, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) {
        self.grab = true; p.grab(true);
        if std::env::var_os("RC_FULLSCREEN").is_some() { self.fs = true; p.fullscreen(true) }   // começa em tela cheia
        let (mut last, mut acc) = (p.now(), 0.0);
        let cap = std::env::var("RC_FPS").ok().and_then(|v| v.parse::<f64>().ok()).filter(|&c| c > 0.0);   // FPS ilimitado; RC_FPS=N limita
        let mut fr = (p.now(), 0u32);
        // RC_SCALE=N (1..4): renderiza em 1/N da janela e amplia (nearest) ao apresentar; padrão 1 = imagem idêntica
        let sc: u32 = if gfx.native_present() { 1 } else { std::env::var("RC_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1u32).clamp(1, 4) };
        let mut up: Vec<u32> = vec![];
        // suavização de tempo de quadro (estilo "Smooth FPS"): relógio virtual avança pela média aparada dos últimos quadros,
        // então tick/interpolação andam em ritmo constante mesmo com tempo de render irregular (janela grande/tela cheia)
        let (mut hist, mut hi, mut vt) = ([0.0f64; 16], 0usize, p.now());
        'main: loop {
            for e in p.poll() {
                let e = if let Event::Resize { w, h } = e { Event::Resize { w: (w / sc).max(1), h: (h / sc).max(1) } } else { e };   // tamanho interno
                if let Event::Resize { w, h } = e { if w > 0 && h > 0 { gfx.resize(w, h) } }
                match e {   // F11 alterna tela cheia; ESC solta o mouse; clique esquerdo captura de novo
                    Event::Key { code: 122, down: true } => { self.fs = !self.fs; p.fullscreen(self.fs); continue }
                    Event::Key { code: 27, down: true } => { self.grab = !self.grab; p.grab(self.grab); continue }
                    Event::Button { btn: 0, down: true } if !self.grab => { self.grab = true; p.grab(true); continue }
                    _ => {}
                }
                if self.handle(e) { break 'main }
            }
            let now = p.now(); let raw = (now - last).min(0.25); last = now;   // clamp evita "espiral da morte"
            hist[hi] = raw; hi = (hi + 1) % hist.len();
            let mut srt = hist; srt.sort_by(|a, b| a.total_cmp(b));
            let smooth = if srt[0] > 0.0 { srt[3..13].iter().sum::<f64>() / 10.0 } else { raw };   // média aparada (descarta 3 menores e 3 maiores)
            let err = now - vt;
            let step = if err.abs() > 0.1 || raw > 4.0 * smooth { vt = now; raw } else { vt += smooth + err * 0.08; smooth + err * 0.08 };   // trava no relógio real: hitch grande = ressincroniza
            acc += step.clamp(0.0, 0.25);
            while acc >= TICK_SECS { self.tick(); acc -= TICK_SECS }
            self.alpha = (acc / TICK_SECS) as f32;
            self.frame(gfx);
            fr.1 += 1; if now - fr.0 >= 0.5 { self.fps = fr.1 as f32 / (now - fr.0) as f32; fr = (now, 0) }
            if let Some((w, h, px)) = gfx.framebuffer() {
                if sc == 1 { p.blit(w, h, px) }
                else {   // amplia por repetição de pixel: monta 1 linha e copia as outras sc-1
                    let (s, ow) = (sc as usize, (w * sc) as usize); up.resize(ow * (h * sc) as usize, 0);
                    for y in 0..h as usize {
                        let r0 = y * s * ow;
                        for (x, &c) in px[y * w as usize..(y + 1) * w as usize].iter().enumerate() { up[r0 + x * s..r0 + x * s + s].fill(c) }
                        for k in 1..s { up.copy_within(r0..r0 + ow, r0 + k * ow) }
                    }
                    p.blit(w * sc, h * sc, &up)
                }
            }
            p.present();
            if !self.grab { std::thread::sleep(Duration::from_millis(16)) }   // pausado (ESC): ~60 FPS, sem gastar CPU à toa
            if let Some(c) = cap { let el = p.now() - now; if el < 1.0 / c { std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / c - el)) } }
        }
    }
}
