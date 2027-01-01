//! Modloader: cada pasta ou `.zip` em `mods/` é um mod. Guia: docs/MODDING.md.
//! Lê nome, descrição, foto (`icon.png`/`pack.png`) e os braços de um modelo CEM (`player*.jem`).
use std::{io::Read, path::{Path, PathBuf}, sync::{Arc, RwLock}};

const OFF: &str = "desativados.txt";
const MAX_FILE: usize = 8 << 20;
pub(crate) const ICON: usize = 32;

/// Caixa de braço, já no espaço do braço do jogo (pixels, y para baixo, origem no ombro).
pub(crate) struct ArmBox { pub min: [f32; 3], pub max: [f32; 3], /// retângulo na skin por face (-x, +x, topo, base, frente, costas)
    pub uv: [[f32; 4]; 6], pub over: bool, pivot: [f32; 3], rot: [f32; 3] }
impl ArmBox {
    /// Gira o ponto em torno do pivô do submodelo (X, Y, Z).
    pub fn turn(&self, p: [f32; 3]) -> [f32; 3] {
        let mut q: [f32; 3] = std::array::from_fn(|i| p[i] - self.pivot[i]);
        for (ax, a) in self.rot.iter().enumerate() {
            let ((s, c), u, v) = (a.to_radians().sin_cos(), (ax + 1) % 3, (ax + 2) % 3);
            (q[u], q[v]) = (q[u] * c - q[v] * s, q[u] * s + q[v] * c);
        }
        std::array::from_fn(|i| q[i] + self.pivot[i])
    }
    /// Pixel da skin (x, y) para o ponto `p` da face `i`.
    pub fn texel(&self, i: usize, p: [f32; 3]) -> (usize, usize) {
        let f: [f32; 3] = std::array::from_fn(|k| ((p[k] - self.min[k]) / (self.max[k] - self.min[k]).max(1e-3)).clamp(0.001, 0.999));
        let (s, t) = match i { 0 => (1.0 - f[2], f[1]), 1 => (f[2], f[1]), 2 => (1.0 - f[0], f[2]), 3 => (1.0 - f[0], 1.0 - f[2]), 4 => (f[0], f[1]), _ => (1.0 - f[0], f[1]) };
        let [u1, v1, u2, v2] = self.uv[i];
        (((u1 + s * (u2 - u1)) as usize).min(63), ((v1 + t * (v2 - v1)) as usize).min(63))
    }
}
/// `[braço direito, braço esquerdo]`.
pub(crate) type Arms = [Vec<ArmBox>; 2];

pub(crate) struct Mod { /// o que o mod muda no jogo (mostrado na tela)
    pub status: Status, pub file: String, pub name: String, pub about: String, pub icon: Vec<u32>, pub on: bool, /// `[skin normal, skin fina]`
    arms: [Option<Arc<Arms>>; 2] }

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Status { Arms, BadModel, Nothing }
impl Status {
    pub fn label(self) -> (&'static str, u32) {
        match self { Status::Arms => ("Muda os braços", 0x6FBF4FFF), Status::BadModel => ("Modelo .jem com erro", 0xFF6A5AFF), Status::Nothing => ("Sem efeito no jogo ainda", 0xE0A040FF) }
    }
}

static MODS: RwLock<Option<Vec<Mod>>> = RwLock::new(None);

pub(crate) fn with<T>(f: impl FnOnce(&[Mod]) -> T) -> T {
    if MODS.read().unwrap().is_none() { reload() }
    f(MODS.read().unwrap().as_deref().unwrap_or(&[]))
}
pub(crate) fn reload() { let m = load(Path::new("mods")); *MODS.write().unwrap() = Some(m) }

/// Braços do primeiro mod ligado que tiver modelo (ordem alfabética).
pub(crate) fn arms(slim: bool) -> Option<Arc<Arms>> { with(|m| m.iter().filter(|m| m.on).find_map(|m| m.arms[slim as usize].clone())) }

/// Liga/desliga e grava em `mods/desativados.txt`.
pub(crate) fn toggle(i: usize) -> std::io::Result<()> {
    let off: Vec<String> = with(|m| m.iter().enumerate().filter(|(k, m)| m.on == (*k == i)).map(|(_, m)| m.file.clone()).collect());
    std::fs::write(Path::new("mods").join(OFF), off.join("\n"))?;
    reload();
    Ok(())
}

