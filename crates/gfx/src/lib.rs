//! Camada gráfica ÚNICA. O jogo só gera `DrawList`; backends só implementam `Backend`.
//! Soft/GL/Vulkan compartilham: formato de vértice, lista de draw e o mesmo "shader" lógico (`Pipeline`).
//! Assim nada é escrito 2x: a paridade é garantida pelo trait + testes de imagem em `backend_conformance`.
pub mod atlas;
pub mod pool;
pub mod soft;
#[cfg(feature = "vulkan")] mod dl;
#[cfg(feature = "vulkan")] pub mod spirv;
#[cfg(feature = "gl")] pub mod gl;
pub mod arena;
#[cfg(feature = "vulkan")] pub mod vulkan;

/// Vértice compacto: posição, uv (1/16 de texel; repete a cada 16 texels), cor empacotada e `tile` do atlas (`atlas::tile`; 0 = só cor).
#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub pos: [f32; 3], pub uv: [u16; 2], pub rgba: u32, pub tile: u16 }

/// Pipelines fixos: poucos estados = poucos trocas = rápido em GPUs fracas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// `Hand`: mão/item em 1ª pessoa — usa `DrawList::hand_proj` (profundidade espremida: sempre na frente do mundo, sem atravessar paredes).
pub enum Pipeline { Opaque, Cutout, Translucent, Ui, Hand, Water, Entity, /// corpo do jogador meio transparente (pontilhado): câmera colada nele
    Ghost }

/// Um lote de triângulos já em espaço de mundo. Um lote por seção de chunk (16³).
/// `id` != 0 = malha estática (chunk): o GL guarda na GPU e não reenvia; mudou a malha = id novo (`Batch::fresh_id`). 0 = reenviada todo quadro (HUD, mão).
pub struct Batch { pub pipeline: Pipeline, pub vertices: Vec<Vertex>, pub indices: Vec<u32>, pub id: u64,
    /// Fim (em índices) dos grupos, 7 por seção 16³: faces -x,+x,-y,+y,-z,+z e sem direção. Vazio = sem descarte.
    pub secs: Vec<u32>, /// bit = direção de costas para a câmera (não desenha)
    pub hide: u8, /// bit = seção escondida pelo terreno (occlusion culling)
    pub skip: u16, /// por seção: bit `entrada*6+saída` = dá para ver de uma face à outra através dela
    pub links: Vec<u64> }
impl Batch {
    /// Trechos (início, fim) dos `n` índices a desenhar, pulando o que está escondido (vizinhos unidos).
    pub fn ranges(&self, n: usize) -> impl Iterator<Item = (usize, usize)> {
        let (mut out, mut start): (Vec<(usize, usize)>, usize) = (Vec::new(), 0);
        let mut add = |a: usize, b: usize| if b > a { match out.last_mut() { Some(l) if l.1 == a => l.1 = b, _ => out.push((a, b)) } };
        for (k, &end) in self.secs.iter().enumerate() {
            let end = (end as usize).min(n);
            if (k % 7 == 6 || self.hide >> (k % 7) & 1 == 0) && self.skip >> (k / 7) & 1 == 0 { add(start, end) }
            start = start.max(end);
        }
        add(start, n);
        out.into_iter()
    }
 pub fn fresh_id() -> u64 { static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1); N.fetch_add(1, std::sync::atomic::Ordering::Relaxed) } }

/// Marca em `Batch::hide` (bits 0..5 são direções): é o céu; o GL o desenha depois do terreno.
pub const SKY: u8 = 0x80;

#[derive(Default)]
/// `day` = brilho do céu (1 = meio-dia); escurece Opaque, Cutout e Hand (GL e Vulkan).
/// `fog` = [início, fim] da névoa de distância em blocos (fim <= 0 desliga); só GL e Vulkan aplicam.
pub struct DrawList { pub view_proj: [[f32; 4]; 4], pub hand_proj: [[f32; 4]; 4], pub batches: Vec<Batch>, pub fog: [f32; 2], pub fog_rgb: [f32; 3], pub day: f32,
    /// Sol do shader: [x, y] da direção (z = 0) e força 0..1 (0 = sem sol direto).
    pub sun: [f32; 3], /// > 0 = shader ligado; é o relógio (segundos) que anima a água. 0 = desligado.
    pub fx: f32, /// malhas que só fazem sombra (corpo inteiro do jogador em 1ª pessoa); as `Entity` de `batches` já fazem
    pub casters: Vec<Batch>, /// tochas e mobs para a sombra da luz de tocha
    pub lamps: Lamps, /// [chuva 0..1 (neve = 0), clarão do raio 0..1]
    pub weather: [f32; 2] }

