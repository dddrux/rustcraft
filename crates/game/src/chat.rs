//! Chat e comandos no formato do 1.12.2 (só o que o jogo suporta).
use crate::{hud, inv::Stack, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_platform::Event;

#[derive(Default)]
pub struct Chat { pub open: bool, input: crate::edit::Field, lines: Vec<(u64, u32, String)>, sent: Vec<String>, at: usize, tab: Option<Tab> }
/// Tab em andamento: texto antes da palavra, candidatos, qual está e o que ficou na caixa.
struct Tab { head: String, list: Vec<String>, k: usize, shown: String }

const WHITE: u32 = 0xFFFF_FFFF; const RED: u32 = 0xFF55_55FF; const GRAY: u32 = 0xAAAA_AAFF;
const CMDS: [(&str, &str); 33] = [("/tree", "//tree <carvalho|salgueiro|palmeira|ipe|baoba>"), ("/pos1", "//pos1"), ("/pos2", "//pos2"), ("/set", "//set <bloco>"), ("/replace", "//replace <de> <para>"), ("/walls", "//walls <bloco>"), ("/copy", "//copy"), ("/paste", "//paste"), ("/stack", "//stack <vezes>"), ("/undo", "//undo"), ("summon", "/summon <criatura> [x y z]"), ("kick", "/kick <jogador> [motivo]"), ("ban", "/ban <jogador> [motivo]"), ("pardon", "/pardon <jogador>"), ("list", "/list"), ("gamemode", "/gamemode <survival|creative>"), ("clear", "/clear [player]"), ("fill", "/fill <x1> <y1> <z1> <x2> <y2> <z2> <block>"), ("give", "/give <player> <item> [amount]"),
    ("help", "/help [command]"), ("tv", "/tv <site|arquivo> | video <link> | pausar | parar | liberar | trancar | volume <0-100>"), ("me", "/me <action ...>"), ("say", "/say <message ...>"), ("seed", "/seed"), ("skin", "/skin <homem|mulher> [semente]"), ("nick", "/nick <apelido>"), ("pessoa", "/pessoa [homem|mulher]"), ("tecla", "/tecla <acao> <tecla> | /tecla padrao"), ("setblock", "/setblock <x> <y> <z> <block>"), ("tp", "/tp [jogador] <jogador | x y z>"), ("time", "/time <set|add> <day|noon|night|midnight|ticks>"), ("weather", "/weather <clear|rain|thunder>"), ("desastre", "/desastre <tornado|terremoto|tsunami|meteoros|raio|on|off>")];
/// Criaturas do /summon: o índice é o `kind` do bicho; o último é o zumbi.
const MOBS: [&str; 13] = ["chicken", "rooster", "chick", "cow", "pig", "sheep", "guinea_pig", "duck", "wolf", "cat", "horse", "boat", "zombie"];
/// Nomes do 1.12.2, na ordem dos ids internos (0 = air).
const NAMES: [&str; 19] = ["air", "stone", "grass", "dirt", "cobblestone", "planks", "bedrock", "sand", "gravel", "log", "leaves", "brick_block", "coal_ore", "iron_ore", "gold_ore", "diamond_ore", "tallgrass", "yellow_flower", "red_flower"];

fn name() -> String { std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "Player".into()) }
fn block(s: &str) -> Result<u16, String> { let n = s.strip_prefix("minecraft:").unwrap_or(s); NAMES.iter().position(|&x| x == n).map(|i| i as u16).or_else(|| { let v = rc_world::block::vanilla(); v.id(n).or_else(|| v.id(&format!("{n}_2"))) }).ok_or_else(|| format!("There is no such block with ID {s}")) }
fn coord(s: &str, base: f32, center: bool) -> Result<f32, String> {
    let bad = || format!("'{s}' is not a valid number");
    let v = match s.strip_prefix('~') {
        Some("") => base,
        Some(r) => base + r.parse::<f32>().map_err(|_| bad())?,
        None => s.parse::<f32>().map_err(|_| bad())? + if center && !s.contains('.') { 0.5 } else { 0.0 },
    };
    if v.is_finite() && v.abs() <= 1_000_000.0 { Ok(v) } else { Err(bad()) }
}
fn me(s: &str, nick: &str) -> Result<(), String> { if s == "@p" || s == "@s" || s == name() || s.eq_ignore_ascii_case(nick) { Ok(()) } else { Err(format!("Player '{s}' cannot be found")) } }