/// Navegador e celular não têm a pasta `mods/`: o pack dos dedos vai dentro do binário (convidado também vê).
#[cfg(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))]
const BUILTIN: Option<(&str, &[u8])> = Some(("Fingers1_0.zip", include_bytes!("../../../mods/Fingers1_0.zip")));
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
const BUILTIN: Option<(&str, &[u8])> = None;

fn load(root: &Path) -> Vec<Mod> {
    let off = std::fs::read_to_string(root.join(OFF)).unwrap_or_default();
    let mut paths: Vec<PathBuf> = std::fs::read_dir(root).map(|d| d.flatten().map(|e| e.path()).collect()).unwrap_or_default();
    paths.sort();
    let mut found: Vec<Mod> = paths.iter().filter(|p| p.is_dir() || p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")))
        .filter_map(|p| read_mod(p.file_name()?.to_str()?, &Source::open(p)?, &off)).collect();
    if let Some((file, data)) = BUILTIN.filter(|(f, _)| !found.iter().any(|m| m.file == *f)) {
        found.extend(Source::zip(data.to_vec()).and_then(|src| read_mod(file, &src, &off)));
    }
    found
}

fn read_mod(file: &str, src: &Source, off: &str) -> Option<Mod> {
        let text = |n: &str| src.read(n).and_then(|d| String::from_utf8(d).ok());
        let toml = text("mod.toml").unwrap_or_default();
        let key = |k: &str| toml.lines().find_map(|l| l.split_once('=').filter(|(a, _)| a.trim() == k).map(|(_, v)| v.trim().trim_matches('"').to_string()));
        let meta = text("pack.mcmeta").and_then(|t| Json::parse(&t));
        let about = key("description").or_else(|| Some(meta.as_ref()?.get("pack")?.get("description")?.plain())).unwrap_or_default();
        let about = clean(&about);
        let name = key("name").unwrap_or_else(|| Path::new(file).file_stem().and_then(|n| n.to_str()).unwrap_or(file).to_string());
        let icon = ["icon.png", "pack.png"].iter().find_map(|n| icon(&src.read(n)?)).unwrap_or_default();
        let found = std::cell::Cell::new(false);
        let jem = |n: &str| ["emf", "optifine"].iter().find_map(|d| text(&format!("assets/minecraft/{d}/cem/{n}"))).and_then(|t| { found.set(true); parse_jem(&t) }).map(Arc::new);
        let wide = jem("player.jem");
        let slim = jem("player_slim.jem").or_else(|| wide.clone());
        let on = !off.lines().any(|l| l == file);
        let status = if wide.is_some() || slim.is_some() { Status::Arms } else if found.get() { Status::BadModel } else { Status::Nothing };
        Some(Mod { status, name: clean(&name), about, icon, on, arms: [wide, slim], file: file.to_string() })
}

/// Tira os códigos de cor do Minecraft (`§x`) e junta as linhas.
fn clean(t: &str) -> String {
    let mut c = t.chars();
    let mut out = String::new();
    while let Some(x) = c.next() { match x { '§' => { c.next(); } '\n' | '\r' | '\t' => out.push(' '), x => out.push(x) } }
    out.trim().to_string()
}

/// PNG reduzido a ICON x ICON (vizinho mais próximo).
fn icon(png: &[u8]) -> Option<Vec<u32>> {
    let (w, h, px) = crate::skin::decode(png, 1024)?;
    Some((0..ICON * ICON).map(|i| px[(i / ICON * h / ICON) * w + i % ICON * w / ICON]).collect())
}

/// Origem dos arquivos de um mod: pasta ou zip (métodos "store" e "deflate").
enum Source { Dir(PathBuf), Zip(Vec<u8>, Vec<(String, u16, usize, usize, usize)>) }
impl Source {
    fn open(p: &Path) -> Option<Source> {
        if p.is_dir() { return Some(Source::Dir(p.to_path_buf())) }
        if std::fs::metadata(p).ok()?.len() > 64 << 20 { return None }
        Source::zip(std::fs::read(p).ok()?)
    }
    fn zip(d: Vec<u8>) -> Option<Source> {
        let n = |o: usize, len: usize| d.get(o..o + len).map(|b| b.iter().rev().fold(0usize, |a, &x| a << 8 | x as usize));
        let end = (0..=d.len().checked_sub(22)?).rev().take(65_557).find(|&i| d[i..].starts_with(b"PK\x05\x06"))?;
        let (count, mut o, mut list) = (n(end + 10, 2)?, n(end + 16, 4)?, Vec::new());
        for _ in 0..count {
            if !d.get(o..)?.starts_with(b"PK\x01\x02") { return None }
            let len = n(o + 28, 2)?;
            let name = String::from_utf8_lossy(d.get(o + 46..o + 46 + len)?).into_owned();
            list.push((name, n(o + 10, 2)? as u16, n(o + 20, 4)?, n(o + 24, 4)?, n(o + 42, 4)?));
            o += 46 + len + n(o + 30, 2)? + n(o + 32, 2)?;
        }
        Some(Source::Zip(d, list))
    }
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        match self {
            Source::Dir(root) => {
                let mut out = Vec::new();
                std::fs::File::open(root.join(name)).ok()?.take(MAX_FILE as u64).read_to_end(&mut out).ok()?;
                Some(out)
            }
            Source::Zip(d, list) => {
                let &(_, method, packed, size, at) = list.iter().find(|e| e.0 == name)?;
                let head = d.get(at..at + 30)?;
                let start = at + 30 + u16::from_le_bytes([head[26], head[27]]) as usize + u16::from_le_bytes([head[28], head[29]]) as usize;
                let body = d.get(start..start.checked_add(packed)?)?;
                match method { _ if size > MAX_FILE => None, 0 => Some(body.to_vec()), 8 => rc_world::flate::inflate(body, size).ok(), _ => None }
            }
        }
    }
}

