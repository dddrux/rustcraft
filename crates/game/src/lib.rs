//! Loop principal: lógica a 20 TPS fixo (acumulador), render desbloqueado.
pub mod anim;
pub mod binds;
pub mod fell;
pub mod furnace;
mod chest;
mod tv;
mod tvsrc;
mod tvui;
mod launcher;
mod edit;
mod files;
pub use launcher::{CHECK, DIRECT, NEWS, SPAWN, STATUS};
pub use font::rects as title_art;
mod jpeg;
mod machine;
pub mod chicken;
pub mod gov;
pub mod lod;
pub mod occlusion;
pub mod hand;
mod items3d;
mod mods;
pub mod hud;
mod loading;
mod title;
mod slash;
pub mod inv;
pub mod menu;
mod multi;
mod social;
mod ride;
mod fish;
mod split;
mod ambient;
pub mod drops;
mod screens;
pub mod dialog;
pub use screens::worlds;
pub mod net;
#[cfg(not(target_arch = "wasm32"))] mod webhost;
#[cfg(target_arch = "wasm32")] mod net_web;
mod clouds;
mod eco;
mod story;
pub mod progress;
mod soundscape;
mod shadow;
pub mod lamps;
mod sky;
mod build;
mod worldedit;
mod chat;
/// Aviso vindo de fora do jogo (atualização): aparece no chat assim que se estiver jogando.
pub static NOTICE: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);
mod sound;
mod music;
pub mod mesh;
mod font;
mod mesher;
pub mod model;
pub mod skin;
pub mod skingen;
pub mod path;
pub mod people;
pub mod phone;
pub mod zombie;
pub mod player;
mod particles;
pub mod invui;
pub mod pad;
mod bend;
mod blockfx;
mod bombs;
mod fire;
mod pvp;
mod armor;
mod boom;
mod nuke;
pub mod weather;
pub mod survival;
use anim::Anim;
use player::Player;
use rc_core::{ChunkPos, TICK_SECS};
use rc_gfx::{Batch, DrawList};
use rc_modapi::{Mod, Registries};
use rc_platform::{Event, Platform};
use rc_world::World;
use std::time::Duration;

/// Chave do HUD em cache: tamanho, slot, itens, quantidades e modo dos ícones (o HUD só é refeito quando algo disso muda).
type HudKey = (u32, u32, usize, [u16; 9], [u8; 9], bool, bool);
/// FPS com a janela sem foco (os ticks seguem a 20 TPS; multiplayer não para).
pub const UNFOCUSED_FPS: u32 = 10;
pub const MENU_FPS: u32 = 60;
pub struct Game { /// roda de emotes aberta: cursor virtual em relação ao centro
    story: story::Story,
    pub prog: progress::Progress,
    pub weather: weather::State, nuke: nuke::State, pub zombies: Vec<zombie::Zombie>, pub fallen: Vec<zombie::Fallen>, pub people: Vec<people::Person>, pub dialog: Option<dialog::Dialog>, emote: Option<[f32; 2]>, emote_cam: bool, my_id: u32, bobber: Option<fish::Bobber>, reel: Option<fish::Reel>, split: split::Split, tags: std::collections::HashMap<u32, (String, Option<&'static skin::Skin>)>, nick: String, /// gesto em andamento: (índice do emote, ticks restantes)
    pub phone: phone::Phone, gesture: (usize, u32), tab: usize, music: Option<music::Music>, sounds: Option<sound::Sounds>, edit: worldedit::Edit, chat: chat::Chat, pub title: bool, guest_ready: bool, binds: Option<binds::Binds>, overlay: Vec<([f32; 4], u32)>, os_cursor: bool, unfocused: bool, pub root: Option<std::path::PathBuf>, pub seed: u32, tv: tv::Tv, net: Option<net::Net>, finder: Option<net::Finder>, others: std::collections::HashMap<u32, ([f32; 3], f32, u16, f32, bool)>, sent_at: u64, pub drops: Vec<drops::Item>, pub chickens: Vec<chicken::Chicken>, next_drop: u32, peers: std::collections::HashMap<u32, (Player, Anim)>, flying: Vec<drops::Fly>, saver: Option<std::thread::JoinHandle<(World, std::io::Result<()>)>>, pub ticks: u64, pub blocks: rc_world::Blocks, pub world: World, pub player: Player, attack: bool, /// botão direito segurado depois de colocar um bloco: ticks até o próximo
    placing: Option<u8>, size: (u32, u32), keys: [bool; 256], grab: bool, mk: Vec<ChunkPos>, meshes: Vec<Batch>, debug: bool, fps: f32, tris: usize, alpha: f32, gov: gov::Gov, lodp: std::collections::HashMap<ChunkPos, (u8, Batch)>, reg: std::collections::HashMap<(i32, i32), Batch>, regdirty: std::collections::HashSet<(i32, i32)>, dead: Vec<u64>, hudc: Option<(HudKey, Batch, Batch)>, clouds: Option<([i32; 7], Batch)>, occ: Option<std::collections::HashMap<ChunkPos, u16>>, occ_key: Option<([i32; 3], i32)>, pub occlusion: bool, frames: gov::Frames, sky: sky::Worker, life: ambient::Cache,
    save_path: Option<std::path::PathBuf>, pub anim: Anim, pub view: u8, last_held: (usize, u16), cam_t: std::cell::Cell<CamT>, vr: i32, /// até onde o terreno já está malhado (alvo, valor suavizado, tick da medida): a névoa não passa daí
    reach: (f32, f32, u64), pub inv_open: bool, pub table: u8, pub chests: std::collections::HashMap<(i32, i32, i32), chest::Slots>, pub(crate) chest: Option<rc_core::BlockPos>, pub(crate) chest2: Option<rc_core::BlockPos>, pub furnaces: std::collections::HashMap<(i32, i32, i32), furnace::Furnace>, furnace: Option<rc_core::BlockPos>, pub menu: u8, acts: (Option<bool>, bool), cur: (f32, f32), clk: (usize, u64), pending: Vec<ChunkPos>, loaded: bool, pub loading: bool, /// relógio dos menus e tempo da quebra da lua (s)
    clock: f32, intro: f32, slash_side: f32, kick: f32, kick_at: u64, paint: Option<(bool, inv::Inventory, Vec<usize>)>, fs: bool,
    /// (slot, item, tick) da última troca na hotbar: controla o nome acima dela.
    named: (usize, u16, u64),
    pad: pad::PadMap,
    drag: Option<usize>, gen: rc_world::Gen, mesher: mesher::Mesher, inflight: std::collections::HashSet<ChunkPos>, water: std::collections::HashMap<ChunkPos, Batch>, parts: Vec<particles::Particle>, fx: blockfx::Fx, bombs: bombs::State, fire: fire::State, pvp: pvp::State, redo: std::collections::HashSet<ChunkPos>, /// chunk já enviado a cada casa 16x16 do mapa de sombras (bool = estava carregado)
    hsent: std::collections::HashMap<(i32, i32), (ChunkPos, bool)>, grid: lamps::Grid, held_at: u64 }
const SEED: u32 = 1337;
const EMOTES: [&str; 7] = ["Sentar", "Rastejar", "Deitar", "Dormir", "Levantar", "Acenar", "Comemorar"];
/// Fatia apontada pelo cursor da roda; perto do centro não escolhe nada.
fn wheel_pick([x, y]: [f32; 2]) -> Option<usize> {
    if x.hypot(y) < 14.0 { return None }
    let turn = (x.atan2(-y) / std::f32::consts::TAU).rem_euclid(1.0);
    Some((turn * EMOTES.len() as f32).round() as usize % EMOTES.len())
}
fn hud_scale(h: u32) -> f32 { rc_core::settings::gui_scale(h) }

const DOOR_LAST: u16 = rc_world::block::FURN_END - 1;
const HOPPER_LAST: u16 = rc_world::block::PISTON0 - 1;
const PISTON_LAST: u16 = rc_world::block::HEAD0 - 1;

impl Game {
    /// Entrada: 9x9 chunks na carga inicial; o resto é gerado sob demanda em `tick` (raio = Options → Render Dist).
    pub fn new(mods: &[Box<dyn Mod>]) -> Self {
        let mut blocks = rc_world::block::vanilla();
        for m in mods { m.init(&mut Registries { blocks: &mut blocks }) }
        let mut player = Player::default(); player.grabs = true;
        let st = rc_core::settings::get(); player.sens = st.sens as f32 / 100.0; player.fov_base = st.fov as f32;
        let world = World::terrain(4, SEED);
        let top = (0..256).rev().find(|&y| world.get(rc_core::BlockPos::new(0, y, 0)) != 0).unwrap_or(40);   // topo real (árvore, se houver)
        player.pos = [0.5, top as f32 + 1.0, 0.5]; player.prev = player.pos;
        let anim = Anim::new(&player);
        let mesher = mesher::Mesher::new(&blocks, rc_world::gen::workers());   // CPU malha enquanto o render roda
        Self { reach: (32.0, 32.0, u64::MAX), last_held: (0, 0), cam_t: Default::default(), story: Default::default(), prog: Default::default(), pad: Default::default(), pvp: Default::default(), bombs: Default::default(), fire: Default::default(), fx: Default::default(), weather: Default::default(), nuke: Default::default(), zombies: Vec::new(), fallen: Vec::new(), dialog: None, people: Vec::new(), table: 0, chests: Default::default(), chest: None, chest2: None, furnaces: Default::default(), furnace: None, emote: None, emote_cam: false, my_id: 0, bobber: None, reel: None, split: Default::default(), tags: Default::default(), nick: String::new(), phone: Default::default(), gesture: (0, 0), tab: 0, music: None, sounds: None, edit: Default::default(), chat: Default::default(), title: false, guest_ready: false, binds: None, overlay: Vec::new(), os_cursor: false, unfocused: false, root: None, seed: SEED, tv: Default::default(), net: None, finder: None, others: Default::default(), sent_at: 0, drops: vec![], chickens: vec![], next_drop: 0, peers: Default::default(), flying: vec![], saver: None, ticks: 0, blocks, world, player, attack: false, placing: None, size: (854, 480), keys: [false; 256], grab: false, mk: vec![], meshes: vec![], debug: false, fps: 0.0, tris: 0, alpha: 1.0, gov: Default::default(), lodp: Default::default(), reg: Default::default(), regdirty: Default::default(), dead: vec![], hudc: None, clouds: None, occ: None, occ_key: None, occlusion: true, frames: Default::default(), sky: Default::default(), life: Default::default(), anim, view: 0, inv_open: false, menu: 0, acts: (None, false), cur: (0.0, 0.0), clk: (99, 0), vr: rc_core::settings::get().view as i32, pending: vec![], loaded: false, loading: false, clock: 0.0, intro: title::BREAK, kick: 0.0, kick_at: 0, slash_side: 1.0, paint: None, fs: false, named: (0, 0, 0),
            held_at: 0, save_path: None, drag: None, gen: rc_world::Gen::new(SEED, rc_world::gen::workers()), mesher, inflight: Default::default(), water: Default::default(), redo: Default::default(), hsent: Default::default(), grid: Default::default(), parts: Vec::new() }
    }
    /// Liga o save em `path`: carrega se existir; `run` grava a cada 30 s (se houve edição) e ao sair.
    /// Save ilegível é renomeado para `.bak`, para nunca ser sobrescrito.
    pub fn open_save(&mut self, path: std::path::PathBuf) {
        match self.world.load(&path, self.seed) {
            Ok(s) => {
                let p = &mut self.player;
                p.pos = s.pos; p.prev = s.pos; p.cam = s.pos; p.yaw = s.yaw; p.pitch = s.pitch; p.flying = s.flying; p.creative = s.creative;
                let c = rc_core::ChunkPos { x: (s.pos[0] / 16.0).floor() as i32, z: (s.pos[2] / 16.0).floor() as i32 };
                if !self.loading { self.world.stream(self.seed, c, 3, 64) }   // chão pronto antes do primeiro tick (senão o jogador cai)
                self.anim = Anim::new(&self.player);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                eprintln!("save ignorado ({e}); movido para .bak");
                if std::fs::rename(&path, path.with_extension("bak")).is_err() { return }
            }
        }
        self.load_drops(&path);
        self.load_weather(&path);
        self.save_path = Some(path);
    }
    /// Grava o mundo agora (sem efeito se `open_save` não foi chamado).
    /// Espera o autosave em andamento (se houver).
    fn join_save(&mut self) {
        if let Some(Ok((job, Err(e)))) = self.saver.take().map(|t| t.join()) { eprintln!("falha ao salvar o mundo: {e}"); self.world.retry_save(job) }
    }
    /// Autosave numa thread de fundo: o quadro não espera o disco.
    fn autosave(&mut self) {
        if self.saver.as_ref().is_some_and(|t| !t.is_finished()) { return }
        self.join_save();
        self.save_drops();
        if !self.world.unsaved { return }
        let Some(path) = self.save_path.clone() else { return };
        let p = &self.player;
        let s = rc_world::SavedPlayer { pos: p.pos, yaw: p.yaw, pitch: p.pitch, flying: p.flying, creative: p.creative };
        if path.exists() { self.save_weather(&path) }
        let seed = self.seed;
        let mut job = self.world.take_save();
        #[cfg(not(target_arch = "wasm32"))]
        { self.saver = Some(std::thread::spawn(move || { rc_core::background_thread(); let r = job.save(&path, seed, &s); (job, r) })); }
        #[cfg(target_arch = "wasm32")] { if let Err(e) = job.save(&path, seed, &s) { eprintln!("falha ao salvar: {e}"); self.world.retry_save(job) } }
    }
    pub fn save(&mut self) {
        if self.player.vit.health <= 0 { self.respawn() }
        self.drain(usize::MAX);   // o save nunca guarda a água do tsunami
        self.join_save();
        self.save_drops();
        let Some(path) = &self.save_path else { return };
        let p = &self.player;
        let s = rc_world::SavedPlayer { pos: p.pos, yaw: p.yaw, pitch: p.pitch, flying: p.flying, creative: p.creative };
        if let Err(e) = self.world.save(path, self.seed, &s) { eprintln!("falha ao salvar o mundo: {e}") }
        else { self.save_weather(path) }
    }
    /// Descarta o mundo atual (e suas malhas) e gera o chão inicial de `seed`.
    pub(crate) fn reset_world(&mut self, seed: u32) {
        self.story = Default::default(); crate::sky::set_moon_whole(false); eco::reset();
        self.weather = Default::default();   // nada do mundo anterior (água, neve, desastres)
        self.seed = seed;
        self.world = World::terrain(if self.loading { 0 } else { 4 }, seed);
        self.gen = rc_world::Gen::new(seed, rc_world::gen::workers());
        self.mesher = mesher::Mesher::new(&self.blocks, rc_world::gen::workers());
        self.dead.extend(self.meshes.drain(..).map(|b| b.id)); self.dead.extend(self.water.drain().map(|w| w.1.id)); self.dead.extend(self.reg.drain().map(|r| r.1.id));
        self.fx = Default::default(); self.bombs = Default::default(); self.mk.clear(); self.lodp.clear(); self.regdirty.clear(); self.pending.clear(); self.inflight.clear(); self.redo.clear(); self.hsent.clear(); self.grid.clear(); self.others.clear(); self.tags.clear(); self.my_id = 0; self.bobber = None; self.peers.clear(); self.drops.clear(); self.flying.clear(); self.player.dropped = None; self.player.felled.clear();
        self.loaded = false; self.save_path = None; self.guest_ready = false;
        let top = (0..256).rev().find(|&y| self.world.get(rc_core::BlockPos::new(0, y, 0)) != 0).unwrap_or(40);
        let (sens, fov) = (self.player.sens, self.player.fov_base);
        self.chickens.clear(); self.people.clear(); self.zombies.clear(); self.fallen.clear(); self.dialog = None;
        self.player = Player::default(); self.player.grabs = true; self.player.sens = sens; self.player.fov_base = fov;
        self.player.pos = [0.5, top as f32 + 1.0, 0.5]; self.player.prev = self.player.pos;
        self.anim = Anim::new(&self.player);
    }
    fn camera_on(&self) -> bool { !self.loading && self.menu == 0 && !self.inv_open && !self.chat.open && self.dialog.is_none() }
    pub fn triangles(&self) -> usize { self.tris }
    /// Ainda há chunk esperando ou sendo malhado (testes que comparam imagens precisam esperar).
    pub fn meshing(&self) -> bool { !self.pending.is_empty() || !self.inflight.is_empty() }
    pub fn occlusion_reset(&mut self) { self.occ_key = None }
    pub fn block_count(&self) -> usize { self.blocks.len() }

    /// Limite de FPS em vigor (0 = sem limite): sem foco cai para `UNFOCUSED_FPS`; no menu/título, para `MENU_FPS` (como o mod Dynamic FPS).
    pub fn fps_cap(&self) -> u32 {
        let user = rc_core::settings::get().fps as u32;
        let top = if self.unfocused { UNFOCUSED_FPS } else if self.menu != 0 || self.title { MENU_FPS } else { return user };
        if user == 0 { top } else { user.min(top) }
    }

