//! Telas de mundos e multiplayer no estilo vanilla: lista, criar, excluir, servidores, conexão direta.
use crate::menu::{self, Btn};
use crate::net::{self, Finder, Net, UI};
use crate::{hud::put_text, hud::quad, hud::ring, hud::SELECTED, hud::SLOT, Game, SEED};
use rc_gfx::Batch;
use std::net::ToSocketAddrs;
use std::path::{Path, PathBuf};

pub const ROWS: usize = 5;
/// Mundos em `root`: a pasta antiga `world/` e `saves/<nome>/`, o mais recente primeiro.
pub fn worlds(root: &Path) -> Vec<(String, PathBuf, u32)> {
    let mut dirs = vec![root.join("world")];
    if let Ok(rd) = std::fs::read_dir(root.join("saves")) { dirs.extend(rd.flatten().map(|e| e.path())) }
    let mut v: Vec<_> = dirs.into_iter().filter_map(|d| {
        let t = std::fs::metadata(d.join("level.dat")).ok()?.modified().ok()?;
        Some((t, d.file_name()?.to_string_lossy().into_owned(), rc_world::save::read_seed(&d)?, d))
    }).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0));
    v.into_iter().map(|(_, n, s, d)| (n, d, s)).collect()
}
/// Copia o mundo para `into/<nome>` (sem sobrescrever cópia anterior).
fn backup(from: &Path, into: &Path, name: &str) -> std::io::Result<()> {
    fn tree(from: &Path, to: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(to)?;
        for e in std::fs::read_dir(from)? {
            let e = e?;
            if e.file_type()?.is_dir() { tree(&e.path(), &to.join(e.file_name()))? } else { std::fs::copy(e.path(), to.join(e.file_name()))?; }
        }
        Ok(())
    }
    let (mut to, mut n) = (into.join(name), 2);
    while to.exists() { to = into.join(format!("{name} {n}")); n += 1 }
    tree(from, &to)
}
/// Semente digitada: número direto, texto vira hash, vazio = relógio.
fn seed_of(t: &str) -> u32 {
    let t = t.trim();
    if t.is_empty() { return std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(SEED, |d| d.as_nanos() as u32) }
    t.parse().unwrap_or_else(|_| t.bytes().fold(0u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)))
}