/// Braços (e mangas) de um `.jem`. As outras partes do modelo ainda são ignoradas.
fn parse_jem(text: &str) -> Option<Arms> {
    let mut arms: Arms = [Vec::new(), Vec::new()];
    for part in Json::parse(text)?.get("models")?.list() {
        let (side, over) = match part.get("part").and_then(Json::str) { Some("right_arm") => (0, false), Some("left_arm") => (1, false), Some("right_sleeve") => (0, true), Some("left_sleeve") => (1, true), _ => continue };
        let t = part.nums::<3>("translate").unwrap_or_default();
        // o .jem tem x e y invertidos e o pivô no ombro em `translate`
        let local = |p: [f32; 3]| [-p[0] - t[0], -p[1] - t[1], p[2]];
        let subs = part.get("submodels").map(Json::list).unwrap_or(&[]);
        for (node, sub) in std::iter::once((part, false)).chain(subs.iter().map(|s| (s, true))) {
            let origin = if sub { node.nums::<3>("translate").unwrap_or_default() } else { [0.0; 3] };
            let r = if sub { node.nums::<3>("rotate").unwrap_or_default() } else { [0.0; 3] };
            for b in node.get("boxes").map(Json::list).unwrap_or(&[]) {
                let c = b.nums::<6>("coordinates")?;
                let grow = b.get("sizeAdd").and_then(Json::num).unwrap_or(0.0);
                let a = local(std::array::from_fn(|i| origin[i] + c[i] - grow));
                let z = local(std::array::from_fn(|i| origin[i] + c[i] + c[i + 3] + grow));
                let mut uv = [[0.0; 4]; 6];
                for (k, n) in ["uvEast", "uvWest", "uvUp", "uvDown", "uvNorth", "uvSouth"].iter().enumerate() { uv[k] = b.nums::<4>(n)? }
                arms[side].push(ArmBox { min: std::array::from_fn(|i| a[i].min(z[i])), max: std::array::from_fn(|i| a[i].max(z[i])), uv, over, pivot: local(origin), rot: [-r[0], -r[1], r[2]] });
            }
        }
    }
    (arms.iter().all(|a| !a.is_empty() && a.len() <= 128)).then_some(arms)
}

