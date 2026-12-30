//! Configurações do jogador: arquivo `options.txt` (linhas `chave:valor`, como o vanilla), editadas no menu do jogo (ESC → Options).
//! Variáveis `RC_*` ainda valem como sobrescrita da sessão (scripts/testes), mas o jeito normal é o menu.
//! Itens marcados `*` no menu só valem após reiniciar (backend, vsync, escala, threads).
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gfx { Auto, Gl, Soft, Vulkan }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub gfx: Gfx,        // * renderizador
    pub vsync: bool,     // *
    pub scale: u8,       // * render em 1/N da janela (1..4)
    pub threads: u8,     // * threads do raster soft (0 = automático)
    pub fps: u16,        // limite de FPS (0 = ilimitado)
    pub view: u8,        // distância de renderização em chunks (2..64)
    pub fov: u8,         // 50..110
    pub sens: u8,        // sensibilidade do mouse em % (25..200)
    pub fullscreen: bool,
    pub fog: bool,       // névoa de distância escondendo a borda do mundo carregado (GL), na hora
    pub lod: bool,       // LOD de chunks distantes (malha simplificada), na hora
    pub auto: bool,      // governador de desempenho: reduz distância/efeitos sozinho se o FPS cair, e devolve quando sobra
    pub mips: bool,      // mipmap trilinear das texturas (GL), na hora
    pub icons3d: bool,   // ícones de bloco em 3D na hotbar/inventário, na hora
    pub sfx: u8,         // volume dos efeitos em %
    pub gui: u8,         // escala da interface (0 = automática)
    pub music: u8,       // volume da música em % (0 = desligada)
    pub bob: bool,       // balanço da câmera ao andar
    pub invert: bool,    // inverte o eixo Y do mouse
    pub show_fps: bool,  // contador de FPS no canto da tela (sem F3, ex.: Android)
    pub shadows: bool,   // shaders 16x (GL): sombra suave, luz de sol/céu, água com reflexo; vale na hora
    pub shlite: bool,    // shaders leves: mesma luz, sem a sombra do sol e sem o reflexo do terreno na água
    pub aa: u8,          // * MSAA do GL: 0 (off), 2, 4 ou 8 amostras (cai para o maior suportado)
    pub res3d: u8,      // resolução do mundo 3D em % (só OpenGL/WebGL)
    pub framegen: bool, // gerador de quadros 2x (só OpenGL/WebGL)
}
/// Build do Raspberry Pi 3B 32 bits (`build.sh` passa `--cfg pi3`): gráficos fixos no mínimo, 480p, tela cheia.
#[allow(unexpected_cfgs)]
pub const PI3: bool = cfg!(pi3);
impl Settings {
    /// Perfil Pi 3B: aprimoramentos sempre desligados (o menu não consegue religar).
    pub fn lite(&mut self) {
        if self.gfx == Gfx::Vulkan { self.gfx = Gfx::Auto }
        (self.shadows, self.framegen, self.mips, self.icons3d, self.bob, self.fog, self.vsync) = (false, false, false, false, false, false, false);
        (self.lod, self.auto, self.fullscreen) = (true, true, true);
        (self.aa, self.scale, self.res3d, self.fps) = (0, 1, 100, 30);
        self.view = self.view.min(4);
    }
}
impl Default for Settings {
    fn default() -> Self { Self { shlite: false, gfx: Gfx::Auto, vsync: false, scale: 1, threads: 0, fps: 0, view: 6, fov: 70, sens: 100, gui: 0, sfx: 100, music: 50, fullscreen: false, aa: 4, fog: true, lod: false, auto: false, mips: true, icons3d: true, shadows: false, show_fps: false, bob: true, invert: false, framegen: false, res3d: 100 } }
}

pub const FPS_STEPS: [u16; 6] = [0, 30, 60, 120, 144, 240];
pub const THREAD_STEPS: [u8; 5] = [0, 1, 2, 4, 8];
const FILE: &str = "options.txt";
const GFX: [(&str, Gfx); 4] = [("auto", Gfx::Auto), ("gl", Gfx::Gl), ("soft", Gfx::Soft), ("vulkan", Gfx::Vulkan)];