/// Botões das telas deste arquivo; `b(id, x, y, largura, rótulo)` usa a grade lógica 320x240.
pub(crate) fn buttons(m: u8, b: &dyn Fn(usize, f32, f32, f32, String) -> Btn) -> Vec<Btn> {
    let u = UI.lock().unwrap();
    let t = |id, x, y, w, l: &str| b(id, x, y, w, l.to_string());
    let field = |id, y, i: usize, hint: &str| { let v = &u.field[i]; let l = if u.focus == i { String::new() } else if v.is_empty() { hint.into() } else { v.to_string() }; b(id, 60.0, y, 200.0, l) };
    let row = |i: usize, name: &str, sub: String| b(menu::WORLD + i, 30.0, 26.0 + 29.0 * (i - u.scroll) as f32, 260.0, format!("{name}\n{sub}"));
    match m {
        menu::WORLDS => {
            let mut v = vec![t(menu::PLAY, 5.0, 184.0, 150.0, "Jogar mundo selecionado"), t(menu::CREATE_NEW, 165.0, 184.0, 150.0, "Criar novo mundo"),
                t(menu::DELETE_ASK, 5.0, 208.0, 150.0, "Excluir"), t(menu::DONE, 165.0, 208.0, 150.0, "Cancelar")];
            v.extend(u.worlds.iter().enumerate().skip(u.scroll).take(ROWS).map(|(i, w)| row(i, &w.0, if rc_world::World::is_flat(w.2) { "Mundo plano".into() } else { format!("Semente {}", w.2) })));
            v
        }
        menu::MULTIPLAYER => {
            let port = if u.focus == 3 { String::new() } else if u.port.is_empty() { "Porta: 25565".into() } else { format!("Porta: {}", u.port) };
            let mut v = vec![t(menu::JOIN, 5.0, 184.0, 150.0, "Entrar no servidor"), t(menu::DIRECT_OPEN, 165.0, 184.0, 150.0, "Conexão direta"),
                b(menu::PORT, 5.0, 208.0, 100.0, port), t(menu::REFRESH, 110.0, 208.0, 100.0, "Atualizar"), t(menu::DONE, 215.0, 208.0, 100.0, "Cancelar")];
            v.extend(u.found.iter().enumerate().skip(u.scroll).take(ROWS).map(|(i, f)| row(i, &f.0, f.1.to_string())));
            v
        }
        menu::CREATE => vec![field(menu::FIELD, 70.0, 0, "Novo mundo"), field(menu::FIELD + 1, 120.0, 1, "(aleatória)"),
            t(menu::MODE, 5.0, 146.0, 150.0, if u.creative { "Modo: Criativo" } else { "Modo: Sobrevivência" }), t(menu::FLAT, 165.0, 146.0, 150.0, if u.flat { "Mundo: Plano" } else { "Mundo: Normal" }),
            t(menu::CREATE_OK, 5.0, 208.0, 150.0, "Criar novo mundo"), t(menu::DONE, 165.0, 208.0, 150.0, "Cancelar")],
        menu::DIRECT => {
            let port = if u.focus == 3 { String::new() } else if u.port.is_empty() { "25565".into() } else { u.port.to_string() };
            vec![field(menu::FIELD + 2, 70.0, 2, ""), b(menu::PORT, 60.0, 120.0, 200.0, port), t(menu::DIRECT_OK, 5.0, 208.0, 150.0, "Entrar no servidor"), t(menu::DONE, 165.0, 208.0, 150.0, "Cancelar")]
        }
        menu::CONVERT => vec![t(menu::CONVERT_COPY, 60.0, 156.0, 200.0, "Fazer cópia e converter"), t(menu::CONVERT_OK, 60.0, 180.0, 200.0, "Já tenho cópia: converter"), t(menu::DONE, 60.0, 204.0, 200.0, "Cancelar")],
        _ => vec![t(menu::DELETE_OK, 5.0, 144.0, 150.0, "Excluir"), t(menu::DONE, 165.0, 144.0, 150.0, "Cancelar")],
    }
}
/// Botões que só valem com um item selecionado aparecem apagados.
pub(crate) fn disabled(id: usize) -> bool { matches!(id, menu::PLAY | menu::DELETE_ASK | menu::JOIN) && UI.lock().unwrap().sel.is_none() }
/// Item de lista: "slot" da hotbar com uma luazinha + nome e detalhe; o selecionado ganha a borda clara.
pub(crate) fn row(b: &mut Batch, k: &Btn, hov: bool, s: f32) {
    let sel = UI.lock().unwrap().sel == Some(k.id - menu::WORLD);
    let (x1, y1) = (k.x + k.w, k.y + 27.0 * s);
    quad(b, k.x, k.y, x1, y1, if sel { 0xFFFFFF20 } else if hov { 0xFFFFFF10 } else { SLOT });
    if sel || hov { ring(b, k.x, k.y, k.w, 27.0 * s, s, if sel { SELECTED } else { 0xFFFFFF50 }) }
    quad(b, k.x + 3.0 * s, k.y + 3.0 * s, k.x + 24.0 * s, k.y + 24.0 * s, SLOT);
    crate::title::moon(b, k.x + 13.5 * s, k.y + 13.5 * s, 6.0 * s, if sel { 0.45 } else { 0.0 }, if sel { 0.8 } else { 0.0 }, 1.0, 0.0);
    let (name, sub) = k.label.split_once('\n').unwrap_or((&k.label, ""));
    put_text(b, k.x + 29.0 * s, k.y + 4.0 * s, s, name, 0xFFFFFFFF);
    put_text(b, k.x + 29.0 * s, k.y + 16.0 * s, s, sub, 0x9C9CB0FF);
}
/// Campo com foco: o botão fica sem rótulo e o texto (com seleção e cursor) vai por cima.
pub(crate) fn field_overlay(b: &mut Batch, m: u8, k: &Btn, s: f32, caret: bool) {
    let u = UI.lock().unwrap();
    let id = match (m, u.focus) { (menu::CREATE | menu::DIRECT, f @ 0..=2) => menu::FIELD + f, (menu::MULTIPLAYER | menu::DIRECT, 3) => menu::PORT, _ => return };
    if k.id != id { return }
    let (mut x, y) = (k.x + 4.0 * s, k.y + 6.0 * s);
    if m == menu::MULTIPLAYER { put_text(b, x, y, s, "Porta: ", 0xD8D8E0FF); x += (crate::font::width("Porta: ") + 1.0) * s }
    let t = if u.focus == 3 { &u.port } else { &u.field[u.focus] };
    t.draw(b, x, y, s, k.x + k.w - 4.0 * s - x, 0xFFFFFFFF, caret);
}
/// Textos soltos (rótulos de campo e avisos): (y lógico, texto).
pub(crate) fn texts(m: u8) -> Vec<(f32, String)> {
    let u = UI.lock().unwrap();
    let msg = |y: f32, empty: &str, n: usize| if !u.msg.is_empty() { vec![(y, u.msg.clone())] } else if n == 0 { vec![(90.0, empty.into())] } else { vec![] };
    match m {
        menu::WORLDS => msg(172.0, "Nenhum mundo salvo", u.worlds.len()),
        menu::MULTIPLAYER => msg(172.0, "Procurando mundos na rede...", u.found.len()),
        menu::CREATE => vec![(58.0, "Nome do mundo".into()), (108.0, "Semente".into()), (172.0, u.msg.clone())],
        menu::DIRECT => vec![(58.0, "Endereço do servidor".into()), (108.0, "Porta".into()), (170.0, u.msg.clone())],
        menu::CONVERT => vec![(58.0, "Este mundo usa o formato antigo.".into()), (74.0, "Ele será convertido para um mais rápido.".into()),
            (96.0, "FAÇA UMA CÓPIA DO MUNDO antes.".into()), (112.0, "Versões antigas do jogo não abrem".into()), (124.0, "o mundo convertido.".into()), (140.0, u.msg.clone())],
        _ => { let n = u.sel.and_then(|i| u.worlds.get(i)).map_or("", |w| w.0.as_str()); vec![(80.0, format!("Excluir o mundo '{n}'?")), (96.0, "Isso não pode ser desfeito.".into())] }
    }
}