    /// Traduz entrada em ações. Retorna true ao sair.
    /// Controles escolhidos pelo jogador (lidos na primeira vez que precisam).
    fn binds(&mut self) -> binds::Binds {
        let root = &self.root;
        *self.binds.get_or_insert_with(|| root.as_ref().and_then(|r| std::fs::read_to_string(r.join("teclas.txt")).ok()).map_or_else(Default::default, |t| binds::Binds::from_text(&t)))
    }
    /// Aplica e grava os controles (chat e tela de controles).
    fn save_binds(&mut self, b: binds::Binds) {
        self.binds = Some(b);
        *binds::SCREEN.lock().unwrap() = (b.0, None);
        if let Some(r) = &self.root { let _ = std::fs::write(r.join("teclas.txt"), b.to_text()); }
    }
    pub fn handle(&mut self, mut e: Event) -> bool {
        // no chat e nos menus as letras são texto: só traduz durante o jogo
        if let Event::Key { code, down } = e { if !self.chat.open && self.menu == 0 { e = Event::Key { code: self.binds().translate(code), down } } }
        if let Event::Key { code, down } = e { if code < 256 { self.keys[code as usize] = down } }
        if let Event::Focus(f) = e {   // sem foco: solta tudo (o "soltar" da tecla vai para outra janela)
            let away = !f && !self.split.on();   // dividido: a janela sem foco continua rodando
            rc_audio::set_paused(away);
            self.unfocused = away; if !f { self.keys = [false; 256]; self.attack = false }
            return false;
        }
        if self.loading { if let Event::Resize { w, h } = e { self.size = (w, h) } return matches!(e, Event::Quit) }
        if self.menu != 0 { return self.handle_menu(e) }
        if self.chat.open {
            match e { Event::Quit => return true, Event::Resize { w, h } => self.size = (w, h), e => self.chat_input(e) }
            return false;
        }
        if self.dialog.is_some() && !matches!(e, Event::Quit) { self.dialog_input(e); return false }
        if !self.inv_open && self.tv_input(e) { return false }
        if self.camera_on() && self.emote.is_none() && self.handle_phone(e) { return false }
        if !self.inv_open && self.handle_emote(e) { return false }
        if let (false, Event::Char(c @ ('t' | 'T' | '/'))) = (self.inv_open, e) { self.open_chat(c); return false }
        if self.inv_open {   // inventário aberto: o mouse (deltas) move um cursor virtual; o jogo não recebe ataque/colocar
            let slot = || inv::slot_at(self.size.0, self.size.1, self.cur.0, self.cur.1, self.table);
            if self.player.creative && self.table == 0 { if let Event::Button { btn: b @ 0..=1, down: true } = e {
                let inv = &mut self.player.hotbar.inv;
                match inv::creative_at(self.size.0, self.size.1, self.tab, self.cur.0, self.cur.1) {
                    inv::Pick::Tab(i) => { self.tab = i; invui::CAT.lock().unwrap().scroll = 0 }
                    inv::Pick::Trash => { inv.cursor = Default::default(); if self.keys[16] { let n = if self.tab == inv::SURVIVAL { inv::CRAFT } else { 9 }; for s in &mut inv.s[..n] { *s = Default::default() } } }
                    inv::Pick::Item(id) => inv.pick(id, self.keys[16]),
                    inv::Pick::Slot(i) => inv.click(i, b == 1, self.keys[16]),
                    inv::Pick::Outside => inv.cursor = Default::default(),
                    inv::Pick::Panel => {}
                }
                self.player.hotbar.sync();
                return false;
            } }
            // rolagem (catálogo ou receitas) e digitação na busca
            let catalog = self.player.creative && self.table == 0 && self.tab != inv::SURVIVAL;
            if let Event::Scroll(d) = e {
                let mut c = invui::CAT.lock().unwrap();
                let v = if catalog { &mut c.scroll } else { &mut c.book };
                *v = if d > 0 { v.saturating_sub(1) } else { *v + 1 };
                return false;
            }
            if catalog && self.tab == inv::SEARCH {
                let mut c = invui::CAT.lock().unwrap();
                match e {
                    Event::Char(_) | Event::Key { code: 8 | 35..=37 | 39 | 46, down: true } => { let (sh, ct) = (self.keys[16], self.keys[17]); c.query.input(e, sh, ct, 24, |ch| ch.is_alphabetic() || ch == ' '); c.scroll = 0; return false }
                    Event::Key { code: 65 | 67 | 86 | 88, down: true } if self.keys[17] => { let sh = self.keys[16]; c.query.input(e, sh, true, 24, |ch| ch.is_alphabetic() || ch == ' '); c.scroll = 0; return false }
                    Event::Key { code: 32 | 65..=90, down: true } => return false,
                    _ => {}
                }
            }
            // painel lateral: receitas e organizar
            if !self.player.creative && self.table < 2 { if let Event::Button { btn: 0, down: true } = e {
                let at = (inv::origin(self.size.0, self.size.1), inv::scale(self.size.1));
                if let Some(hit) = invui::side_at(at.0, at.1, self.cur) {
                    let v = &mut self.player.hotbar.inv;
                    match hit {
                        invui::Side::Sort => invui::sort(v),
                        invui::Side::Recipe(i) => if let Some(c) = invui::craftable(v, self.table == 1).get(i) { invui::craft(v, c); },
                        invui::Side::Panel => {}
                    }
                    self.player.hotbar.sync();
                    return false;
                }
            } }
            // no catálogo os slots do sobrevivência não existem; 1-9 sobre um item enche a hotbar
            if self.player.creative && self.table == 0 && self.tab != inv::SURVIVAL {
                if let Event::Key { code: c @ 49..=57, down: true } = e {
                    let k = (c - 49) as usize;
                    match inv::creative_at(self.size.0, self.size.1, self.tab, self.cur.0, self.cur.1) {
                        inv::Pick::Item(id) => self.player.hotbar.inv.s[k] = inv::Stack { id, n: inv::max_of(id), wear: 0 },
                        inv::Pick::Slot(i) => self.player.hotbar.inv.swap_hotbar(i, k),
                        _ => {}
                    }
                    self.player.hotbar.sync();
                    return false;
                }
            }
            match e {
                Event::Quit => return true,
                Event::MouseMove { dx, dy } => { self.cur = ((self.cur.0 + dx).clamp(0.0, self.size.0 as f32), (self.cur.1 + dy).clamp(0.0, self.size.1 as f32)); self.paint_move() }
                Event::MousePos { x, y } => { self.cur = (x, y); self.paint_move() }
                Event::Button { down: false, .. } => self.paint = None,
                Event::Button { btn: b @ 0..=1, down: true } if slot().is_none() => {
                    let s = inv::scale(self.size.1);
                    let outside = (self.cur.0 - self.size.0 as f32 / 2.0).abs() > 92.0 * s || (self.cur.1 - self.size.1 as f32 / 2.0).abs() > 83.0 * s;
                    let c = self.player.hotbar.inv.cursor;
                    if outside && !c.is_empty() {   // esquerdo: pilha; direito: 1
                        let n = if b == 0 { c.n } else { 1 };
                        self.player.hotbar.inv.cursor.n -= n;
                        if self.player.hotbar.inv.cursor.n == 0 { self.player.hotbar.inv.cursor = Default::default() }
                        self.throw(c.id, n, c.wear);
                    }
                }
                Event::Button { btn: b @ 0..=1, down: true } => if let Some(i) = slot() {
                    let inv = &mut self.player.hotbar.inv;
                    if b == 0 && self.clk.0 == i && self.ticks - self.clk.1 <= 8 { inv.collect(); self.clk = (99, 0) }
                    else {
                        let id = inv.cursor.id;
                        // guarda o estado de antes: se arrastar para outros slots, desfaz e divide
                        self.paint = (!inv.cursor.is_empty() && !self.keys[16] && inv.paintable(i, id)).then(|| (b == 1, inv.clone(), vec![i]));
                        inv.click(i, b == 1, self.keys[16]); if b == 0 { self.clk = (i, self.ticks) }
                    }
                    self.player.hotbar.sync();
                },
                Event::Key { code: 70, down: true } => if let Some(i) = slot().filter(|&i| i < 36) { self.swap_off(i) },
                Event::Key { code: 82, down: true } => { invui::sort(&mut self.player.hotbar.inv); self.player.hotbar.sync() }
                Event::Key { code: c @ 49..=57, down: true } => if let Some(i) = slot() { self.player.hotbar.inv.swap_hotbar(i, (c - 49) as usize); self.player.hotbar.sync() },
                Event::Key { code: 81, down: true } => if let Some(i) = slot().filter(|&i| i != inv::OUT) {   // Q sobre o slot (Ctrl = pilha)
                    let st = self.player.hotbar.inv.s[i];
                    if !st.is_empty() {
                        let n = if self.keys[17] { st.n } else { 1 };
                        let v = &mut self.player.hotbar.inv;
                        v.s[i].n -= n; v.refresh(); self.player.hotbar.sync();
                        self.throw(st.id, n, st.wear);
                    }
                },
                Event::Key { code: 69, down: true } => self.set_inv(false),
                Event::Resize { w, h } => self.size = (w, h),
                _ => {}
            }
            return false
        }
        if let Event::Key { code: 74, down: true } = e { if !self.chat.open && self.menu == 0 && !self.inv_open && self.dialog.is_none() && self.replay_story().is_ok() { return false } }   // J: diário
        if let Event::Key { code: 115, down: true } = e { self.set_creative(!self.player.creative); return false }   // F4
        match e {
            Event::Quit => return true,
            Event::Key { code: 69, down: true } => self.set_inv(true),   // E
            Event::Button { btn: 0, down: true } if self.grab && (self.hit_player() || self.hit_zombie() || self.hit_person() || self.hit_chicken()) => { self.attack = false; self.melee_fx(); self.anim.punch(); self.swing_fx(); self.send_swing() }
            Event::Button { btn: 0, down: true } if self.grab && self.dress() => { self.attack = false; self.anim.punch(); self.swing_fx(); self.send_swing() }
            Event::Button { btn: 0, down } => { self.attack = down; if down && self.grab { self.anim.punch(); self.swing_fx() } }
            Event::Button { btn: 1, down: false } => { self.placing = None; self.anim.eat_t = 0 }
            Event::Button { btn: 2, down: true } if self.grab => self.pick_block(),
            Event::Button { btn: 1, down: true } if self.grab && self.talk_person() => {}
            Event::Button { btn: 1, down: true } => {
                let held = self.player.hotbar.held();
                let aim = self.player.target(&self.world).map(|h| (h.pos, self.world.get(h.pos))).filter(|_| !self.sneaking());
                let telao = self.player.target(&self.world).filter(|h| held != rc_world::block::TELAO && self.world.get(h.pos) == rc_world::block::TELAO);
                if let Some(h) = telao { self.telao_open(h.pos, [h.prev.x - h.pos.x, h.prev.y - h.pos.y, h.prev.z - h.pos.z]) }
                else if let Some((p, rc_world::block::FURNACE | rc_world::block::FURNACE_LIT)) = aim { self.open_furnace(p) }
                else if matches!(aim, Some((_, rc_world::block::LANTERN))) && (rc_world::block::ITEM0..rc_world::block::CHICKEN_EGG).contains(&held) { self.enchant() }
                else if let Some((p, rc_world::block::CHEST)) = aim { self.open_chest(p) }
                else if let Some((p, rc_world::block::HOPPER0..=HOPPER_LAST)) = aim { self.open_chest(p) }
                else if let Some((p, rc_world::block::PISTON0..=PISTON_LAST)) = aim { if self.toggle_piston(p) { self.anim.punch() } }
                else if let Some((p, id)) = aim.filter(|a| rc_world::block::is_bench(a.1) && !self.sneaking()) { self.sit_bench(p, (id - rc_world::block::BENCH0) as usize) }
                else if let Some((p, id @ (rc_world::block::LAMP_OFF | rc_world::block::LAMP_ON))) = aim.filter(|_| !self.sneaking()) { self.world.set(p, if id == rc_world::block::LAMP_OFF { rc_world::block::LAMP_ON } else { rc_world::block::LAMP_OFF }); self.anim.punch() }
                else if let Some((p, _)) = aim.filter(|a| progress::is_sofa(a.1)) { self.sleep(p) }
                else if let Some((p, rc_world::block::DOOR0..=DOOR_LAST)) = aim { player::toggle_door(&mut self.world, p); self.anim.punch(); let from = self.heard(); if let Some(s) = &self.sounds { s.block(rc_world::block::DOOR0, sound::Kind::Place, from) } }
                else if !self.sneaking() && self.player.target(&self.world).is_some_and(|h| self.world.get(h.pos) == rc_world::block::CRAFT_TABLE) { self.set_inv(true); self.player.hotbar.inv.wide = true; self.table = 1 }
                else if self.sneaking() && held == rc_world::block::STICK && self.player.heal_spell() { self.anim.punch() }
                else if self.sneaking() && held == rc_world::block::FEATHER && self.player.leap_spell() { self.anim.punch() }
                else if self.sneaking() && held == rc_world::block::BONE && self.player.dash_spell() { self.anim.punch() }
                else if self.sneaking() && held == rc_world::block::COAL && !self.guest() && self.player.light_spell(&mut self.world) { self.anim.punch() }
                else if self.sneaking() && held == rc_world::block::CLAY_BALL && self.player.breath_spell() { self.anim.punch() }
                else if self.sneaking() && held == rc_world::block::WHEAT && !self.guest() && self.player.harvest_spell(&mut self.world) { self.anim.punch() }
                else if held == rc_world::block::FLINT_STEEL { self.ignite() }
                else if held == rc_world::block::BAZOOKA { self.fire_bazooka() }
                else if held == rc_world::block::MEGA_BAZOOKA { self.fire_mega() }
                else if self.use_rod() || self.use_mount() || self.use_pet() || self.feed_animal() || self.use_corpse() { self.anim.punch() }
                else if self.use_bone_meal() { self.anim.punch() }
                else if self.start_eating() {}
                else if [rc_world::block::CHICKEN_EGG, rc_world::block::COW_EGG, rc_world::block::PIG_EGG, rc_world::block::SHEEP_EGG, rc_world::block::CAVY_EGG, rc_world::block::DUCK_EGG, rc_world::block::DOG_EGG, rc_world::block::CAT_EGG, rc_world::block::HORSE_EGG].contains(&held) { self.use_egg() }
                else if self.player.place(&mut self.world) { self.placing = Some(4); self.anim.punch(); let from = self.heard(); if let Some(s) = &self.sounds { s.block(held, sound::Kind::Place, from) } }
            }
            Event::Key { code: c @ 49..=57, down: true } => self.player.hotbar.select((c - 49) as usize),
            Event::Key { code: 16, down: true } if self.dismount() => self.keys[16] = false,
            Event::Key { code: 81, down: true } => self.throw_held(),   // Q
            Event::Key { code: 70, down: true } => { let sel = self.player.hotbar.sel; self.swap_off(sel) }   // F: segunda mão
            Event::Key { code: 114, down: true } => self.debug = !self.debug,   // F3
            Event::Key { code: 116, down: true } => { self.view = (self.view + 1) % 3; self.emote_cam = false }   // F5: 1ª pessoa / 3ª atrás / 3ª frente
            Event::Scroll(d) => self.player.hotbar.scroll(d),
            Event::MouseMove { dx, dy } => if self.grab { self.player.queue_look(dx, if rc_core::settings::get().invert { -dy } else { dy }) },
            Event::Resize { w, h } => self.size = (w, h),
            _ => {}
        }
        false
    }
    fn handle_menu(&mut self, e: Event) -> bool {
        if files::active(self.menu) { self.files_input(e); return matches!(e, Event::Quit) }
        if self.menu == menu::LAUNCHER { self.launcher_input(e); return matches!(e, Event::Quit) }
        let mut st = rc_core::settings::get();
        if let Event::Button { btn: 0, down: true } = e {
            if menu::hit(self.menu, &st, self.size.0, self.size.1, self.cur.0, self.cur.1).is_some() { if let Some(s) = &self.sounds { s.click() } }
        }
        self.screen_input(e);
        if let (menu::CONTROLS, Event::Key { code, down: true }) = (self.menu, e) {
            let wait = binds::SCREEN.lock().unwrap().1;
            if let Some(i) = wait { let mut b = self.binds(); if b.bind(i, code) { self.save_binds(b) } }
        }
        match e {
            Event::Quit => return true,
            Event::MouseMove { dx, dy } => { self.cur = ((self.cur.0 + dx).clamp(0.0, self.size.0 as f32), (self.cur.1 + dy).clamp(0.0, self.size.1 as f32)); self.drag_to() }
            Event::MousePos { x, y } => { self.cur = (x, y); self.drag_to() }
            Event::Resize { w, h } => self.size = (w, h),
            Event::Button { down: false, .. } => self.drag = None,
            Event::Button { btn: b @ 0..=1, down: true } => match (self.menu, menu::hit(self.menu, &st, self.size.0, self.size.1, self.cur.0, self.cur.1)) {
                (m, Some(i)) if m >= menu::MAIN => return self.menu_click(i),
                (menu::PAUSE, Some(menu::LAN)) => return self.menu_click(menu::LAN),
                (menu::PAUSE, Some(menu::SPLIT_BTN)) => { self.split.ask = true; self.menu = 0 }
                (menu::PAUSE, Some(menu::DIARY_BTN)) => { self.menu = 0; if let Err(e) = self.replay_story() { self.print(0xFF5555FF, e) } }
                (menu::PAUSE, Some(menu::SHAPE_BTN)) => build::next_shape(),
                (menu::PAUSE, Some(menu::SIZE_BTN)) => build::next_size(),
                (menu::PAUSE, Some(0)) => self.menu = 0,
                (menu::PAUSE | menu::PROGRESS, Some(menu::PERKS_BTN)) => self.open_perks(),
                (menu::PAUSE, Some(menu::PROGRESS_BTN)) => self.open_progress(),
                (menu::PROGRESS, Some(menu::DONE)) => self.menu = menu::PAUSE,
                (menu::PERKS, Some(menu::DONE)) => self.menu = menu::PAUSE,
                (menu::PERKS, Some(i)) if (menu::PERK0..menu::PERK0 + 5).contains(&i) => self.buy_perk(i - menu::PERK0),
                (menu::PAUSE, Some(1)) => self.menu = menu::OPTIONS,
                (menu::PAUSE, Some(3)) => return true,
                (menu::OPTIONS, Some(menu::GFX)) => self.menu = menu::GRAPHICS,
                (menu::OPTIONS, Some(menu::CTRL)) => { *binds::SCREEN.lock().unwrap() = (self.binds().0, None); self.menu = menu::CONTROLS }
                (menu::CONTROLS, Some(i)) if (binds::KEY0..binds::RESET).contains(&i) => binds::SCREEN.lock().unwrap().1 = Some(i - binds::KEY0),
                (menu::CONTROLS, Some(binds::RESET)) => self.save_binds(Default::default()),
                (menu::OPTIONS, Some(menu::DONE)) => self.menu = self.options_back(),
                (menu::GRAPHICS | menu::CONTROLS, Some(menu::DONE)) => self.menu = menu::OPTIONS,
                (_, Some(i)) if menu::slider(i) => { self.drag = Some(i); self.drag_to() }
                (menu::OPTIONS | menu::GRAPHICS | menu::CONTROLS, Some(i)) => { st.step(i, if b == 1 { -1 } else { 1 }); rc_core::settings::set(st); self.apply(&st) }
                _ => {}
            },
            _ => {}
        }
        false
    }
    /// Arrasta o slider pressionado até a posição do cursor.
    fn paint_move(&mut self) {
        let Some(i) = inv::slot_at(self.size.0, self.size.1, self.cur.0, self.cur.1, self.table) else { return };
        let Some((right, before, slots)) = &mut self.paint else { return };
        if slots.contains(&i) || slots.len() >= before.cursor.n as usize || !before.paintable(i, before.cursor.id) { return }
        slots.push(i);
        let mut v = before.clone();
        v.spread(slots, *right);
        self.player.hotbar.inv = v;
        self.player.hotbar.sync();
        self.clk = (99, 0);
    }
    fn drag_to(&mut self) {
        let Some(i) = self.drag else { return };
        let (mut st, sc) = (rc_core::settings::get(), menu::scale(self.size.1));
        let Some(b) = menu::buttons(self.menu, &st, self.size.0, self.size.1).into_iter().find(|b| b.id == i) else { return };
        let old = st; menu::slide(i, &mut st, (self.cur.0 - b.x - 5.0 * sc) / (b.w - 10.0 * sc));
        if st != old { rc_core::settings::set(st); self.apply(&st) }
    }
    /// Aplica na hora o que não precisa reiniciar.
    fn apply(&mut self, s: &rc_core::settings::Settings) {
        if let Some((_, h, c)) = self.hudc.take() { self.dead.extend([h.id, c.id]) }   // a escala da GUI pode ter mudado
        self.vr = s.view as i32; self.player.sens = s.sens as f32 / 100.0; self.player.fov_base = s.fov as f32;
        if s.fullscreen != self.fs { self.acts.0 = Some(s.fullscreen) }
    }
    fn options_back(&self) -> u8 { if self.title { menu::MAIN } else { menu::PAUSE } }
    /// ESC: volta um nível (Options → pausa → jogo; inventário → jogo); no jogo abre a pausa.
    pub fn esc(&mut self) {
        if self.phone.on { return self.phone.close() }
        if self.loading { return }
        if files::close(self.menu) { if self.menu == menu::TV { self.menu = 0 } return }
        if self.emote.take().is_some() || self.dialog.take().is_some() { return }
        if self.chat.open { self.chat.open = false; return }
        if self.menu == menu::CONTROLS && binds::SCREEN.lock().unwrap().1.take().is_some() { return }
        match (self.menu, self.inv_open) {
            (menu::MAIN | menu::DEAD | menu::LAUNCHER, _) => {}
            (menu::WORLDS | menu::MULTIPLAYER, _) => { self.menu = menu::MAIN; self.finder = None }
            (menu::CREATE | menu::DELETE | menu::CONVERT, _) => self.open_screen(menu::WORLDS),
            (menu::DIRECT, _) => { self.menu_click(menu::MULTI); }
            (menu::OPTIONS, _) => self.menu = self.options_back(),
            (menu::GRAPHICS | menu::CONTROLS, _) => self.menu = menu::OPTIONS,
            (menu::PERKS | menu::PROGRESS, _) => self.menu = menu::PAUSE,
            (menu::PAUSE | menu::TV, _) => self.menu = 0,
            (_, true) => self.set_inv(false),
            _ => { self.menu = menu::PAUSE; self.attack = false; self.cur = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0) }
        }
    }
    /// Abre/fecha o inventário (fechar devolve grade e cursor ao inventário).
    pub fn set_inv(&mut self, on: bool) {
        self.paint = None;
        if on == self.inv_open { return }
        if !on { self.close_furnace(); self.close_chest() }
        self.inv_open = on; self.table = 0; self.player.hotbar.inv.wide = false; self.attack = false; self.cur = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0);
        if !on {
            if self.player.creative { self.player.hotbar.inv.cursor = Default::default() }
            self.player.hotbar.inv.close(); self.player.hotbar.sync()
        }
    }
    /// Botões da versão web: -1 fora do jogo (título/menu), 0 sobrevivência, 1 criativo.
    /// Para o teclado virtual: 1 = há campo de texto aberto, 0 = jogando (dá para abrir o chat), -1 = nem um nem outro.
    pub fn typing(&self) -> i32 { if self.chat.open || matches!(self.menu, menu::CREATE | menu::DIRECT) || self.menu == menu::LAUNCHER && launcher::editing() { 1 } else if self.menu == 0 && !self.title && !self.inv_open { 0 } else { -1 } }
    pub fn mode(&self) -> i32 { if self.title || self.menu != 0 { -1 } else { self.player.creative as i32 } }
    pub fn toggle_mode(&mut self) { let on = !self.player.creative; if self.mode() >= 0 { self.set_creative(on) } }
    pub fn set_creative(&mut self, on: bool) {
        self.player.creative = on;
        if !on { self.player.flying = false }
        self.world.unsaved = true;
    }
    fn hit_zombie(&mut self) -> bool {
        let p = &self.player;
        let (eye, dir, from) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir(), p.pos);
        let wall = p.target(&self.world).map_or(f32::MAX, |h| { let lo = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32]; chicken::ray_box(eye, dir, lo, lo.map(|v| v + 1.0)).unwrap_or(f32::MAX) });
        let near = self.zombies.iter().enumerate().filter_map(|(i, z)| {
            let q = z.body.pos;
            let r = 0.3 * z.size();
            chicken::ray_box(eye, dir, [q[0] - r, q[1], q[2] - r], [q[0] + r, q[1] + z.body.h * z.size(), q[2] + r]).filter(|&t| t < wall.min(3.5)).map(|t| (t, i))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = near else { return false };
        let q = self.zombies[i].body.pos;
        if let Some(s) = &self.sounds { s.groan((q[0] - from[0]).hypot(q[2] - from[2])) }
        let cost = if rc_world::block::is_sword(self.player.hotbar.held()) { 1 } else { 2 };
        self.player.wear_held(cost);
        if self.guest() {   // quem decide é o anfitrião
            if let Some(n) = &mut self.net { n.send(&format!("H {i} {} {} {}", from[0], from[1], from[2]), None) }
        } else if { self.alert_horde(q); self.zombies[i].hit(from) } {
            self.kill_zombie(i);
            self.story.kill();
            if !self.player.creative { self.player.vit.xp += 5 }
        }
        true
    }
    /// O grito de um que apanhou enfurece os outros por perto.
    fn alert_horde(&mut self, at: [f32; 3]) {
        for z in &mut self.zombies { if (z.body.pos[0] - at[0]).hypot(z.body.pos[2] - at[2]) < 16.0 { z.rage = 240 } }
    }
    /// À noite aparecem até 12, a 16–32 blocos, na grama; de dia o sol acaba com eles.
    /// Tira o zumbi do jogo e deixa o corpo para a animação de morte (avisa os convidados).
    pub(crate) fn kill_zombie(&mut self, i: usize) {
        let z = self.zombies.remove(i);
        if let Some(n) = self.net.as_mut().filter(|n| n.is_host()) { let p = z.body.pos; n.send(&format!("ZX {} {} {} {}", p[0], p[1], p[2], z.body.yaw), None) }
        self.fall(z);
    }
    pub(crate) fn fall(&mut self, mut z: zombie::Zombie) {
        z.body.prev = z.body.pos;
        self.fallen.push(zombie::Fallen { z, t: 0 });
    }
    pub fn tick_zombies(&mut self) {
        self.fallen.retain_mut(|f| { f.t += 1; f.t < zombie::DEATH });
        enum Prey { Host, Person(usize), Guest(u32) }
        if self.guest() { for z in &mut self.zombies { z.follow() } return }
        // sumir na morte evita ser mordido de novo ao renascer
        if !zombie::night(self.world.time) || self.player.vit.health <= 0 { self.zombies.clear(); return }
        let me = self.player.pos;
        if self.ticks % 100 == 0 && !self.player.creative && self.zombies.len() < 12 {
            let seed = (self.ticks as u32 ^ self.seed).wrapping_mul(2654435761);
            let (sin, cos) = ((seed % 628) as f32 / 100.0).sin_cos();
            let d = 10.0 + ((seed >> 10) % 13) as f32;   // perto o bastante para ver brotar
            let (x, z) = ((me[0] + cos * d).floor() as i32, (me[2] + sin * d).floor() as i32);
            let at = |y| self.world.get(rc_core::BlockPos::new(x, y, z));
            if let Some(y) = (1..200).rev().find(|&y| at(y) != 0).filter(|&y| matches!(at(y), rc_world::block::GRASS | rc_world::block::DIRT | rc_world::block::SAND) && at(y + 1) == 0 && at(y + 2) == 0) {
                let mut risen = zombie::Zombie::new([x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5]);
                risen.rise = zombie::RISE;
                risen.set_kind(seed >> 3);
                self.zombies.push(risen);
            }
        }
        self.zombies.retain(|z| (z.body.pos[0] - me[0]).hypot(z.body.pos[2] - me[2]) < 80.0);
        self.guards_fight();
        // torrões de terra e barulho de cavar enquanto saem do chão
        let digging: Vec<([f32; 3], u8)> = self.zombies.iter().filter(|z| z.rise > 0).map(|z| (z.body.pos, z.rise)).collect();
        for (p, rise) in digging {
            for k in 0..3u32 {
                let a = (rise as u32 * 7 + k * 37) as f32;
                let (s, c) = a.sin_cos();
                self.particle([p[0] + c * 0.35, p[1] + 0.05, p[2] + s * 0.35], [c * 0.05, 0.1 + 0.03 * k as f32, s * 0.05], 18, if k == 0 { 0x6E4A2AFF } else { 0x3E2A18FF }, 0.09, 0.02);
            }
            if rise % 10 == 0 { if let Some(s) = &self.sounds { s.block(rc_world::block::DIRT, sound::Kind::Break, Some((p, self.player.eye(), self.player.yaw))) } }
        }
        for (i, z) in self.zombies.iter_mut().enumerate() {
            // cada um geme no seu tempo
            if (self.ticks + i as u64 * 37) % 110 == 0 { if let Some(s) = &self.sounds { s.groan((z.body.pos[0] - me[0]).hypot(z.body.pos[2] - me[2])) } }
            // vai atrás de quem estiver mais perto: jogador, convidado ou pessoa
            let q = z.body.pos;
            let far = |p: [f32; 3]| (p[0] - q[0]).hypot(p[2] - q[2]);
            let mine = if self.player.creative { f32::MAX } else { far(me) };
            let people = self.people.iter().enumerate().map(|(j, h)| (h.body.pos, Prey::Person(j)));
            let guests = self.others.iter().map(|(&id, o)| (o.0, Prey::Guest(id)));
            let near = people.chain(guests).filter(|x| far(x.0) < mine.min(16.0)).min_by(|a, b| far(a.0).total_cmp(&far(b.0)));
            let (at, prey) = near.map_or((me, Prey::Host), |x| x);
            if z.tick(&self.world, &self.blocks, at) {
                let (power, hard) = (z.damage(), z.kind == 2);
                match prey {
                    Prey::Person(j) => self.people[j].hit(z.body.pos),
                    Prey::Guest(id) => if let Some(n) = &mut self.net { n.send_to(id, "M 3") },
                    Prey::Host => if !self.player.creative {
                        self.player.damage(power);
                        let (x, zz) = (me[0] - z.body.pos[0], me[2] - z.body.pos[2]);
                        let f = if hard { 0.5 } else { 0.18 } / x.hypot(zz).max(0.1);
                        self.player.vel = [self.player.vel[0] + x * f, self.player.vel[1].max(if hard { 0.3 } else { 0.12 }), self.player.vel[2] + zz * f];
                    },
                }
            }
        }
        // o que foi arrombado: porta abre, folhagem cai
        let broke: Vec<rc_core::BlockPos> = self.zombies.iter_mut().filter_map(|z| z.broke.take()).collect();
        for p in broke {
            let id = self.world.get(p);
            if rc_world::block::is_leaves(id) { self.world.set(p, rc_world::block::AIR) } else { player::toggle_door(&mut self.world, p) }
            if let Some(s) = &self.sounds { s.block(rc_world::block::DOOR0, sound::Kind::Break, Some(([p.x as f32, p.y as f32, p.z as f32], self.player.eye(), self.player.yaw))) }
        }
        // não se amontoam num ponto só: a horda se espalha
        for i in 1..self.zombies.len() {
            let (a, b) = self.zombies.split_at_mut(i);
            let (z, o) = (&mut b[0], a.iter_mut());
            for y in o {
                let (dx, dz) = (z.body.pos[0] - y.body.pos[0], z.body.pos[2] - y.body.pos[2]);
                let d = dx.hypot(dz);
                if d < 0.7 && d > 0.01 && z.rise == 0 && y.rise == 0 && (z.body.pos[1] - y.body.pos[1]).abs() < 1.0 {
                    let f = (0.7 - d) * 0.08 / d;
                    (z.body.vel[0], z.body.vel[2]) = (z.body.vel[0] + dx * f, z.body.vel[2] + dz * f);
                    (y.body.vel[0], y.body.vel[2]) = (y.body.vel[0] - dx * f, y.body.vel[2] - dz * f);
                }
            }
        }
    }
    /// Guardas adultos golpeiam o zumbi que chegar a 2,5 blocos (1 golpe por segundo).
    fn guards_fight(&mut self) {
        let mut dead = Vec::new();
        for (i, h) in self.people.iter_mut().enumerate() {
            if !h.guard() || (self.ticks + i as u64 * 7) % 20 != 0 { continue }
            let p = h.body.pos;
            let Some(k) = self.zombies.iter().position(|z| (z.body.pos[0] - p[0]).hypot(z.body.pos[2] - p[2]) < 2.5 && (z.body.pos[1] - p[1]).abs() < 1.5) else { continue };
            let q = self.zombies[k].body.pos;
            h.body.yaw = (p[0] - q[0]).atan2(q[2] - p[2]);
            h.anim.punch();
            if self.zombies[k].hit(p) { dead.push(k) }
        }
        dead.sort_unstable(); dead.dedup();
        for k in dead.into_iter().rev() { self.kill_zombie(k) }
    }
    fn hit_person(&mut self) -> bool {
        let p = &self.player;
        let (eye, dir, from) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir(), p.pos);
        let wall = p.target(&self.world).and_then(|h| { let lo = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32]; chicken::ray_box(eye, dir, lo, lo.map(|v| v + 1.0)) }).unwrap_or(f32::MAX);
        let near = self.people.iter_mut().filter_map(|h| {
            let q = h.body.pos;
            chicken::ray_box(eye, dir, [q[0] - 0.3, q[1], q[2] - 0.3], [q[0] + 0.3, q[1] + h.body.h, q[2] + 0.3]).filter(|&t| t < wall.min(3.5)).map(|t| (t, h))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, h)) = near else { return false };
        h.hit(from);
        let cost = if rc_world::block::is_sword(self.player.hotbar.held()) { 1 } else { 2 };
        self.player.wear_held(cost);
        true
    }
    /// Botão direito numa pessoa: ela olha para o jogador e fala. true = havia uma.
    fn talk_person(&mut self) -> bool {
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let wall = p.target(&self.world).and_then(|h| { let lo = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32]; chicken::ray_box(eye, dir, lo, lo.map(|v| v + 1.0)) }).unwrap_or(f32::MAX);
        let near = self.people.iter().enumerate().filter_map(|(i, h)| {
            let q = h.body.pos;
            chicken::ray_box(eye, dir, [q[0] - 0.3, q[1], q[2] - 0.3], [q[0] + 0.3, q[1] + h.body.h, q[2] + 0.3]).filter(|&t| t < wall.min(3.5)).map(|t| (t, i))
        }).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = near else { return false };
        let mut who = self.people[i].meet();
        who.night = (13000..23000).contains(&(self.world.time % 24000));
        let at = self.people[i].body.pos;
        for c in self.chickens.iter().filter(|c| c.dead == 0 && c.kind != 11 && (c.pos[0] - at[0]).hypot(c.pos[2] - at[2]) < 24.0) {
            let k = match c.kind { 0..=2 | 7 => 0, 3 | 4 => 1, _ => 2 };
            who.animals[k] = who.animals[k].saturating_add(1);
        }
        let mut talk = dialog::Dialog::new(i, who, self.ticks);
        // pedido: entregar um tronco rende XP
        if !self.guest() && !self.player.creative && rc_world::block::is_log(self.player.hotbar.held()) {
            self.people[i].gain(rc_world::block::LOG, 1);
            self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync();
            self.player.vit.xp += 5;
            talk.say("Um tronco! Era disso que eu precisava. Obrigado.");
        }
        // missão: segurar a pilha com a quantidade pedida
        let n = self.people[i].quests;
        let (item, qty, xp, _, thanks) = dialog::wish(talk.seed().wrapping_add(n));
        let sel = self.player.hotbar.sel;
        if !self.guest() && !self.player.creative && self.player.hotbar.held() == item && self.player.hotbar.counts()[sel] >= qty {
            self.people[i].gain(item, qty);
            for _ in 0..qty { self.player.hotbar.inv.take_one(sel); }
            self.player.hotbar.sync();
            self.player.vit.xp += xp;
            self.people[i].quests = n.wrapping_add(1);
            talk.say(&format!("{thanks} Próximo pedido: {}", dialog::wish(talk.seed().wrapping_add(n + 1)).3));
        }
        self.story.talked = true;
        if let Some(line) = self.story_gossip() { talk.also(line) }
        self.dialog = Some(talk);
        self.world.unsaved = true;
        (self.attack, self.cur) = (false, (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0));
        true
    }
    /// Teclado e mouse durante a conversa; o resto do jogo não recebe nada.
    fn dialog_input(&mut self, e: Event) {
        let (w, h, now) = (self.size.0, self.size.1, self.ticks);
        let Some(d) = &mut self.dialog else { return };
        let mut end = false;
        match e {
            Event::Resize { w, h } => self.size = (w, h),
            Event::MouseMove { dx, dy } => { self.cur = ((self.cur.0 + dx as f32).clamp(0.0, w as f32), (self.cur.1 + dy as f32).clamp(0.0, h as f32)); d.hover(w, h, self.cur, now); }
            Event::MousePos { x, y } => { self.cur = (x, y); d.hover(w, h, self.cur, now); }
            Event::Button { btn: 0, down: true } => match d.hover(w, h, self.cur, now) { Some(k) => end = d.choose(k, now), None => d.advance(now) },
            Event::Scroll(s) => d.step(-(s as i32).signum(), now),
            Event::Key { code: c @ 49..=57, down: true } => end = d.choose(c as usize - 49, now),
            Event::Key { code: 87 | 38, down: true } => d.step(-1, now),
            Event::Key { code: 83 | 40, down: true } => d.step(1, now),
            Event::Key { code: 13 | 32, down: true } => if d.options(now).is_empty() { d.advance(now) } else { end = d.choose(d.selected(), now) },
            Event::Key { code: 69, down: true } => end = true,
            _ => {}
        }
        if end { self.dialog = None }
    }
    /// A pessoa presta atenção; a conversa acaba se ela ficar longe ou o jogador se machucar.
    fn tick_dialog(&mut self) {
        let Some(i) = self.dialog.as_ref().map(|d| d.person) else { return };
        let (me, hurt) = (self.player.pos, self.player.vit.hurt > 0 || self.menu == menu::DEAD);
        match self.people.get_mut(i) {
            Some(p) if !hurt && (p.body.pos[0] - me[0]).hypot(p.body.pos[2] - me[2]) < 6.0 => p.attend(),
            _ => self.dialog = None,
        }
    }
    /// Golpe na galinha que está na mira (antes de qualquer bloco). true = havia uma.
    fn hit_chicken(&mut self) -> bool {
        use rc_world::block::ITEM0;
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let wall = p.target(&self.world).and_then(|h| { let lo = [h.pos.x as f32, h.pos.y as f32, h.pos.z as f32]; chicken::ray_box(eye, dir, lo, lo.map(|v| v + 1.0)) }).unwrap_or(f32::MAX);
        let held = p.hotbar.held();
        let sword = rc_world::block::is_sword(held);
        let damage = if sword { [4, 5, 6, 4, 7][((rc_world::block::base_tool(held) - ITEM0) / 5) as usize] + 3 * rc_world::block::is_enchanted(held) as i32 } else { 1 };
        if !self.guest() {
            if let Some((at, dead)) = crate::ambient::strike(&self.world, eye, dir, wall.min(3.5), damage, self.ticks as f32 + self.alpha) {
                self.sparks(at, dead);
                if dead {
                    self.player.hotbar.inv.give(rc_world::block::RAW_FISH);
                    self.player.hotbar.sync();
                }
                return true
            }
        }
        if !self.guest() {
            if let Some((at, kelp)) = crate::ambient::cut_plant(&self.world, eye, dir, wall.min(3.5), self.ticks as f32 + self.alpha) {
                for i in 0..14u32 {
                    let a = i as f32 * 2.4;
                    self.particle(at, [a.cos() * 0.04, 0.01 + 0.012 * (i % 4) as f32, a.sin() * 0.04], 10 + i % 8, [0x4E8A2EFF, 0x65A038FF][i as usize % 2], 0.035, 0.004);
                }
                if kelp {
                    self.player.hotbar.inv.give(rc_world::block::SEAWEED);
                    self.player.hotbar.sync();
                }
                return true
            }
        }
        let near = self.chickens.iter_mut().filter_map(|c| c.ray(eye, dir).filter(|&t| t < wall.min(3.5)).map(|t| (t, c))).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, c)) = near else { return false };
        let (pos, kind) = (c.pos, c.kind);
        // crítico: acertar caindo dá 50% a mais (como no vanilla)
        let crit = !p.ground && !p.wet && !p.flying && p.vel[1] < -0.1;
        let damage = if crit { damage + damage / 2 } else { damage };
        let hit = c.hit([dir[0], dir[2]], damage);
        if self.guest() {   // quem decide é o anfitrião
            if let Some(i) = self.chickens.iter().position(|c| c.pos == pos) { if let Some(n) = &mut self.net { n.send(&format!("HK {i} {} {} {damage}", dir[0], dir[2]), None) } }
        }
        if hit {
            self.player.wear_held(if sword { 1 } else { 2 });
            if kind < 3 { self.feathers(pos, kind, 8) }
            if sword || crit { self.sparks([pos[0], pos[1] + 0.5, pos[2]], crit) }
        }
        true
    }
    /// Golpe que acertou: faíscas voxel, onda de choque e tranco na câmera (mais forte no 3º do combo e no crítico).
    fn melee_fx(&mut self) {
        let now = self.ticks as u64;
        if now.saturating_sub(self.kick_at) < 6 { return }
        self.kick_at = now;
        let p = &self.player;
        let big = self.anim.next_combo() == 3 || (!p.ground && !p.wet && !p.flying && p.vel[1] < -0.1);
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let at = std::array::from_fn(|i| eye[i] + dir[i] * 1.8);
        self.kick = if big { 0.09 } else { 0.045 };
        self.hit_sparks(at, big);
    }
    /// Golpe com espada: liga o rastro, alternando o lado.
    fn swing_fx(&mut self) {
        if rc_world::block::is_sword(self.player.hotbar.held()) { self.anim.slash() }
    }
    fn repeat_place(&mut self) {
        let Some(wait) = self.placing else { return };
        if !self.grab || self.inv_open || self.menu != 0 { self.placing = None; return }
        if wait > 1 { self.placing = Some(wait - 1); return }
        self.placing = Some(4);
        let held = self.player.hotbar.held();
        if rc_world::block::is_hoe(held) || !self.player.place(&mut self.world) { return }
        self.anim.punch();
        let from = self.heard();
        if let Some(s) = &self.sounds { s.block(held, sound::Kind::Place, from) }
    }
    /// Botão do meio: põe na mão o bloco mirado (no criativo, mesmo sem ter).
    fn pick_block(&mut self) {
        let Some(h) = self.player.target(&self.world) else { return };
        let seen = self.world.get(h.pos);
        let id = inv::drop_of(seen).unwrap_or(seen);
        // grama e pedra "soltam" outra coisa: procura primeiro o próprio bloco
        let creative = self.player.creative;
        let bar = &mut self.player.hotbar;
        let find = |want: u16| bar.inv.s.iter().take(36).position(|s| !s.is_empty() && s.id == want);
        match find(seen).or_else(|| find(id)) {
            Some(i) if i < 9 => bar.sel = i,
            Some(i) => bar.inv.swap_hotbar(i, bar.sel),
            None if creative => { let sel = bar.sel; bar.inv.s[sel] = inv::Stack { id: seen, n: 1, wear: 0 } }
            None => return,
        }
        bar.sync();
    }
    /// Sementes na mão + clique num adulto: fica pronto para reproduzir.
    /// Ferramenta numa lanterna: os Lanterneiros guardavam luz nas coisas. Custa XP.
    pub(crate) fn enchant(&mut self) {
        const COST: u32 = 25;
        let (sel, held) = (self.player.hotbar.sel, self.player.hotbar.held());
        if !self.player.creative {
            if self.player.vit.xp < COST { self.print(0xFF5555FF, format!("Encantar custa {COST} de XP (você tem {}).", self.player.vit.xp)); return }
            self.player.vit.xp -= COST;
        }
        self.player.hotbar.inv.s[sel].id = rc_world::block::ENCH0 + (held - rc_world::block::ITEM0);
        self.player.hotbar.sync();
        self.anim.punch();
        let p = self.player.pos;
        self.sparks([p[0], p[1] + 1.2, p[2]], false);
        let name = hud::item_name(self.player.hotbar.held());
        self.print(0xC080FFFF, format!("A luz entrou: {name}."));
        self.world.unsaved = true;
    }
    /// Botão direito em cão ou gato: a primeira comida domestica; depois, sem comida na mão, o dono manda sentar ou seguir.
    fn use_pet(&mut self) -> bool {
        let held = self.player.hotbar.held();
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let near = self.chickens.iter().enumerate().filter(|(_, c)| c.dead == 0).filter_map(|(i, c)| c.ray(eye, dir).filter(|&t| t < 3.5).map(|t| (t, i))).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, i)) = near else { return false };
        let c = &self.chickens[i];
        if !matches!(c.kind, 8 | 9) { return false }
        let (name, pos, tamed) = (if c.kind == 8 { "cachorro" } else { "gato" }, c.pos, c.tamed());
        let food = chicken::likes(c.kind, held);
        if food == tamed { return false }
        if self.guest() {   // o anfitrião decide; a comida sai daqui
            if let Some(n) = &mut self.net { n.send(&format!("PT {i}"), None) }
        } else if self.chickens[i].pet_act(&social::my_nick(), food) == Some(false) {
            let owner = self.chickens[i].owner.clone();
            self.print(0xAAAAAAFF, format!("Este {name} é de {owner}."));
            return true;
        } else { self.world.unsaved = true }
        if !tamed {
            if !self.player.creative { self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync() }
            self.sparks([pos[0], pos[1] + 0.8, pos[2]], false);
            self.print(0x55FF55FF, format!("Agora o {name} é seu. Botão direito: sentar ou seguir."));
        } else if !self.guest() {
            let sit = self.chickens[i].told_to_sit();
            self.print(0xAAAAAAFF, format!("O {name} {}.", if sit { "sentou e vai esperar" } else { "vai com você" }));
        }
        true
    }
    /// Pedido `PT` de um convidado (só o anfitrião): vale o que ele tem na mão e precisa estar perto.
    pub(crate) fn pet_msg(&mut self, from: u32, i: usize) {
        let (Some(o), Some(tag), Some(c)) = (self.others.get(&from), self.tags.get(&from), self.chickens.get_mut(i)) else { return };
        if (o.0[0] - c.pos[0]).hypot(o.0[2] - c.pos[2]) > 6.0 { return }
        let food = chicken::likes(c.kind, o.2);
        if c.pet_act(&tag.0, food) == Some(true) { self.world.unsaved = true }
    }
    /// Troca de apelido: os bichos acompanham, a não ser que outra pessoa ainda use o nome antigo.
    pub(crate) fn rename_owner(&mut self, old: &str, new: &str) {
        if old.is_empty() || new.is_empty() || self.tags.values().any(|t| t.0 == old) { return }
        for c in self.chickens.iter_mut().filter(|c| c.owner == old) { c.owner = new.into() }
    }
    fn feed_animal(&mut self) -> bool {
        if self.guest() { return false }
        let food = self.player.hotbar.held();
        let p = &self.player;
        let (eye, dir) = ([p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.dir());
        let near = self.chickens.iter_mut().filter_map(|c| c.ray(eye, dir).filter(|&t| t < 3.5).map(|t| (t, c))).min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((_, c)) = near else { return false };
        if !chicken::likes(c.kind, food) || !c.feed() { return false }
        let pos = c.pos;
        self.sparks([pos[0], pos[1] + 0.8, pos[2]], false);
        if !self.player.creative { self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync() }
        true
    }
    fn use_egg(&mut self) {
        let Some(h) = self.player.target(&self.world) else { return };
        let p = [h.prev.x as f32 + 0.5, h.prev.y as f32, h.prev.z as f32 + 0.5];
        let seed = (self.ticks as u32).wrapping_mul(2654435761);
        let kind = match self.player.hotbar.held() { rc_world::block::COW_EGG => 3, rc_world::block::PIG_EGG => 4, rc_world::block::SHEEP_EGG => 5, rc_world::block::CAVY_EGG => 6, rc_world::block::DUCK_EGG => 7, rc_world::block::DOG_EGG => 8, rc_world::block::CAT_EGG => 9, rc_world::block::HORSE_EGG => 10, _ => [0, 0, 1, 2][(seed >> 29) as usize % 4] };
        self.chickens.push(chicken::Chicken::of(kind, p, seed));   // galinha, galo ou pintinho
        self.anim.punch();
        if !self.player.creative { self.player.hotbar.inv.take_one(self.player.hotbar.sel); self.player.hotbar.sync() }
    }
    /// Nascimento natural: um grupo de 2 ou 3 na grama, a 16–40 blocos, sem limite de população.
    pub fn spawn_animals(&mut self, seed: u32) {
        let me = self.player.pos;
        if self.guest() { return }
        let dist = |c: &chicken::Chicken| (c.pos[0] - me[0]).hypot(c.pos[2] - me[2]);
        // no limite, some 1 bicho distante para nascerem outros perto; save antigo lotado encolhe até o limite.
        // Nunca filhote nem quem foi alimentado há pouco.
        let players: Vec<[f32; 3]> = std::iter::once(me).chain(self.others.values().map(|o| o.0)).collect();
        let away = |c: &chicken::Chicken| players.iter().map(|p| (c.pos[0] - p[0]).hypot(c.pos[2] - p[2])).fold(f32::MAX, f32::min);
        while self.chickens.len() >= chicken::MAX {
            let min = if self.chickens.len() > chicken::MAX { 0.0 } else { 96.0 };
            let far = self.chickens.iter().enumerate().filter(|(_, c)| c.baby == 0 && c.love == 0 && c.rest == 0 && c.kind != 11 && !c.saddled() && !c.tamed() && !c.ridden() && away(c) >= min).max_by(|a, b| away(a.1).total_cmp(&away(b.1))).map(|x| x.0);
            let Some(i) = far else { break };
            self.chickens.swap_remove(i);
        }
        let room = chicken::MAX.saturating_sub(self.chickens.len()).min(chicken::MAX_NEAR.saturating_sub(self.chickens.iter().filter(|c| dist(c) < chicken::NEAR).count()));
        if room == 0 { return }
        let (sin, cos) = ((seed % 628) as f32 / 100.0).sin_cos();
        let d = 16.0 + ((seed >> 10) % 25) as f32;
        let (x, z) = ((me[0] + cos * d).floor() as i32, (me[2] + sin * d).floor() as i32);
        // cachorro e gato só nascem perto de vila
        let kinds: &[u8] = if rc_world::village::near(self.seed, x, z).is_some() { &[0, 3, 7, 8, 9, 8, 9] } else { &[0, 3, 4, 5, 6, 7, 10, 10] };
        let kind = kinds[(seed >> 20) as usize % kinds.len()];
        for i in 0..(2 + (seed >> 28) as i32 % 2).min(room as i32) {
            let at = |y| self.world.get(rc_core::BlockPos::new(x + i, y, z));
            let Some(y) = (1..200).rev().find(|&y| at(y) != 0) else { continue };
            if at(y) != rc_world::block::GRASS { continue }
            self.chickens.push(chicken::Chicken::of(kind, [(x + i) as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5], seed.wrapping_add(i as u32)));
        }
    }
    /// Pessoas chegam sozinhas: 1 por vez, na grama, a 24–40 blocos, até haver 3 por perto (sem teto no mundo).
    pub fn spawn_people(&mut self, seed: u32) {
        let me = self.player.pos;
        let near = self.people.iter().filter(|p| (p.body.pos[0] - me[0]).hypot(p.body.pos[2] - me[2]) < 96.0).count();
        if self.guest() || near >= 3 { return }
        let (sin, cos) = ((seed % 628) as f32 / 100.0).sin_cos();
        let d = 24.0 + ((seed >> 10) % 17) as f32;
        let (x, z) = ((me[0] + cos * d).floor() as i32, (me[2] + sin * d).floor() as i32);
        let at = |y| self.world.get(rc_core::BlockPos::new(x, y, z));
        let Some(y) = (1..200).rev().find(|&y| at(y) != 0) else { return };
        if at(y) != rc_world::block::GRASS { return }
        self.people.push(people::Person::new([x as f32 + 0.5, y as f32 + 1.0, z as f32 + 0.5], seed >> 20 & 1 == 0, seed));
    }
    /// Povoa as vilas prontas perto do jogador: um morador por casa, uma vez só (moradores vão no save).
    pub fn populate_villages(&mut self) {
        use rc_world::village::{village_at, CELL, HOUSES};
        let Some(seed) = self.world.seed else { return };
        if self.guest() { return }
        let me = self.player.pos;
        let (gx, gz) = ((me[0].floor() as i32).div_euclid(CELL), (me[2].floor() as i32).div_euclid(CELL));
        for (x, z) in (gx - 1..=gx + 1).flat_map(|x| (gz - 1..=gz + 1).map(move |z| (x, z))) {
            let Some((vx, h, vz)) = village_at(seed, x, z) else { continue };
            let center = rc_core::BlockPos::new(vx, h + 1, vz);
            if (vx as f32 - me[0]).hypot(vz as f32 - me[2]) > 80.0 || self.people.iter().any(|p| p.resident && p.village == Some(center)) { continue }
            if !HOUSES.iter().all(|&(a, b)| self.world.loaded(rc_core::BlockPos::new(vx + a + 2, h, vz + b + 2))) { continue }
            for (i, (a, b)) in HOUSES.into_iter().enumerate() {
                let c = rc_core::BlockPos::new(vx + a, h + 1, vz + b);
                let r = (seed ^ (c.x as u32).wrapping_mul(0x9E37_79B9) ^ (c.z as u32).wrapping_mul(0x85EB_CA6B)).wrapping_add(i as u32);
                // quem mora numa construção especial tem o ofício dela (`trade` = seed / 7 % 5)
                let r = rc_world::village::trade_of(i).map_or(r, |t| (r % 0x7000_0000) / 35 * 35 + t * 7);
                let mut p = people::Person::new([c.x as f32 + 2.5, c.y as f32, c.z as f32 + 2.5], r >> 7 & 1 == 0, r);
                (p.resident, p.site, p.village, p.age) = (true, Some(c), Some(center), people::ADULT);
                self.people.push(p);
            }
        }
    }
    /// Galinhas perto do jogador (longe, o pedaço pode nem estar carregado).
    fn tick_people(&mut self) {
        if self.guest() { for p in &mut self.people { p.follow() } return }
        let me = self.player.pos;
        for i in 0..self.people.len() {
            let p = self.people[i].body.pos;
            if (p[0] - me[0]).hypot(p[2] - me[2]) >= 48.0 { continue }   // longe: parada (chunks podem não estar carregados)
            let taken: Vec<_> = self.people.iter().enumerate().filter(|x| x.0 != i).filter_map(|x| x.1.site).collect();
            self.person_loot(i);
            // quem chega numa vila entra nela
            if self.people[i].village.is_none() {
                self.people[i].village = self.people.iter().filter_map(|o| o.village).find(|v| (v.x as f32 - p[0]).hypot(v.z as f32 - p[2]) < 48.0);
            }
            self.people[i].tick(&mut self.world, &self.blocks, &taken, me);
            self.player.felled.append(&mut self.people[i].body.felled);
            for (b, id) in std::mem::take(&mut self.people[i].broke) {
                if let Some(item) = inv::drop_of(id) { self.pop(item, b) }
            }
        }
    }
    pub(crate) fn tick_chickens(&mut self) {
        if self.guest() {
            for c in &mut self.chickens {
                c.follow();
                let wet = self.world.get(rc_core::BlockPos::new(c.pos[0].floor() as i32, (c.pos[1] + 0.2).floor() as i32, c.pos[2].floor() as i32)) == rc_world::block::WATER;
                c.float(wet);
                if let (Some(hurt), Some(s)) = (c.voice.take(), &self.sounds) { let d = (c.pos[0] - self.player.pos[0]).hypot(c.pos[2] - self.player.pos[2]); if c.kind < 3 || c.kind == 7 { s.cluck(hurt, d) } else if c.kind < 5 { s.cattle(c.kind == 3, hurt, d) } else { s.call(c.kind, hurt, d) } }
            }
            return
        }
        let (w, bl, me) = (&self.world, &self.blocks, self.player.pos);
        let at = |p: [f32; 3]| {
            let id = w.get(rc_core::BlockPos::new(p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32));
            (rc_world::block::is_shaped(id) || bl.get(id).opaque || rc_world::block::is_leaves(id), id == rc_world::block::WATER)
        };
        let night = (13000..23000).contains(&(self.world.time % 24000));
        for c in &mut self.chickens { c.night = night }
        let players: Vec<[f32; 3]> = std::iter::once(me).chain(self.others.values().map(|o| o.0)).collect();
        let held = self.player.hotbar.held();
        let seen: Vec<([f32; 3], u16)> = players.iter().enumerate().map(|(i, p)| (*p, if i == 0 { held } else { 0 })).collect();
        let foes: Vec<[f32; 3]> = self.zombies.iter().filter(|z| z.hp > 0).map(|z| z.body.pos).collect();
        if self.chickens.iter().any(|c| !c.owner.is_empty()) {
            if self.nick.is_empty() || self.ticks % 20 == 0 { self.nick = social::my_nick() }
            let named: Vec<(&str, [f32; 3])> = std::iter::once((self.nick.as_str(), me)).chain(self.others.iter().filter_map(|(id, o)| self.tags.get(id).map(|t| (t.0.as_str(), o.0)))).collect();
            chicken::aim(&mut self.chickens, &named);
        }
        chicken::think(&mut self.chickens, &seen, &foes);
        let active: Vec<bool> = self.chickens.iter().map(|c| players.iter().any(|p| (c.pos[0] - p[0]).hypot(c.pos[2] - p[2]) < 48.0)).collect();
        for (c, &on) in self.chickens.iter_mut().zip(&active) { if on { c.tick(&at) } else { c.freeze() } }
        // bichos não ficam um dentro do outro: empurrão leve entre quem se sobrepõe
        let body: Vec<([f32; 3], f32)> = self.chickens.iter().zip(&active).map(|(c, &on)| (c.pos, if c.dead > 0 || !on || c.ridden() && c.kind == 11 { 0.0 } else { c.girth() })).collect();
        for (i, c) in self.chickens.iter_mut().enumerate() {
            for (j, &(p, r)) in body.iter().enumerate() {
                let (dx, dz) = (c.pos[0] - p[0], c.pos[2] - p[2]);
                let (d, min) = (dx.hypot(dz), r + body[i].1);
                if i == j || r == 0.0 || body[i].1 == 0.0 || d >= min || (c.pos[1] - p[1]).abs() > 1.0 { continue }
                let n = if d > 0.01 { [dx / d, dz / d] } else { [if i < j { 1.0 } else { -1.0 }, 0.0] };
                let force = ((min - d) * 0.12).min(0.05);   // quanto mais sobrepostos, mais forte
                c.shove([n[0] * force, n[1] * force]);
            }
        }
        let mut puffs = vec![];
        let mut gear = vec![];
        for c in &mut self.chickens {
            let wet = at([c.pos[0], c.pos[1] + 0.2, c.pos[2]]).1;
            c.float(wet);
            if let (Some(hurt), Some(s)) = (c.voice.take(), &self.sounds) { let d = (c.pos[0] - me[0]).hypot(c.pos[2] - me[2]); if c.kind < 3 || c.kind == 7 { s.cluck(hurt, d) } else if c.kind < 5 { s.cattle(c.kind == 3, hurt, d) } else { s.call(c.kind, hurt, d) } }
            if c.dead >= 24 && (c.saddled() || c.kind == 11) { gear.push((c.pos, if c.kind == 11 { rc_world::block::BOAT_ITEM } else { rc_world::block::SADDLE })) }
            if c.dead >= 24 { puffs.push((c.pos, c.kind, c.baby > 0)) }
        }
        self.chickens.retain(|c| c.dead < 24);
        chicken::breed(&mut self.chickens, self.ticks as u32);
        for (p, item) in gear { self.spawn(item, p, [0.0; 2], 10, 1) }
        for (p, kind, young) in puffs {   // galinha vira corpo, soltando penas; os outros bichos também viram corpo
            if young { continue }   // filhote não solta nada
            if !self.player.creative { self.player.vit.xp += 1 + (self.ticks % 3) as u32 }   // 1 a 3 de XP por animal
            if kind >= 11 { continue }   // bote não é bicho
            if kind >= 3 { self.spawn(rc_world::block::CORPSE0 + kind as u16 - 3, p, [0.0; 2], 30, 1); continue }
            self.spawn(rc_world::block::DEAD_HEN + kind as u16, p, [0.0; 2], 30, 1);
            self.feathers(p, kind, 28);
        }
    }
    /// Outros jogadores: posição suavizada e animação própria (andar, pular, nadar).
    fn tick_peers(&mut self) {
        self.peers.retain(|id, _| self.others.contains_key(id));
        for (&id, &(pos, yaw, _, pitch, sneak)) in &self.others {
            let (p, a) = self.peers.entry(id).or_insert_with(|| { let mut p = Player::default(); p.pos = pos; p.prev = pos; p.yaw = yaw; let a = Anim::new(&p); (p, a) });
            p.prev = p.pos;
            let far = (0..3).any(|i| (pos[i] - p.pos[i]).abs() > 8.0);   // teleporte
            p.pos = std::array::from_fn(|i| if far { pos[i] } else { p.pos[i] + (pos[i] - p.pos[i]) * 0.6 });
            p.yaw = yaw;
            p.pitch = pitch;
            p.set_sneak(sneak);
            p.pose = self.chickens.iter().any(|c| c.seat_of(id).is_some()) as u8;
            let at = |dy: f32| rc_core::BlockPos::new(p.pos[0].floor() as i32, (p.pos[1] + dy).floor() as i32, p.pos[2].floor() as i32);
            p.wet = p.in_water(&self.world);
            let under = self.world.get(at(-0.1));
            p.ground = rc_world::block::is_shaped(under) || self.blocks.get(under).opaque;
            p.vel[1] = p.pos[1] - p.prev[1];
            a.tick(p, false);
        }
    }

    /// O mundo anda? Menu pausa o jogo sozinho; no multiplayer só a tela de morte pausa (senão os outros travam).
    fn runs(&self) -> bool { self.menu == 0 || self.net.is_some() && !self.title && self.menu != menu::DEAD }
    pub fn tick(&mut self) {
        if self.loading { self.stream(); self.tick_peers(); self.tick_pvp(); return }   // mundo abrindo: sem física, mas rede e chunks seguem
        self.ticks += 1;
        if self.phone.on && (self.player.vit.hurt > 0 || self.mounted()) { self.phone.close() }
        self.phone.tick();
        if !self.guest() { grow_crops(&mut self.world, self.player.pos, self.ticks as u64) }
        self.world.time += 1;
        if self.guest() { self.world.loose.clear() } else { self.world.fall() }
        self.stream();
        if self.ticks % 10 == 0 && self.loaded {   // chunks que cruzaram a borda do LOD (ida ou volta) são malhados de novo
            let ch: Vec<ChunkPos> = self.mk.iter().copied().chain(self.lodp.keys().copied()).filter(|&k| self.want_lod(k) != self.lodp.get(&k).map_or(0, |x| x.0)).collect();
            for cp in ch { if !self.pending.contains(&cp) { self.pending.push(cp) } }
        }
        let (was, vy, was_wet) = (self.player.ground, self.player.vel[1], self.player.wet);
        let mounted = self.mounted();   // montado: as teclas vão para a montaria, o jogador não anda por baixo
        self.player.tick_move(&self.world, &self.blocks, if mounted || self.inv_open || self.menu != 0 || self.dialog.is_some() { &[false; 256] } else { &self.keys });
        self.ride_tick();
        self.tick_fishing();
        self.refill_hand();
        self.tick_eating();
        let hit = self.attack && self.grab && self.player.target(&self.world).is_some();
        let from = self.heard();   // bloco mirado antes de quebrar
        let aimed = self.player.target(&self.world).filter(|_| self.attack).map_or(0, |h| self.world.get(h.pos));
        self.player.tick_vitals(&self.world); self.check_death();
        let mined = self.player.target(&self.world).map(|h| h.pos);
        let around = self.player.target(&self.world).filter(|_| self.attack).map_or(Vec::new(), |h| self.player.hammer_area(&self.world, h.pos, h.prev, aimed));
        self.repeat_place();
        let broke = self.player.tick_break(&mut self.world, &self.blocks, self.attack);
        self.tick_drops();
        self.tick_furnaces();
        self.tick_chests();
        if self.ticks % 200 == 0 { self.spawn_animals((self.ticks as u32 ^ self.seed).wrapping_mul(2654435761)) }
        if self.ticks % 40 == 7 { self.populate_villages() }
        if self.ticks % 1200 == 600 { self.spawn_people((self.ticks as u32 ^ self.seed).wrapping_mul(2246822519)) }
        self.tick_chickens();
        self.collide_animals();
        self.seat_rider();
        self.tick_people();
        self.tick_zombies();
        self.tick_dialog();
        self.tick_story();
        self.tick_progress();
        self.tick_soundscape();
        if broke { if let Some(at) = mined { self.break_fx(aimed, at) } for q in around { if self.world.get(q) == 0 { self.break_fx(aimed, q) } } }
        if self.player.wet && !was_wet && vy < -0.2 { self.splash(self.player.pos); self.player.soak = ((-vy - 0.2) * 0.45).min(0.55); if let Some(s) = &self.sounds { s.splash() } }
        self.tick_nukes();
        self.tick_bombs();
        self.tick_fire();
        self.tick_pvp();
        self.tick_weather();
        self.tick_rockets();
        self.tick_mega();
        if !rc_core::settings::PI3 { self.tick_particles(); }
        self.tick_blockfx();
        self.tick_bend();
        self.kick = if self.kick < 0.004 { 0.0 } else { self.kick * 0.68 };
        let p = &self.player;
        if p.wet && !p.ground && self.ticks % 12 == 0 && (p.pos[0] - p.prev[0]).hypot(p.pos[2] - p.prev[2]) > 0.03 { if let Some(s) = &self.sounds { s.swim() } }
        let ticks = self.ticks;
        if let Some(s) = &mut self.sounds {
            if broke { s.block(aimed, sound::Kind::Break, from) } else if aimed != 0 && ticks % 4 == 0 { s.block(aimed, sound::Kind::Dig, from) }
        }
        let p = &mut self.player;
        let (jumped, landed) = (was && !p.ground && p.vel[1] > 0.2, !was && p.ground && vy < -0.2 && !p.flying);
        if landed { p.dip = ((-vy - 0.3) * 0.5).clamp(0.0, 0.35) }   // amortece: a câmera afunda e volta
        if jumped || landed {
            let under = self.world.get(rc_core::BlockPos::new(p.pos[0].floor() as i32, (p.pos[1] - if jumped { 0.6 } else { 0.05 }).floor() as i32, p.pos[2].floor() as i32));
            if let Some(s) = &mut self.sounds {
                if !p.wet { s.hop(under, landed) }   // impulso e aterrissagem soam como passo
                if landed && vy < -0.6 { s.land(under, -vy) }
            }
        }
        self.gesture.1 = self.gesture.1.saturating_sub(1);
        let on = |i: usize| (self.gesture.0 == i && self.gesture.1 > 0) as u8 as f32;
        let (wave, cheer) = (on(5), on(6));
        self.anim.cur.wave += (wave - self.anim.cur.wave) * 0.4;
        self.anim.cur.cheer += (cheer - self.anim.cur.cheer) * 0.4;
        if self.emote_cam && self.gesture.1 == 0 && matches!(self.player.pose, 0 | 2) { self.view = 0; self.emote_cam = false }
        if self.player.pose == 4 && self.ticks % 14 == 0 { let body = self.anim.cur.body; self.zzz(body) }
        // poeira: impulso, aterrissagem (mais forte quanto maior a queda) e passadas
        let (pl, ticks) = (&self.player, self.ticks);
        if !pl.wet && !pl.flying {
            let moving = (pl.pos[0] - pl.prev[0]).hypot(pl.pos[2] - pl.prev[2]) > 0.08;
            if jumped { self.dust(6, 0.05) }
            else if landed { self.dust(6 + (-vy * 14.0).min(20.0) as u32, 0.04 - vy * 0.08) }
            else if was && pl.ground && moving && !pl.sneak {
                if pl.sprint { if ticks % 2 == 0 { self.dust(2, 0.03) } } else if ticks % 5 == 0 { self.dust(1, 0.02) }
            }
        }
        self.anim.tick(&self.player, hit);
        if self.player.dig().is_some_and(|n| n % 4 == 1) { if let Some((at, _)) = self.player.crack() { let id = self.world.get(at); self.chips(id, at) } }
        // passo: toca quando a fase da animação cruza o ponto em que o calcanhar encosta
        let beat = |l: f32| (l * 0.6662 / std::f32::consts::PI).floor() as i32;
        let (now, p) = (beat(self.anim.cur.limb), &self.player);
        if was && p.ground && !p.wet && p.pose == 0 && now != beat(self.anim.prev.limb) && self.anim.cur.spd > 0.02 && self.anim.cur.spd < 1.0 {
            let under = self.world.get(rc_core::BlockPos::new(p.pos[0].floor() as i32, (p.pos[1] - 0.05).floor() as i32, p.pos[2].floor() as i32));
            let weight = if p.sneak { 0.45 } else { 0.9 + 0.6 * self.anim.cur.run };
            if let Some(s) = &self.sounds { s.step(under, weight, now & 1 == 0) }
        }
        self.tick_peers();
    }
    /// Gera, instala e descarta chunks (também roda com o jogo pausado).
    pub fn stream(&mut self) {
        // terreno infinito: gera até 2 chunks/tick perto do jogador e descarrega (com malha) os distantes
        let c = ChunkPos { x: (self.player.pos[0] / 16.0).floor() as i32, z: (self.player.pos[2] / 16.0).floor() as i32 };
        // chunks novos: threads geram (mais próximos primeiro); aqui só instalamos o que ficou pronto
        self.gen.request(&self.world.missing(c, self.vr, 512));
        for _ in 0..256 {
            let Some((cp, ch)) = self.gen.try_recv() else { break };
            if (cp.x - c.x).pow(2) + (cp.z - c.z).pow(2) <= (self.vr + 1).pow(2) { self.world.insert_chunk(cp, ch) }   // jogador já se afastou: descarta
        }
        for cp in self.world.drop_far(c, self.vr + 1) {
            self.occ_key = None;
            self.pending.retain(|&k| k != cp); self.redo.remove(&cp);
            if let Some(i) = self.mk.iter().position(|&k| k == cp) { self.mk.swap_remove(i); self.dead.push(self.meshes.swap_remove(i).id); } self.put_water(cp, None);
            if self.lodp.remove(&cp).is_some() { self.regdirty.insert((cp.x.div_euclid(4), cp.z.div_euclid(4))); }
        }
    }
    /// B abre/fecha; 1-5, ou mouse/scroll + clique, escolhe. true = evento consumido.
    fn handle_phone(&mut self, e: Event) -> bool {
        if !self.phone.on {
            if !matches!(e, Event::Key { code: 38, down: true }) || self.mounted() { return false }
            self.phone.open(); self.attack = false; self.placing = None; self.anim.eat_t = 0;
            return true;
        }
        match e {
            Event::Key { code, down: true } => self.phone.key(code as _),
            Event::Button { btn, down } => { if btn == 0 && down { self.phone.shot = true } true }
            Event::Scroll(d) => { self.phone.scroll(d as _); true }
            _ => false,
        }
    }
    fn handle_emote(&mut self, e: Event) -> bool {
        let Some(at) = self.emote else {
            if let Event::Key { code: 66, down: true } = e { self.emote = Some([0.0; 2]); self.attack = false; return true }
            return false
        };
        match e {
            Event::Key { code: 66, down: true } => self.emote = None,
            Event::Key { code: c @ 49..=55, down: true } => self.pick_emote(c as usize - 49),
            Event::MouseMove { dx, dy } => {
                // o cursor fica preso num círculo: voltar ou trocar de fatia é sempre rápido
                let (x, y) = (at[0] + dx as f32, at[1] + dy as f32);
                let k = (60.0 / x.hypot(y)).min(1.0);
                self.emote = Some([x * k, y * k]);
            }
            Event::Scroll(d) => {
                let n = EMOTES.len() as i32;
                let i = wheel_pick(at).map_or(if d > 0 { 0 } else { -1 }, |i| i as i32 - (d as i32).signum());
                let a = i.rem_euclid(n) as f32 / n as f32 * std::f32::consts::TAU;
                self.emote = Some([a.sin() * 60.0, -a.cos() * 60.0]);
            }
            Event::Button { btn: 0, down: true } => match wheel_pick(at) { Some(i) => self.pick_emote(i), None => self.emote = None },
            Event::Button { btn: 1, down: true } => self.emote = None,
            Event::Button { .. } => {}
            _ => return false,
        }
        true
    }
    /// Emotes que não fariam nada agora (aparecem apagados na roda).
    fn emotes_off(&self) -> [bool; 7] {
        let p = &self.player;
        let grounded = !p.flying && !p.wet && p.ground;
        std::array::from_fn(|i| match i {
            0..=3 => !grounded,
            4 => !grounded || p.pose == 0,
            _ => p.pose != 0,
        })
    }
    /// Senta no banco: um pouco à frente do encosto, de costas para ele.
    fn sit_bench(&mut self, at: rc_core::BlockPos, side: usize) {
        use std::f32::consts::{FRAC_PI_2, PI};
        let (dx, dz, yaw) = [(-0.18, 0.0, FRAC_PI_2), (0.18, 0.0, -FRAC_PI_2), (0.0, -0.18, PI), (0.0, 0.18, 0.0)][side.min(3)];
        self.player.pos = [at.x as f32 + 0.5 + dx, at.y as f32 + 0.5, at.z as f32 + 0.5 + dz];
        self.player.yaw = yaw;
        self.player.ground = true;
        self.pick_emote(0);
    }

    /// Adubo: a muda tem 45% de chance de virar árvore; a plantação avança um estágio.
    fn use_bone_meal(&mut self) -> bool {
        use rc_world::block::{is_crop, is_ripe, is_sapling, BONE_MEAL};
        if self.player.hotbar.held() != BONE_MEAL { return false }
        let Some((p, id)) = self.player.target(&self.world).map(|h| (h.pos, self.world.get(h.pos))) else { return false };
        if is_sapling(id) {
            if (self.ticks as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32 & 99 < 45 { worldedit::grow_sapling(&mut self.world, p); }
        } else if is_crop(id) && !is_ripe(id) { self.world.set(p, id + 1) } else { return false }
        if !self.player.creative { let sel = self.player.hotbar.sel; self.player.hotbar.inv.take_one(sel); self.player.hotbar.sync() }
        true
    }

    fn pick_emote(&mut self, i: usize) {
        self.emote = None;
        if i >= 5 {   // gestos: só de pé, vistos em 3ª pessoa
            if self.player.pose == 0 { self.gesture = (i, 60); if self.view == 0 { self.view = 2; self.emote_cam = true } }
            return;
        }
        self.gesture.1 = 0;
        let pose = if i < 4 { i as u8 + 1 } else { 0 };
        let p = &self.player;
        let need = match pose { 0 => 1.8, 1 => 1.2, _ => 0.6 };
        if p.flying || p.wet || !p.ground || (pose == 0 && p.pose == 0) || !p.fits(&self.world, &self.blocks, need) { return }
        self.player.set_pose(pose);
        // sentar/deitar/dormir: mostra em 3ª pessoa
        if matches!(pose, 1 | 3 | 4) && self.view == 0 { self.view = 1; self.emote_cam = true }
    }
    fn sneaking(&self) -> bool { self.player.sneak }

    /// Câmera (olho, yaw, pitch): 1ª pessoa, ou 3ª pessoa a até 4 blocos, recuada se houver bloco no caminho.
    /// O jogador não atravessa bicho grande (e o empurra de leve).
    fn collide_animals(&mut self) {
        if self.mounted() { return }
        let solid = |w: &rc_world::World, bl: &rc_world::Blocks, p: [f32; 3]| [0.1, 1.5].iter().any(|&h| {
            let id = w.get(rc_core::BlockPos::new(p[0].floor() as i32, (p[1] + h).floor() as i32, p[2].floor() as i32));
            rc_world::block::is_shaped(id) || bl.get(id).opaque });
        let guest = self.guest();
        for c in &mut self.chickens {
            let r = c.girth();
            if r < 0.3 || c.kind == 11 || c.dead > 0 { continue }
            let p = self.player.pos;
            let (dx, dz) = (p[0] - c.pos[0], p[2] - c.pos[2]);
            let (d, min) = (dx.hypot(dz), r + 0.3);
            if d >= min || (p[1] - c.pos[1]).abs() > 1.0 { continue }
            let n = if d > 0.01 { [dx / d, dz / d] } else { [1.0, 0.0] };
            let q = [c.pos[0] + n[0] * min, p[1], c.pos[2] + n[1] * min];
            // confere a borda do corpo do jogador, para não entrar na parede
            if !solid(&self.world, &self.blocks, [q[0] + n[0] * 0.3, q[1], q[2] + n[1] * 0.3]) { self.player.pos = q }
            if !guest { c.shove([-n[0] * 0.012, -n[1] * 0.012]) }
        }
    }

    /// Acabou a pilha da mão? Puxa outra igual da mochila.
    fn swap_off(&mut self, i: usize) {
        let inv = &mut self.player.hotbar.inv;
        std::mem::swap(&mut inv.s[i], &mut inv.off);
        if inv.off.n == 0 { inv.off = Default::default() }
        self.player.hotbar.sync();
        self.world.unsaved = true;
    }

    /// Luz dinâmica (com ou sem shaders): o que brilha em qualquer mão ilumina em volta.
    /// Refaz só as malhas ao alcance, no máximo a cada 3 ticks.
    fn update_held_light(&mut self) {
        let h = &self.player.hotbar;
        let e = rc_world::block::emits(h.held()).max(rc_world::block::emits(h.inv.off.id));
        let p = self.player.pos.map(|v| v.floor() as i32);
        let new = (e > 0 && !self.title).then(|| (rc_core::BlockPos::new(p[0], p[1], p[2]), e));
        let old = self.world.held;
        if new == old || (new.is_some() && old.is_some() && self.ticks.wrapping_sub(self.held_at) < 3) { return }
        (self.world.held, self.held_at) = (new, self.ticks);
        for (p, e) in old.into_iter().chain(new) {
            let r = e as i32 - 1;
            for x in (p.x - r) >> 4..=(p.x + r) >> 4 { for z in (p.z - r) >> 4..=(p.z + r) >> 4 {
                let cp = ChunkPos { x, z };
                if self.world.has(cp) && !self.pending.contains(&cp) { self.pending.push(cp) }
            } }
        }
    }

    fn refill_hand(&mut self) {
        let h = &mut self.player.hotbar;
        let (sel, was) = self.last_held;
        if !self.inv_open && sel == h.sel && was != 0 && h.inv.s[sel].is_empty() {
            if let Some(i) = (9..36).find(|&i| h.inv.s[i].id == was && h.inv.s[i].n > 0) { h.inv.s.swap(i, sel); h.sync() }
        }
        self.last_held = (h.sel, if h.inv.s[h.sel].is_empty() { 0 } else { h.inv.s[h.sel].id });
    }

    /// 1ª pessoa de verdade (durante a transição do F5 o corpo aparece assim que a câmera se afasta).
    fn first_person_now(&self) -> bool { self.view == 0 && self.cam_t.get().now[2] < 0.5 && !(self.phone.selfie && self.phone_k() > 0.3) }
    /// 0..1: quanto a câmera do celular já assumiu o quadro.
    fn phone_k(&self) -> f32 { let k = ((self.phone.at(self.alpha) - 0.4) / 0.6).clamp(0.0, 1.0); k * k * (3.0 - 2.0 * k) }

    /// Câmera com transição suave ao trocar de vista: gira em volta do jogador enquanto afasta ou aproxima.
    fn camera(&self) -> ([f32; 3], f32, f32) {
        let (e0, y0, p0) = self.game_camera();
        let k = self.phone_k();
        if k <= 0.0 { return (e0, y0, p0) }
        let (e1, y1, p1) = self.phone_camera();
        (std::array::from_fn(|i| e0[i] + (e1[i] - e0[i]) * k), y0 + anim::wrap(y1 - y0) * k, p0 + (p1 - p0) * k)
    }
    /// Traseira = olho do jogador. Selfie = onde está o celular (braço direito estendido), olhando para o rosto.
    fn phone_camera(&self) -> ([f32; 3], f32, f32) {
        let p = &self.player;
        let e = p.eye();
        if !self.phone.selfie { return (e, p.yaw, p.pitch) }
        let (d, right) = (p.dir(), [-p.yaw.cos(), 0.0, -p.yaw.sin()]);
        let off: [f32; 3] = std::array::from_fn(|i| d[i] * 0.74 + right[i] * 0.56);
        let len = off.iter().map(|v| v * v).sum::<f32>().sqrt();
        let free = camera_reach(|r| r <= len + 0.1 && { let q: [f32; 3] = std::array::from_fn(|i| e[i] + off[i] / len * r); self.blocks.get(self.world.get(rc_core::BlockPos::new(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32))).opaque });
        let mut cam: [f32; 3] = std::array::from_fn(|i| e[i] + off[i] / len * len.min(free));
        cam[1] += 0.1;
        // mira um pouco abaixo dos olhos, entre o rosto e o peito
        let v = [e[0] + right[0] * 0.05 - cam[0], e[1] - 0.16 - cam[1], e[2] + right[2] * 0.05 - cam[2]];
        let n = v.iter().map(|v| v * v).sum::<f32>().sqrt().max(0.01);
        (cam, (-v[0]).atan2(v[2]), (-v[1] / n).asin())
    }
    fn game_camera(&self) -> ([f32; 3], f32, f32) {
        let target = self.camera_target();
        let p = &self.player;
        let e = p.eye();
        let dist = (0..3).map(|i| (target.0[i] - e[i]).powi(2)).sum::<f32>().sqrt();
        // [giro em relação ao jogador, sinal da inclinação, distância]
        let goal = match self.view { 0 => [0.0, 1.0, 0.0], 1 => [0.0, 1.0, dist], _ => [std::f32::consts::PI, -1.0, dist] };
        let now = self.ticks as f32 + self.alpha;
        let mut c = self.cam_t.get();
        if c.view != self.view { (c.view, c.start, c.from) = (self.view, now, c.now) }
        let k = ((now - c.start) / CAM_TICKS).clamp(0.0, 1.0);
        let k = k * k * k * (k * (k * 6.0 - 15.0) + 10.0);   // começa e termina sem tranco
        c.now = std::array::from_fn(|i| c.from[i] + (goal[i] - c.from[i]) * k);
        if k >= 1.0 { c.now = goal; self.cam_t.set(c); return target }
        let (yaw, pitch) = (p.yaw + c.now[0], p.pitch * c.now[1]);
        let d = [-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()];
        // parede no caminho do giro: aproxima em vez de atravessar
        let want = c.now[2];
        let free = camera_reach(|r| r <= want + 0.1 && { let q: [f32; 3] = std::array::from_fn(|i| e[i] - d[i] * r); self.blocks.get(self.world.get(rc_core::BlockPos::new(q[0].floor() as i32, q[1].floor() as i32, q[2].floor() as i32))).opaque });
        c.now[2] = want.min(free);
        self.cam_t.set(c);
        (std::array::from_fn(|i| e[i] - d[i] * c.now[2]), yaw, pitch)
    }

    fn camera_target(&self) -> ([f32; 3], f32, f32) {
        let p = &self.player;
        if self.view == 0 {
            let o = model::head_sway(p, &self.anim.at(self.alpha), self.sneaking());
            let e = p.eye();
            return ([e[0] + o[0], e[1] + o[1], e[2] + o[2]], p.yaw, p.pitch);
        }
        let (mut e0, d, s) = (p.eye(), p.dir(), if self.view == 1 { -1.0 } else { 1.0 });
        // sentado/deitado o olho fica rente ao chão e a câmera colava na cabeça: sobe o eixo se houver espaço
        if p.pose != 0 {
            let y = p.pos[1] + 1.2;
            if y > e0[1] && !self.blocks.get(self.world.get(rc_core::BlockPos::new(e0[0].floor() as i32, (y + 0.17).floor() as i32, e0[2].floor() as i32))).opaque { e0[1] = y }
        }
        let at = |k: f32| [e0[0] + d[0] * s * k, e0[1] + d[1] * s * k, e0[2] + d[2] * s * k];
        // testa uma caixa em volta da câmera (não só o ponto): o plano próximo não corta paredes (xray)
        let t = camera_reach(|k| { let q = at(k); (0..8).any(|c| {
            let v: [i32; 3] = std::array::from_fn(|i| (q[i] + if c >> i & 1 == 0 { -0.17 } else { 0.17 }).floor() as i32);
            let id = self.world.get(rc_core::BlockPos::new(v[0], v[1], v[2]));
            rc_world::block::is_shaped(id) || rc_world::block::is_leaves(id) || self.blocks.get(id).opaque }) });
        (at(t), if self.view == 1 { p.yaw } else { p.yaw + std::f32::consts::PI }, if self.view == 1 { p.pitch } else { -p.pitch })
    }

    /// Refaz a malha dos chunks alterados e desenha mundo + HUD.
    /// Troca a malha de água do chunk (None = LOD/descarregado).
    fn put_water(&mut self, cp: ChunkPos, wa: Option<Batch>) {
        if let Some(old) = self.water.remove(&cp) { self.dead.push(old.id) }
        if let Some(mut b) = wa.filter(|b| !b.vertices.is_empty()) { b.id = Batch::fresh_id(); self.water.insert(cp, b); }
    }
    /// Envia ao backend as alturas novas ou alteradas em volta da câmera (poucas por quadro).
    fn send_heights(&mut self, gfx: &mut dyn rc_gfx::Backend, e: [f32; 3]) {
        let (cx, cz) = ((e[0] / 16.0).floor() as i32, (e[2] / 16.0).floor() as i32);
        let mut left = 16;
        for dz in -7..=7 { for dx in -7..=7 {
            let cp = ChunkPos { x: cx + dx, z: cz + dz };
            let (slot, now) = ((cp.x.rem_euclid(16), cp.z.rem_euclid(16)), (cp, self.world.chunk(cp).is_some()));
            if self.hsent.get(&slot) == Some(&now) { continue }
            gfx.shadow_heights(cp.x, cp.z, &shadow::heights(&self.world, &self.blocks, cp));
            self.hsent.insert(slot, now);
            left -= 1;
            if left == 0 { return }
        } }
    }
    fn put_mesh(&mut self, cp: ChunkPos, mut b: Batch, lod: u8) {
        let slot = (cp.x.rem_euclid(16), cp.z.rem_euclid(16));
        if self.hsent.get(&slot).map_or(false, |s| s.0 == cp) { self.hsent.remove(&slot); }
        let rk = (cp.x.div_euclid(4), cp.z.div_euclid(4));   // região 4x4 chunks: as malhas LOD de uma região viram 1 desenho só
        let i = self.mk.iter().position(|&k| k == cp);
        // oclusão só muda se a ligação entre as seções mudar (colocar/quebrar bloco quase nunca muda)
        if lod > 0 || i.map_or(true, |i| self.meshes[i].links != b.links) { self.occ_key = None }
        if lod > 0 {
            if let Some(i) = i { self.mk.swap_remove(i); self.dead.push(self.meshes.swap_remove(i).id) }
            self.lodp.insert(cp, (lod, b)); self.regdirty.insert(rk); return
        }
        if self.lodp.remove(&cp).is_some() { self.regdirty.insert(rk); }
        b.id = Batch::fresh_id();
        match i { Some(i) => { self.dead.push(self.meshes[i].id); self.meshes[i] = b } None => { self.mk.push(cp); self.meshes.push(b) } }
    }
    /// Nível de detalhe do chunk: 0 = completo, 1..=3 = LOD (histerese de 1 chunk em cada limiar para não alternar na borda).
    fn want_lod(&self, cp: ChunkPos) -> u8 {
        if !rc_core::settings::get().lod { return 0 }
        let (px, pz) = ((self.player.pos[0] / 16.0).floor() as i32, (self.player.pos[2] / 16.0).floor() as i32);
        let d2 = (cp.x - px).pow(2) + (cp.z - pz).pow(2);
        let cur = self.lodp.get(&cp).map_or(0, |x| x.0) as usize;
        let mut lvl = 0;
        for (k, &s) in lod::START.iter().enumerate() { let r = if cur > k { s } else { s + 1 }; if d2 > r * r { lvl = k as u8 + 1 } }
        lvl
    }
    /// (chunks já malhados, total) no raio que precisa estar pronto para o mundo aparecer.
    fn load_progress(&self) -> (usize, usize) {
        let c = ChunkPos { x: (self.player.pos[0] / 16.0).floor() as i32, z: (self.player.pos[2] / 16.0).floor() as i32 };
        let r = self.vr.min(6);
        let has: std::collections::HashSet<ChunkPos> = self.mk.iter().chain(self.lodp.keys()).copied().collect();
        let (mut done, mut total) = (0, 0);
        for dx in -r..=r { for dz in -r..=r { if dx * dx + dz * dz <= r * r { total += 1; done += has.contains(&ChunkPos { x: c.x + dx, z: c.z + dz }) as usize } } }
        (done, total)
    }
    /// Distância até o chunk mais próximo ainda sem malha. Recua depressa (voando) e avança devagar.
    fn loaded_reach(&mut self) -> f32 {
        let now = self.ticks as u64;
        if self.reach.2 != now && (self.reach.2 == u64::MAX || now % 4 == 0) {
            let [x, _, z] = self.player.pos;
            let c = ChunkPos { x: (x / 16.0).floor() as i32, z: (z / 16.0).floor() as i32 };
            let has: std::collections::HashSet<ChunkPos> = self.mk.iter().chain(self.lodp.keys()).copied().collect();
            let r = self.vr - 1;   // a borda do raio entra e sai a cada passo
            let mut best = self.vr as f32 * 16.0;
            for dx in -r..=r { for dz in -r..=r {
                let cp = ChunkPos { x: c.x + dx, z: c.z + dz };
                if dx * dx + dz * dz > r * r || has.contains(&cp) { continue }
                let (x0, z0) = (cp.x as f32 * 16.0, cp.z as f32 * 16.0);
                best = best.min((x0 - x).max(x - x0 - 16.0).max(0.0).hypot((z0 - z).max(z - z0 - 16.0).max(0.0)));
            } }
            self.reach = (best, self.reach.1, now);
        }
        let (to, cur, _) = self.reach;
        self.reach.1 = cur + (to - cur) * if to < cur { 0.2 } else { 0.03 };
        self.reach.1
    }
    pub fn frame(&mut self, gfx: &mut dyn rc_gfx::Backend) {
        self.player.smooth_look();
        self.player.set_cam(self.alpha);
        if self.loading { self.stream() }
        // antes de malhar: o clique coloca o bloco fora do tick, e a malha não pode sair com ele
        if let Some((at, id)) = self.player.placed.take() { self.build_fx(id, at) }
        self.update_held_light();
        for cp in self.world.take_dirty() { if !self.pending.contains(&cp) { self.pending.push(cp) } }
        let (mut e, yaw, mut pitch) = self.camera();
        let k = self.shake();
        if k > 0.0 { let t = (self.ticks as f32 + self.alpha) * 2.3; e[0] += t.sin() * k; e[1] += (t * 1.7).cos() * k; e[2] += (t * 1.3).sin() * k; pitch += (t * 2.1).sin() * k * 0.08; }
        // mais próximos primeiro (pop pelo fim); carga inicial sem limite, depois no máximo MESH_BUDGET por quadro (pelo menos 1 chunk)
        let dist = |c: &ChunkPos| { let (dx, dz) = (c.x as f32 * 16.0 + 8.0 - e[0], c.z as f32 * 16.0 + 8.0 - e[2]); dx * dx + dz * dz };
        self.pending.sort_unstable_by(|a, b| dist(b).total_cmp(&dist(a)));
        if !self.loaded && !self.loading {   // carga inicial síncrona: o mundo aparece completo no primeiro quadro
            let all = std::mem::take(&mut self.pending);
            for (cp, b, wa) in mesher::batch_par(&self.world, &self.blocks, all) { self.put_water(cp, Some(wa)); self.put_mesh(cp, b, 0) }
        } else {   // depois: threads de CPU malham em paralelo; aqui só instalamos o que ficou pronto e enviamos poucos chunks por quadro
            let t0 = std::time::Instant::now(); let mut got = 0;
            while let Some((cp, b, wa, lo)) = self.mesher.try_recv() {
                got += 1;
                self.inflight.remove(&cp); if !self.world.has(cp) { continue }   // descarregado enquanto era malhado
                self.put_water(cp, wa); self.put_mesh(cp, b, lo);
                if self.redo.remove(&cp) && !self.pending.contains(&cp) { self.pending.push(cp) }   // mudou enquanto era malhado
                if got >= 96 || t0.elapsed().as_secs_f32() > if self.loading { 0.012 } else { 0.004 } { break }   // orçamento por quadro: o resto fica na fila p/ o próximo (sem pico de upload)
            }
            let cap = self.mesher.workers() * 8;   // trabalhos simultâneos: enche todos os núcleos sem inundar a fila
            // espera os 4 vizinhos que ainda vão ser gerados: senão cada chunk é malhado até 5 vezes
            let c = ChunkPos { x: (self.player.pos[0] / 16.0).floor() as i32, z: (self.player.pos[2] / 16.0).floor() as i32 };
            let mut hold = vec![];
            while self.inflight.len() < cap {
                let Some(cp) = self.pending.pop() else { break };
                let waits = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| { let k = ChunkPos { x: cp.x + dx, z: cp.z + dz }; !self.world.has(k) && (k.x - c.x).pow(2) + (k.z - c.z).pow(2) <= self.vr.pow(2) });
                if waits { hold.push(cp); continue }
                if self.inflight.contains(&cp) { self.redo.insert(cp); continue }
                let lo = self.want_lod(cp); let mut snap = self.world.snapshot(cp); self.fx.hide(&mut snap); self.mesher.submit(cp, snap, lo); self.inflight.insert(cp);
            }
            self.pending.extend(hold);
        }
        if self.loading {
            let (done, total) = self.load_progress();
            let breaking = !rc_core::settings::PI3 && self.intro < title::BREAK;   // a lua se parte antes de o mundo aparecer
            if breaking || done < total {
                let ui = if breaking { title::breaking(self.size.0, self.size.1, self.clock, self.intro) } else { loading::draw(self.size.0, self.size.1, done, total, self.clock) };
                gfx.render(&DrawList { view_proj: Default::default(), hand_proj: Default::default(), batches: vec![ui], fog: [0.0; 2], fog_rgb: [0.0; 3], day: 1.0, sun: [0.0; 3], fx: 0.0, casters: vec![], lamps: Default::default(), weather: [0.0; 2] });
                if !self.dead.is_empty() { gfx.forget(&self.dead); self.dead.clear() }
                return;
            }
            self.loading = false;
        }
        self.loaded = true;
        let aspect = self.size.0 as f32 / self.size.1.max(1) as f32;
        let (an, fov) = (self.anim.at(self.alpha), self.player.fov(self.alpha) * self.zoom() / (1.0 + (self.phone.zoom.max(1.0) - 1.0) * self.phone_k()) * if self.phone.selfie { 1.0 + 0.16 * self.phone_k() } else { 1.0 });
        let mut an = an;
        (an.cell, an.selfie, an.cpose) = (self.phone.at(self.alpha), self.phone.selfie, self.phone.pose);
        let st_bob = rc_core::settings::get().bob;
        let vp = Player::view_proj_ex(aspect, e, yaw, pitch, fov, if st_bob && !matches!(self.player.pose, 1 | 5 | 6) { [an.walk, an.bob * (1.0 - 0.7 * an.run), an.tilt] } else { [0.0; 3] });   // mundo: balanço + FOV de corrida
        let vph = Player::view_proj_ex(aspect, e, yaw, pitch, 70.0, [0.0; 3]);   // mão: FOV fixo 70, balanço já está na cadeia da mão
        // frustum de verdade (4 lados + atrás da câmera) contra a caixa de cada chunk; visíveis em ordem frente→trás (menos overdraw)
        let add = |a: [f32; 4], b: [f32; 4], k: f32| std::array::from_fn::<f32, 4, _>(|j| a[j] + k * b[j]);
        let pl = [add(vp[3], vp[0], 1.0), add(vp[3], vp[0], -1.0), add(vp[3], vp[1], 1.0), add(vp[3], vp[1], -1.0), vp[3]];
        let lvl = rc_core::settings::perf() as usize;
        let lim = if lvl == 0 { f32::MAX } else { let r = ((self.vr + 2) as f32 * 16.0 + 8.0) * gov::FRAC[lvl]; r * r };   // governador: corta os chunks mais distantes
        let culled = |x0: f32, z0: f32, sz: f32, y1: f32| pl.iter().any(|p| p[0] * if p[0] > 0.0 { x0 + sz } else { x0 } + p[1] * if p[1] > 0.0 { y1 } else { 0.0 } + p[2] * if p[2] > 0.0 { z0 + sz } else { z0 } + p[3] < 0.0);
        // névoa acompanha a distância de desenho (governador) e o que já carregou: chunk novo nasce escondido nela
        let reach = self.loaded_reach();
        let fend = (self.vr as f32 * 16.0 * gov::FRAC[lvl]).min(reach).max(32.0);
        // o que está todo dentro da névoa tem a cor do céu: não desenha (só GL e Vulkan aplicam névoa)
        let far = if rc_core::settings::get().fog && matches!(gfx.name(), "gl" | "vulkan") { fend * fend } else { f32::MAX };
        let hidden = |x0: f32, z0: f32, sz: f32| { let (dx, dz) = ((x0 - e[0]).max(e[0] - x0 - sz).max(0.0), (z0 - e[2]).max(e[2] - z0 - sz).max(0.0)); dx * dx + dz * dz > far };
        // occlusion culling: só refaz a busca quando a câmera muda de seção ou alguma malha muda
        let key = (e.map(|v| (v / 16.0).floor() as i32), self.vr);
        if self.occ_key != Some(key) {
            self.occ_key = Some(key);
            let by: std::collections::HashMap<ChunkPos, &[u64]> = self.mk.iter().copied().zip(self.meshes.iter().map(|m| &m.links[..])).collect();
            self.occ = self.occlusion.then(|| occlusion::visible(e, self.vr + 1, |c| by.get(&c).copied())).flatten();
        }
        // entidades: caixa (centro nos pés, meia largura r, de y0 a y1) contra o mesmo frustum e a névoa
        let occ = self.occ.as_ref();
        let seen = |p: [f32; 3], r: f32, y0: f32, y1: f32| {
            let (lo, hi) = ([p[0] - r, p[1] + y0, p[2] - r], [p[0] + r, p[1] + y1, p[2] + r]);
            pl.iter().all(|q| (0..3).map(|i| q[i] * if q[i] > 0.0 { hi[i] } else { lo[i] }).sum::<f32>() + q[3] >= 0.0) && !hidden(lo[0], lo[2], 2.0 * r) && occ.map_or(true, |o| occlusion::box_visible(o, lo, hi))
        };
        let ks: Vec<(i32, i32)> = self.regdirty.iter().take(8).copied().collect();
        for k in ks {
            self.regdirty.remove(&k);   // regiões LOD alteradas: junta as malhas dos chunks numa só (menos chamadas de desenho)
            if let Some(old) = self.reg.remove(&k) { self.dead.push(old.id) }
            let (mut vs, mut is) = (vec![], vec![]);
            for dx in 0..4 { for dz in 0..4 { if let Some(p) = self.lodp.get(&ChunkPos { x: k.0 * 4 + dx, z: k.1 * 4 + dz }).map(|x| &x.1) { let base = vs.len() as u32; vs.extend_from_slice(&p.vertices); is.extend(p.indices.iter().map(|i| i + base)) } } }
            if !vs.is_empty() { self.reg.insert(k, Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Opaque, vertices: vs, indices: is, id: Batch::fresh_id() }); }
        }
        let mut ord: Vec<(f32, usize)> = vec![];
        for (i, cp) in self.mk.iter().enumerate() {
            let (x0, z0, y1) = (cp.x as f32 * 16.0, cp.z as f32 * 16.0, self.world.chunk_top(*cp) as f32);
            let out = culled(x0, z0, 16.0, y1) || hidden(x0, z0, 16.0);
            if !out { let (dx, dz) = (x0 + 8.0 - e[0], z0 + 8.0 - e[2]); let d = dx * dx + dz * dz; if d <= lim { ord.push((d, i)) } }
        }
        ord.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let (mut vis, mut bs) = (vec![], vec![]);
        for (_, i) in ord {
            let (cp, m) = (self.mk[i], &mut self.meshes[i]);
            let (x, z, top) = (cp.x as f32 * 16.0, cp.z as f32 * 16.0, self.world.chunk_top(cp) as f32 + 1.0);
            m.hide = [e[0] > x + 16.5, e[0] < x - 0.5, e[1] > top, e[1] < -0.5, e[2] > z + 16.5, e[2] < z - 0.5].iter().enumerate().fold(0, |h, (k, &b)| h | (b as u8) << k);
            m.skip = self.occ.as_ref().map_or(0, |o| !o.get(&cp).copied().unwrap_or(0));
            if !m.links.is_empty() && (!m.skip) & (u16::MAX >> (16 - m.links.len().min(16))) == 0 { continue }   // chunk inteiro escondido
            vis.push(i); bs.push(std::mem::replace(m, Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Opaque, vertices: vec![], indices: vec![], id: 0 })); }
        let mut rv: Vec<((i32, i32), f32)> = self.reg.keys().filter_map(|&k| { let (x0, z0) = (k.0 as f32 * 64.0, k.1 as f32 * 64.0); let (dx, dz) = (x0 + 32.0 - e[0], z0 + 32.0 - e[2]); let d = dx * dx + dz * dz;
            (d <= lim && !culled(x0, z0, 64.0, 256.0) && !hidden(x0, z0, 64.0)).then_some((k, d)) }).collect();
        rv.sort_unstable_by(|a, b| a.1.total_cmp(&b.1));
        let rkeys: Vec<(i32, i32)> = rv.into_iter().map(|r| r.0).collect();
        for k in &rkeys { bs.push(self.reg.remove(k).unwrap()) }
        let alpha = self.alpha;
        for (id, (p, an)) in &mut self.peers {
            let Some(&(_, _, item, ..)) = self.others.get(id) else { continue };
            p.set_cam(alpha);
            if !seen(p.pos, 2.0, -2.0, 3.0) { continue }   // jogador fora da tela: nem monta o modelo
            let pose = an.at(alpha);
            let mut m = match self.tags.get(id).and_then(|t| t.1) {
                Some(s) => skin::with(s, || model::player_with(p, &pose, p.sneak, item, &self.blocks)),
                None => model::player_with(p, &pose, p.sneak, item, &self.blocks),
            };
            shadow::apply(&mut m, shadow::factor(&self.world, &self.blocks, p.eye(), sky::light((self.world.time % 24000) as f32) * self.weather.dim()));
            if self.pvp.hurt.contains_key(id) {   // apanhou: fica avermelhado
                for v in &mut m.vertices { let [r, g, b, a] = v.rgba.to_be_bytes(); v.rgba = u32::from_be_bytes([r, g / 3, b / 3, a]); }
            }
            bs.push(m);
            bs.extend(model::trail(p, &pose, p.sneak, item, &self.blocks));
        }
        {
            let (_, yaw, pitch) = self.camera();
            let tags = self.name_tags(yaw, pitch);
            if !tags.vertices.is_empty() { bs.push(tags) }
            let life = self.life.get(&self.world, e, self.ticks as f32 + self.alpha, self.world.time % 24000, self.weather.wet > 0.2, &|p| shadow::factor(&self.world, &self.blocks, p, sky::light((self.world.time % 24000) as f32) * self.weather.dim()));
            if !life.vertices.is_empty() { bs.push(life) }
        }
        // muitos mobs = simplifica mais perto
        let crowd = self.zombies.len() + self.people.len() + self.chickens.len();
        let near = if crowd > 60 { 6.0 } else if crowd > 20 { 10.0 } else { 20.0 };
        model::set_lod(e, near);
        // a luz lê o mundo (numa thread só); a malha de cada corpo vai para os núcleos
        let day = sky::light((self.world.time % 24000) as f32) * self.weather.dim();
        for z in self.zombies.iter_mut().chain(self.fallen.iter_mut().map(|f| &mut f.z)) { z.body.set_cam(alpha) }
        for h in &mut self.people { h.body.set_cam(alpha) }
        let zombies: Vec<_> = self.zombies.iter().map(|z| (z, None)).chain(self.fallen.iter().map(|f| (&f.z, Some(f.t as f32 + alpha)))).filter(|(z, _)| !too_far(z.body.pos, self.player.pos) && seen(z.body.pos, 2.0, -2.0, 3.0)).map(|(z, death)| {
            let mut an = z.anim.at(if death.is_some() { 1.0 } else { alpha });
            an.zed = true;
            (&z.body, an, z.skin, z.sunk(), z.size(), z.kind, shadow::factor(&self.world, &self.blocks, z.body.eye(), day), death)
        }).collect();
        let blocks = &self.blocks;
        bs.extend(model::par_bodies(&zombies, |(body, an, skin, sunk, size, kind, dark, death)| {
            let mut m = skin::with(skin, || model::player_with(body, an, false, 0, blocks));
            shadow::apply(&mut m, *dark);
            // pele esverdeada; corredor amarelado, brutamontes escuro e maior
            let tint = [[0.5, 1.0, 0.5], [0.95, 0.9, 0.35], [0.55, 0.45, 0.4]][*kind as usize % 3];
            for v in &mut m.vertices {
                v.pos = std::array::from_fn(|i| body.pos[i] + (v.pos[i] - body.pos[i]) * *size);
                v.pos[1] -= sunk;
                let [r, g, b, a] = v.rgba.to_be_bytes();
                let t8 = |c: u8, f: f32| (c as f32 * f) as u8;
                v.rgba = u32::from_be_bytes([t8(r, tint[0]), t8(g, tint[1]), t8(b, tint[2]), a]);
                if let Some(t) = *death {
                    v.pos = zombie::death_pose(v.pos, body.pos, body.yaw, t);
                    // clarão vermelho do golpe final e depois vai escurecendo
                    let [r, g, b, a] = v.rgba.to_be_bytes();
                    let k = |c: u8, f: f32| (c as f32 * f).min(255.0) as u8;
                    let fade = 1.0 - (t / zombie::DEATH as f32).min(1.0) * 0.5;
                    let (red, other) = if t < 6.0 { (2.0, 0.6) } else { (fade, fade) };
                    v.rgba = u32::from_be_bytes([k(r, red), k(g, other), k(b, other), a]);
                }
            }
            m
        }));
        let people: Vec<_> = self.people.iter().filter(|h| !too_far(h.body.pos, self.player.pos) && seen(h.body.pos, 2.0, -2.0, 3.0)).map(|h| {
            let mut an = h.anim.at(alpha);
            an.baby = h.baby();
            // na mão: o que a pessoa tirou do próprio inventário
            (&h.body, an, h.skin, h.hand, h.scale(), shadow::factor(&self.world, &self.blocks, h.body.eye(), day))
        }).collect();
        bs.extend(model::par_bodies(&people, |(body, an, skin, item, k, dark)| {
            let mut m = skin::with(skin, || model::player_with(body, an, body.sneak, *item, blocks));
            shadow::apply(&mut m, *dark);
            if *k < 1.0 {   // criança: encolhe em volta dos pés
                let o: [f32; 3] = std::array::from_fn(|i| body.prev[i] + (body.pos[i] - body.prev[i]) * alpha);
                for v in &mut m.vertices { for i in 0..3 { v.pos[i] = o[i] + (v.pos[i] - o[i]) * k } }
            }
            m
        }));
        model::set_lod(e, f32::MAX);   // jogador e mão sempre em detalhe total
        if !self.drops.is_empty() || !self.flying.is_empty() { bs.push(self.drop_batch(&seen)) }
        if !self.parts.is_empty() { bs.push(self.particle_batch(&seen)) }
        if self.fx.any() { bs.push(self.blockfx_batch()) }
        self.nuke_batches(&mut bs);
        if let Some(b) = self.bomb_batch() { bs.push(b) }
        self.weather_batches(e, &mut bs);
        // nuvens: a malha só é refeita a cada 4 ticks, 1 bloco andado ou mudança de luz; no resto reusa a da GPU (mesma imagem)
        let mut cloud_id = 0;
        let day = ((sky::light((self.world.time % 24000) as f32) - 0.10) / 0.90).clamp(0.0, 1.0);
        let t = self.ticks / 4 * 4;
        let ck = [t as i32, e[0].floor() as i32, e[1].floor() as i32, e[2].floor() as i32, (self.weather.wet * 64.0) as i32, (self.weather.cloud_light() * 128.0) as i32, (day * 128.0) as i32];
        if !rc_core::settings::PI3 {
            let cl = match self.clouds.take() {
                Some((k, b)) if k == ck => b,
                old => {
                    if let Some((_, b)) = old { self.dead.push(b.id) }
                    let mut cl = clouds::mesh(e, t as f32, self.weather.wet);
                    cl.id = Batch::fresh_id();
                for v in &mut cl.vertices {
                    let a = ((v.rgba & 255) as f32 * (0.65 + 0.35 * day)) as u32;
                    v.rgba = weather::darken(v.rgba, self.weather.cloud_light());
                    v.rgba = (((v.rgba >> 24) as f32 * (0.11 + 0.89 * day)) as u32) << 24
                        | ((((v.rgba >> 16) & 255) as f32 * (0.12 + 0.88 * day)) as u32) << 16 | ((((v.rgba >> 8) & 255) as f32 * (0.17 + 0.83 * day)) as u32) << 8 | a;
                }
                    cl
                }
            };
            cloud_id = cl.id;
            bs.push(cl);   // volta para self.clouds depois de desenhado
        }
        let now = (self.world.time % 24000) as f32;
        if rc_core::settings::get().fog && gfx.name() != "gl" && !Player::submerged(&self.world, e) {
            let ground = |x: i32, z: i32| {
                let from = e[1] as i32 + 6;
                (from - 20..=from).rev().find(|&y| { let id = self.world.get(rc_core::BlockPos::new(x, y, z)); id != 0 && self.blocks.get(id).opaque }).map(|y| y as f32 + 1.0)
            };
            // o rumo do olhar só muda o tom no nascer/pôr; a névoa usa o da câmera
            bs.push(clouds::mist(e, self.ticks as f32 + self.alpha, (sky::gloom(now) + self.weather.wet * 0.45).min(1.0), self.weather.tint(sky::fog_color(now, self.player.yaw)), ground));
        }
        // em 1ª pessoa é o mesmo corpo da 3ª, sem a cabeça (sem mão flutuante); a sombra usa o corpo inteiro
        let mut casters = Vec::new();
        if self.first_person_now() && rc_core::settings::get().shadows && gfx.wants_heights() { casters.push(model::player_with(&self.player, &an, self.sneaking(), self.anim.shown, &self.blocks)) }
        {
            items3d::rod_begin(self.bobber.is_some() || self.reel.is_some());
            let mut m = if self.first_person_now() { model::first_person(&self.player, &an, self.sneaking(), self.anim.shown, &self.blocks) }
                else { model::player_with(&self.player, &an, self.sneaking(), self.anim.shown, &self.blocks) };
            let rod = self.fishing_batch(items3d::rod_end());
            if !rod.vertices.is_empty() { bs.push(rod) }
            let dark = shadow::factor(&self.world, &self.blocks, self.player.eye(), sky::light((self.world.time % 24000) as f32) * self.weather.dim());
            shadow::apply(&mut m, if self.phone.on && self.phone.light { dark.max(1.0) } else { dark });
            if self.player.vit.hurt > 0 { for v in &mut m.vertices { v.rgba = v.rgba & 0xFF00_00FF | (v.rgba >> 1) & 0x007F_7F00 } }
            // câmera colada no corpo (3ª pessoa ou no meio do F5): meio transparente
            if !self.first_person_now() && self.phone_k() == 0.0 && self.cam_t.get().now[2] < GHOST_DIST { m.pipeline = rc_gfx::Pipeline::Ghost }
            if self.phone.selfie || self.phone_k() < 0.5 { bs.push(m) }
            if !self.first_person_now() { bs.extend(model::trail(&self.player, &an, self.sneaking(), self.anim.shown, &self.blocks)) }
        }
        let corpses = self.corpses();
        if !self.chickens.is_empty() || !corpses.is_empty() {
            let sun = sky::light((self.world.time % 24000) as f32) * self.weather.dim();
            // muitos mobs juntos: só monta malha de quem aparece, e a sombra é calculada 1 vez por bloco
            let on = |c: &&chicken::Chicken| !too_far(c.pos, self.player.pos) && seen(c.pos, 1.5, -0.3, 2.2);
            let cache = std::cell::RefCell::new(std::collections::HashMap::new());
            let light = |p: [f32; 3]| *cache.borrow_mut().entry(p.map(|v| v.floor() as i32)).or_insert_with(|| shadow::factor(&self.world, &self.blocks, [p[0], p[1] + 0.6, p[2]], sun));
            model::set_lod(e, near);
            bs.push(chicken::batch(self.chickens.iter().filter(on), self.alpha, &light, e));
            bs.push(chicken::batch(corpses.iter().filter(on), self.alpha, &light, e));
            model::set_lod(e, f32::MAX);
        }
        // água: depois do mundo opaco, de trás para frente
        let mut wk: Vec<ChunkPos> = vis.iter().map(|&i| self.mk[i]).filter(|c| self.water.contains_key(c)).collect();
        wk.reverse();
        let (wat_at, wat_n) = (bs.len(), wk.len());
        for c in &wk { bs.push(self.water.remove(c).unwrap()) }
        if let Some((p, k)) = self.player.crack() {
            bs.push(survival::crack(&self.world, &self.blocks, p, k));
            if let Some(h) = self.player.target(&self.world).filter(|h| h.pos == p) {
                for q in self.player.hammer_area(&self.world, p, h.prev, self.world.get(p)) { bs.push(survival::crack(&self.world, &self.blocks, q, k)) }
            }
        }
        let under = Player::submerged(&self.world, e);
        if under { bs.push(hud::underwater(self.size.0, self.size.1)) }
        if let Some(r) = self.reticle().filter(|_| self.phone_k() == 0.0) { bs.push(r) }
        let nworld = bs.len();
        let st = rc_core::settings::get();
        let key: HudKey = (self.size.0, self.size.1, self.player.hotbar.sel, self.player.hotbar.slots, self.player.hotbar.counts(), st.icons3d, self.view == 0);
        let (hk, hb, cb) = match self.hudc.take() {   // HUD em cache: só refaz (e reenvia à GPU) quando a chave muda
            Some(x) if x.0 == key => x,
            old => {
                if let Some((_, a, b)) = old { self.dead.extend([a.id, b.id]) }
                let (mut a, mut b) = (hud::hud(key.0, key.1, key.2, &key.3, &self.blocks), hud::counts(key.0, key.1, &key.4));
                if !key.6 { a.vertices.drain(..8); a.indices.drain(..12); for i in &mut a.indices { *i -= 8 } }   // F5: sem mira
                a.id = Batch::fresh_id(); b.id = Batch::fresh_id(); (key, a, b)
            }
        };
        bs.push(hb); bs.push(cb);
        if self.menu == 0 && !self.title { if let Some(b) = hud::off_slot(self.size.0, self.size.1, self.player.hotbar.inv.off.id, self.player.hotbar.inv.off.n, &self.blocks) { bs.push(b) } }
        if let Some(f) = self.nuke_flash() { bs.push(f) }
        if self.menu == 0 { bs.extend(self.hurt_veil()) }
        let survive = !self.player.creative;
        if survive && self.menu == 0 && !self.inv_open { bs.push(survival::hud(self.size.0, self.size.1, &self.player.vit, self.player.armor().0, self.ticks)); bs.push(hud::wear_bars(self.size.0, self.size.1, &self.player.hotbar.inv.s)) }
        if self.menu == 0 && self.dialog.is_none() { bs.push(self.chat_hud()) }
        if self.menu == 0 && !self.inv_open && self.dialog.is_none() && !self.chat.open && !self.debug { bs.extend(self.story_hud()) }
        if let Some(at) = self.emote.filter(|_| self.menu == 0) { bs.push(hud::emotes(self.size.0, self.size.1, wheel_pick(at), &EMOTES, &self.emotes_off())) }
        let (sel, held) = (self.player.hotbar.sel, self.player.hotbar.held());
        if (sel, held) != (self.named.0, self.named.1) { self.named = (sel, held, self.ticks) }
        if !self.inv_open && self.menu == 0 && self.dialog.is_none() {
            if let Some(mut n) = hud::selected_name(self.size.0, self.size.1, held, self.ticks - self.named.2) {
                if survive { let up = 23.0 * hud_scale(self.size.1); for v in &mut n.vertices { v.pos[1] -= up } }   // acima dos corações
                bs.push(n)
            }
        }
        if self.inv_open { {
            let (p, (w, h)) = (&self.player, self.size);
            bs.push(if p.creative && self.table == 0 && self.tab != inv::SURVIVAL { inv::creative_gui(w, h, self.tab, &p.hotbar.inv, self.cur, &self.blocks) } else { inv::gui(w, h, &p.hotbar.inv, self.cur, &self.blocks, p.creative && self.table == 0, self.table, self.furnace.and_then(|q| self.furnaces.get(&(q.x, q.y, q.z))).map_or((0.0, 0.0), |f| (f.burn as f32 / f.max.max(1) as f32, f.cook as f32 / furnace::COOK as f32))) });
            if self.table == 0 && !(p.creative && self.tab != inv::SURVIVAL) { if let Some(g) = bs.last_mut() { inv::doll(g, w, h, self.cur) } }
        } }
        if let Some(d) = self.dialog.as_ref().filter(|_| self.menu == 0) { bs.push(d.draw(self.size.0, self.size.1, self.ticks)) }
        if self.menu != 0 { bs.push(menu::draw_at(self.menu, self.title, &st, self.size.0, self.size.1, self.cur, self.clock)) }
        if !self.os_cursor && (self.menu != 0 || self.inv_open || self.dialog.is_some()) { bs.push(hud::cursor(self.size.1, self.cur)) }
        if self.debug {
            let (p, c) = (self.player.pos, self.player.pos.map(|v| (v / 16.0).floor() as i32));
            let look = self.player.target(&self.world).map_or("-".to_string(), |h| format!("{} {} {} ID: {}", h.pos.x, h.pos.y, h.pos.z, self.world.get(h.pos)));
            let l = [format!("FPS: {:.0}", self.fps), format!("FRAME MS: {:.1} WORST 5S: {:.1}", self.frames.avg_ms(), self.frames.worst_ms()), format!("XYZ: {:.2} / {:.2} / {:.2}", p[0], p[1], p[2]), format!("CHUNK: {} {}", c[0], c[2]),
                format!("YAW: {:.1} PITCH: {:.1}", self.player.yaw.to_degrees().rem_euclid(360.0), self.player.pitch.to_degrees()), format!("LOOK: {look}"),
                format!("TRIS: {} CHUNKS: {}/{}", self.tris, vis.len(), self.mk.len()), format!("GROUND: {} FLY: {}", self.player.ground as u8, self.player.flying as u8), format!("TICKS: {} PERF: {}", self.ticks, lvl), format!("ATK: {} GRAB: {} DIG: {}", self.attack as u8, self.grab as u8, self.player.dig().map_or("-".to_string(), |n| n.to_string()))];
            let mut l = l.to_vec(); l.push(format!("GPU: {}", rc_gfx::short(&gfx.info(), 46)));
            bs.push(hud::debug(self.size.1, &l));
        } else if st.show_fps && !self.title {
            bs.push(hud::debug(self.size.1, &[format!("FPS: {:.0}", self.fps)]));
        }
        let fog = if under { [2.0, 32.0] } else if st.fog { let g = sky::gloom((self.world.time % 24000) as f32); [fend * (0.55 - 0.47 * g) * self.weather.sight() * (1.0 - 0.6 * self.weather.wet), fend * (1.0 - 0.45 * g) * self.weather.sight()] } else { [0.0, 0.0] };
        let time = (self.world.time % 24000) as f32 + self.alpha;
        let (dim, mut dome) = (self.weather.dim(), self.sky.get(e, time));
        for v in &mut dome.vertices { v.rgba = self.weather.tint_rgba(v.rgba) }
        self.weather.overcast(&mut dome, e, time);
        dome.hide = rc_gfx::SKY;
        bs.insert(0, dome);   // o céu vem primeiro (o GL adia p/ depois do terreno)
        let mut sun = [0.0; 3];
        let mut fx = 0.0;
        if st.shadows && gfx.wants_heights() {
            sun = sky::sun(time); sun[2] *= if under { 0.0 } else { dim };
            // volta a cada 20π s: todas as frequências das ondas são múltiplas de 0,1
            fx = ((self.world.time % 1_256_637) as f32 + self.alpha) / 20.0 % (20.0 * std::f32::consts::PI) + 0.001;
            self.send_heights(gfx, e)
        } else { self.hsent.clear(); self.grid.clear() }
        let mut lamps = rc_gfx::Lamps::default();
        if fx > 0.0 {
            lamps = self.grid.update(&self.world, &self.blocks, gfx, e);
            if !lamps.list.is_empty() {   // mobs e jogador barram a luz da tocha
                // passo das pernas: balança só quando anda
                let t = self.ticks as f32 + self.alpha;
                let step = |p: &Player| (t * 0.6).sin() * ((p.pos[0] - p.prev[0]).hypot(p.pos[2] - p.prev[2]) * 8.0).min(1.0) * 0.22;
                let body = |p: [f32; 3], yaw: f32, k: f32, kind: f32, sw: f32| [p[0], p[1], p[2], yaw, k, kind, sw];
                let mut bodies = vec![body(self.player.pos, self.player.yaw, 1.0, 0.0, step(&self.player))];
                bodies.extend(self.zombies.iter().map(|z| body(z.body.pos, z.body.yaw, 1.0, 0.0, step(&z.body))));
                bodies.extend(self.people.iter().map(|h| body(h.body.pos, h.body.yaw, h.scale(), 0.0, step(&h.body))));
                bodies.extend(self.chickens.iter().map(|c| if (3..=5).contains(&c.kind) { body(c.pos, c.yaw(), c.radius().1 / 1.2, 2.0, 0.0) } else { body(c.pos, c.yaw(), 1.0, 1.0, 0.0) }));
                lamps::nearest(&mut bodies, e, |b| [b[0], b[1], b[2]]);
                lamps.bodies = bodies;
            }
        }
        let weather = [self.weather.wet * (1.0 - self.snow_mix()), (self.weather.flash() as f32 / 12.0).min(1.0)];
        let mut list = DrawList { view_proj: vp, hand_proj: hand::hand_proj(&vph), batches: bs, fog, fog_rgb: if under { [0.05, 0.1, 0.3] } else { self.weather.tint(sky::fog_color(time, yaw)) }, day: sky::light(time) * dim, sun, fx, casters, lamps, weather };
        if !self.overlay.is_empty() {   // controles de toque: só neste quadro (não entram no cache do HUD)
            let mut b = rc_gfx::Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: rc_gfx::Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
            for &([x0, y0, x1, y1], c) in &self.overlay { hud::quad(&mut b, x0, y0, x1, y1, c) }
            list.batches.push(b);
        }
        self.tv_update();
        self.tv_upload(gfx);
        let tv = self.tv_batch().map(|b| {
            let i = list.batches.iter().position(|b| matches!(b.pipeline, rc_gfx::Pipeline::Hand | rc_gfx::Pipeline::Ui)).unwrap_or(list.batches.len());
            let n = b.len();
            list.batches.splice(i..i, b);
            i..i + n
        });
        if self.menu == 0 && self.phone.on && self.phone_k() > 0.5 {
            // com o celular aberto o visor substitui o HUD (que volta para a lista logo depois)
            let hud = list.batches.split_off(nworld);
            list.batches.push(self.phone.draw(self.size.0, self.size.1));
            self.tris = gfx.render(&list);
            list.batches.truncate(nworld);
            list.batches.extend(hud);
            if self.phone.shot { let dir = std::path::PathBuf::from("fotos"); self.phone.save(gfx.capture(), &dir) }
        } else {
            self.tris = gfx.render(&list);
        }
        if let Some(r) = tv { list.batches.drain(r); }
        if !self.overlay.is_empty() { list.batches.pop(); }
        list.batches.remove(0);   // céu: refeito a cada quadro
        let mut rest = list.batches.split_off(nworld);   // [HUD, contagens, ...]: HUD volta pro cache, o resto morre
        if rest.len() >= 2 { let h = rest.remove(0); let c = rest.remove(0); self.hudc = Some((hk, h, c)) }   // o corpo vai junto do mundo: o HUD é o primeiro
        // malhas que já estão na GPU não precisam da cópia na RAM: solta (o id fica; o backend desenha pelo buffer)
        let gone = |b: &mut Batch| if b.id != 0 && !b.vertices.is_empty() && gfx.resident(b.id) { b.vertices = Vec::new(); b.indices = Vec::new() };
        if let Some((_, h, c)) = &mut self.hudc { gone(h); gone(c) }
        for (c, mut b) in wk.into_iter().zip(list.batches.drain(wat_at..wat_at + wat_n)) { gone(&mut b); self.water.insert(c, b); }
        if let Some(i) = list.batches.iter().position(|b| cloud_id != 0 && b.id == cloud_id) { self.clouds = Some((ck, list.batches.remove(i))); }
        let mut it = list.batches.into_iter();
        for i in vis { let mut b = it.next().unwrap(); gone(&mut b); self.meshes[i] = b }
        for k in rkeys { let mut b = it.next().unwrap(); gone(&mut b); self.reg.insert(k, b); }
        if !self.dead.is_empty() { gfx.forget(&self.dead); self.dead.clear() }
    }

    /// Escolhe o clima (menu, superfície, caverna = 3+ blocos de rocha/terra acima) e avança a música.
    /// Posição do bloco mirado em relação ao jogador, para o som vir do lugar certo.
    fn heard(&self) -> Option<([f32; 3], [f32; 3], f32)> {
        let p = &self.player;
        p.target(&self.world).map(|h| ([h.pos.x as f32 + 0.5, h.pos.y as f32 + 0.5, h.pos.z as f32 + 0.5], [p.pos[0], p.pos[1] + p.eye_h(), p.pos[2]], p.yaw))
    }
    fn music_tick(&mut self) {
        let p = self.player.pos;
        let (x, y, z) = (p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32);
        let roof = || (y + 2..y + 48).filter(|&h| !matches!(rc_world::block::like(self.world.get(rc_core::BlockPos::new(x, h, z))), rc_world::block::AIR | rc_world::block::LEAVES | rc_world::block::LOG)).count() >= 3;
        let mood = if self.title { music::Mood::Menu } else if roof() { music::Mood::Cave } else { music::Mood::Game };
        if let Some(m) = &mut self.music { m.tick(mood, rc_core::settings::get().music) }
    }

    pub fn run(&mut self, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) {
        let mut st = self.start(p, gfx);
        while self.step(&mut st, p, gfx) {}
    }
    /// Prepara o laço; o navegador chama `step` a cada quadro.
    pub fn start(&mut self, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) -> Loop {
        self.os_cursor = p.has_cursor(); self.title = true;
        self.music = music::Music::open();
        self.sounds = sound::Sounds::open();   // só no jogo de verdade (testes ficam mudos)
        let lost = false;   // perdeu o foco com a câmera ligada: só volta a prender no clique
        let separate = SPAWN.get().is_some();
        if DIRECT.load(std::sync::atomic::Ordering::Relaxed) { self.menu = menu::MAIN } else { self.open_launcher() }
        self.cur = (self.size.0 as f32 / 2.0, self.size.1 as f32 / 2.0);
        // o jogo aberto pelo launcher começa sempre em tela cheia (F11 sai)
        let direct = DIRECT.load(std::sync::atomic::Ordering::Relaxed);
        if !separate && (direct || rc_core::settings::get().fullscreen) && std::env::var_os("RC_DIVIDIR").is_none() { self.fs = true; p.fullscreen(true) }   // começa em tela cheia (Options)
        self.split_boot(p);
        let (last, acc) = (p.now(), 0.0);
        let fr = (p.now(), 0u32);
        // RC_SCALE=N (1..4): renderiza em 1/N da janela e amplia (nearest) ao apresentar; padrão 1 = imagem idêntica
        let sc: u32 = if gfx.native_present() { 1 } else { rc_core::settings::get().scale as u32 };
        let up: Vec<u32> = vec![];
        // suavização de tempo de quadro (estilo "Smooth FPS"): relógio virtual avança pela média aparada dos últimos quadros,
        // então tick/interpolação andam em ritmo constante mesmo com tempo de render irregular (janela grande/tela cheia)
        let (tcpu, tswap) = (0.0f64, 0.0f64);
        let (hist, hi, vt) = ([0.0f64; 16], 0usize, p.now());
        let saved_at = p.now();
        Loop { lost, last, acc, fr, sc, up, tcpu, tswap, hist, hi, vt, saved_at }
    }
    /// Um quadro. `false` = o jogo pediu para sair (já salvo).
    pub fn step(&mut self, st: &mut Loop, p: &mut dyn Platform, gfx: &mut dyn rc_gfx::Backend) -> bool {
        let Loop { mut lost, mut last, mut acc, mut fr, sc, mut up, mut tcpu, mut tswap, mut hist, mut hi, mut vt, mut saved_at } = std::mem::take(st);
            if self.menu == 0 && !self.title { if let Some(t) = NOTICE.try_lock().ok().and_then(|mut n| n.take()) { self.print(0xFFFF_55FF, t) } }
            let mut evs = p.poll();
            if let Some(s) = p.gamepad().filter(|_| !launcher::running()) {   // o controle é do jogo aberto
                let keys = self.binds().0;
                let cur = (self.cur.0 * sc as f32, self.cur.1 * sc as f32);
                let size = (self.size.0 * sc, self.size.1 * sc);
                let play = self.camera_on();
                evs.extend(self.pad.events(s, play, keys, cur, size, ((p.now() - last) as f32).min(0.05)));
            }
            for e in evs {
                let e = match e {   // coordenadas internas (RC_SCALE)
                    Event::Resize { w, h } => Event::Resize { w: (w / sc).max(1), h: (h / sc).max(1) },
                    Event::MousePos { x, y } => Event::MousePos { x: x / sc as f32, y: y / sc as f32 },
                    e => e,
                };
                if let Event::Resize { w, h } = e { if w > 0 && h > 0 { gfx.resize(w, h) } }
                match e {   // F11 alterna tela cheia; ESC solta o mouse; clique esquerdo captura de novo
                    Event::Key { code: 122, down: true } if SPAWN.get().is_none() => { self.fs = !self.fs; p.fullscreen(self.fs); let mut s = rc_core::settings::get(); s.fullscreen = self.fs; rc_core::settings::set(s); continue }
                    Event::Key { code: 27, down: true } => { self.esc(); continue }
                    Event::Button { down: true, .. } if lost => { lost = false; if self.camera_on() { continue } }
                    Event::Focus(false) => lost = true,
                    Event::Focus(true) => fr = (p.now(), 0),   // não mede FPS com os quadros lentos
                    _ => {}
                }
                if self.handle(e) { self.split.close(); self.save(); return false }
            }
            if let Some(f) = self.acts.0.take() { self.fs = f; p.fullscreen(f) }
            self.split_tick(p);
            let want = self.camera_on() && !lost && !self.split.second;   // o jogador 2 não prende o mouse   // mouse preso só com a câmera ligada
            if want != self.grab { self.grab = want; p.grab(want) }
            let now = p.now(); let raw = (now - last).min(0.25); last = now;   // clamp evita "espiral da morte"
            self.frames.add(raw); hist[hi] = raw; hi = (hi + 1) % hist.len();
            let mut srt = hist; srt.sort_by(|a, b| a.total_cmp(b));
            let smooth = if srt[0] > 0.0 { srt[3..13].iter().sum::<f64>() / 10.0 } else { raw };   // média aparada (descarta 3 menores e 3 maiores)
            let err = now - vt;
            let step = if err.abs() > 0.1 || raw > 4.0 * smooth { vt = now; raw } else { vt += smooth + err * 0.08; smooth + err * 0.08 };   // trava no relógio real: hitch grande = ressincroniza
            acc += step.clamp(0.0, 0.25);
            while acc >= TICK_SECS { if self.runs() { self.tick() } else if !self.title { self.stream() } self.music_tick(); acc -= TICK_SECS }   // menu pausa o jogo, não o carregamento
            let dt = (raw as f32).min(0.05);   // engasgo ao criar o mundo não pula a animação
            self.clock += dt;
            if self.loading {
                if self.intro == 0.0 { if let Some(s) = &self.sounds { s.moon_break() } }   // som junto do 1º quadro
                self.intro += dt
            }
            self.net_tick();
            self.launcher_tick();
            if self.runs() { self.alpha = (acc / TICK_SECS) as f32 }   // pausado: interpolação congelada (senão o boneco treme)
            if p.surface_changed() { gfx.new_surface(&mut |i, g| p.vk_surface(i, g)) }
            let k = 1.0 / sc as f32;
            self.overlay = p.overlay().into_iter().map(|(r, c)| (r.map(|v| v * k), c)).collect();
            self.frame(gfx);
            if now - saved_at >= 30.0 { saved_at = now; self.autosave() }
            fr.1 += 1; if now - fr.0 >= 0.5 {
                self.frames.close();
                self.fps = fr.1 as f32 / (now - fr.0) as f32; fr = (now, 0);
                if std::env::var_os("RC_FPS").is_some() { let n = 1000.0 / (self.fps as f64 * 0.5).max(1.0); println!("FPS: {:.0} | CPU: {:.1} ms | SWAP: {:.1} ms | TRIS: {}", self.fps, tcpu * n, tswap * n, self.tris) }
                (tcpu, tswap) = (0.0, 0.0);
                let s = rc_core::settings::get();
                let lvl = if s.auto && self.grab && self.menu == 0 && self.ticks > 100 { self.gov.update(self.fps, if s.fps == 0 { 60.0 } else { (s.fps as f32).min(60.0) }, now) } else { self.gov.lvl };
                rc_core::settings::set_perf(if s.auto { lvl } else { 0 });
            }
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
            if launcher::idle(self.clock) { std::thread::sleep(Duration::from_millis(100)) }
            let t = p.now(); tcpu += t - now;
            p.present();
            tswap += p.now() - t;
            if cfg!(not(target_arch = "wasm32")) && !self.grab { std::thread::sleep(Duration::from_millis(16)) }   // pausado (ESC): ~60 FPS, sem gastar CPU à toa
            if let Some(c) = Some(self.fps_cap() as f64).filter(|&c| c > 0.0) { let el = p.now() - now; if cfg!(not(target_arch = "wasm32")) && el < 1.0 / c { std::thread::sleep(std::time::Duration::from_secs_f64(1.0 / c - el)) } }
        *st = Loop { lost, last, acc, fr, sc, up, tcpu, tswap, hist, hi, vt, saved_at };
        true
    }
}

