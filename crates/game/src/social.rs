//! Multijogador: apelido e skin de cada um, e o nome em cima da cabeça.
use crate::{skin, skingen, Game};
use rc_gfx::{Batch, Pipeline};
use std::{collections::HashMap, sync::Mutex};

/// Letras, números, `_` e `-`, até 16.
pub fn clean(n: &str) -> String { n.chars().filter(|c| c.is_alphanumeric() || matches!(c, '_' | '-')).take(16).collect() }

pub fn my_nick() -> String {
    let n = clean(&std::env::var("RC_NICK").ok().or_else(|| std::fs::read_to_string("nick.txt").ok()).unwrap_or_default());
    if n.is_empty() { "Jogador".into() } else { n }
}

/// Skin escolhida com /skin: (mulher, semente).
pub fn my_skin() -> Option<(bool, u32)> {
    let s = std::fs::read_to_string("skin.txt").ok()?;
    let (f, seed) = s.trim().split_once(' ')?;
    Some((f == "1", seed.parse().ok()?))
}

/// Skins geradas dos outros; o teto impede que um par mande sementes sem fim e encha a memória.
fn remote_skin(female: bool, seed: u32) -> Option<&'static skin::Skin> {
    static CACHE: Mutex<Option<HashMap<(bool, u32), &'static skin::Skin>>> = Mutex::new(None);
    let mut c = CACHE.lock().unwrap();
    let c = c.get_or_insert_with(HashMap::new);
    if let Some(s) = c.get(&(female, seed)) { return Some(s) }
    if c.len() >= 64 { return None }
    let s: &'static skin::Skin = Box::leak(Box::new(skin::Skin::from_pixels(skingen::generate(female, seed))));
    c.insert((female, seed), s);
    Some(s)
}

/// Linha de rede: `N <id> <f|m|-> <semente> <apelido>`.
pub fn line(id: u32) -> String {
    let (f, seed) = my_skin().map_or(("-", 0), |(f, s)| (if f { "f" } else { "m" }, s));
    format!("N {id} {f} {seed} {}", my_nick())
}

impl Game {
    pub(crate) fn set_tag(&mut self, id: u32, kind: &str, seed: &str, nick: &str) {
        let s = match (kind, seed.parse::<u32>()) { ("f" | "m", Ok(seed)) => remote_skin(kind == "f", seed), _ => None };
        let old = self.tags.insert(id, (clean(nick), s));
        // convidado trocou de apelido: os bichos dele continuam dele
        if let Some((old, _)) = old.filter(|_| !self.guest()) { if old != clean(nick) { self.rename_owner(&old, &clean(nick)) } }
    }

    /// Nomes como placas viradas para a câmera (`yaw`, `pitch`).
    pub(crate) fn name_tags(&self, yaw: f32, pitch: f32) -> Batch {
        let mut out = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Entity, vertices: vec![], indices: vec![], id: 0 };
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        // direita e cima da câmera (frente = (-sen yaw, 0, cos yaw), inclinada por pitch)
        let right = [-cy, 0.0, -sy];
        let up = [-sy * sp, cp, cy * sp];
        for (id, (p, _)) in &self.peers {
            let Some((name, _)) = self.tags.get(id).filter(|t| !t.0.is_empty()) else { continue };
            let mut text = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Ui, vertices: vec![], indices: vec![], id: 0 };
            crate::font::draw_ex(&mut text, -crate::font::width(name) / 2.0, -4.0, 1.0, name, 0xFFFF_FFFF, false);
            let base = out.vertices.len() as u32;
            let head = [p.pos[0], p.pos[1] + 2.2, p.pos[2]];
            const K: f32 = 1.0 / 40.0;
            for mut v in text.vertices {
                let (x, y) = (v.pos[0] * K, -v.pos[1] * K);
                v.pos = std::array::from_fn(|i| head[i] + right[i] * x + up[i] * y);
                out.vertices.push(v);
            }
            // os dois lados, para não depender da ordem dos cantos
            for t in text.indices.chunks_exact(3) { out.indices.extend([t[0], t[1], t[2], t[0], t[2], t[1]].map(|i| i + base)) }
        }
        out
    }
}
