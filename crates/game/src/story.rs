//! História em capítulos (sobrevivência, mundo normal): "O Último Sino".
//! Cada capítulo tem um objetivo que o jogo confere sozinho; ao cumprir, revela um trecho da lore.
use crate::{dialog::wrap, font, hud::quad, zombie, Game};
use rc_core::BlockPos;
use rc_gfx::{Batch, Pipeline};
use rc_world::block::{is_log, is_torch, BREAD, COAL, COOKED_CHICKEN, DIAMOND, DIAMOND_ORE, IRON_INGOT, LANTERN, SADDLE, TORCH, ITEM0};
const SWORD_STONE: u16 = ITEM0 + 5;

struct Chapter { title: &'static str, goal: &'static str, need: u32, xp: u32, lore: &'static str }
const fn c(title: &'static str, goal: &'static str, need: u32, xp: u32, lore: &'static str) -> Chapter { Chapter { title, goal, need, xp, lore } }

const PROLOGUE: &str = "Você acordou sem saber seu nome. A lua está partida no céu, e em algum lugar, muito longe, um sino parou de tocar. Comece pelo começo: junte madeira.";
const CHAPTERS: [Chapter; 10] = [
    c("Cinzas", "Junte 4 troncos", 4, 10, "A madeira daqui tem veios cinzentos. É a poeira da Noite dos Cacos: ela cai devagar há anos. Antes de escurecer, você vai precisar de luz."),
    c("Uma luz", "Tenha 4 tochas (graveto + carvão)", 4, 10, "O fogo afasta a poeira. Na parede de alguém, há muito tempo, estava escrito: quem tem luz ainda lembra quem é. Procure os que sobraram."),
    c("Os que sobraram", "Converse com um morador (botão direito)", 1, 10, "\"Havia um Lanterneiro que tocou o sino a noite inteira\", dizem. \"Quase ninguém saiu. Ele ficou até o fim, olhando a lua quebrar.\""),
    c("A primeira noite", "Atravesse uma noite até o amanhecer", 1, 20, "Ao amanhecer, há pegadas em volta do seu abrigo. Um par delas parou diante de você por muito tempo. Não eram de um Mudado."),
    c("Os Mudados", "Liberte 3 Mudados (zumbis)", 3, 30, "Um deles segurava um bilhete: \"A lanterna pode juntar o que a lua perdeu. Ferro para o corpo, fogo para a alma. Não deixem o sineiro sozinho.\""),
    c("Ferro antigo", "Funda 3 lingotes de ferro", 3, 30, "Os Lanterneiros forjavam molduras de ferro para prender a luz. O bilhete dizia a verdade. Agora junte o ferro e o fogo."),
    c("A lanterna", "Faça uma lanterna (tocha + lingote de ferro)", 1, 40, "Quando a lanterna acende, você sente que alguém a reconhece. De noite, com ela na mochila, olhe bem para a escuridão."),
    c("O sineiro", "À noite, com a lanterna, encare os olhos brancos", 1, 50, "Ele usa o seu rosto porque já não lembra o próprio. É o Eco do Lanterneiro que tocou o sino. Os olhos ficaram brancos de tanto ver a lua cair. Ele quer terminar o trabalho: falta um caco."),
    c("O caco", "Consiga um diamante", 1, 60, "Não é pedra: é um caco da lua, guardado no fundo. Com o caco e a lanterna, a Vigília pode começar. Leve os dois e, à noite, coloque a lanterna no chão."),
    c("A última vigília", "À noite, coloque a lanterna e defenda-a", VIGIL, 200, "A lanterna sobe em silêncio e a lua se fecha, inteira pela primeira vez em uma geração. O Eco toca o sino uma última vez, devolve o seu rosto e, enfim, descansa. Obrigado, vigia."),
];
pub(crate) const SEEK: usize = 7;   // "O sineiro"
const LAST: usize = CHAPTERS.len() - 1;
const VIGIL: u32 = 2400;   // 2 minutos
const CARD: u32 = 110;
/// Sem avançar por este tempo (5 min), um pensamento aponta o caminho.
const LOST: u32 = 6000;
const HINTS: [&str; 10] = [
    "Madeira primeiro. As árvores ainda estão de pé.", "Carvão nas pedras, um graveto... uma tocha.", "Não posso ser o único. Alguém deve morar por aqui.",
    "Preciso estar vivo quando o sol voltar.", "Os que andam à noite... talvez só descansem se eu os derrubar.", "O ferro se esconde na pedra. O fogo da fornalha faz o resto.",
    "Uma tocha presa em ferro. Uma lanterna.", "Com a lanterna comigo, alguém me observa no escuro. Preciso olhar de volta.", "O caco está fundo, onde a pedra brilha azul.",
    "Lanterna no chão, à noite, com o caco comigo. E não sair de perto." ];
/// O que um morador comenta conforme a história anda.
const GOSSIP: [&str; 10] = [
    "Você está com cara de quem acordou agora. Junte lenha antes que escureça.", "Sem luz a poeira entra nos sonhos. Não durma no escuro.", "Faz tempo que ninguém pergunta pelo sino...",
    "Se ouvir o sino de noite, não vá atrás. Ainda não.", "Os Mudados eram vizinhos nossos. Seja rápido com eles, é gentileza.", "Meu avô dizia que ferro segura luz.",
    "Essa história de lanterna... os antigos faziam assim.", "Dizem que ele aparece para quem carrega luz. Com o rosto de quem olha.", "Caco de lua não se vende. Se achar um, guarde junto do peito.",
    "Se for fazer o que estou pensando... volte. Alguém aqui vai esperar." ];
const THOUGHTS: [&str; 5] = [
    "A lua partida está subindo. A poeira começa a cair.", "Aquilo... já foi uma pessoa.", "O corpo pede descanso. Comer alguma coisa, depressa.",
    "Amanheceu. Ainda estou aqui.", "Um sino. Muito longe... ou dentro da cabeça?" ];

#[derive(Default)]
pub(crate) struct Story { pub stage: usize, pub talked: bool, pub seen: bool, progress: u32, night: bool, altar: Option<BlockPos>, started: bool,
    /// narração na fila (texto, cor) e há quantos ticks a primeira está na tela
    lines: std::collections::VecDeque<(String, u32)>, shown: u32, card: u32, pub diary: bool, idle: u32, last: (usize, u32), heard: u32 }

impl Story {
    pub fn done(&self) -> bool { self.stage >= CHAPTERS.len() }
    pub fn kill(&mut self) { if self.stage == 4 { self.progress += 1 } }
    pub fn save(&self, dir: &std::path::Path) {
        let t = format!("{} {} {}", self.stage, self.progress, self.started as u8);
        let t = format!("{t} {}", self.heard);
        if let Err(e) = std::fs::write(dir.join("historia.txt"), t) { eprintln!("falha ao salvar a história: {e}") }
    }
    pub fn load(&mut self, dir: &std::path::Path) {
        let Ok(t) = std::fs::read_to_string(dir.join("historia.txt")) else { return };
        let v: Vec<u32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        let [stage, progress, started, ref rest @ ..] = v[..] else { return };
        self.heard = rest.first().copied().unwrap_or(0);
        (self.stage, self.started) = ((stage as usize).min(CHAPTERS.len()), started != 0);
        self.progress = if self.stage == LAST { 0 } else { progress };   // a vigília recomeça
    }
    /// Texto do trecho que está sendo mostrado.
    fn page(&self) -> (String, &'static str) {
        if self.stage == 0 { ("Prólogo - O Último Sino".into(), PROLOGUE) }
        else { let ch = &CHAPTERS[self.stage - 1]; (ch.title.into(), ch.lore) }
    }
    /// Põe o texto na narração, uma frase de cada vez.
    fn say(&mut self, text: &str, col: u32) {
        let mut one = String::new();
        for word in text.split_whitespace() {
            if !one.is_empty() { one.push(' ') }
            one.push_str(word);
            if word.ends_with(['.', '?', '!', '"']) && one.chars().count() > 24 { self.lines.push_back((std::mem::take(&mut one), col)) }
        }
        if !one.is_empty() { self.lines.push_back((one, col)) }
    }
    /// Pensamento que só vem uma vez por mundo.
    fn once(&mut self, k: usize) -> bool {
        if self.heard & 1 << k != 0 { return false }
        self.heard |= 1 << k;
        self.say(THOUGHTS[k], 0xC8D4E8);
        true
    }
    fn hold(text: &str) -> u32 { 50 + text.chars().count() as u32 * 3 / 2 }
}

impl Game {
    /// A história só corre em sobrevivência, em mundo normal (no plano não há minério) e para o anfitrião.
    fn story_on(&self) -> bool { !self.guest() && !self.player.creative && !rc_world::World::is_flat(self.seed) }

    pub(crate) fn tick_story(&mut self) {
        crate::sky::set_moon_whole(self.story.done());
        if !self.story_on() || !self.loaded { return }
        self.story.card = self.story.card.saturating_sub(1);
        if let Some((line, _)) = self.story.lines.front() {
            self.story.shown += 1;
            if self.story.shown > Story::hold(line) { self.story.lines.pop_front(); self.story.shown = 0 }
        }
        self.story_mood();
        if !self.story.started { self.story.started = true; self.tell(); self.story.say("(J abre o diário)", 0x909090); return }
        if self.story.done() { return }
        let count = |f: &dyn Fn(u16) -> bool| self.player.hotbar.inv.s[..crate::inv::CRAFT].iter().chain([&self.player.hotbar.inv.cursor]).filter(|s| f(s.id)).map(|s| s.n as u32).sum::<u32>();
        let night = zombie::night(self.world.time);
        match self.story.stage {
            0 => self.story.progress = count(&is_log),
            1 => self.story.progress = count(&is_torch),
            2 => {
                self.story.progress = self.story.talked as u32;
                if self.ticks % 200 == 0 { self.story_villager() }
            }
            3 => {
                if night { self.story.night = true }
                else if self.story.night && self.world.time % 24000 < 12000 { self.story.progress = 1 }
                if self.player.vit.health <= 0 { self.story.night = false }
            }
            5 => self.story.progress = count(&|i| i == IRON_INGOT),
            6 => self.story.progress = count(&|i| i == LANTERN),
            SEEK => self.story.progress = self.story.seen as u32,
            8 => self.story.progress = count(&|i| i == DIAMOND || i == DIAMOND_ORE),
            LAST => self.tick_vigil(night),
            _ => {}   // capítulo 5: conta em `kill`
        }
        let ch = &CHAPTERS[self.story.stage];
        if self.story.progress >= ch.need {
            self.player.vit.xp += ch.xp;
            (self.story.stage, self.story.progress, self.story.night) = (self.story.stage + 1, 0, false);
            (self.story.talked, self.story.seen) = (false, false);
            self.world.unsaved = true;
            self.tell();
            self.reward(self.story.stage - 1);
        }
    }
    /// Presente de cada capítulo: o que ajuda no próximo.
    fn reward(&mut self, done: usize) {
        let (items, text): (&[(u16, u8)], &str) = match done {
            0 => (&[(COAL, 2)], "2 carvões (para as tochas)"),
            1 => (&[(BREAD, 3)], "3 pães"),
            2 => (&[(COOKED_CHICKEN, 3)], "3 frangos assados (um viajante divide a janta)"),
            3 => (&[(SWORD_STONE, 1)], "uma espada de pedra"),
            4 => (&[(IRON_INGOT, 1)], "1 lingote de ferro"),
            5 => (&[(COAL, 4)], "4 carvões"),
            6 => (&[(TORCH, 8)], "8 tochas"),
            7 => (&[(BREAD, 4)], "4 pães"),
            8 => (&[(COOKED_CHICKEN, 4), (TORCH, 8)], "comida e tochas para a Vigília"),
            _ => (&[(SADDLE, 1), (DIAMOND, 3)], "uma sela e 3 diamantes"),
        };
        for &(id, n) in items { for _ in 0..n { self.player.hotbar.inv.give(id); } }
        self.player.hotbar.sync();
        self.story.say(&format!("Você agora tem {text}."), 0x9FBF8F);
    }
    /// `/historia` (ou a tecla J): abre e fecha o diário.
    pub(crate) fn replay_story(&mut self) -> Result<(), String> {
        if !self.story_on() { return Err("A história só existe em sobrevivência, num mundo normal.".into()) }
        self.story.diary = !self.story.diary;
        Ok(())
    }
    /// Vira a página: título discreto e o trecho narrado em legendas.
    fn tell(&mut self) {
        let (_, text) = self.story.page();
        self.story.card = CARD;
        self.story.lines.clear();
        self.story.shown = 0;
        self.story.say(text, 0xF0E4C8);
        self.world.unsaved = true;
    }
    /// Comentário do morador sobre o momento da história.
    pub(crate) fn story_gossip(&self) -> Option<&'static str> { if self.story_on() { GOSSIP.get(self.story.stage).copied() } else { None } }
    /// Clima: poeira caindo à noite, o sino ao longe e pensamentos nos momentos certos.
    fn story_mood(&mut self) {
        let night = zombie::night(self.world.time);
        let me = self.player.pos;
        let done = self.story.done();
        if night && !done && self.ticks % 4 == 0 {
            let k = (self.ticks as u32 / 4).wrapping_mul(2654435761);
            let at = [me[0] + (k % 1400) as f32 / 100.0 - 7.0, me[1] + 2.0 + (k >> 11 & 255) as f32 / 64.0, me[2] + (k >> 19) as f32 % 1400.0 / 100.0 - 7.0];
            self.particle(at, [0.004, -0.02, 0.003], 120, 0xB8B8C0FF, 0.035, 0.0);
        }
        if self.story.lines.is_empty() {
            let close = self.zombies.iter().any(|z| (z.body.pos[0] - me[0]).hypot(z.body.pos[2] - me[2]) < 14.0);
            let day = self.world.time % 24000 < 12000;
            let _ = close && self.story.once(1) || self.player.vit.health <= 6 && self.player.vit.health > 0 && self.story.once(2)
                || night && self.story.once(0) || day && self.story.heard & 1 != 0 && self.story.once(3);
        }
        // o sino do prólogo: de noite, de vez em quando
        if night && !done && self.story.stage > 0 && self.ticks % 2400 == 1200 {
            if let Some(s) = &self.sounds { s.bell(52.0) }
            self.story.once(4);
        }
        // perdido há muito tempo: o diário sopra o caminho
        if done { return }
        let now = (self.story.stage, self.story.progress);
        if now != self.story.last { (self.story.last, self.story.idle) = (now, 0) } else { self.story.idle += 1 }
        if self.story.idle >= LOST { self.story.idle = 0; self.story.say(HINTS[self.story.stage], 0xC8D4E8) }
    }
    /// Garante alguém para conversar: sem morador por perto, um viajante chega.
    fn story_villager(&mut self) {
        let me = self.player.pos;
        if self.people.iter().any(|p| (p.body.pos[0] - me[0]).hypot(p.body.pos[2] - me[2]) < 48.0) { return }
        for k in 0..8 {
            let a = k as f32 * 0.785;
            let Some(at) = self.story_ground(me[0] + a.cos() * 10.0, me[2] + a.sin() * 10.0) else { continue };
            self.people.push(crate::people::Person::new(at, k % 2 == 0, self.ticks as u32 ^ self.seed));
            self.story.say("Passos. Alguém vem chegando.", 0xC8D4E8);
            return
        }
    }
    /// Chão livre (2 blocos de altura) perto da altura do jogador.
    fn story_ground(&self, x: f32, z: f32) -> Option<[f32; 3]> {
        let (bx, bz, top) = (x.floor() as i32, z.floor() as i32, self.player.pos[1] as i32 + 8);
        let air = |y| self.world.get(BlockPos::new(bx, y, bz)) == 0;
        let y = (top - 20..top).rev().find(|&y| !air(y))?;
        (air(y + 1) && air(y + 2)).then_some([bx as f32 + 0.5, y as f32 + 1.0, bz as f32 + 0.5])
    }
    fn tick_vigil(&mut self, night: bool) {
        let me = self.player.pos;
        let dist = |q: BlockPos| (q.x as f32 + 0.5 - me[0]).hypot(q.z as f32 + 0.5 - me[2]);
        let Some(altar) = self.story.altar else {
            if !night || self.ticks % 20 != 0 { return }
            let diamond = self.player.hotbar.inv.s[..crate::inv::CRAFT].iter().any(|s| s.n > 0 && (s.id == DIAMOND || s.id == DIAMOND_ORE));
            let (x, y, z) = (me[0].floor() as i32, me[1].floor() as i32, me[2].floor() as i32);
            let found = (-6..7).flat_map(|dx| (-3..4).flat_map(move |dy| (-6..7).map(move |dz| BlockPos::new(x + dx, y + dy, z + dz)))).find(|&q| self.world.get(q) == LANTERN);
            if let Some(q) = found {
                if !diamond { if self.story.lines.is_empty() { self.story.say("A lanterna espera. Falta o caco da lua.", 0xE8A0A0) } return }
                (self.story.altar, self.story.progress) = (Some(q), 0);
                self.story.say("A Vigília começou. Não se afaste da luz.", 0xF0E4C8);
            }
            return
        };
        let lost = if self.player.vit.health <= 0 { Some("Você caiu.") } else if self.world.get(altar) != LANTERN { Some("A lanterna foi retirada.") } else if dist(altar) > 20.0 { Some("Você se afastou demais.") } else { None };
        if let Some(why) = lost {
            (self.story.altar, self.story.progress) = (None, 0);
            self.story.say(&format!("{why} A Vigília se apagou... outra noite, então."), 0xE8A0A0);
            return
        }
        self.world.time = 18000;   // a noite não passa até o fim da Vigília
        self.story.progress += 1;
        if self.story.progress % 300 == 1 && self.zombies.len() < 8 {
            for k in 0..3 {
                let a = (self.story.progress / 300 * 3 + k) as f32 * 2.4;
                let Some(at) = self.story_ground(altar.x as f32 + a.cos() * 11.0, altar.z as f32 + a.sin() * 11.0) else { continue };
                let mut z = zombie::Zombie::new(at);
                z.rise = zombie::RISE;
                self.zombies.push(z);
            }
        }
        if self.story.progress >= VIGIL { self.world.time = 23500 }
    }
    /// Quase nada na tela: título ao virar o capítulo, legenda enquanto se narra, diário só a pedido.
    pub(crate) fn story_hud(&self) -> Option<Batch> {
        if !self.story_on() || !self.story.started { return None }
        let (w, h) = (self.size.0 as f32, self.size.1);
        let s = rc_core::settings::gui_scale(h).min((w / 250.0).floor()).max(1.0);
        let h = h as f32;
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        // texto centrado, com sombra, que aparece e some suavemente
        let soft = |b: &mut Batch, y: f32, t: &str, col: u32, a: f32| {
            let a = (a.clamp(0.0, 1.0) * 255.0) as u32;
            if a < 8 { return }
            let x = (w - font::width(t) * s) / 2.0;
            font::draw_ex(b, x + s, y + s, s, t, a * 3 / 4, false);
            font::draw_ex(b, x, y, s, t, col << 8 | a, false);
        };
        let fade = |t: u32, total: u32| (t.min(total.saturating_sub(t)) as f32 / 14.0).min(1.0);
        let roman = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
        if self.story.card > 0 {
            let a = fade(self.story.card, CARD);
            match CHAPTERS.get(self.story.stage) {
                Some(ch) => soft(&mut b, 14.0 * s, &format!("{}  ·  {}", roman[self.story.stage], ch.title), 0xE8D4A0, a),
                None => soft(&mut b, 14.0 * s, "O Último Sino", 0xE8D4A0, a),
            }
        }
        if let Some((line, col)) = self.story.lines.front() {
            let a = fade(self.story.shown, Story::hold(line));
            let rows = wrap(line, (w / s - 24.0).min(260.0));
            let top = h - (64.0 + rows.len() as f32 * 10.0) * s;
            for (i, l) in rows.iter().enumerate() { soft(&mut b, top + i as f32 * 10.0 * s, l, *col, a) }
        }
        if self.story.stage == LAST && self.story.altar.is_some() {   // vigília: só um fio de luz enchendo
            let k = self.story.progress.min(VIGIL) as f32 / VIGIL as f32;
            let (x0, half) = (w / 2.0 - 40.0 * s, 80.0 * s);
            quad(&mut b, x0, 6.0 * s, x0 + half, 8.0 * s, 0x0000_0080);
            quad(&mut b, x0, 6.0 * s, x0 + half * k, 8.0 * s, 0xF0D890D0);
        }
        if self.story.diary {
            let width = (w - 12.0 * s).min(230.0 * s);
            let x0 = (w - width) / 2.0;
            let (title, lore) = self.story.page();
            let mut rows: Vec<(String, u32)> = vec![("Diário".into(), 0xE8D4A0FF), (String::new(), 0)];
            rows.push((title, 0xC8B080FF));
            rows.extend(wrap(lore, width / s - 16.0).into_iter().map(|l| (l, 0xE8E4D8FF)));
            if let Some(ch) = CHAPTERS.get(self.story.stage) {
                let n = self.story.progress.min(ch.need);
                let count = if self.story.stage != LAST && ch.need > 1 { format!(" ({n}/{})", ch.need) } else { String::new() };
                rows.push((String::new(), 0));
                rows.push((format!("{}  ·  {}", roman[self.story.stage], ch.title), 0xC8B080FF));
                rows.extend(wrap(&format!("{}{count}", ch.goal), width / s - 16.0).into_iter().map(|l| (l, 0xFFFFFFFF)));
            }
            let height = (rows.len() as f32 * 10.0 + 12.0) * s;
            let y0 = ((h - height) / 2.0).max(2.0 * s);
            quad(&mut b, x0, y0, x0 + width, y0 + height, 0x1A120AD8);
            for (i, (t, c)) in rows.iter().enumerate() { if !t.is_empty() { font::draw(&mut b, x0 + 8.0 * s, y0 + (7.0 + i as f32 * 10.0) * s, s, t, *c) } }
        }
        (!b.vertices.is_empty()).then_some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inv::Stack;

    fn step(g: &mut Game, stage: usize) { g.tick_story(); assert_eq!(g.story.stage, stage, "parou antes do capítulo {}", stage + 1) }

    /// Do prólogo ao final: cada objetivo avança o capítulo e o final sobrevive ao save.
    #[test]
    fn tela_fica_limpa_depois_da_narracao() {
        let mut g = Game::new(&[]);
        g.loaded = true; g.world.time = 1000;
        for _ in 0..3000 { g.tick_story() }
        assert!(g.story_hud().is_none());
        g.replay_story().unwrap();
        assert!(g.story_hud().is_some());
    }

    #[test]
    fn story_can_be_finished() {
        let mut g = Game::new(&[]);
        g.loaded = true; g.world.time = 1000;
        let give = |g: &mut Game, id, n| { g.player.hotbar.inv.s.iter_mut().for_each(|s| *s = Stack::default()); g.player.hotbar.inv.s[0] = Stack { id, n, wear: 0 } };
        step(&mut g, 0);
        give(&mut g, rc_world::block::LOG, 4); step(&mut g, 1);
        give(&mut g, rc_world::block::TORCH, 4); step(&mut g, 2);
        g.story.talked = true; step(&mut g, 3);
        g.player.hotbar.inv.s.iter_mut().for_each(|s| *s = Stack::default());
        g.world.time = 14000; step(&mut g, 3);
        g.world.time = 24100; step(&mut g, 4);
        for _ in 0..3 { g.story.kill() } step(&mut g, 5);
        give(&mut g, IRON_INGOT, 3); step(&mut g, 6);
        give(&mut g, LANTERN, 1); step(&mut g, 7);
        g.story.seen = true; step(&mut g, 8);
        give(&mut g, DIAMOND, 1); step(&mut g, 9);
        // vigília: lanterna no chão, à noite, com o caco
        let p = g.player.pos;
        let at = BlockPos::new(p[0] as i32 + 1, p[1] as i32, p[2] as i32);
        g.world.set(at, LANTERN);
        g.world.time = 14000;
        for _ in 0..VIGIL + 40 { g.ticks += 1; g.tick_story() }
        assert!(g.story.done() && g.story_hud().is_some());
        let dir = std::env::temp_dir().join(format!("historia-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        g.story.save(&dir);
        let mut s = Story::default();
        s.load(&dir);
        assert!(s.done() && s.started);
        std::fs::remove_dir_all(dir).ok();
        crate::sky::set_moon_whole(false);
    }
}

#[cfg(test)]
mod mega_tests {
    use crate::{chicken::Chicken, inv::Stack, Game};
    use rc_world::block::*;

    #[test]
    fn every_animal_leaves_a_body_and_tools_get_enchanted() {
        let mut g = Game::new(&[]);
        g.world = rc_world::World::flat(1);
        for kind in [0u8, 3, 4, 5, 6, 7, 8, 9, 10] {
            g.chickens.clear(); g.drops.clear();
            let mut c = Chicken::of(kind, [30.5, 4.0, 30.5], 7);
            c.dead = 23;
            g.chickens.push(c);
            g.tick_chickens();
            assert!(g.drops.iter().any(|d| is_corpse(d.item)), "bicho {kind} sem corpo");
        }
        (g.player.vit.xp, g.player.creative) = (30, false);
        g.player.hotbar.inv.s[0] = Stack { id: ITEM0 + 10, n: 1, wear: 0 };
        g.player.hotbar.sync();
        g.enchant();
        let id = g.player.hotbar.held();
        assert!(is_enchanted(id) && is_sword(id) && g.player.vit.xp == 5);
        assert!(mine_speed(ENCH0 + 6, STONE) > mine_speed(ITEM0 + 6, STONE));
        assert!(crate::hud::item_name(id).contains("Afiação"));
    }
}