/// `org` = canto da grade de `shadow_voxels`; `list` = tochas; `bodies` = [x, y, z (pés), giro, escala, tipo (0 gente, 1 ave, 2 quadrúpede), passo das pernas] de cada mob (máx. 6 de cada).
#[derive(Default)]
pub struct Lamps { pub org: [f32; 3], pub list: Vec<[f32; 3]>, pub bodies: Vec<[f32; 7]> }

/// `Vertex::tile` de um lote opaco que mostra o vídeo de `Backend::video` (uv 0..4096 = imagem inteira).
pub const VIDEO: u16 = u16::MAX;
pub trait Backend {
    /// Guarda um quadro RGBA (bytes R,G,B,A). false = este backend não desenha `VIDEO`.
    fn video(&mut self, _w: u32, _h: u32, _rgba: &[u32]) -> bool { false }
    fn name(&self) -> &'static str;
    /// Texto da GPU em uso (GL: renderer | versão). Outros backends: o nome.
    fn info(&self) -> String { self.name().to_string() }
    fn resize(&mut self, w: u32, h: u32);
    /// Refaz a superfície da janela (Vulkan no Android, ao voltar do segundo plano).
    fn new_surface(&mut self, _make: &mut dyn FnMut(usize, *const std::ffi::c_void) -> u64) {}
    /// Envia a lista; retorna nº de triângulos desenhados (útil p/ métricas e testes).
    fn render(&mut self, list: &DrawList) -> usize;
    /// Pixels 0xAARRGGBB prontos p/ `Platform::blit` (só backends por software; GL/Vulkan apresentam sozinhos).
    /// true = o backend apresenta sozinho (GL/Vulkan): o jogo não usa `framebuffer`/`blit` nem `RC_SCALE`.
    fn native_present(&self) -> bool { false }
    /// true = a malha `id` já está na memória do backend (GPU): o jogo pode soltar a cópia da CPU.
    fn resident(&self, _id: u64) -> bool { false }
    /// Malhas `id` descartadas pelo jogo: libere os buffers.
    fn forget(&mut self, _ids: &[u64]) {}
    /// true = o backend desenha sombras e quer as alturas (`shadow_heights`).
    fn wants_heights(&self) -> bool { false }
    /// Alturas do chunk (cx, cz), 16x16 em RGBA (z*16+x): R = topo sólido, G >= 128 soma meio bloco.
    fn shadow_heights(&mut self, _cx: i32, _cz: i32, _h: &[u8]) {}
    /// Fatia `y` (0..32) da grade do que barra a luz: 64×64 RGBA (z*64+x), alfa 255 = bloco.
    fn shadow_voxels(&mut self, _y: usize, _rgba: &[u8]) {}
    fn framebuffer(&self) -> Option<(u32, u32, &[u32])> { None }
    /// Cópia do último quadro (ARGB, de cima p/ baixo), p/ as fotos do celular.
    fn capture(&mut self) -> Option<(u32, u32, Vec<u32>)> { self.framebuffer().map(|(w, h, p)| (w, h, p.to_vec())) }
}

/// true = o renderizador GL é por software na CPU (llvmpipe/softpipe/swrast): o driver da GPU não carregou (ou `DRI_PRIME` apontou p/ uma GPU sem driver).
pub fn is_software(renderer: &str) -> bool { let r = renderer.to_ascii_lowercase(); ["llvmpipe", "softpipe", "swrast", "software", "lavapipe"].iter().any(|k| r.contains(k)) }
/// Texto curto e só ASCII (a fonte do F3 não tem todos os símbolos), com no máximo `n` caracteres.
pub fn short(s: &str, n: usize) -> String { s.chars().map(|c| if c.is_ascii_alphanumeric() || " .-/:|+,_".contains(c) { c } else { ' ' }).take(n).collect() }

/// Escolhe backend em runtime: GL (se o `Platform` entregou contexto e a opção Graphics não é Software) > Soft (portátil, sempre disponível).
/// `RC_GFX=soft|gl` força. GL que falhar ao iniciar cai no Soft com aviso.
pub fn create(w: u32, h: u32, gl: Option<&dyn Fn(&str) -> *const std::ffi::c_void>) -> Box<dyn Backend> {
    #[cfg(feature = "gl")]
    if let (Some(l), true) = (gl, rc_core::settings::get().gfx != rc_core::settings::Gfx::Soft) {
        match gl::Gl::new(w, h, l) { Ok(g) => {
            let i = g.info();   // sempre mostra qual GPU o driver entregou (confira com DRI_PRIME=0/1)
            eprintln!("GPU: {i}");
            if is_software(&i) { eprintln!("AVISO: renderização por software (CPU); o driver da GPU não foi carregado. Rode `glxinfo -B` com a mesma variável DRI_PRIME.") }
            return Box::new(g) }
            Err(e) => eprintln!("GL indisponível ({e}); usando soft") }
    }
    let _ = gl;
    Box::new(soft::Soft::new(w, h))
}