impl Game {
    /// Troca de tela limpando seleção, rolagem e aviso.
    pub(crate) fn open_screen(&mut self, m: u8) {
        self.menu = m;
        let list = if m == menu::WORLDS { self.root.as_deref().map(worlds) } else { None };
        let mut u = UI.lock().unwrap();
        if let Some(l) = list { u.worlds = l }
        if m != menu::DELETE && m != menu::CONVERT { u.sel = None; u.scroll = 0; u.msg.clear() }
        u.focus = match m { menu::CREATE => 0, menu::DIRECT => 2, _ => 9 };
        if m == menu::CREATE { u.field[0].clear(); u.field[1].clear(); u.creative = false; u.flat = false; }
    }
    /// Teclado, roda do mouse e Enter nas telas de lista/texto.
    pub(crate) fn screen_input(&mut self, e: rc_platform::Event) {
        use rc_platform::Event;
        let m = self.menu;
        if m == menu::DEAD { return }
        match e {
            Event::Scroll(d) => { let mut u = UI.lock().unwrap(); let n = if m == menu::WORLDS { u.worlds.len() } else { u.found.len() }; u.scroll = (u.scroll as i32 - d).clamp(0, n.saturating_sub(ROWS) as i32) as usize }
            Event::Key { code: 13, down: true } => { let id = match m { menu::WORLDS => menu::PLAY, menu::CREATE => menu::CREATE_OK, menu::DIRECT => menu::DIRECT_OK, menu::MULTIPLAYER => menu::JOIN, _ => return }; self.menu_click(id); }
            Event::Key { code: 9, down: true } => { let mut u = UI.lock().unwrap(); u.focus = match (m, u.focus) { (menu::CREATE, 0) => 1, (menu::CREATE, _) => 0, (menu::DIRECT, 2) => 3, (menu::DIRECT, _) => 2, (_, f) => f } }
            Event::Key { code, down: true } => {
                let (shift, ctrl) = (self.keys[16], self.keys[17]);
                let mut u = UI.lock().unwrap();
                let f = u.focus;
                if f > 3 { return }
                let c = match code {
                    48..=57 => Some(code as u8 as char),
                    65..=90 if f != 3 => Some(if shift { code as u8 as char } else { (code as u8).to_ascii_lowercase() as char }),
                    32 if f < 2 => Some(' '),
                    110 | 188 | 190 if f == 2 => Some('.'),
                    _ => None,
                };
                let max = [16, 20, 40, 5][f];
                let t = if f == 3 { &mut u.port } else { &mut u.field[f] };
                match c { Some(c) if !ctrl => t.insert(c.encode_utf8(&mut [0; 4]), max), _ => { t.input(e, shift, ctrl, max, |c| match f { 3 => c.is_ascii_digit(), 2 => c.is_ascii_alphanumeric() || ".-:".contains(c), _ => true }); } }
            }
            _ => {}
        }
    }
    /// Clique nas telas do menu; devolve true para sair do jogo.
    pub fn menu_click(&mut self, id: usize) -> bool {
        match id {
            menu::SINGLE => self.open_screen(menu::WORLDS),
            menu::RESPAWN => self.respawn(),
            menu::MULTI => { self.open_screen(menu::MULTIPLAYER); self.search() }
            menu::OPTS => self.menu = menu::OPTIONS,
            menu::QUIT => return true,
            menu::TO_TITLE => self.to_title(),
            menu::DONE => self.esc(),
            menu::REFRESH => { self.open_screen(menu::MULTIPLAYER); self.search() }
            menu::CREATE_NEW => self.open_screen(menu::CREATE),
            menu::DIRECT_OPEN => { self.finder = None; self.open_screen(menu::DIRECT) }
            menu::PORT => UI.lock().unwrap().focus = 3,
            i if (menu::FIELD..menu::FIELD + 3).contains(&i) => UI.lock().unwrap().focus = i - menu::FIELD,
            menu::PLAY => {
                let w = { let u = UI.lock().unwrap(); u.sel.and_then(|i| u.worlds.get(i).cloned()) };
                if let Some((_, dir, seed)) = w {
                    if rc_world::save::needs_conversion(&dir) { UI.lock().unwrap().msg.clear(); self.menu = menu::CONVERT }
                    else { self.start_world(Some(dir), seed) }
                }
            }
            menu::CONVERT_COPY | menu::CONVERT_OK => {
                let w = { let u = UI.lock().unwrap(); u.sel.and_then(|i| u.worlds.get(i).cloned()) };
                let Some((name, dir, seed)) = w else { return false };
                let copied = match (&self.root, id == menu::CONVERT_COPY) { (Some(root), true) => backup(&dir, &root.join("copias"), &name), _ => Ok(()) };
                match copied.and_then(|_| rc_world::save::convert(&dir)) {
                    Ok(()) => self.start_world(Some(dir), seed),
                    Err(e) => UI.lock().unwrap().msg = format!("falhou: {e}"),
                }
            }
            menu::MODE => { let mut u = UI.lock().unwrap(); u.creative = !u.creative }
            menu::FLAT => { let mut u = UI.lock().unwrap(); u.flat = !u.flat }
            menu::CREATE_OK => self.create_world(),
            menu::DELETE_ASK => if UI.lock().unwrap().sel.is_some() { self.menu = menu::DELETE },
            menu::DELETE_OK => {
                let dir = { let u = UI.lock().unwrap(); u.sel.and_then(|i| u.worlds.get(i)).map(|w| w.1.clone()) };
                let r = dir.map(std::fs::remove_dir_all);
                self.open_screen(menu::WORLDS);
                if let Some(Err(e)) = r { UI.lock().unwrap().msg = format!("falha ao excluir: {e}") }
            }
            menu::JOIN => { let a = { let u = UI.lock().unwrap(); u.sel.and_then(|i| u.found.get(i)).map(|f| f.1) }; if let Some(a) = a { self.join(Net::join(a)) } }
            menu::DIRECT_OK => {
                let host = UI.lock().unwrap().field[2].to_string();
                match net::port().and_then(|p| (host.as_str(), p).to_socket_addrs().ok()).and_then(|mut a| a.find(|a| a.is_ipv4())) {
                    Some(a) if !host.is_empty() => self.join(Net::join(a)),
                    _ => UI.lock().unwrap().msg = "endereço ou porta inválidos".into(),
                }
            }
            menu::LAN => match net::port().ok_or_else(|| "porta inválida".to_string()).and_then(|p| Net::host(p).map(|n| (n, p)).map_err(|e| e.to_string())) {
                Ok((mut n, p)) => {
                    #[allow(unused_mut)] let mut msg = format!("Aberto na porta {p}");
                    // quem não tem o jogo entra pelo navegador, servido por este aparelho
                    #[cfg(not(target_arch = "wasm32"))]
                    match crate::webhost::start(p) {
                        Ok(w) => { msg = format!("LAN {p} - navegador: {}", w.url); n.web = Some(w) }
                        Err(e) => msg = format!("Porta {p} (sem web: {e})"),
                    }
                    println!("{msg}");
                    self.net = Some(n); let mut u = UI.lock().unwrap(); u.lan = true; u.msg = msg
                }
                Err(e) => UI.lock().unwrap().msg = e,
            },
            i if i >= menu::WORLD => {
                let i = i - menu::WORLD;
                let again = { let mut u = UI.lock().unwrap(); let a = u.sel == Some(i); u.sel = Some(i); a };
                if again { return self.menu_click(if self.menu == menu::WORLDS { menu::PLAY } else { menu::JOIN }) }   // 2º clique entra
            }
            _ => {}
        }
        false
    }
    /// Pausa → menu principal: salva, encerra a rede e descarta o mundo.
    fn to_title(&mut self) {
        if self.net.as_ref().is_some_and(|n| !n.is_host()) { self.save_guest() } else { self.save() }
        if self.split.on() { self.split.ask = true }   // o `split_tick` fecha a 2ª janela
        self.net = None; self.finder = None; self.tv = Default::default();
        { let mut u = UI.lock().unwrap(); u.lan = false; u.msg.clear() }
        self.loading = false;
        self.reset_world(SEED);
        self.menu = menu::MAIN; self.title = true;
    }
    fn create_world(&mut self) {
        let Some(root) = self.root.clone() else { return };
        let (name, seed, creative) = { let u = UI.lock().unwrap(); (u.field[0].trim().to_string(), rc_world::World::typed_seed(seed_of(&u.field[1]), u.flat), u.creative) };
        let base = if name.is_empty() { "Novo mundo".to_string() } else { name };
        let mut dir = root.join("saves").join(&base);
        let mut n = 2;
        while dir.exists() { dir = root.join("saves").join(format!("{base} {n}")); n += 1 }
        if let Err(e) = std::fs::create_dir_all(&dir) { UI.lock().unwrap().msg = format!("falha ao criar: {e}"); return }
        let first = self.title;
        self.start_world(Some(dir), seed);
        if first { self.intro = 0.0 }
        self.player.creative = creative;
        self.save();   // já aparece na lista mesmo sem edições
    }
    /// Sai do menu para um mundo novo em folha (`dir` = None: convidado, nunca grava).
    fn start_world(&mut self, dir: Option<PathBuf>, seed: u32) {
        self.intro = crate::title::BREAK;   // sem a lua se partindo; só `create_world` a mostra
        self.loading = self.title;   // só na janela: sem quadros (testes, sem tela) abre direto
        self.reset_world(seed);
        if let Some(d) = dir { self.open_save(d) }
        self.finder = None; self.menu = 0; self.title = false;
    }
    pub(crate) fn join(&mut self, r: std::io::Result<Net>) {
        match r {
            Ok(n) => { self.start_world(None, SEED); self.net = Some(n); UI.lock().unwrap().lan = true }   // a semente do anfitrião chega em seguida
            Err(e) => UI.lock().unwrap().msg = e.to_string(),
        }
    }
    fn search(&mut self) {
        UI.lock().unwrap().found.clear();
        self.finder = net::port().and_then(|p| Finder::new(p).ok());
    }
}