impl Game {
    pub fn print(&mut self, col: u32, t: String) {
        self.chat.lines.push((self.ticks, col, t));
        if self.chat.lines.len() > 100 { self.chat.lines.remove(0); }
    }
    /// Mensagem vista por todos.
    fn broadcast(&mut self, t: String) {
        let mut end = t.len().min(240);
        while !t.is_char_boundary(end) { end -= 1 }
        if let Some(n) = &mut self.net { n.send(&format!("C {}", &t[..end]), None) }
        self.print(WHITE, t);
    }
    pub(crate) fn open_chat(&mut self, c: char) {
        self.chat.open = true; self.chat.input.set(if c == '/' { "/" } else { "" }); self.chat.at = self.chat.sent.len();
        self.keys = [false; 256]; self.attack = false;
    }
    pub(crate) fn chat_input(&mut self, e: Event) {
        let (shift, ctrl) = (self.keys[16], self.keys[17]);
        self.keys = [false; 256];
        (self.keys[16], self.keys[17]) = (shift, ctrl);
        let c = &mut self.chat;
        if c.input.input(e, shift, ctrl, 200, |_| true) { return }
        match e {
            Event::Key { code: 38, down: true } if c.at > 0 => { c.at -= 1; c.input.set(c.sent[c.at].clone()) }
            Event::Key { code: 40, down: true } if c.at < c.sent.len() => { c.at += 1; c.input.set(c.sent.get(c.at).cloned().unwrap_or_default()) }
            Event::Key { code: 9, down: true } => self.tab_complete(shift),
            Event::Key { code: 13, down: true } => {
                c.open = false;
                let t = std::mem::take(&mut c.input).trim().to_string();
                if t.is_empty() { return }
                c.sent.push(t.clone());
                match t.strip_prefix('/') {
                    Some(cmd) => if let Err(e) = self.command(cmd) { self.print(RED, e) },
                    None => self.broadcast(format!("<{}> {t}", name())),
                }
            }
            _ => {}
        }
    }
    fn host_only(&self) -> Result<(), String> { if self.guest() { Err("Só o anfitrião pode usar este comando".into()) } else { Ok(()) } }
    /// Todos na partida, este jogador primeiro: (id, apelido).
    fn players(&self) -> Vec<(u32, String)> {
        let mine = if self.guest() { self.my_id } else { 0 };
        let me = if self.nick.is_empty() { name() } else { self.nick.clone() };
        let mut v = vec![(mine, me)];
        let mut rest: Vec<(u32, String)> = self.tags.iter().filter(|(&i, t)| i != mine && !t.0.is_empty()).map(|(&i, t)| (i, t.0.clone())).collect();
        rest.sort();
        v.extend(rest);
        v
    }
    fn player_names(&self) -> Vec<String> { self.players().into_iter().map(|p| p.1).collect() }
    fn find_player(&self, s: &str) -> Result<(u32, String), String> {
        let all = self.players();
        if s == "@s" || s == "@p" { return Ok(all[0].clone()) }
        all.into_iter().find(|p| p.1.eq_ignore_ascii_case(s)).ok_or_else(|| format!("Player '{s}' cannot be found"))
    }
    pub(crate) fn teleport(&mut self, p: [f32; 3]) { self.player.pos = p; self.player.prev = p; self.player.cam = p }
    /// `/tp x y z [yaw pitch]`, `/tp jogador`, `/tp quem para_quem`, `/tp quem x y z`. Erro vazio = mostrar o uso.
    fn tp_command(&mut self, a: &[&str]) -> Result<(), String> {
        let mine = self.players()[0].clone();
        let (who, rest) = if matches!(a.len(), 2 | 4 | 6) { (self.find_player(a[0])?, &a[1..]) } else { (mine.clone(), a) };
        if who.0 != mine.0 { self.host_only()? }
        let (p, to) = match rest.len() {
            1 => { let t = self.find_player(rest[0])?; let p = if t.0 == mine.0 { self.player.pos } else { self.others.get(&t.0).ok_or_else(|| format!("{} ainda não apareceu", t.1))?.0 }; (p, t.1) }
            3 | 5 => {
                let base = if who.0 == mine.0 { self.player.pos } else { self.others.get(&who.0).map_or(self.player.pos, |o| o.0) };
                let p = [coord(rest[0], base[0], true)?, coord(rest[1], base[1], false)?, coord(rest[2], base[2], true)?];
                if rest.len() == 5 && who.0 == mine.0 { self.player.yaw = coord(rest[3], self.player.yaw.to_degrees(), false)?.to_radians(); self.player.pitch = coord(rest[4], self.player.pitch.to_degrees(), false)?.clamp(-90.0, 90.0).to_radians() }
                (p, format!("{:.2}, {:.2}, {:.2}", p[0], p[1], p[2]))
            }
            _ => return Err(String::new()),
        };
        if who.0 == mine.0 { self.teleport(p) }
        else if let Some(n) = &mut self.net { n.send_to(who.0, &format!("TP {} {} {}", p[0], p[1], p[2])) }
        self.print(WHITE, format!("Teleported {} to {to}", who.1));
        Ok(())
    }
    /// Candidatos para a palavra que começa depois de `head`.
    fn suggestions(&self, head: &str, word: &str) -> Vec<String> {
        let a: Vec<&str> = head.split_whitespace().collect();
        let all: Vec<String> = match (a.first().copied(), a.len()) {
            (None, _) => CMDS.iter().map(|c| format!("/{}", c.0)).collect(),
            (Some("/help"), 1) => CMDS.iter().map(|c| c.0.into()).collect(),
            (Some("/tp"), 1 | 2) | (Some("/kick" | "/ban" | "/give" | "/clear"), 1) => self.player_names(),
            (Some("/pardon"), 1) => crate::net::banned().into_iter().map(|b| b.0).collect(),
            (Some("/summon"), 1) => MOBS.iter().map(|m| m.to_string()).collect(),
            (Some("/gamemode"), 1) => vec!["creative".into(), "survival".into()],
            (Some("/time"), 1) => vec!["set".into(), "add".into()],
            (Some("/time"), 2) => ["day", "noon", "night", "midnight"].map(String::from).to_vec(),
            (Some("//tree"), 1) => crate::worldedit::TREES.map(String::from).to_vec(),
            (Some("//set" | "//walls"), 1) | (Some("//replace"), 1 | 2) | (Some("/fill"), 7) | (Some("/setblock"), 4) | (Some("/give"), 2) => self.blocks.names().map(String::from).collect(),
            (Some("/fill"), 1..=6) | (Some("/setblock"), 1..=3) | (Some("/summon"), 2..=4) => vec!["~".into()],
            _ => vec![],
        };
        let w = word.to_lowercase();
        let mut v: Vec<String> = all.into_iter().filter(|c| c.to_lowercase().starts_with(&w)).collect();
        v.sort();
        v
    }
    /// Tab completa; apertar de novo passa para o próximo (Shift volta).
    fn tab_complete(&mut self, back: bool) {
        let text = self.chat.input.to_string();
        let t = match self.chat.tab.take().filter(|t| t.shown == text) {
            Some(mut t) => { t.k = (t.k + if back { t.list.len() - 1 } else { 1 }) % t.list.len(); t }
            None => {
                let i = text.rfind(' ').map_or(0, |i| i + 1);
                let list = self.suggestions(&text[..i], &text[i..]);
                if list.is_empty() || !text.starts_with('/') { return }
                Tab { head: text[..i].to_string(), list, k: 0, shown: String::new() }
            }
        };
        let shown = format!("{}{}", t.head, t.list[t.k]);
        self.chat.input.set(shown.clone());
        self.chat.tab = Some(Tab { shown, ..t });
    }
    fn command(&mut self, line: &str) -> Result<(), String> {
        let a: Vec<&str> = line.split_whitespace().collect();
        let Some((&cmd, a)) = a.split_first() else { return Err("Unknown command. Try /help for a list of commands".into()) };
        let usage = || CMDS.iter().find(|c| c.0 == cmd).map_or("Unknown command. Try /help for a list of commands".to_string(), |c| format!("Usage: {}", c.1));
        let feet = self.player.pos;
        let pos = |s: &[&str]| -> Result<BlockPos, String> { let mut v = [0i32; 3]; for i in 0..3 { v[i] = coord(s[i], feet[i], false)?.floor() as i32 } Ok(BlockPos::new(v[0], v[1], v[2])) };
        if cmd == "tv" { return self.tv_command(line.trim_start()[2..].trim()) }   // caminho pode ter espaços
        if let Some(we) = cmd.strip_prefix('/') {
            self.host_only()?;
            let m = self.world_edit(we, a)?;
            self.print(WHITE, m);
            return Ok(())
        }
        match (cmd, a.len()) {
            ("historia", 0) => self.replay_story()?,
            ("melhorias", 0) => self.open_perks(),
            ("progresso", 0) => self.open_progress(),
            ("dividir", 0) => self.split.ask = true,
            ("help" | "?", 0) => { self.print(GRAY, "--- Showing help ---".into()); for c in CMDS { self.print(WHITE, c.1.into()) } }
            ("help" | "?", 1) => { let c = CMDS.iter().find(|c| c.0 == a[0]).ok_or("Unknown command. Try /help for a list of commands")?; self.print(WHITE, format!("Usage: {}", c.1)) }
            ("weather" | "desastre", 1) => {
                if self.guest() { return Err("Só o anfitrião controla o clima".into()) }
                if !self.weather_command(cmd, a[0]) { return Err(usage()) }
                self.print(WHITE, format!("{cmd}: {}", a[0]));
            }
            ("skin", 1 | 2) => {
                let female = match a[0] { "mulher" | "female" => true, "homem" | "male" => false, _ => return Err(usage()) };
                let seed = match a.get(1) { Some(v) => v.parse::<u32>().map_err(|_| usage())?, None => std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| (d.as_nanos() % 1_000_000) as u32) };
                crate::skin::wear(&crate::skingen::to_png(&crate::skingen::generate(female, seed))).map_err(|e| e.to_string())?;
                std::fs::write("skin.txt", format!("{} {seed}", female as u8)).map_err(|e| e.to_string())?;
                self.print(WHITE, format!("Skin nova: /skin {} {seed}", a[0]));
            }
            ("nick", 1) => {
                let n = crate::social::clean(a[0]);
                if n.is_empty() { return Err(usage()) }
                let old = crate::social::my_nick();
                std::fs::write("nick.txt", &n).map_err(|e| e.to_string())?;
                if !self.guest() { self.rename_owner(&old, &n) }
                self.nick = n.clone();
                self.print(WHITE, format!("Seu apelido agora é {n}"));
            }
            ("tecla", 1 | 2) => {
                let mut b = self.binds();
                match a {
                    ["padrao"] => b = Default::default(),
                    [action, key] if b.set(action, key) => {}
                    _ => { self.print(GRAY, "Ações: frente tras esquerda direita pular agachar inventario soltar camera gesto. Teclas 1-9 e T são fixas.".into()); return Err(usage()) }
                }
                self.binds = Some(b);
                if let Some(r) = &self.root { std::fs::write(r.join("teclas.txt"), b.to_text()).map_err(|e| e.to_string())? }
                self.print(WHITE, "Controles salvos.".into());
            }
            ("pessoa", 0 | 1) => {
                if self.guest() { return Err("Só quem criou o mundo pode chamar pessoas".into()) }
                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| (d.as_nanos() % 1_000_000) as u32);
                let female = match a.first() { None => seed % 2 == 0, Some(&"mulher") => true, Some(&"homem") => false, _ => return Err(usage()) };
                // nasce 3 blocos à frente, na altura dos pés do jogador
                let pos = [feet[0] - self.player.yaw.sin() * 3.0, feet[1] + 0.1, feet[2] + self.player.yaw.cos() * 3.0];
                self.people.push(crate::people::Person::new(pos, female, seed));
                self.print(WHITE, "Chegou alguém.".into());
            }
            ("say", 1..) => self.broadcast(format!("[{}] {}", name(), a.join(" "))),
            ("me", 1..) => self.broadcast(format!("* {} {}", name(), a.join(" "))),
            ("time", 2) => {
                self.host_only()?;
                let n = match a[1] { "day" => 1000, "noon" => 6000, "night" => 13000, "midnight" => 18000, v => v.parse::<u64>().map_err(|_| usage())? };
                self.world.time = match a[0] { "set" => n, "add" => self.world.time.saturating_add(n), _ => return Err(usage()) };
                self.print(WHITE, format!("Set the time to {}", self.world.time));
            }
            ("seed", 0) => self.print(WHITE, format!("Seed: {}", self.seed)),
            ("tp", 1..=6) => self.tp_command(a).map_err(|e| if e.is_empty() { usage() } else { e })?,
            ("list", 0) => { let l = self.player_names(); self.print(WHITE, format!("{} jogador(es): {}", l.len(), l.join(", "))) }
            ("summon", 1 | 4) => {
                self.host_only()?;
                let kind = a[0].strip_prefix("minecraft:").unwrap_or(a[0]);
                let kind = MOBS.iter().position(|&m| m == if kind == "dog" { "wolf" } else { kind }).ok_or_else(|| format!("Criatura desconhecida: {}", a[0]))?;
                let p = if a.len() == 4 { [coord(a[1], feet[0], true)?, coord(a[2], feet[1], false)?, coord(a[3], feet[2], true)?] }
                    else { [feet[0] - self.player.yaw.sin() * 2.0, feet[1] + 0.1, feet[2] + self.player.yaw.cos() * 2.0] };
                if !self.world.loaded(BlockPos::new(p[0].floor() as i32, 0, p[2].floor() as i32)) { return Err("Fora do mundo carregado".into()) }
                if kind + 1 == MOBS.len() {
                    if self.zombies.len() >= 64 { return Err("Zumbis demais".into()) }
                    self.zombies.push(crate::zombie::Zombie::new(p));
                } else {
                    if self.chickens.len() >= crate::chicken::MAX { return Err("Bichos demais".into()) }
                    self.chickens.push(crate::chicken::Chicken::of(kind as u8, p, self.ticks as u32));
                }
                self.print(WHITE, format!("Criado: {}", MOBS[kind]));
            }
            ("kick" | "ban", 1..) => {
                self.host_only()?;
                let (id, nick) = self.find_player(a[0])?;
                if id == 0 { return Err("Você não pode expulsar a si mesmo".into()) }
                let why = if a.len() > 1 { a[1..].join(" ") } else if cmd == "ban" { "Você foi banido deste mundo".into() } else { "Você foi expulso".into() };
                let Some(p) = self.net.as_mut().and_then(|n| n.peers.iter_mut().find(|p| p.id == id)) else { return Err(format!("Player '{nick}' cannot be found")) };
                if cmd == "ban" {
                    let mut list = crate::net::banned();
                    list.push((nick.clone(), p.ip().map_or_else(|| "-".into(), |i| i.to_string())));
                    crate::net::save_banned(&list).map_err(|e| e.to_string())?;
                }
                p.send(&format!("KICK {why}")); p.kick = true;
                self.broadcast(format!("{nick} foi {}: {why}", if cmd == "ban" { "banido" } else { "expulso" }));
            }
            ("pardon", 1) => {
                self.host_only()?;
                let mut list = crate::net::banned();
                let n = list.len();
                list.retain(|b| !b.0.eq_ignore_ascii_case(a[0]));
                if list.len() == n { return Err(format!("{} não está banido", a[0])) }
                crate::net::save_banned(&list).map_err(|e| e.to_string())?;
                self.print(WHITE, format!("{} pode voltar", a[0]));
            }
            ("gamemode", 1) => {
                let on = match a[0] { "creative" | "c" | "1" => true, "survival" | "s" | "0" => false, m => return Err(format!("Unknown game mode: {m}")) };
                self.set_creative(on);
                self.print(WHITE, format!("Modo de jogo alterado para {}", if on { "Criativo" } else { "Sobrevivência" }));
            }
            ("give", 2..=3) => {
                me(a[0], &self.nick)?;
                let id = match a[1].strip_prefix("minecraft:").unwrap_or(a[1]).split_once('_').and_then(|(m, t)| Some(rc_world::block::MATERIALS.iter().position(|x| x.0 == m)? * 5 + rc_world::block::TOOLS.iter().position(|x| x.0 == t)?)) {
                    Some(k) => rc_world::block::ITEM0 + k as u16, None => block(a[1])? };
                if id == 0 { return Err(format!("There is no such item with name {}", a[1])) }
                let total: u32 = a.get(2).map_or(Ok(1), |n| n.parse().ok().filter(|n| (1..=64).contains(n)).ok_or(format!("'{n}' is not a valid number")))?;
                let mut left = total as u8;
                for empty in [false, true] { for s in self.player.hotbar.inv.s[..36].iter_mut() {
                    if left > 0 && (if empty { s.is_empty() } else { !s.is_empty() && s.id == id }) {
                        let have = if empty { 0 } else { s.n };
                        let n = left.min(crate::inv::max_of(id).saturating_sub(have));
                        if n > 0 { *s = Stack { id, n: have + n, wear: 0 }; left -= n }
                    }
                } }
                self.player.hotbar.sync();
                if left as u32 == total { return Err("Inventory is full".into()) }
                self.print(WHITE, format!("Given [{}] * {} to {}", hud::item_name(id), total - left as u32, name()));
            }
            ("clear", 0..=1) => {
                if let Some(p) = a.first() { me(p, &self.nick)? }
                let mut n = 0u32;
                for s in self.player.hotbar.inv.s.iter_mut() { if !s.is_empty() { n += s.n as u32 } *s = Stack::default() }
                self.player.hotbar.sync();
                if n == 0 { return Err(format!("Could not clear the inventory of {}, no items to remove", name())) }
                self.print(WHITE, format!("Cleared the inventory of {}, removing {n} items", name()));
            }
            ("setblock", 4) => {
                self.host_only()?;
                let (p, id) = (pos(a)?, block(a[3])?);
                if !(0..256).contains(&p.y) || !self.world.loaded(p) { return Err("Cannot place block outside of the world".into()) }
                if self.world.get(p) == id { return Err("The block couldn't be placed".into()) }
                self.world.set(p, id);
                self.print(WHITE, "Block placed".into());
            }
            ("fill", 7) => {
                self.host_only()?;
                let (p, q, id) = (pos(a)?, pos(&a[3..])?, block(a[6])?);
                let (lo, hi) = (BlockPos::new(p.x.min(q.x), p.y.min(q.y), p.z.min(q.z)), BlockPos::new(p.x.max(q.x), p.y.max(q.y), p.z.max(q.z)));
                let vol = (hi.x - lo.x + 1) as i64 * (hi.y - lo.y + 1) as i64 * (hi.z - lo.z + 1) as i64;
                if vol > 32768 { return Err(format!("Too many blocks in the specified area ({vol} > 32768)")) }
                if lo.y < 0 || hi.y > 255 { return Err("Cannot place block outside of the world".into()) }
                for x in lo.x..=hi.x { for z in lo.z..=hi.z { if !self.world.loaded(BlockPos::new(x, 0, z)) { return Err("Cannot place block outside of the world".into()) } } }
                let mut n = 0;
                for y in lo.y..=hi.y { for z in lo.z..=hi.z { for x in lo.x..=hi.x { let p = BlockPos::new(x, y, z); if self.world.get(p) != id { self.world.set(p, id); n += 1 } } } }
                if n == 0 { return Err("No blocks filled".into()) }
                self.print(WHITE, format!("{n} blocks filled"));
            }
            _ => return Err(usage()),
        }
        Ok(())
    }
    /// Linhas recentes (10 s) ou, com o chat aberto, o histórico e a caixa de digitação.
    pub(crate) fn chat_hud(&self) -> Batch {
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        let s = (self.size.1 / 240).max(1) as f32;
        let mut y = self.size.1 as f32 - 40.0 * s;
        for (t, col, l) in self.chat.lines.iter().rev().take(if self.chat.open { 18 } else { 10 }) {
            if !self.chat.open && self.ticks.saturating_sub(*t) > 200 { break }
            y -= 9.0 * s;
            hud::quad(&mut b, 2.0 * s, y - s, 2.0 * s + 320.0 * s, y + 8.0 * s, 0x0000_0070);
            hud::put_text(&mut b, 4.0 * s, y, s, l, *col);
        }
        if let Some(t) = self.tv_time() {
            let x = (self.size.0 as f32 - crate::font::width(&t) * s) / 2.0;
            hud::put_text(&mut b, x.round(), (self.size.1 as f32 / 2.0 - 20.0 * s).round(), s, &t, WHITE);
        }
        // Tab segurado: lista de jogadores; com o chat aberto, as sugestões
        if !self.chat.open && self.keys[9] && self.net.is_some() {
            let w = 160.0 * s;
            let x = (self.size.0 as f32 - w) / 2.0;
            for (i, n) in self.player_names().iter().enumerate() {
                let y = (12.0 + 10.0 * i as f32) * s;
                hud::quad(&mut b, x, y - s, x + w, y + 9.0 * s, 0x0000_0090);
                hud::put_text(&mut b, x + 4.0 * s, y, s, n, WHITE);
            }
        }
        if let Some(t) = self.chat.tab.as_ref().filter(|t| self.chat.open && t.list.len() > 1 && t.shown == self.chat.input.to_string()) {
            let first = t.k.saturating_sub(7);
            for (row, (i, c)) in t.list.iter().enumerate().skip(first).take(8).enumerate() {
                let y = self.size.1 as f32 - (24.0 + 10.0 * row as f32) * s;
                hud::quad(&mut b, 2.0 * s, y - s, 142.0 * s, y + 9.0 * s, 0x0000_00C0);
                hud::put_text(&mut b, 4.0 * s, y, s, c, if i == t.k { 0xFFFF_55FF } else { GRAY });
            }
        }
        if self.chat.open {
            let y = self.size.1 as f32 - 12.0 * s;
            hud::quad(&mut b, 2.0 * s, y - 2.0 * s, self.size.0 as f32 - 2.0 * s, y + 10.0 * s, 0x0000_0090);
            self.chat.input.draw(&mut b, 4.0 * s, y, s, self.size.0 as f32 - 8.0 * s, WHITE, true);
        }
        b
    }
    pub(crate) fn chat_remote(&mut self, t: &str) { self.print(WHITE, t.chars().filter(|c| !c.is_control()).take(240).collect()) }
}