impl Settings {
    fn set_kv(&mut self, k: &str, v: &str) {
        let n = || v.trim().parse::<i64>().ok();
        match k.trim() {
            "gfx" => if let Some(g) = GFX.iter().find(|g| g.0 == v.trim()) { self.gfx = g.1 },
            "res3d" => self.res3d = v.trim().parse().unwrap_or(100).clamp(50, 100),
            "framegen" => self.framegen = v.trim() == "true" || v.trim() == "1",
            "vsync" => self.vsync = v.trim() == "true" || v.trim() == "1",
            "fullscreen" => self.fullscreen = v.trim() == "true" || v.trim() == "1",
            "scale" => if let Some(n) = n() { self.scale = n.clamp(1, 4) as u8 },
            "threads" => if let Some(n) = n() { self.threads = n.clamp(0, 16) as u8 },
            "fps" => if let Some(n) = n() { self.fps = n.clamp(0, 1000) as u16 },
            "fog" => self.fog = v.trim() == "true" || v.trim() == "1",
            "lod" => self.lod = v.trim() == "true" || v.trim() == "1",
            "auto" => self.auto = v.trim() == "true" || v.trim() == "1",
            "mips" => self.mips = v.trim() == "true" || v.trim() == "1",
            "icons3d" => self.icons3d = v.trim() == "true" || v.trim() == "1",
            "shadows" => self.shadows = v.trim() == "true" || v.trim() == "1",
            "shlite" => self.shlite = v.trim() == "true" || v.trim() == "1",
            "show_fps" => self.show_fps = v.trim() == "true" || v.trim() == "1",
            "bob" => self.bob = v.trim() == "true" || v.trim() == "1",
            "invert" => self.invert = v.trim() == "true" || v.trim() == "1",
            "aa" => if let Some(n) = n() { self.aa = [0, 2, 4, 8].into_iter().filter(|&a| a as i64 <= n.max(0)).max().unwrap_or(0) },
            "view" => if let Some(n) = n() { self.view = n.clamp(2, 64) as u8 },
            "fov" => if let Some(n) = n() { self.fov = n.clamp(50, 110) as u8 },
            "sfx" => if let Some(n) = n() { self.sfx = n.clamp(0, 100) as u8 },
            "gui" => if let Some(n) = n() { self.gui = n.clamp(0, 4) as u8 },
            "music" => if let Some(n) = n() { self.music = n.clamp(0, 100) as u8 },
            "sens" => if let Some(n) = n() { self.sens = n.clamp(25, 200) as u8 },
            _ => {}
        }
    }
    pub fn parse(text: &str) -> Self { let mut s = Self::default(); for l in text.lines() { if let Some((k, v)) = l.split_once(':') { s.set_kv(k, v) } } s }
    pub fn to_text(&self) -> String {
        let g = GFX.iter().find(|g| g.1 == self.gfx).unwrap().0;
        format!("gfx:{g}\nvsync:{}\nscale:{}\nthreads:{}\nfps:{}\nview:{}\nfov:{}\nsens:{}\nfullscreen:{}\naa:{}\nmips:{}\nicons3d:{}\nauto:{}\nlod:{}\nfog:{}\nmusic:{}\nbob:{}\ninvert:{}\nsfx:{}\ngui:{}\nshadows:{}\nshow_fps:{}\nframegen:{}\nres3d:{}\nshlite:{}\n", self.vsync, self.scale, self.threads, self.fps, self.view, self.fov, self.sens, self.fullscreen, self.aa, self.mips, self.icons3d, self.auto, self.lod, self.fog, self.music, self.bob, self.invert, self.sfx, self.gui, self.shadows, self.show_fps, self.framegen, self.res3d, self.shlite)
    }
    /// Sobrescritas `RC_*` (só nesta sessão).
    fn env(&mut self) {
        for (e, k) in [("RC_GFX", "gfx"), ("RC_VSYNC", "vsync"), ("RC_SCALE", "scale"), ("RC_THREADS", "threads"), ("RC_FPS", "fps"), ("RC_VIEW", "view"), ("RC_AA", "aa"), ("RC_MIPS", "mips"), ("RC_ICONS3D", "icons3d"), ("RC_AUTO", "auto"), ("RC_LOD", "lod"), ("RC_FOG", "fog"), ("RC_SHADOWS", "shadows"), ("RC_FRAMEGEN", "framegen"), ("RC_RES", "res3d")] {
            if let Ok(v) = std::env::var(e) { self.set_kv(k, &v) }
        }
        if std::env::var_os("RC_FULLSCREEN").is_some() { self.fullscreen = true }
    }
    /// Passo do botão `i` do menu (`dir` = +1 / -1; cíclico nas listas, limitado nas faixas).
    pub fn step(&mut self, i: usize, dir: i32) {
        fn cyc<T: Copy + PartialEq>(v: &mut T, l: &[T], d: i32) { let p = l.iter().position(|x| x == v).unwrap_or(0) as i32; *v = l[(p + d).rem_euclid(l.len() as i32) as usize] }
        match i {
            0 => self.view = (self.view as i32 + dir).clamp(2, 64) as u8,
            1 => self.fov = (self.fov as i32 + dir * 5).clamp(50, 110) as u8,
            2 => self.sens = (self.sens as i32 + dir * 25).clamp(25, 200) as u8,
            3 => cyc(&mut self.fps, &FPS_STEPS, dir),
            4 => self.fullscreen = !self.fullscreen,
            5 => self.vsync = !self.vsync,
            6 => { let l: Vec<Gfx> = GFX.iter().map(|g| g.1).collect(); cyc(&mut self.gfx, &l, dir) }
            7 => self.scale = (self.scale as i32 - 1 + dir).rem_euclid(4) as u8 + 1,
            8 => cyc(&mut self.threads, &THREAD_STEPS, dir),
            9 => cyc(&mut self.aa, &[0, 2, 4, 8], dir),
            10 => self.mips = !self.mips,
            11 => self.icons3d = !self.icons3d,
            12 => self.auto = !self.auto,
            13 => self.lod = !self.lod,
            14 => self.fog = !self.fog,
            15 => self.music = (self.music as i32 + dir * 10).clamp(0, 100) as u8,
            16 => self.bob = !self.bob,
            17 => self.invert = !self.invert,
            19 => self.gui = (self.gui as i32 + dir).rem_euclid(5) as u8,
            18 => self.sfx = (self.sfx as i32 + dir * 10).clamp(0, 100) as u8,
            // Sim → Leve → Não
            22 => (self.shadows, self.shlite) = match (self.shadows, self.shlite) { (true, false) => (true, true), (true, true) => (false, false), _ => (true, false) },
            23 => self.show_fps = !self.show_fps,
            24 => self.framegen = !self.framegen,
            25 => cyc(&mut self.res3d, &[100, 85, 70, 50], dir),
            _ => {}
        }
    }
}

