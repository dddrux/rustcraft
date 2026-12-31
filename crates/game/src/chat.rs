//! Chat e comandos no formato do 1.12.2 (só o que o jogo suporta).
use crate::{hud, inv::Stack, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_platform::Event;

#[derive(Default)]
pub struct Chat { pub open: bool, input: crate::edit::Field, lines: Vec<(u64, u32, String)>, sent: Vec<String>, at: usize }

const WHITE: u32 = 0xFFFF_FFFF; const RED: u32 = 0xFF55_55FF; const GRAY: u32 = 0xAAAA_AAFF;
const CMDS: [(&str, &str); 22] = [("historia", "/historia"), ("gamemode", "/gamemode <survival|creative>"), ("clear", "/clear [player]"), ("fill", "/fill <x1> <y1> <z1> <x2> <y2> <z2> <block>"), ("give", "/give <player> <item> [amount]"),
    ("help", "/help [command]"), ("tv", "/tv <site|arquivo> | video <link> | pausar | parar | liberar | trancar | volume <0-100>"), ("me", "/me <action ...>"), ("say", "/say <message ...>"), ("seed", "/seed"), ("melhorias", "/melhorias"), ("progresso", "/progresso"), ("dividir", "/dividir"), ("skin", "/skin <homem|mulher> [semente]"), ("nick", "/nick <apelido>"), ("pessoa", "/pessoa [homem|mulher]"), ("tecla", "/tecla <acao> <tecla> | /tecla padrao"), ("setblock", "/setblock <x> <y> <z> <block>"), ("tp", "/tp [player] <x> <y> <z> [yaw] [pitch]"), ("time", "/time <set|add> <day|noon|night|midnight|ticks>"), ("weather", "/weather <clear|rain|thunder>"), ("desastre", "/desastre <tornado|terremoto|tsunami|meteoros|raio|on|off>")];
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
fn me(s: &str) -> Result<(), String> { if s == "@p" || s == "@s" || s == name() { Ok(()) } else { Err(format!("Player '{s}' cannot be found")) } }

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
            Event::Key { code: 9, down: true } => {   // Tab completa comando ou bloco
                let i = c.input.rfind(' ').map_or(0, |i| i + 1);
                let w = c.input[i..].to_string();
                let found = if i == 0 { w.strip_prefix('/').and_then(|p| CMDS.iter().find(|x| x.0.starts_with(p))).map(|x| format!("/{}", x.0)) }
                    else { NAMES.iter().find(|n| !w.is_empty() && n.starts_with(&w)).map(|n| n.to_string()) };
                if let Some(f) = found { let t = format!("{}{f}", &c.input[..i]); c.input.set(t) }
            }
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
    fn command(&mut self, line: &str) -> Result<(), String> {
        let a: Vec<&str> = line.split_whitespace().collect();
        let Some((&cmd, a)) = a.split_first() else { return Err("Unknown command. Try /help for a list of commands".into()) };
        let usage = || CMDS.iter().find(|c| c.0 == cmd).map_or("Unknown command. Try /help for a list of commands".to_string(), |c| format!("Usage: {}", c.1));
        let feet = self.player.pos;
        let pos = |s: &[&str]| -> Result<BlockPos, String> { let mut v = [0i32; 3]; for i in 0..3 { v[i] = coord(s[i], feet[i], false)?.floor() as i32 } Ok(BlockPos::new(v[0], v[1], v[2])) };
        if cmd == "tv" { return self.tv_command(line.trim_start()[2..].trim()) }   // caminho pode ter espaços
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
                let n = match a[1] { "day" => 1000, "noon" => 6000, "night" => 13000, "midnight" => 18000, v => v.parse::<u64>().map_err(|_| usage())? };
                self.world.time = match a[0] { "set" => n, "add" => self.world.time.saturating_add(n), _ => return Err(usage()) };
                self.print(WHITE, format!("Set the time to {}", self.world.time));
            }
            ("seed", 0) => self.print(WHITE, format!("Seed: {}", self.seed)),
            ("tp", 3..=6) => {
                let a = if a.len() == 4 || a.len() == 6 { me(a[0])?; &a[1..] } else { a };
                if a.len() != 3 && a.len() != 5 { return Err(usage()) }
                let p = [coord(a[0], feet[0], true)?, coord(a[1], feet[1], false)?, coord(a[2], feet[2], true)?];
                if a.len() == 5 { self.player.yaw = coord(a[3], self.player.yaw.to_degrees(), false)?.to_radians(); self.player.pitch = coord(a[4], self.player.pitch.to_degrees(), false)?.clamp(-90.0, 90.0).to_radians() }
                self.player.pos = p; self.player.prev = p; self.player.cam = p;
                self.print(WHITE, format!("Teleported {} to {:.2}, {:.2}, {:.2}", name(), p[0], p[1], p[2]));
            }
            ("gamemode", 1) => {
                let on = match a[0] { "creative" | "c" | "1" => true, "survival" | "s" | "0" => false, m => return Err(format!("Unknown game mode: {m}")) };
                self.set_creative(on);
                self.print(WHITE, format!("Modo de jogo alterado para {}", if on { "Criativo" } else { "Sobrevivência" }));
            }
            ("give", 2..=3) => {
                me(a[0])?;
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
                if let Some(p) = a.first() { me(p)? }
                let mut n = 0u32;
                for s in self.player.hotbar.inv.s.iter_mut() { if !s.is_empty() { n += s.n as u32 } *s = Stack::default() }
                self.player.hotbar.sync();
                if n == 0 { return Err(format!("Could not clear the inventory of {}, no items to remove", name())) }
                self.print(WHITE, format!("Cleared the inventory of {}, removing {n} items", name()));
            }
            ("setblock", 4) => {
                let (p, id) = (pos(a)?, block(a[3])?);
                if !(0..256).contains(&p.y) || !self.world.loaded(p) { return Err("Cannot place block outside of the world".into()) }
                if self.world.get(p) == id { return Err("The block couldn't be placed".into()) }
                self.world.set(p, id);
                self.print(WHITE, "Block placed".into());
            }
            ("fill", 7) => {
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
        if self.chat.open {
            let y = self.size.1 as f32 - 12.0 * s;
            hud::quad(&mut b, 2.0 * s, y - 2.0 * s, self.size.0 as f32 - 2.0 * s, y + 10.0 * s, 0x0000_0090);
            self.chat.input.draw(&mut b, 4.0 * s, y, s, self.size.0 as f32 - 8.0 * s, WHITE, true);
        }
        b
    }
    pub(crate) fn chat_remote(&mut self, t: &str) { self.print(WHITE, t.chars().filter(|c| !c.is_control()).take(240).collect()) }
}
