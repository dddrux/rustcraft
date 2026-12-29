//! Conversa estilo RPG: caixa na base da tela, texto aparecendo aos poucos e perguntas para escolher.
//! A história fica em `NODES` (dados): novo assunto = nova linha e o índice dela em `ROOT` ou no `next` de outra.
use crate::{font, hud::{quad, ring, SELECTED, SLOT}};
use rc_gfx::{Batch, Pipeline};

/// O que a conversa precisa saber sobre a pessoa.
#[derive(Clone, Copy)]
pub struct Who { pub seed: u32, pub female: bool, pub talks: u32, /// missões já cumpridas
    pub quests: u32, pub building: bool, pub village: bool, /// é noite; bichos vivos por perto: galinhas, bois e porcos, ovelhas e porquinhos
    pub night: bool, pub animals: [u8; 3] }

struct Node { ask: &'static str, pages: &'static [&'static str], next: &'static [usize] }
const fn n(ask: &'static str, pages: &'static [&'static str], next: &'static [usize]) -> Node { Node { ask, pages, next } }

/// Índices com texto montado pela pessoa.
const YOU: usize = 0;
const NOW: usize = 1;
const SECRET: usize = 14;
const SEEN: usize = 15;
const ROOT: &[usize] = &[YOU, NOW, 2, 6, 9, 12, SECRET];

const NODES: &[Node] = &[
    n("Quem é você?", &[], &[]),
    n("O que está fazendo?", &[], &[SEEN]),
    n("O que aconteceu com a lua?", &[
        "Meu avô chamava ela de Lanterna Velha. Era quadrada, inteira. Dava para andar à noite só com a luz dela.",
        "Então veio a Noite dos Cacos. Um estalo, como gelo num lago... e o céu ficou cheio de riscos de fogo.",
        "Desde então ela está assim, faltando pedaços. A gente finge que se acostumou.",
    ], &[3, 4, 5]),
    n("Quem quebrou a lua?", &[
        "Depende de quem conta. Os mineradores dizem que cavamos fundo demais e acordamos algo embaixo.",
        "Os mais velhos culpam os Lanterneiros: tentaram puxar a força da lua para dentro de cristais.",
        "E tem quem jure que alguma coisa veio de fora e bateu nela. Eu? Só sei que ninguém pediu desculpas.",
    ], &[11]),
    n("Onde caíram os pedaços?", &[
        "Por toda parte. Os pequenos viraram poeira. Os grandes abriram buracos que ainda brilham, dizem.",
        "O maior caiu para o leste, além de onde qualquer um daqui já andou. Quem foi procurar não voltou.",
    ], &[]),
    n("E se a lua terminar de cair?", &[
        "...Não gosto dessa pergunta. Algumas noites juro que ela está maior do que ontem.",
        "Se for para cair, que me encontre com a casa pronta e a tocha acesa.",
    ], &[]),
    n("Quem são os zumbis?", &[
        "Gente. Era gente como nós. A poeira dos cacos entrava pelo nariz, pelos olhos... e a pessoa mudava.",
        "Primeiro esqueciam os nomes. Depois o caminho de casa. Por último, que um dia foram alguém.",
        "Dizem que só saem à noite porque o que restou da lua ainda os chama.",
    ], &[7, 8]),
    n("Dá para curá-los?", &[
        "Uns curandeiros tentaram com água de poço, ervas, rezas. Nada que eu tenha visto funcionar.",
        "Mas há quem diga que os Lanterneiros deixaram anotações. Se existem, estão debaixo da terra.",
    ], &[11]),
    n("Você perdeu alguém?", &[
        "...Perdi. Todo mundo aqui perdeu.",
        "Falam que alguns Mudados ainda param diante da antiga porta, como se esperassem abrir. Por isso não olho muito.",
    ], &[]),
    n("Como era o mundo antes?", &[
        "Havia cidades de pedra ligadas por estradas, mercados, torres com vidro em todas as janelas.",
        "Os Lanterneiros cuidavam de tudo. Sabiam guardar luz em cristal e fazer coisas que hoje chamamos de magia.",
        "Depois dos Cacos, as cidades ficaram vazias. Nós não somos o fim delas. Somos o recomeço.",
    ], &[10, 11]),
    n("Por que vocês constroem em volta de poços?", &[
        "Porque a água lavava a poeira. Quem tinha poço na Noite dos Cacos teve mais chance de continuar sendo gente.",
        "Virou costume: primeiro o poço, depois as casas, depois um caminho de cada porta até a água.",
    ], &[]),
    n("Quem eram os Lanterneiros?", &[
        "Estudiosos. Olhavam para o céu como a gente olha para uma horta.",
        "Na última noite, um deles teria tocado um sino por horas, avisando. Quase ninguém saiu de casa.",
        "Se achar uma ruína com um quadrado partido ao meio, entre com tocha. E não confie no silêncio.",
    ], &[]),
    n("Algum conselho para sobreviver?", &[
        "Antes de escurecer, tenha teto, tocha e comida. Nessa ordem.",
        "Árvore se corta de baixo para cima, e casa boa começa pelos cantos.",
    ], &[]),
    n("Até mais.", &[], &[]),
    n("Você parece guardar um segredo...", &[
        "Já que você sempre volta... vou contar. Eu ainda tenho um pedaço. Um caco pequeno, frio como poço.",
        "Em noite clara ele vibra, e eu escuto algo como vozes. Uma delas repete: \"leste, leste\".",
        "Não conte a ninguém. E se um dia for para lá, volte para me dizer o que viu.",
    ], &[]),
    n("O que você viu por aqui?", &[], &[]),
];
const BYE: usize = 13;

pub fn name(w: Who) -> &'static str {
    const F: [&str; 10] = ["Iara", "Brisa", "Lia", "Nara", "Dalva", "Cora", "Jandira", "Maia", "Rosa", "Tainá"];
    const M: [&str; 10] = ["Bento", "Caio", "Dario", "Iberê", "Joaquim", "Tomé", "Raul", "Anselmo", "Davi", "Moacir"];
    if w.female { F[w.seed as usize / 7 % 10] } else { M[w.seed as usize / 7 % 10] }
}
/// Falas que dependem de quem é a pessoa.
fn pages(i: usize, w: Who) -> Vec<String> {
    const PAST: [&str; 5] = [
        "Minha família tecia redes. O rio secou quando um caco caiu na nascente.",
        "Nasci depois dos Cacos. Nunca vi a lua inteira, só ouvi contar.",
        "Eu era de uma cidade de pedra. Vim andando por muitas noites até parar aqui.",
        "Minha mãe era curandeira. Guardo as receitas dela, mesmo sem entender todas.",
        "Meu pai vigiava a estrada. Uma noite saiu com a tocha e a tocha voltou sozinha.",
    ];
    match i {
        YOU => vec![format!("Me chamo {}. {}", name(w), PAST[w.seed as usize / 11 % 5]), if w.village { "Agora esta vila é meu lar.".into() } else { "Ainda procuro um lugar para chamar de lar.".into() }],
        NOW => vec![if w.building { "Levantando uma casa. Uma tábua de cada vez, que é como se levanta um povo.".into() } else if w.village { "Cuidando da vila e olhando o céu. Alguém precisa fazer as duas coisas.".into() } else { "Andando, juntando madeira, procurando um bom chão.".into() }],
        SEEN => {
            let seen: Vec<String> = [("galinha", "galinhas"), ("boi ou porco", "bois e porcos"), ("ovelha ou porquinho", "ovelhas e porquinhos")].iter().zip(w.animals)
                .filter(|x| x.1 > 0).map(|((one, many), k)| format!("{k} {}", if k == 1 { one } else { many })).collect();
            vec![if seen.is_empty() { "Nenhum bicho por perto. Quieto demais.".into() } else { format!("Contei aqui perto: {}.", seen.join(", ")) },
                if w.night { "E é noite. Não se afaste da luz.".into() } else { "Aproveite o dia enquanto há sol.".into() }]
        }
        _ => NODES[i].pages.iter().map(|s| s.to_string()).collect(),
    }
}

/// Missões além do tronco: item, quantidade, XP, pedido e agradecimento. Cada uma cumprida passa para a seguinte.
pub fn wish(n: u32) -> (u16, u8, u32, &'static str, &'static str) {
    use rc_world::block::*;
    match n % 12 {
        0 => (COBBLE, 1, 3, "Pedregulho também serve.", "Pedregulho! Vai firmar o meu chão."),
        1 => (COOKED_CHICKEN, 1, 10, "Ando sonhando com frango assado.", "Frango quente! Há quanto tempo."),
        2 => (BREAD, 1, 8, "Faz tempo que não como pão de verdade.", "Pão fresco! Você plantou o trigo?"),
        3 => (BONE, 1, 5, "Preciso de um osso para fazer agulhas.", "Bom osso. Vai render várias agulhas."),
        4 => (TORCH, 1, 4, "A noite anda escura. Uma tocha ajudaria.", "Luz! Hoje durmo mais tranquilo."),
        5 => (FEATHER, 1, 6, "Se achar uma pena, guardo para você.", "Uma pena inteira. Obrigado."),
        6 => (COAL, 5, 12, "Me arranja 5 carvões? O fogo está morrendo.", "Carvão! A lareira agradece."),
        7 => (IRON_INGOT, 3, 20, "Com 3 lingotes de ferro eu conserto as ferramentas.", "Ferro bom. Agora vai dar trabalho direito."),
        8 => (WHEAT, 6, 10, "Preciso de 6 trigos para replantar o canteiro.", "Que trigo bonito. Vai dar colheita."),
        9 => (STICK, 8, 5, "8 gravetos, para os cabos.", "Cabos novos para todo mundo."),
        10 => (PLANKS, 16, 8, "16 tábuas de carvalho fechariam meu telhado.", "Telhado fechado, enfim."),
        _ => (DIAMOND, 1, 40, "Dizem que os Lanterneiros usavam diamante. Você traria um?", "...É igual ao que meu avô descrevia."),
    }
}

pub struct Dialog { pub person: usize, who: Who, pages: Vec<String>, page: usize, next: &'static [usize], node: usize, sel: usize, start: u64, full: bool, asked: u32 }

impl Dialog {
    pub fn new(person: usize, who: Who, now: u64) -> Self {
        let hello = if who.talks == 0 { ["Ah! Um rosto novo. Faz tempo que não vejo um.", "Calma, não se assuste. Você também é dos que sobraram?"][who.seed as usize % 2] }
            else { ["Você voltou. Isso é raro hoje em dia.", "Bom te ver inteiro. O que quer saber?", "Opa! Sente-se, a noite é longa."][who.talks as usize % 3] };
        let job = ["lenhador", "construtor", "guarda", "lavrador", "minerador"][who.seed as usize / 7 % 5];
        Self { person, who, pages: vec![format!("{hello} Eu trabalho como {job}. Se me trouxer um tronco, agradeço. {}", wish(who.seed.wrapping_add(who.quests)).3)], page: 0, next: &[], node: usize::MAX, sel: 0, start: now, full: false, asked: 0 }
    }
    pub fn seed(&self) -> u32 { self.who.seed }
    /// Troca a fala de abertura.
    pub fn say(&mut self, t: &str) { self.pages = vec![t.into()]; self.page = 0 }
    pub fn also(&mut self, t: &str) { self.pages.push(t.into()) }
    /// Texto corrido da fala atual.
    pub fn line(&self) -> &str { &self.pages[self.page] }
    fn typed(&self, now: u64) -> usize { if self.full { usize::MAX } else { (now - self.start) as usize * 3 } }
    fn done_typing(&self, now: u64) -> bool { self.typed(now) >= self.line().chars().count() }
    /// Perguntas disponíveis agora (só depois da última página). O segredo pede visitas.
    pub fn options(&self, now: u64) -> Vec<usize> {
        if self.page + 1 < self.pages.len() || !self.done_typing(now) { return vec![] }
        let mut v: Vec<usize> = if self.next.is_empty() { ROOT.iter().copied().filter(|&i| i != SECRET || self.who.talks >= 3).collect() } else { self.next.to_vec() };
        if !self.next.is_empty() { v.push(usize::MAX) }   // voltar
        v.push(BYE);
        v
    }
    /// Espaço, Enter ou clique fora das opções: completa o texto ou passa a página.
    pub fn advance(&mut self, now: u64) {
        if !self.done_typing(now) { self.full = true } else if self.page + 1 < self.pages.len() { (self.page, self.start, self.full) = (self.page + 1, now, false) }
    }
    /// Escolhe a opção `k`. true = a conversa acabou.
    pub fn choose(&mut self, k: usize, now: u64) -> bool {
        let Some(&i) = self.options(now).get(k) else { return false };
        if i == BYE { return true }
        (self.page, self.sel, self.start, self.full) = (0, 0, now, false);
        if i == usize::MAX { self.next = &[]; self.pages = vec!["Claro. Mais alguma coisa?".into()]; return false }
        (self.node, self.pages, self.next) = (i, pages(i, self.who), NODES[i].next);
        self.asked |= 1 << i;
        false
    }
    pub fn step(&mut self, d: i32, now: u64) { let n = self.options(now).len() as i32; if n > 0 { self.sel = (self.sel as i32 + d).rem_euclid(n) as usize } }
    pub fn selected(&self) -> usize { self.sel }
    /// Mouse em `c`: opção embaixo dele (também passa a ser a marcada).
    pub fn hover(&mut self, w: u32, h: u32, c: (f32, f32), now: u64) -> Option<usize> {
        let l = self.layout(w, h, now);
        let k = (0..self.options(now).len()).find(|&k| { let y = l.opts + k as f32 * 13.0 * l.s; c.0 >= l.x0 && c.0 < l.x1 && c.1 >= y && c.1 < y + 11.0 * l.s });
        if let Some(k) = k { self.sel = k }
        k
    }
    fn layout(&self, w: u32, h: u32, now: u64) -> Layout {
        let s = rc_core::settings::gui_scale(h).min((w as f32 / 250.0).floor()).max(1.0);
        let width = (w as f32 - 8.0 * s).min(320.0 * s);
        let x0 = (w as f32 - width) / 2.0;
        let lines = wrap(self.line(), width / s - 16.0);
        let n = self.options(now).len();
        let text = lines.len().max(3) as f32 * 10.0 + 10.0;
        let height = (text + n as f32 * 13.0) * s;
        let y0 = (h as f32 - height - 42.0 * s).max(14.0 * s);   // acima da hotbar e dos corações
        Layout { s, x0, x1: x0 + width, y0, y1: y0 + height, opts: y0 + (text + 2.0) * s, lines }
    }
    pub fn draw(&self, w: u32, h: u32, now: u64) -> Batch {
        let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
        let Layout { s, x0, x1, y0, y1, opts, lines } = self.layout(w, h, now);
        // mesmo desenho da hotbar: quadrados pretos translúcidos, separados; o escolhido ganha borda clara fina
        let text_end = opts - 2.0 * s;
        quad(&mut b, x0, y0, x1, text_end, SLOT);
        let who = name(self.who);
        quad(&mut b, x0, y0 - 14.0 * s, x0 + (font::width(who) + 12.0) * s, y0 - 2.0 * s, SLOT);
        font::draw(&mut b, x0 + 6.0 * s, y0 - 11.0 * s, s, who, 0xFFFFFFFF);
        let mut left = self.typed(now);
        for (i, t) in lines.iter().enumerate() {
            let part: String = t.chars().take(left).collect();
            left = left.saturating_sub(t.chars().count() + 1);
            font::draw(&mut b, x0 + 8.0 * s, y0 + (8.0 + i as f32 * 10.0) * s, s, &part, 0xFFFFFFFF);
        }
        let list = self.options(now);
        for (k, &i) in list.iter().enumerate() {
            let ask = if i == usize::MAX { "Outro assunto." } else { NODES[i].ask };
            let seen = i < 32 && self.asked >> i & 1 == 1;
            let col = if k == self.sel { 0xFFFFFFFF } else if seen { 0x8A8A8AFF } else { 0xC8C8C8FF };
            let y = opts + k as f32 * 13.0 * s;
            quad(&mut b, x0, y, x1, y + 11.0 * s, SLOT);
            if k == self.sel { ring(&mut b, x0, y, x1 - x0, 11.0 * s, s, SELECTED) }
            font::draw(&mut b, x0 + 8.0 * s, y + 2.0 * s, s, &format!("{}. {ask}", k + 1), col);
        }
        if list.is_empty() && self.done_typing(now) && now / 10 % 2 == 0 { font::draw(&mut b, x1 - 12.0 * s, y1 - 11.0 * s, s, ">", 0xFFFFFFFF) }
        b
    }
}
struct Layout { s: f32, x0: f32, x1: f32, y0: f32, y1: f32, opts: f32, lines: Vec<String> }
/// Quebra em linhas de até `max` unidades de fonte.
pub(crate) fn wrap(t: &str, max: f32) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for word in t.split(' ') {
        match v.last_mut() {
            Some(l) if font::width(l) + 4.0 + font::width(word) <= max => { l.push(' '); l.push_str(word) }
            _ => v.push(word.into()),
        }
    }
    v
}

#[cfg(test)]
mod seen_tests {
    #[test] fn counts_animals() {
        let w = super::Who { seed: 1, female: true, talks: 0, quests: 0, building: false, village: false, night: true, animals: [1, 2, 0] };
        assert_eq!(super::pages(super::SEEN, w)[0], "Contei aqui perto: 1 galinha, 2 bois e porcos.");
    }
}