#[cfg(test)]
mod testes_comandos {
    use super::*;
    use crate::net::Net;
    #[test] fn tab_completa_e_alterna() {
        let mut g = Game::new(&[]);
        g.chat.input.set("/su"); g.tab_complete(false);
        assert_eq!(g.chat.input.to_string(), "/summon");
        g.chat.input.set("/summon c"); g.tab_complete(false);
        assert_eq!(g.chat.input.to_string(), "/summon cat");
        g.tab_complete(false); assert_eq!(g.chat.input.to_string(), "/summon chick");
        g.tab_complete(true); assert_eq!(g.chat.input.to_string(), "/summon cat");
    }
    #[test] fn tp_e_kick_em_rede() {
        let mut h = Game::new(&[]);
        let host = Net::host(0).unwrap();
        let port = host.addr().unwrap().port();
        h.net = Some(host);
        let mut c = Game::new(&[]);
        c.net = Some(Net::join(([127, 0, 0, 1], port).into()).unwrap());
        c.nick = "Bia".into();
        let turn = |h: &mut Game, c: &mut Game| for _ in 0..60 { h.ticks += 1; c.ticks += 1; h.net_tick(); c.net_tick(); std::thread::sleep(std::time::Duration::from_millis(3)) };
        turn(&mut h, &mut c);
        let id = h.net.as_ref().unwrap().peers[0].id;
        h.set_tag(id, "-", "0", "Bia");
        h.command("tp Bia 10 80 10").unwrap();
        turn(&mut h, &mut c);
        assert_eq!(c.player.pos, [10.5, 80.0, 10.5]);
        assert!(c.command("kick Bia").is_err(), "convidado não expulsa");
        h.set_tag(id, "-", "0", "Bia");
        h.command("kick Bia tchau").unwrap();
        turn(&mut h, &mut c);
        assert!(h.net.as_ref().unwrap().peers.is_empty() && c.net.as_ref().is_none_or(|n| n.peers.is_empty()));
    }
}