/// Maior distância (até 4) da câmera de 3ª pessoa antes do 1º ponto bloqueado.
/// Duração da troca de câmera, em ticks (0,35 s).
const CAM_TICKS: f32 = 12.0;
/// Distância da câmera abaixo da qual o próprio corpo fica meio transparente.
const GHOST_DIST: f32 = 1.7;

#[derive(Clone, Copy)]
struct CamT { view: u8, start: f32, from: [f32; 3], now: [f32; 3] }
impl Default for CamT { fn default() -> Self { Self { view: 0, start: -100.0, from: [0.0, 1.0, 0.0], now: [0.0, 1.0, 0.0] } } }

pub fn camera_reach(blocked: impl Fn(f32) -> bool) -> f32 {
    let mut free = 0.0;
    for i in 1..=40 {
        let k = i as f32 * 0.1;
        if blocked(k) {
            let mut b = k;
            for _ in 0..8 { let m = (free + b) * 0.5; if blocked(m) { b = m } else { free = m } }
            return free;
        }
        free = k;
    }
    free
}

/// Gente e bicho além de 64 blocos (na horizontal) não são montados nem desenhados.
pub fn too_far(a: [f32; 3], b: [f32; 3]) -> bool { (a[0] - b[0]).powi(2) + (a[2] - b[2]).powi(2) > 64.0 * 64.0 }