#[cfg(test)]
mod testes_criar {
    use super::*;
    #[test] fn cria_mundo_plano_criativo_e_reabre_igual() {
        let root = std::env::temp_dir().join(format!("rc-criar-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mut g = Game::new(&[]);
        g.root = Some(root.clone());
        g.open_screen(menu::CREATE);
        g.menu_click(menu::MODE);
        g.menu_click(menu::FLAT);
        g.menu_click(menu::CREATE_OK);
        let seed = g.seed;
        assert!(rc_world::World::is_flat(seed) && g.player.creative && g.player.pos[1] == 4.0, "{:?}", g.player.pos);
        let (_, dir, saved) = worlds(&root).remove(0);
        assert_eq!(saved, seed);
        let mut h = Game::new(&[]);
        h.reset_world(saved);
        h.open_save(dir);
        assert!(h.player.creative);
        assert_eq!(h.world.get(rc_core::BlockPos::new(5, 3, 5)), rc_world::block::GRASS);
        assert_eq!(h.world.get(rc_core::BlockPos::new(5, 4, 5)), 0);
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod menu_principal {
    #[test] fn volta_ao_titulo_sem_mundo_aberto() {
        let mut g = crate::Game::new(&[]);
        g.menu_click(crate::menu::TO_TITLE);
        assert!(g.title && g.menu == crate::menu::MAIN && g.net.is_none() && g.save_path.is_none());
    }
}