/// Nível do governador (0 = tudo no máximo … 5): só leitura p/ o renderizador; quem escreve é o jogo.
static PERF: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);
pub fn perf() -> u8 { PERF.load(std::sync::atomic::Ordering::Relaxed) }
pub fn set_perf(l: u8) { PERF.store(l, std::sync::atomic::Ordering::Relaxed) }

fn cell() -> &'static Mutex<Settings> {
    static S: OnceLock<Mutex<Settings>> = OnceLock::new();
    S.get_or_init(|| {
        let mut s = Settings::parse(&std::fs::read_to_string(FILE).unwrap_or_default());
        s.env(); if PI3 { s.lite() } Mutex::new(s)
    })
}
/// Configurações atuais (cópia barata).
/// Escala da interface para uma janela de altura `h`: automática, ou a escolhida (nunca maior que a automática).
pub fn gui_scale(h: u32) -> f32 {
    let auto = (h / 240).max(1);
    (match get().gui { 0 => auto, n => (n as u32).min(auto) }) as f32
}
pub fn get() -> Settings { *cell().lock().unwrap() }
/// Troca e grava `options.txt` (falha de I/O é ignorada: o jogo segue com o valor em memória).
pub fn set(mut s: Settings) { if PI3 { s.lite() } *cell().lock().unwrap() = s; let _ = std::fs::write(FILE, s.to_text()); }

#[cfg(test)] mod t { use super::*;
    #[test] fn texto_ida_e_volta() {
        let mut s = Settings::default(); for i in 0..16 { s.step(i, 1); s.step(i, 1) }
        assert_eq!(Settings::parse(&s.to_text()), s);
        assert_eq!(Settings::parse("view:99\nfov:1\nlixo\nsens:abc").view, 64);
        let mut d = Settings::default(); d.step(7, 1); assert_eq!(d.scale, 2); d.step(7, -1); d.step(7, -1); assert_eq!(d.scale, 4);
    } }