/// Como o tick aleatório do vanilla: 3 sorteios por seção, a até 4 chunks do jogador (y 48..128).
/// Água a até 4 blocos, no nível do solo ou da planta.
pub fn irrigated(w: &World, p: rc_core::BlockPos) -> bool {
    (-4..=4).any(|x| (-4..=4).any(|z| (-1..=0).any(|y| w.get(rc_core::BlockPos::new(p.x + x, p.y + y, p.z + z)) == rc_world::block::WATER)))
}
pub fn grow_crops(w: &mut World, at: [f32; 3], tick: u64) {
    use rc_world::block::{is_crop, is_ripe};
    let (cx, cz) = ((at[0] as i32) >> 4, (at[2] as i32) >> 4);
    let mut r = tick.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for x in cx - 4..=cx + 4 { for z in cz - 4..=cz + 4 { for s in 3..8 { for _ in 0..3 {
        r ^= r << 13; r ^= r >> 7; r ^= r << 17;
        let p = rc_core::BlockPos::new(x * 16 + (r & 15) as i32, s * 16 + (r >> 4 & 15) as i32, z * 16 + (r >> 8 & 15) as i32);
        let id = w.get(p);
        if rc_world::block::is_sapling(id) && r >> 41 & 7 == 0 { worldedit::grow_sapling(w, p); }
        if id == rc_world::block::CANE { machine::grow_cane(w, p) }
        // irrigada cresce sempre que sorteada; seca, só metade das vezes
        if is_crop(id) && !is_ripe(id) && (r >> 40 & 1 == 0 || irrigated(w, p) || w.get(rc_core::BlockPos::new(p.x, p.y - 1, p.z)) == rc_world::block::FARMLAND || w.wheat_field(p.x, p.z)) { w.set(p, id + 1) }
    } } } }
}