/// JSON mínimo para `pack.mcmeta` e `.jem`.
enum Json { Num(f32), Str(String), List(Vec<Json>), Map(Vec<(String, Json)>), Other }
impl Json {
    fn parse(t: &str) -> Option<Json> { Self::value(&mut t.trim_start_matches('\u{feff}').chars().peekable(), 0) }
    fn value(c: &mut std::iter::Peekable<std::str::Chars>, depth: u8) -> Option<Json> {
        fn skip(c: &mut std::iter::Peekable<std::str::Chars>) { while c.next_if(|x| x.is_whitespace() || *x == ',' || *x == ':').is_some() {} }
        if depth > 32 { return None }
        skip(c);
        Some(match c.next()? {
            '"' => { let mut s = String::new(); loop { match c.next()? { '"' => break, '\\' => s.push(match c.next()? { 'n' => '\n', 't' => '\t', 'u' => { let h: String = c.by_ref().take(4).collect(); u32::from_str_radix(&h, 16).ok().and_then(char::from_u32).unwrap_or('?') } x => x }), x => s.push(x) } } Json::Str(s) }
            '[' => { let mut v = Vec::new(); loop { skip(c); if c.next_if_eq(&']').is_some() { break } v.push(Self::value(c, depth + 1)?) } Json::List(v) }
            '{' => { let mut v = Vec::new(); loop { skip(c); if c.next_if_eq(&'}').is_some() { break } let Json::Str(k) = Self::value(c, depth + 1)? else { return None }; v.push((k, Self::value(c, depth + 1)?)) } Json::Map(v) }
            first => { let mut s = String::from(first); while let Some(x) = c.next_if(|x| x.is_alphanumeric() || "+-.".contains(*x)) { s.push(x) } s.parse().map(Json::Num).unwrap_or(Json::Other) }
        })
    }
    fn get(&self, k: &str) -> Option<&Json> { match self { Json::Map(m) => m.iter().find(|e| e.0 == k).map(|e| &e.1), _ => None } }
    /// Texto do Minecraft: string, lista ou objeto com `text`/`extra`.
    fn plain(&self) -> String {
        match self {
            Json::Str(s) => s.clone(),
            Json::List(v) => v.iter().map(Json::plain).collect(),
            Json::Map(_) => ["text", "extra"].iter().filter_map(|k| self.get(k)).map(Json::plain).collect(),
            _ => String::new(),
        }
    }
    fn list(&self) -> &[Json] { match self { Json::List(v) => v, _ => &[] } }
    fn str(&self) -> Option<&str> { match self { Json::Str(s) => Some(s), _ => None } }
    fn num(&self) -> Option<f32> { match self { Json::Num(n) => Some(*n), _ => None } }
    fn nums<const N: usize>(&self, k: &str) -> Option<[f32; N]> { let v: Vec<f32> = self.get(k)?.list().iter().filter_map(Json::num).collect(); v.try_into().ok() }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test] fn outro_jogador_tem_dedos_e_zumbi_nao() {
        *MODS.write().unwrap() = Some(load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods")));
        let g = crate::Game::new(&[]);
        let other: &'static crate::skin::Skin = Box::leak(Box::new(crate::skin::default_skin()));
        let verts = |zed| crate::skin::with(other, || crate::model::player(&g.player, &crate::anim::Snap { zed, ..Default::default() }, false).vertices.len());
        assert!(verts(false) > verts(true));
    }
    #[test] fn descricao_de_pack_e_status() {
        let j = Json::parse(r#"[{"text":"\u00a7aDedos"},{"text":" ","extra":["novos"]}]"#).unwrap();
        assert_eq!(clean(&j.plain()), "Dedos novos");
        let m = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods"));
        let status = |f: &str| m.iter().find(|m| m.file == f).unwrap().status;
        assert_eq!((status("Fingers1_0.zip"), status("example")), (Status::Arms, Status::Nothing));
    }
    #[test] fn zip_dos_dedos_carrega_com_foto_e_bracos() {
        let m = load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../mods"));
        let f = m.iter().find(|m| m.file == "Fingers1_0.zip").expect("mod dos dedos");
        assert_eq!(f.icon.len(), ICON * ICON);
        for arms in f.arms.iter().map(|a| a.as_ref().expect("braços")) {
            for a in arms.iter() {
                let (lo, hi) = a.iter().filter(|b| !b.over).fold((99f32, -99f32), |(l, h), b| (l.min(b.min[1]), h.max(b.max[1])));
                assert!((lo + 2.0).abs() < 0.1 && (hi - 10.0).abs() < 0.1, "braço de {lo} a {hi}");
            }
        }
    }
}