#[derive(Default)]
pub struct Loop { lost: bool, last: f64, acc: f64, fr: (f64, u32), sc: u32, up: Vec<u32>, tcpu: f64, tswap: f64, hist: [f64; 16], hi: usize, vt: f64, saved_at: f64 }

#[cfg(test)]
mod camera_testes {
    use super::*;
    #[test] fn f5_faz_transicao() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        (g.player.pos, g.player.prev, g.player.cam) = ([0.5, 10.0, 0.5], [0.5, 10.0, 0.5], [0.5, 10.0, 0.5]);
        let eye = g.camera().0;
        g.view = 1;
        assert!((g.camera().0[2] - eye[2]).abs() < 0.1, "começa no olho");
        g.ticks += 3;
        let meio = g.camera().0[2];
        g.ticks += 10;
        let fim = g.camera().0[2];
        assert!(fim < meio && meio < eye[2], "{fim} {meio}");
    }
}

#[cfg(test)]
mod conforto_testes {
    use super::*;
    #[test] fn mao_se_reabastece() {
        let mut g = Game::new(&[]);
        let st = inv::Stack { id: rc_world::block::DIRT, n: 1, wear: 0 };
        (g.player.hotbar.inv.s[0], g.player.hotbar.inv.s[20]) = (st, st);
        g.player.hotbar.select(0);
        g.refill_hand();
        g.player.hotbar.inv.take_one(0);
        g.refill_hand();
        assert!(g.player.hotbar.inv.s[0].n == 1 && g.player.hotbar.inv.s[20].is_empty());
    }
}

#[cfg(test)]
mod colisao_testes {
    use super::*;
    #[test] fn jogador_nao_atravessa_boi() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        g.chickens = vec![chicken::Chicken::of(3, [0.5, 4.0, 0.5], 1)];
        g.player.pos = [0.6, 4.0, 0.5];
        g.collide_animals();
        assert!((g.player.pos[0] - 0.5).abs() >= 0.6, "{:?}", g.player.pos);
    }
}

#[cfg(test)]
mod off_tests {
    #[test]
    fn segunda_mao_salva() {
        let mut i = crate::inv::Inventory::default();
        i.off = crate::inv::Stack { id: rc_world::block::TORCH, n: 5, wear: 0 };
        let v = crate::inv::Inventory::from_text(&i.to_text(), |_| true);
        assert_eq!((v.off.id, v.off.n), (rc_world::block::TORCH, 5));
        assert!(rc_world::block::emits(v.off.id) > 0);
    }
}
