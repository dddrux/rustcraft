//! Backend OpenGL 2.1 / OpenGL ES 2.0 (desktop Linux/Windows e Android). Mesma entrada do `soft` (`DrawList`) e mesma
//! semântica de `Pipeline`; funções GL vêm de um `Loader` (glXGetProcAddress/wglGetProcAddress/eglGetProcAddress), sem linkar libGL.
//! O contexto é criado e apresentado (swap) pelo `Platform`; aqui só se desenha. Diferença conhecida p/ o soft: atlas NEAREST sem mipmap (TODO(patch)).
use super::*;
use std::ffi::{c_char, c_void, CString};

/// Resolve o endereço de uma função GL pelo nome (nulo = ausente).
pub type Loader<'a> = &'a dyn Fn(&str) -> *const c_void;

#[cfg(target_arch = "wasm32")]
macro_rules! gl_fns { ($($f:ident = $n:literal ($($t:ty),*) $(-> $r:ty)?;)*) => {
    #[allow(non_snake_case)] mod imp { use super::*; #[link(wasm_import_module = "gl")] extern "C" { $( #[link_name = $n] pub fn $f($(_: $t),*) $(-> $r)?; )* } }
    struct F { $($f: unsafe extern "C" fn($($t),*) $(-> $r)?),* }
    impl F { fn load(_: Loader) -> Result<F, String> { let mut f = F { $($f: imp::$f),* }; f.get_string = web_string; Ok(f) } }
} }
#[cfg(target_arch = "wasm32")]
unsafe extern "C" fn web_string(e: u32) -> *const u8 { match e {
    0x1F02 => b"OpenGL ES 2.0 WebGL\0".as_ptr(), 0x1F03 => b"GL_OES_element_index_uint GL_OES_standard_derivatives\0".as_ptr(), _ => b"WebGL\0".as_ptr() } }
#[cfg(not(target_arch = "wasm32"))]
macro_rules! gl_fns { ($($f:ident = $n:literal ($($t:ty),*) $(-> $r:ty)?;)*) => {
    struct F { $($f: unsafe extern "system" fn($($t),*) $(-> $r)?),* }
    impl F { fn load(l: Loader) -> Result<F, String> { Ok(F { $($f: {
        let p = l($n); if p.is_null() { return Err(format!("OpenGL: função {} ausente", $n)) }
        unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($t),*) $(-> $r)?>(p) } }),* }) } }
} }
gl_fns! {
    get_error = "glGetError"() -> u32; get_string = "glGetString"(u32) -> *const u8; viewport = "glViewport"(i32, i32, i32, i32); clear_color = "glClearColor"(f32, f32, f32, f32); clear = "glClear"(u32);
    enable = "glEnable"(u32); disable = "glDisable"(u32); depth_mask = "glDepthMask"(u8); depth_func = "glDepthFunc"(u32); cull_face = "glCullFace"(u32);
    front_face = "glFrontFace"(u32); blend_func = "glBlendFunc"(u32, u32); create_shader = "glCreateShader"(u32) -> u32;
    shader_source = "glShaderSource"(u32, i32, *const *const c_char, *const i32); compile_shader = "glCompileShader"(u32);
    get_shaderiv = "glGetShaderiv"(u32, u32, *mut i32); shader_log = "glGetShaderInfoLog"(u32, i32, *mut i32, *mut c_char);
    create_program = "glCreateProgram"() -> u32; attach_shader = "glAttachShader"(u32, u32); bind_attrib = "glBindAttribLocation"(u32, u32, *const c_char);
    link_program = "glLinkProgram"(u32); get_programiv = "glGetProgramiv"(u32, u32, *mut i32); program_log = "glGetProgramInfoLog"(u32, i32, *mut i32, *mut c_char);
    use_program = "glUseProgram"(u32); uniform_loc = "glGetUniformLocation"(u32, *const c_char) -> i32;
    uniform_m4 = "glUniformMatrix4fv"(i32, i32, u8, *const f32); uniform_2f = "glUniform2f"(i32, f32, f32); uniform_3f = "glUniform3f"(i32, f32, f32, f32); uniform_1f = "glUniform1f"(i32, f32); uniform_4f = "glUniform4f"(i32, f32, f32, f32, f32); uniform_1i = "glUniform1i"(i32, i32);
    gen_buffers = "glGenBuffers"(i32, *mut u32); del_buffers = "glDeleteBuffers"(i32, *const u32); bind_buffer = "glBindBuffer"(u32, u32); buffer_data = "glBufferData"(u32, isize, *const c_void, u32);
    enable_attrib = "glEnableVertexAttribArray"(u32); attrib_ptr = "glVertexAttribPointer"(u32, i32, u32, u8, i32, *const c_void);
    draw_elements = "glDrawElements"(u32, i32, u32, *const c_void); buffer_sub = "glBufferSubData"(u32, isize, isize, *const c_void); gen_textures = "glGenTextures"(i32, *mut u32); active_texture = "glActiveTexture"(u32); tex_sub = "glTexSubImage2D"(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void); bind_texture = "glBindTexture"(u32, u32);
    tex_image = "glTexImage2D"(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void); tex_param = "glTexParameteri"(u32, u32, i32);
    pixel_store = "glPixelStorei"(u32, i32); copy_sub = "glCopyTexSubImage2D"(u32, i32, i32, i32, i32, i32, i32, i32); disable_attrib = "glDisableVertexAttribArray"(u32); read_pixels = "glReadPixels"(i32, i32, i32, i32, u32, u32, *mut c_void);
}

/// Layout de `Vertex` (repr(C), 24 bytes): pos f32×3 @0 · uv u16×2 @12 · rgba u8×4 @16 · tile u16 @20. Conferido por teste.
pub const VERTEX_LAYOUT: (usize, [usize; 4]) = (24, [0, 12, 16, 20]);
use crate::atlas::COLS;
use crate::arena::{self, Free, Packed};

type Multi = unsafe extern "system" fn(u32, *const i32, u32, *const *const c_void, i32);
struct Page { region: (i32, i32), vbo: u32, ibo: u32, v: Free, i: Free }
/// Onde a malha mora: página, (início, tamanho) dos vértices e dos índices.
#[derive(Clone, Copy)] struct Slot { page: usize, v: (u32, u32), i: (u32, u32) }
/// Um desenho múltiplo pendente: trechos da mesma página e do mesmo pipeline.
struct Run { pipe: Pipeline, page: usize, counts: Vec<i32>, offs: Vec<*const c_void> }

/// Matriz do jogo (linhas, `clip[r] = Σ m[r][j]·p[j]`) -> 16 floats em ordem de coluna (glUniformMatrix4fv sem transpose, válido em GLES2).
pub fn colmajor(m: &[[f32; 4]; 4]) -> [f32; 16] { std::array::from_fn(|i| m[i % 4][i / 4]) }

/// Parte vertical da base da câmera (direita, cima, frente) e a altura dela, tiradas de `view_proj`: a névoa usa a altura do mundo.
fn eye_height(m: &[[f32; 4]; 4]) -> [f32; 4] {
    let axis = |r: usize| { let n = (m[r][0] * m[r][0] + m[r][1] * m[r][1] + m[r][2] * m[r][2]).sqrt().max(1e-6); (m[r][1] / n, m[r][3] / n) };
    let a = [axis(0), axis(1), axis(3)];
    [a[0].0, a[1].0, a[2].0, -a.iter().map(|(y, t)| y * t).sum::<f32>()]
}

/// Homografia NDC atual -> NDC do quadro anterior (só a rotação da câmera). `None` = salto grande demais: desenhar de verdade.
pub fn reproject(old: &[[f32; 4]; 4], new: &[[f32; 4]; 4]) -> Option<[[f32; 3]; 3]> {
    let a3 = |m: &[[f32; 4]; 4]| [0, 1, 3].map(|r| [m[r][0], m[r][1], m[r][2]]);
    let (a, b) = (a3(old), a3(new));
    let c = |i: usize, j: usize| b[(j + 1) % 3][(i + 1) % 3] * b[(j + 2) % 3][(i + 2) % 3] - b[(j + 1) % 3][(i + 2) % 3] * b[(j + 2) % 3][(i + 1) % 3];
    let det: f32 = (0..3).map(|k| b[0][k] * c(k, 0)).sum();
    if det.abs() < 1e-6 { return None }
    let h: [[f32; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|j| (0..3).map(|k| a[r][k] * c(k, j)).sum::<f32>() / det));
    let (p, q) = (camera(old), camera(new));
    if (0..3).map(|i| (p[i] - q[i]).powi(2)).sum::<f32>() > 4.0 { return None }   // teleporte/renascer
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let v = h.map(|r| r[0] * x + r[1] * y + r[2]);
        if v[2] <= 0.1 || (v[0] / v[2]).abs() > 1.12 || (v[1] / v[2]).abs() > 1.12 { return None }   // giro brusco
    }
    Some(h)
}

/// `old * inversa(new)`: leva um ponto (x, y, z, 1) do NDC atual ao clip do quadro anterior (giro + deslocamento). f64 por causa das coordenadas grandes.
pub fn between(old: &[[f32; 4]; 4], new: &[[f32; 4]; 4]) -> Option<[[f32; 4]; 4]> {
    let mut a: [[f64; 8]; 4] = std::array::from_fn(|r| std::array::from_fn(|c| if c < 4 { new[r][c] as f64 } else { (c - 4 == r) as u8 as f64 }));
    for c in 0..4 {   // Gauss-Jordan com pivô
        let p = (c..4).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c].abs() < 1e-12 { return None }
        a.swap(c, p);
        let d = a[c][c]; for v in &mut a[c] { *v /= d }
        let row = a[c];
        for r in (0..4).filter(|&r| r != c) { let k = a[r][c]; for j in 0..8 { a[r][j] -= k * row[j] } }
    }
    Some(std::array::from_fn(|r| std::array::from_fn(|c| (0..4).map(|k| old[r][k] as f64 * a[k][c + 4]).sum::<f64>() as f32)))
}

/// Reprojeção por pixel: chuta a profundidade no mesmo ponto e refina 3 vezes (o movimento entre dois quadros é pequeno).
fn warp_depth_src() -> (String, String) {
    let (v, _) = warp_src(false);
    (v, "#version 120\nvarying vec2 q; uniform sampler2D scr; uniform sampler2D dep; uniform vec4 g0; uniform vec4 g1; uniform vec4 g3; uniform vec3 h0; uniform vec3 h1; uniform vec3 h2;\nvoid main(){ vec2 uv = q * 0.5 + 0.5; for (int i = 0; i < 3; i++) { vec4 p = vec4(q, texture2D(dep, uv).r * 2.0 - 1.0, 1.0); uv = vec2(dot(g0, p), dot(g1, p)) / dot(g3, p) * 0.5 + 0.5; } vec4 e = vec4(q, texture2D(dep, uv).r * 2.0 - 1.0, 1.0); if (distance(vec2(dot(g0, e), dot(g1, e)) / dot(g3, e) * 0.5 + 0.5, uv) > 0.003) { vec3 v = vec3(q, 1.0); uv = vec2(dot(h0, v), dot(h1, v)) / dot(h2, v) * 0.5 + 0.5; } gl_FragColor = texture2D(scr, 1.0 - abs(1.0 - abs(uv))); }\n".into())
}

fn warp_src(es: bool) -> (String, String) {
    let head = if es { "" } else { "#version 120\n#define highp\n#define mediump\n" };
    let prec = if es { "#ifdef GL_FRAGMENT_PRECISION_HIGH\nprecision highp float;\n#else\nprecision mediump float;\n#endif\n" } else { "" };
    (format!("{head}attribute vec3 p; varying vec2 q;\nvoid main(){{ q = p.xy; gl_Position = vec4(p.xy, 0.0, 1.0); }}\n"),
     format!("{head}{prec}varying vec2 q; uniform sampler2D scr; uniform vec3 h0; uniform vec3 h1; uniform vec3 h2;\nvoid main(){{ vec3 v = vec3(q, 1.0); float w = dot(h2, v); vec2 uv = vec2(dot(h0, v), dot(h1, v)) / w * 0.5 + 0.5; gl_FragColor = texture2D(scr, 1.0 - abs(1.0 - abs(uv))); }}\n"))
}

/// Fonte GLSL gerada em Rust (regra RUST_ONLY: nada de shader escrito à mão em arquivo). `es` = GLSL ES 1.00; senão GLSL 1.20 (GL 2.1).
/// `ui`: posição em pixels (y p/ baixo) em vez de matriz. Retorna (vértice, fragmento).
pub fn sources(es: bool, ui: bool, atlas: (usize, usize)) -> (String, String) {
    let head = if es { "" } else { "#version 120\n#define highp\n#define mediump\n" };
    let pos = if ui { "uniform vec2 vp;\nvoid main(){ gl_Position = vec4(p.x/vp.x*2.0-1.0, 1.0-p.y/vp.y*2.0, 0.0, 1.0);" }
              else { "uniform mat4 m; uniform float day; uniform float ps; uniform vec3 org;\nvoid main(){ gl_Position = m*vec4(p*ps+org,1.0);" };
    let view = if ui { "vv = vec3(0.0);" } else { "vv = vec3(gl_Position.x / length(vec3(m[0][0], m[1][0], m[2][0])), gl_Position.y / length(vec3(m[0][1], m[1][1], m[2][1])), gl_Position.w);" };
    let dim = if ui { "" } else { " if (t > 0.5 && abs(vc.r - vc.g) > 0.001) vc.rgb = vec3(max(vc.r * day, vc.g)); else vc.rgb *= day;" };
    let v = format!("{head}attribute vec3 p; attribute vec2 uv; attribute vec4 c; attribute float t;\nvarying highp vec2 vuv; varying vec4 vc; varying float vt; varying vec3 vv;\n{pos} vuv = uv/256.0; vc = c.wzyx; vt = t; {view}{dim} }}\n");
    let prec = if es { "#ifdef GL_FRAGMENT_PRECISION_HIGH\nprecision highp float;\n#else\nprecision mediump float;\n#endif\n" } else { "" };
    let dx = "#ifdef GL_OES_standard_derivatives\n#extension GL_OES_standard_derivatives : enable\n#endif\n";
    let lod = "  float l = 0.0;\n#if defined(GL_OES_standard_derivatives) || !defined(GL_ES)\n  if (mip > 0.5) { vec2 t = vuv * 16.0; float d = max(dot(dFdx(t), dFdx(t)), dot(dFdy(t), dFdy(t))); l = clamp(0.5 * log2(max(d, 1e-8)) - 0.35, 0.0, 4.0); }\n#endif\n";
    let f = format!("{head}{dx}{prec}uniform sampler2D tex; uniform float tx; uniform float cut; uniform float mip; uniform vec2 fog; uniform vec3 fogc; uniform vec4 eye;\nvarying highp vec2 vuv; varying vec4 vc; varying float vt; varying vec3 vv;\n\
        vec4 S(float m, float i){{ float row = floor(i / {cols:.1}); float col = i - row * {cols:.1}; float e = exp2(-m); float s = 16.0 * e;\n  vec2 q = clamp(fract(vuv) * s, 0.001, s - 0.001);\n  return texture2D(tex, (vec2({aw:.1} * 2.0 * (1.0 - e) + col * s, row * s) + q) / vec2({w:.1}, {h:.1})); }}\n\
        void main(){{ vec4 o = vc;\n{lod}  if (tx > 0.5 && vt > 0.5) {{\n    float i = floor(vt + 0.5) - 1.0; float m0 = floor(l);\n    float fr = l - m0; o = S(m0, i); if (fr > 0.02) o = mix(o, S(min(m0 + 1.0, 4.0), i), fr);\n    o.rgb *= vc.rgb; {DISCARD} }}\n  if (fog.y > 0.0) {{ float dist = length(vv); float far = smoothstep(fog.x, fog.y, dist);\n    float k = max(0.6 - fog.x / fog.y, 0.0) * 0.014; float fy = eye.w + dot(eye.xyz, vv);\n    if (k > 0.0) {{ o.rgb = mix(vec3(dot(o.rgb, vec3(0.3, 0.59, 0.11))), o.rgb, 1.12);\n      float low = exp(-max((min(eye.w, fy) + (eye.w + fy) * 0.5) * 0.5 - 64.0, 0.0) / 14.0);\n      far = 1.0 - (1.0 - far) * exp(-max(dist - 6.0, 0.0) * k * low); }}\n    o.rgb = mix(o.rgb, fogc, far); }}\n  gl_FragColor = o; }}\n", DISCARD = DISCARD, cols = COLS as f32, aw = (COLS * 16) as f32, w = atlas.0 as f32, h = atlas.1 as f32);
    (v, f)
}

/// Shader "RTX leve" (opção Shaders 16x): sombra suave do sol presa aos pixels 1/16, sol quente + céu frio (luz indireta
/// falsa), tocha alaranjada, curva de cor e neblina que brilha do lado do sol. Uma passada só, sem framebuffer extra.
/// A sombra é um raio que anda coluna a coluna no mapa de alturas (o sol só anda em X e Y); a penumbra cresce com a distância.
pub fn shadowed((v, f): (String, String)) -> (String, String) {
    let v = v.replace("void main(){", "uniform float ent; varying highp vec3 wp; varying vec2 vk;\nvoid main(){ wp = p*ps+org;")
        // vk.x = quanto o ponto vê o céu (caverna não muda) · vk.y = quanto da luz dele é de tocha
        .replace("vt = t; ", "vt = t; { float r = c.a*day; vk = vec2(mix(smoothstep(0.12, 0.4, c.a), 1.0, ent), (t > 0.5 && abs(c.a - c.b) > 0.001) ? clamp((c.b - r*0.6) / max(c.b, 0.001), 0.0, 1.0) : 0.0); } ");
    let code = "uniform sampler2D hm; uniform vec3 sun; uniform vec3 sunc; uniform vec3 ambc; uniform vec3 cam; uniform float maxh; uniform float steps; uniform float time; varying highp vec3 wp; varying vec2 vk;
#if defined(GL_OES_standard_derivatives) || !defined(GL_ES)
vec3 normal(){ vec3 c = cross(dFdx(wp), dFdy(wp)); float l = length(c); return l > 0.0 ? c/l : vec3(0.0, 1.0, 0.0); }
#else
vec3 normal(){ return vec3(0.0, 1.0, 0.0); }
#endif
uniform sampler2D mobs; uniform float mobsOn;
float mob(vec2 u, float mine){ vec4 s = texture2D(mobs, u); return s.b > 0.5 ? (s.r + s.g/255.0)/s.b - mine : 0.0; }
float mobshade(vec3 n){
  vec3 q = (floor((wp + n*0.01)*16.0) + 0.5) / 16.0 - floor(cam*16.0)/16.0;
  vec2 u = vec2(q.z, q.y*sun.x - q.x*sun.y) / 32.0 + 0.5;
  if (mobsOn < 0.5 || abs(u.x - 0.5) > 0.49 || abs(u.y - 0.5) > 0.49) return 1.0;
  float mine = 0.5 + dot(q.xy, sun.xy) / 96.0;
  float g = mob(u, mine);
  float hit = step(0.0012, g);
  if (steps < 20.0) return 1.0 - hit;
  float r = (1.0 + min(max(g, 0.0)*96.0, 3.0)) / 512.0;
  return 1.0 - (2.0*hit + step(0.0012, mob(u + vec2(r, 0.0), mine)) + step(0.0012, mob(u - vec2(r, 0.0), mine)) + step(0.0012, mob(u + vec2(0.0, r), mine)) + step(0.0012, mob(u - vec2(0.0, r), mine))) / 6.0;
}
uniform float rain; uniform float flash; uniform sampler2D vox; uniform vec3 vorg; uniform vec3 lamps[6]; uniform float nlamps; uniform vec4 body[6]; uniform vec3 kind[6]; uniform float nbox;
bool box(vec3 o, vec3 iv, float far, vec3 lo, vec3 hi){
  vec3 a = (lo - o)*iv; vec3 b = (hi - o)*iv; vec3 n = min(a, b); vec3 m = max(a, b);
  float t0 = max(max(n.x, n.y), n.z); float t1 = min(min(m.x, m.y), m.z);
  return t0 < t1 && t1 > 0.03 && t0 < far;
}
/* 0 = bloco ou mob entre o ponto e a tocha: anda bloco a bloco (DDA) na grade e testa as caixas dos mobs */
float ray(highp vec3 p, vec3 d, float len){
  d += step(abs(d), vec3(0.0001))*0.0002;
  vec3 inv = 1.0/d;
  for (int i = 0; i < 6; i++) {
    if (float(i) >= nbox) break;
    float k = kind[i].x; vec3 rel = p - body[i].xyz;
    vec3 mid = vec3(0.0, k, 0.0) - rel; float tm = dot(mid, d);
    if (tm < -k || tm > len + k || dot(mid, mid) - tm*tm > 1.3*k*k) continue;
    float cs = cos(body[i].w); float sn = sin(body[i].w);
    vec3 o = vec3(rel.x*cs + rel.z*sn, rel.y, rel.z*cs - rel.x*sn) / k;
    vec3 v = vec3(d.x*cs + d.z*sn, d.y, d.z*cs - d.x*sn);
    vec3 iv = 1.0/(v + step(abs(v), vec3(0.0001))*0.0002);
    float far = (len - 0.3)/k; bool hit; float sw = kind[i].z;
    if (kind[i].y < 0.5) hit = box(o, iv, far, vec3(-0.25, 1.40, -0.25), vec3(0.25, 1.90, 0.25)) || box(o, iv, far, vec3(-0.50, 0.70, -0.13), vec3(0.50, 1.40, 0.13))
      || box(o, iv, far, vec3(-0.25, 0.0, -0.13 + sw), vec3(-0.03, 0.70, 0.13 + sw)) || box(o, iv, far, vec3(0.03, 0.0, -0.13 - sw), vec3(0.25, 0.70, 0.13 - sw));
    else if (kind[i].y > 1.5) hit = box(o, iv, far, vec3(-0.35, 0.45, -0.55), vec3(0.35, 1.10, 0.50)) || box(o, iv, far, vec3(-0.22, 0.75, 0.45), vec3(0.22, 1.25, 0.85))
      || box(o, iv, far, vec3(-0.30, 0.0, -0.50), vec3(-0.10, 0.45, -0.30)) || box(o, iv, far, vec3(0.10, 0.0, -0.50), vec3(0.30, 0.45, -0.30))
      || box(o, iv, far, vec3(-0.30, 0.0, 0.25), vec3(-0.10, 0.45, 0.45)) || box(o, iv, far, vec3(0.10, 0.0, 0.25), vec3(0.30, 0.45, 0.45));
    else hit = box(o, iv, far, vec3(-0.22, 0.22, -0.28), vec3(0.22, 0.62, 0.25)) || box(o, iv, far, vec3(-0.13, 0.55, 0.15), vec3(0.13, 0.90, 0.42))
      || box(o, iv, far, vec3(-0.13, 0.0, -0.06), vec3(-0.05, 0.22, 0.04)) || box(o, iv, far, vec3(0.05, 0.0, -0.06), vec3(0.13, 0.22, 0.04));
    if (hit) return 0.0;
  }
  vec3 q = p - vorg; vec3 cell = floor(q); vec3 s = sign(d);
  vec3 next = (cell + max(s, 0.0) - q)*inv; vec3 delta = abs(inv);
  for (int i = 0; i < 18; i++) {
    float t;
    if (next.x < next.y && next.x < next.z) { t = next.x; next.x += delta.x; cell.x += s.x; }
    else if (next.y < next.z) { t = next.y; next.y += delta.y; cell.y += s.y; }
    else { t = next.z; next.z += delta.z; cell.z += s.z; }
    if (t > len - 0.45 || cell.x < 0.0 || cell.y < 0.0 || cell.z < 0.0 || cell.x > 63.5 || cell.y > 31.5 || cell.z > 63.5) break;
    vec2 at = vec2(cell.x + mod(cell.y, 8.0)*64.0 + 0.5, cell.z + floor(cell.y/8.0)*64.0 + 0.5) / vec2(512.0, 256.0);
    if (texture2D(vox, at).a > 0.5) return 0.0;
  }
  return 1.0;
}
float march(vec3 q){
  float d = sun.x >= 0.0 ? 1.0 : -1.0; float k = sun.y / max(abs(sun.x), 0.001);
  float cell = floor(q.x); float z = (floor(q.z) + 0.5) / 256.0; float t = 0.0; float lit = 1.0;
  if (q.y >= floor(texture2D(hm, vec2((cell + 0.5) / 256.0, z)).b*255.0 + 0.5)) return 1.0;   // nada no caminho chega a esta altura
  for (int i = 0; i < 24; i++) {
    float y = q.y + t*k; if (y >= maxh || float(i) >= steps) break;
    vec2 h = texture2D(hm, vec2((cell + 0.5) / 256.0, z)).rg;
    float gap = y - floor(h.r*255.0 + 0.5) - step(0.25, h.g)*0.5;
    if (gap < 0.0) {
      float pen = 0.03 + t*0.16; float sh = clamp(-gap/pen, 0.0, 1.0);
      float fz = fract(q.z); float side = min(fz, 1.0 - fz);   // borda lateral: a coluna vizinha em z deixa passar um pouco
      if (side < pen) {
        vec2 h2 = texture2D(hm, vec2((cell + 0.5) / 256.0, z + (fz < 0.5 ? -1.0 : 1.0) / 256.0)).rg;
        if (y >= floor(h2.r*255.0 + 0.5) + step(0.25, h2.g)*0.5) sh *= 0.5 + 0.5*side/pen;
      }
      lit = min(lit, 1.0 - sh); if (lit <= 0.0) return 0.0; }
    cell += d; t = d > 0.0 ? cell - q.x : q.x - cell - 1.0;
  }
  return lit;
}
/* o mapa de alturas diz que há sombra; a grade de blocos confere se há um vão (ponte, beiral) por onde o sol passa */
float sunlit(vec3 n){
  if (dot(n.xy, sun.xy) < -0.05) return 0.0;
  vec3 p = (floor((wp + n*0.01)*16.0) + 0.5) / 16.0;
  float lit = march(p);
  if (lit > 0.5 || steps < 20.0) return lit;
  vec3 q = p - vorg; vec3 cell = floor(q);
  if (cell.x < 0.0 || cell.y < 0.0 || cell.z < 0.0 || cell.x > 63.5 || cell.y > 31.5 || cell.z > 63.5) return lit;
  vec3 d = vec3(sun.x, sun.y, 0.0) + vec3(0.0001, 0.0001, 0.0); vec3 s = sign(d);
  vec3 next = (cell + max(s, 0.0) - q)/d; vec2 delta = abs(1.0/d.xy);
  for (int i = 0; i < 20; i++) {
    float t;
    if (next.x < next.y) { t = next.x; next.x += delta.x; cell.x += s.x; }
    else { t = next.y; next.y += delta.y; cell.y += s.y; }
    if (p.y + d.y*t >= maxh) return 1.0;
    if (cell.x < 0.0 || cell.y < 0.0 || cell.x > 63.5 || cell.y > 31.5) return max(lit, march(p + d*t));
    vec2 at = vec2(cell.x + mod(cell.y, 8.0)*64.0 + 0.5, cell.z + floor(cell.y/8.0)*64.0 + 0.5) / vec2(512.0, 256.0);
    if (texture2D(vox, at).a > 0.1) return lit;
  }
  return lit;
}
/* quanto da luz de tocha chega: média das tochas próximas, pesada pela força de cada uma aqui */
float torchlit(vec3 n){
  vec3 p = (floor((wp + n*0.02)*16.0) + 0.5) / 16.0;
  float sum = 0.0; float got = 0.0;
  for (int i = 0; i < 6; i++) {
    if (float(i) >= nlamps) break;
    vec3 d = lamps[i] - p; float len = length(d); float w = max(12.0 - len, 0.0);
    if (w <= 0.0) continue;
    w *= w; sum += w;
    if (dot(n, d) <= 0.0) continue;
    if (steps < 20.0) { got += w*ray(p, d/len, len); continue; }
    vec3 side = normalize(vec3(-d.z, 0.35*length(d.xz) + 0.001, d.x))*0.27;
    vec3 a = d + side; vec3 b = d - side; float la = length(a); float lb = length(b);
    got += 0.3333*w*(ray(p, d/len, len) + ray(p, a/la, la) + ray(p, b/lb, lb));
  }
  return sum > 0.0 ? got/sum : 1.0;
}
float hash(vec2 p){ p = mod(p, 251.0); return fract(sin(dot(p, vec2(12.9898, 78.233)))*43758.5453); }
float noise(vec2 p){ vec2 i = floor(p); vec2 f = fract(p); f = f*f*(3.0 - 2.0*f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y); }
/* anel de um pingo por célula: (direção do centro, força) */
vec3 drop(vec2 f){ float ph = fract(time*1.5 + hash(floor(f))); vec2 d = fract(f) - 0.5; float r = length(d);
  return vec3(d/max(r, 0.02), (1.0 - smoothstep(0.03, 0.10, abs(r - ph*0.48)))*(1.0 - ph)); }
/* chão na chuva: escurece, espelha o céu, junta poças com respingos e brilha perto das tochas. Só onde não há teto. */
vec3 wetted(vec3 col, vec3 n, float w, float tl){
  vec2 c = floor(wp.xz + n.xz*0.5); vec2 h = texture2D(hm, (c + 0.5) / 256.0).rg;
  w *= step(floor(h.r*255.0 + 0.5) + step(0.25, h.g)*0.5 - 0.05, wp.y + max(n.y, 0.0)*0.05);
  if (w <= 0.0) return col;
  col *= 1.0 - 0.30*w;
  if (n.y < 0.5) return col;
  vec3 p = (floor(wp*16.0) + 0.5) / 16.0;
  float pool = smoothstep(0.50, 0.66, noise(p.xz*0.33))*w;
  vec3 V = normalize(cam - p); vec3 R = reflect(-V, n); float m = 1.0 - clamp(dot(n, V), 0.0, 1.0); float fr = m*m*m*m;
  vec3 sky = mix(fogc, fogc*vec3(0.55, 0.70, 1.0), clamp(R.y, 0.0, 1.0));
  col = mix(col, sky, clamp(w*(0.05 + 0.45*fr) + pool*(0.25 + 0.55*fr), 0.0, 0.85)) ;
  if (pool > 0.01) col += drop(p.xz*2.0).z*pool*0.16;   // anel só onde há poça
  for (int i = 0; i < 6; i++) {
    if (float(i) >= nlamps) break;
    vec3 d = lamps[i] - p; float len = length(d); float s = max(dot(R, d/len), 0.0);
    s *= s; s *= s; s *= s; s *= s; s *= s;
    col += vec3(1.0, 0.68, 0.36) * s * max(1.0 - len/12.0, 0.0) * (0.22*w + 0.9*pool) * tl;
  }
  return col;
}
void main(){ vec3 n = normal(); /* antes do discard: depois dele a derivada fica indefinida */";
    let light = "  { float dist = length(vv);
    float direct = sqrt(max(dot(n, normalize(vec3(sun.xy, 0.35))), 0.0)) * sun.z * step(0.001, vk.x);
    float a = 1.0 - smoothstep(64.0, 96.0, dist); if (direct > 0.0 && a > 0.0 && steps > 0.0) direct *= mix(1.0, min(sunlit(n), mobshade(n)), a);
    float cl = sin(wp.x*0.045 + time*0.1) + sin(wp.z*0.061 - time*0.2) + sin((wp.x + wp.z)*0.029 + time*0.1);   // sombra das nuvens passando
    direct *= 1.0 - 0.5*smoothstep(0.5, 1.7, cl);
    vec3 li = ambc * (0.92 + 0.08*n.y) + vec3(0.04, 0.02, 0.0) * (1.0 - abs(n.y)) + sunc * direct;
    float tl = 1.0; if (vk.y > 0.01 && vk.x > 0.0 && nlamps > 0.0 && dist < 48.0) tl = torchlit(n);
    vec3 warm = mix(vec3(1.14, 0.84, 0.62), vec3(1.20, 1.03, 0.82), smoothstep(0.25, 0.90, vc.r)) * (1.0 + 0.018*sin(time*7.3) + 0.012*sin(time*12.7));
    li = mix(li, warm * mix(vec3(0.46, 0.45, 0.52), vec3(1.0), smoothstep(0.0, 1.0, tl)), smoothstep(0.0, 1.0, vk.y));
    li += vec3(0.70, 0.76, 1.0)*flash;
    o.rgb *= mix(vec3(1.0), li, vk.x);
    if (dist < 48.0) {   // fundo da água: azulado, com a luz do sol ondulando em riscos
      vec3 c = floor(wp + n*0.5) - vorg;
      if (c.x >= 0.0 && c.y >= 0.0 && c.z >= 0.0 && c.x < 63.5 && c.y < 31.5 && c.z < 63.5) {
        float a = texture2D(vox, vec2(c.x + mod(c.y, 8.0)*64.0 + 0.5, c.z + floor(c.y/8.0)*64.0 + 0.5) / vec2(512.0, 256.0)).a;
        if (a > 0.04 && a < 0.09) {
          vec3 p = (floor(wp*16.0) + 0.5) / 16.0; float u = p.x + p.y*0.6; float v = p.z + p.y*0.4;
          float w1 = sin(u*2.6 + time*1.4 + sin(v*2.1 + time)); float w2 = sin(v*2.4 - time*1.2 + sin(u*1.9 - time*0.9));
          float k = max(1.0 - abs(w1 + w2), 0.0); k *= k;
          o.rgb *= vec3(0.78, 0.94, 1.08); o.rgb += sunc * (k*0.85*sun.z*vk.x) * (1.0 - smoothstep(32.0, 48.0, dist));
        }
      }
    }
    if (rain*vk.x > 0.01 && dist < 72.0) o.rgb = wetted(o.rgb, n, rain*vk.x, tl);
    o.rgb = mix(vec3(dot(o.rgb, vec3(0.3, 0.59, 0.11))), o.rgb, 1.12);
    o.rgb = min(o.rgb, 0.82) + 0.18 * (1.0 - exp(-max(o.rgb - 0.82, 0.0) * 5.5));
    o.rgb = mix(o.rgb, o.rgb*o.rgb*(3.0 - 2.0*o.rgb), 0.22 * vk.x * (1.0 - 0.8*vk.y)); }
  if (nlamps > 0.0) {   // halo da chama: brilho no ar em volta de cada tocha; bloco na frente esconde
    vec3 ray_ = wp - cam; float far_ = length(ray_); vec3 dir_ = ray_/far_; float glow = 0.0;
    for (int i = 0; i < 6; i++) {
      if (float(i) >= nlamps) break;
      vec3 to = lamps[i] - cam; float t = dot(to, dir_);
      if (t > 0.3 && t < far_ + 0.25) { float d2 = max(dot(to, to) - t*t, 0.0); glow += exp(-d2*14.0)*0.6 + exp(-d2*2.5)*0.22; }
    }
    o.rgb += vec3(1.0, 0.56, 0.20) * glow * 0.42 * (1.0 - 0.75*dot(fogc, vec3(0.3, 0.59, 0.11)));
  }
  if (fog.y > 0.0)";
    let f = f.replacen("void main(){", code, 1).replace("  if (fog.y > 0.0)", light)
        .replace("o.rgb = mix(o.rgb, fogc, far); }", "float g = max(dot(normalize(wp - cam).xy, sun.xy), 0.0); g *= g; g *= g*g; o.rgb = mix(o.rgb, fogc + sunc*(g*sun.z*0.6), far); }");
    (v, f)
}

/// Canal azul do mapa de alturas (256×256, em toro): abaixo dessa altura o raio do sol **pode** bater em algo; dela para
/// cima é luz na certa, e o shader responde com uma leitura em vez de andar 24 passos. `east` = sol para +x, `k` = subida por bloco.
pub fn sun_bound(map: &mut [u8], east: bool, k: f32) {
    for row in map.chunks_exact_mut(256 * 4) {
        let top = |row: &[u8], x: usize| row[x * 4] as f32 + if row[x * 4 + 1] >= 64 { 0.5 } else { 0.0 };
        let mut far = 0.0f32;   // maior altura daqui em diante, já descontada a subida do raio
        for i in (0..512).rev() {   // duas voltas: o mapa é um toro
            let x = if east { i % 256 } else { 255 - i % 256 };
            let h = top(row, x);
            if i < 256 { row[x * 4 + 2] = h.max(far).ceil().min(255.0) as u8 }
            far = h.max(far - k);
        }
    }
}

/// Água do shader (sobre `shadowed`). `scr` = cópia da tela antes da água: dela saem a refração e o reflexo. O raio
/// refletido anda no mapa de alturas; onde bate no terreno (ou vai para o céu) o ponto é projetado de volta na cópia.
pub fn watery((v, f): (String, String)) -> (String, String) {
    let decl = "uniform sampler2D scr; uniform highp mat4 mv; uniform vec2 res;
vec3 mirrored(highp vec4 q, vec3 other){
  if (q.w <= 0.0) return other;
  vec2 u = q.xy/q.w*0.5 + 0.5;
  vec2 e = smoothstep(vec2(0.0), vec2(0.08), u) * smoothstep(vec2(0.0), vec2(0.08), 1.0 - u);
  return mix(other, texture2D(scr, u).rgb, e.x*e.y);
}
void main(){";
    let water = "  { vec3 n = normal(); if (n.y > 0.5) {
    float dist = length(vv); float fade = 1.0 - smoothstep(24.0, 110.0, dist);
    float a = wp.x*1.3 + wp.z*0.4 + time*1.6; float b = wp.x*2.1 + wp.z*2.3 - time*2.3; float c = wp.z*1.7 - wp.x*0.5 + time*1.3;
    float e = wp.x*4.1 - wp.z*3.3 + time*2.9; float h = wp.x*1.9 + wp.z*6.3 - time*3.4;
    vec2 g = (vec2(1.3, 0.4)*cos(a)*0.030 + vec2(2.1, 2.3)*cos(b)*0.012 + vec2(-0.5, 1.7)*cos(c)*0.022 + vec2(4.1, -3.3)*cos(e)*0.005 + vec2(1.9, 6.3)*cos(h)*0.003) * (0.15 + 0.85*fade);
    if (rain > 0.01 && dist < 40.0) { vec3 r1 = drop(wp.xz*1.7); vec3 r2 = drop(wp.xz*2.3 + 7.3); g += (r1.xy*r1.z + r2.xy*r2.z)*rain*0.16; }
    vec3 wn = normalize(vec3(-g.x, 1.0, -g.y));
    vec3 V = normalize(cam - wp); float nv = clamp(dot(wn, V), 0.0, 1.0); float m = 1.0 - nv; float fr = 0.03 + 0.97*m*m*m*m;
    vec3 R = reflect(-V, wn); R.y = max(R.y, 0.02);
    vec3 refl = mix(fogc, fogc*vec3(0.42, 0.62, 0.98), clamp(R.y*1.6, 0.0, 1.0));
    bool hit = false;
    if (steps > 20.0) {
      float t = 0.4; float last = 0.0;
      for (int i = 0; i < 20; i++) {
        vec3 p = wp + R*t; if (p.y >= maxh) break;
        vec2 hh = texture2D(hm, (floor(p.xz) + 0.5) / 256.0).rg;
        if (p.y < floor(hh.r*255.0 + 0.5) + step(0.25, hh.g)*0.5) {
          p = wp + R*(0.5*(t + last));
          refl = mirrored(mv*vec4(p, 1.0), fogc*0.3); hit = true; break;
        }
        last = t; t += 0.45 + t*0.17;
      }
    }
    if (!hit) refl = mirrored(mv*vec4(R, 0.0), refl);
    vec2 uv0 = gl_FragCoord.xy / res;
    vec3 under = texture2D(scr, uv0 + wn.xz*0.035*fade).rgb;
    vec3 deep = vec3(0.04, 0.30, 0.44) * dot(fogc, vec3(0.3, 0.59, 0.11));
    vec3 body = mix(under*vec3(0.50, 0.82, 0.92), deep, 0.35 + 0.45*m);
    float s = max(dot(R, vec3(sun.xy, 0.0)), 0.0); float s2 = s*s; s2 *= s2; s2 *= s2;
    vec3 spark = sunc * (pow(s, 600.0)*7.0 + s2*s2*s2*0.22) * sun.z * vk.x;
    if (hit) spark *= 0.0;
    vec3 col = mix(body, refl, fr*(0.25 + 0.75*vk.x)) + spark;
    vec3 px = (floor(wp*16.0) + 0.5) / 16.0; float shore = 0.0;   // espuma onde há margem a até 1/4 de bloco
    for (int i = 0; i < 4; i++) {
      vec2 of = i == 0 ? vec2(0.25, 0.0) : i == 1 ? vec2(-0.25, 0.0) : i == 2 ? vec2(0.0, 0.25) : vec2(0.0, -0.25);
      vec2 hh = texture2D(hm, (floor(px.xz + of) + 0.5) / 256.0).rg; float top = floor(hh.r*255.0 + 0.5) + step(0.25, hh.g)*0.5;
      shore += step(wp.y + 0.05, top) * step(top, wp.y + 1.5) * 0.5;
    }
    float foam = min(shore, 1.0) * smoothstep(0.35, 0.75, noise(px.xz*5.0 + vec2(sin(time*1.3), cos(time*1.1))*1.5)) * fade;
    col = mix(col, vec3(1.05, 1.08, 1.12)*dot(fogc, vec3(0.3, 0.59, 0.11)), foam*0.65);
    o = vec4(col, 1.0); } }
  if (fog.y > 0.0)";
    (v, f.replacen("void main(){", decl, 1).replacen("  if (fog.y > 0.0)", water, 1))
}

/// Mapa de sombra dos mobs e do jogador: a silhueta vista do sol (32×32 m em volta da câmera, 16 px por bloco como as texturas); R+G = distância rumo ao sol.
pub fn caster(es: bool) -> (String, String) {
    let head = if es { "" } else { "#version 120\n" };
    let prec = if es { "#ifdef GL_FRAGMENT_PRECISION_HIGH\nprecision highp float;\n#else\nprecision mediump float;\n#endif\n" } else { "" };
    let v = format!("{head}attribute vec3 p; uniform vec3 cam; uniform vec3 sun; varying float d;\nvoid main(){{ vec3 q = p - floor(cam*16.0)/16.0; float along = dot(q.xy, sun.xy); d = 0.5 + along/96.0;\n  gl_Position = vec4(q.z/16.0, (q.y*sun.x - q.x*sun.y)/16.0, -along/48.0, 1.0); }}\n");
    let f = format!("{head}{prec}varying float d;\nvoid main(){{ float x = clamp(d, 0.0, 1.0)*255.0; gl_FragColor = vec4(floor(x)/255.0, fract(x), 1.0, 1.0); }}\n");
    (v, f)
}

/// Passada final do quadro (antes da mão e do HUD): brilho, vinheta e, com o sol na tela, raios que o cenário recorta, clarão e reflexos de lente.
/// A visibilidade sai do próprio pixel do sol na cópia da tela: atrás de bloco, nuvem ou chuva tudo some.
pub fn sunfx(es: bool) -> (String, String) {
    let head = if es { "" } else { "#version 120\n" };
    let prec = if es { "precision mediump float;\n" } else { "" };
    let v = format!("{head}attribute vec3 p; varying vec2 uv;\nvoid main(){{ uv = p.xy*0.5 + 0.5; gl_Position = vec4(p, 1.0); }}\n");
    let f = format!("{head}{prec}{}", "uniform sampler2D scr; uniform vec2 sunuv; uniform vec2 res; uniform vec3 sunc; varying vec2 uv;
float lum(vec2 u){ return dot(texture2D(scr, u).rgb, vec3(0.3, 0.59, 0.11)); }
float disc(vec2 at, float r, vec2 asp){ return 1.0 - smoothstep(r*0.6, r, length((uv - at)*asp)); }
/* acabamento de cinema: brilho ao redor do que é muito claro (tocha, céu, reflexo) e bordas um pouco escuras */
vec3 finish(vec3 base){
  vec2 px = vec2(res.y/res.x, 1.0)*0.008; vec3 sum = vec3(0.0);
  for (int i = 0; i < 8; i++) {
    float a = float(i)*0.7854 + 0.4; float r = mod(float(i), 2.0) < 0.5 ? 1.0 : 2.3;
    sum += max(texture2D(scr, uv + vec2(cos(a), sin(a))*px*r).rgb - 0.83, 0.0);
  }
  vec3 col = base + sum*0.26*(1.0 - base*0.6);
  col *= 1.0 - 0.15*smoothstep(0.45, 0.80, length(uv - 0.5));
  /* ruído de 1/255: tira as faixas do degradê do céu e da névoa */
  return col + (fract(52.98*fract(dot(gl_FragCoord.xy, vec2(0.06711, 0.00584)))) - 0.5)/255.0;
}
void main(){
  vec3 col = finish(texture2D(scr, uv).rgb);
  float vis = sunc.r > 0.0 ? smoothstep(0.88, 0.97, lum(sunuv)) : 0.0;
  if (vis <= 0.0) { gl_FragColor = vec4(col, 1.0); return; }
  vec2 asp = vec2(res.x/res.y, 1.0); vec2 d = (uv - sunuv)*asp; float r = length(d);
  float rays = 0.0;
  if (r < 0.75) {
    vec2 st = (sunuv - uv) / 16.0; vec2 q = uv + st*fract(sin(dot(gl_FragCoord.xy, vec2(12.9898, 78.233)))*43758.5453); float w = 1.0;
    for (int i = 0; i < 16; i++) {
      rays += smoothstep(0.78, 0.97, lum(q)) * (1.0 - smoothstep(0.06, 0.30, length((q - sunuv)*asp))) * w;
      q += st; w *= 0.93;
    }
    rays *= (1.0 - smoothstep(0.35, 0.75, r)) / 9.0;
  }
  float glow = exp(-r*r*30.0)*0.22 + exp(-r*5.0)*0.10;
  float streak = exp(-abs(d.y)*90.0) * exp(-abs(d.x)*3.5) * 0.18;
  vec2 opp = vec2(1.0) - sunuv;
  vec3 ghost = vec3(0.05, 0.09, 0.05)*disc(mix(sunuv, opp, 0.65), 0.045, asp) + vec3(0.04, 0.05, 0.10)*disc(mix(sunuv, opp, 1.05), 0.085, asp) + vec3(0.09, 0.05, 0.03)*disc(mix(sunuv, opp, 1.40), 0.030, asp);
  vec3 tint = sunc / max(sunc.r, 0.001);
  gl_FragColor = vec4(col + (tint*(rays*0.55 + glow + streak) + ghost) * vis, 1.0);
}
");
    (v, f)
}

/// Cor do sol (somada) e do céu (multiplica) por horário: `sun` = direção [x, y] (x > 0 de manhã), `day` = brilho 0..1.
/// Manhã rosada e suave, meio-dia neutro, tarde dourada, pôr do sol laranja com sombra roxa, hora azul e luar.
pub fn sky_light(sun: [f32; 3], day: f32) -> ([f32; 3], [f32; 3]) {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| -> [f32; 3] { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) };
    let morning = (sun[0] * 3.0 + 0.5).clamp(0.0, 1.0);
    let both = |am: [f32; 3], pm: [f32; 3]| mix(pm, am, morning);
    // altura do sol: horizonte → meio do caminho → alto
    let mid = ((sun[1] - 0.05) / 0.40).clamp(0.0, 1.0);
    let high = ((sun[1] - 0.45) / 0.45).clamp(0.0, 1.0);
    let color = mix(mix(both([1.02, 0.50, 0.36], [1.30, 0.42, 0.02]), both([0.82, 0.62, 0.28], [0.98, 0.54, 0.12]), mid), [0.62, 0.55, 0.40], high);
    let amb = mix(mix(both([0.74, 0.66, 0.84], [0.90, 0.60, 0.60]), both([0.64, 0.68, 0.84], [0.70, 0.62, 0.76]), mid), [0.61, 0.70, 0.90], high);
    // noite → crepúsculo (rosado ao nascer, azul-violeta ao anoitecer) → dia
    let light = ((day - 0.1) / 0.9).clamp(0.0, 1.0);
    let night = [1.90, 2.30, 3.30];
    let dusk = both([1.40, 1.05, 1.55], [1.30, 0.98, 1.70]);
    (color, if light < 0.35 { mix(night, dusk, light / 0.35) } else { mix(dusk, amb, (light - 0.35) / 0.65) })
}

/// Onde o sol (direção no infinito) cai na tela, em 0..1 (y para cima); `None` = atrás ou longe da borda.
pub fn sun_screen(m: &[[f32; 4]; 4], sun: [f32; 3]) -> Option<[f32; 2]> {
    let row = |r: usize| m[r][0] * sun[0] + m[r][1] * sun[1];
    let w = row(3);
    if w <= 0.05 { return None }
    let uv = [row(0) / w * 0.5 + 0.5, row(1) / w * 0.5 + 0.5];
    uv.iter().all(|v| (-0.02..=1.02).contains(v)).then_some(uv)
}

/// Posição da câmera no mundo: o ponto em que as linhas x, y e w de `view_proj` zeram (Cramer).
pub fn camera(m: &[[f32; 4]; 4]) -> [f32; 3] {
    let det = |a: [[f32; 3]; 3]| a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0]) + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    let r = [m[0], m[1], m[3]];
    let a: [[f32; 3]; 3] = std::array::from_fn(|i| [r[i][0], r[i][1], r[i][2]]);
    let d = det(a);
    if d.abs() < 1e-9 { return [0.0; 3] }
    std::array::from_fn(|k| { let mut c = a; for i in 0..3 { c[i][k] = -r[i][3] } det(c) / d })
}

/// Pontilhado 50% (só quando `cut` = 2): transparência sem ordenar nem misturar.
const STIPPLE: &str = "if (cut > 1.5 && mod(floor(gl_FragCoord.x) + floor(gl_FragCoord.y), 2.0) < 0.5) discard; vec4 o = vc;";
const DISCARD: &str = "if (cut > 0.5 && S(0.0, i).a < 0.5) discard;";

#[derive(Default)]
struct Prog { id: u32, ps: i32, org: i32, m: i32, vp: i32, tx: i32, cut: i32, mip: i32, fog: i32, fogc: i32, eye: i32, day: i32, sun: i32, maxh: i32, sunc: i32, ambc: i32, cam: i32, ent: i32, steps: i32, time: i32, mv: i32, res: i32, sunuv: i32, mobs_on: i32, vorg: i32, nlamps: i32, nbox: i32, lamps: [i32; 6], body: [i32; 6], kind: [i32; 6], rain: i32, flash: i32 }

pub struct Gl { es: bool, video: Option<(Prog, u32)>, /// gerador de quadros: programa de reprojeção, linhas da homografia, textura, câmera e tamanho do último quadro real
    warp: Option<(Prog, [i32; 3])>, fg_tex: u32, fg_size: (u32, u32), fg_vp: Option<[[f32; 4]; 4]>, fg_gen: bool,
    /// variante com profundidade (só OpenGL de desktop): acompanha também o andar, não só o giro
    warp_d: Option<(Prog, [i32; 7])>, fg_dtex: u32, fg_depth: bool,
    /// programas do shader (opaco, recorte, água); vazio = GPU não suporta
    shadow: Option<[Prog; 3]>, flare: Option<Prog>, /// cópia da tela (reflexo, refração e raios) e o tamanho dela
    scr: u32, scr_size: (u32, u32), /// mapa de sombra dos mobs: programa, textura, lado e se vale neste quadro
    caster: Option<Prog>, vox: u32, mob_tex: u32, mob_size: u32, mobs_on: bool, hm: u32, hmap: Vec<u8>, hkey: (bool, i32), hdirty: bool, maxh: f32, f: F, w: u32, h: u32, world: Prog, cutout: Prog, ui: Prog, vbo: u32, ibo: u32, tex: u32, u32_idx: bool, idx: Vec<u16>, cache: std::collections::HashMap<u64, (u32, u32, u64, i32, bool)>, frame: u64, pub info: String,
    multi: Option<Multi>, pages: Vec<Option<Page>>, slots: std::collections::HashMap<u64, Slot>, /// false = caminho antigo (p/ comparar)
    pub arena: bool, /// chamadas de desenho do último quadro
    pub draws: usize }

impl Gl {
    /// Cria o backend no contexto GL já corrente. Erro = o chamador cai no `Soft`.
    pub fn new(w: u32, h: u32, load: Loader) -> Result<Gl, String> {
        let f = F::load(load)?;
        let s = |e: u32| unsafe { let p = (f.get_string)(e); if p.is_null() { String::new() } else { std::ffi::CStr::from_ptr(p as *const c_char).to_string_lossy().into_owned() } };
        let (ver, ext) = (s(0x1F02), s(0x1F03));
        let es = ver.starts_with("OpenGL ES");
        let major: u32 = ver.trim_start_matches("OpenGL ES ").chars().next().and_then(|c| c.to_digit(10)).unwrap_or(0);
        if major < 2 { return Err(format!("OpenGL {ver}: precisa de 2.0+ / ES 2.0+")) }
        let (aw, ah, img) = crate::atlas::grid_mips();
        let mut gl = Gl { es, video: None, hmap: vec![0; 256 * 256 * 4], hkey: (false, 0), hdirty: true, warp: None, fg_tex: 0, fg_size: (0, 0), fg_vp: None, fg_gen: false, warp_d: None, fg_dtex: 0, fg_depth: false, w, h, world: Prog::default(), cutout: Prog::default(), ui: Prog::default(), shadow: None, flare: None, scr: 0, scr_size: (0, 0), caster: None, vox: 0, mob_tex: 0, mob_size: 0, mobs_on: false, hm: 0, maxh: 0.0,
            vbo: 0, ibo: 0, tex: 0, u32_idx: !es || ext.contains("GL_OES_element_index_uint"), idx: vec![], cache: Default::default(), frame: 0,
            multi: { let p = load("glMultiDrawElements"); (!p.is_null() && !es).then(|| unsafe { std::mem::transmute::<*const c_void, Multi>(p) }) },
            pages: vec![], slots: Default::default(), arena: true, draws: 0, info: format!("{} | {}", s(0x1F01), ver), f };
        unsafe {
            // `discard` no shader desliga o early-Z (caro em GCN antiga): só o programa de recorte o mantém
            let (v, fs) = sources(es, false, (aw, ah));
            gl.world = gl.program((v.clone(), fs.replace(DISCARD, "")))?; gl.cutout = gl.program((v, fs.replace("vec4 o = vc;", STIPPLE)))?; gl.ui = gl.program(sources(es, true, (aw, ah)))?;
            // falha ao compilar a variante = jogo segue sem sombras
            if !es || ext.contains("GL_OES_standard_derivatives") {
                let (v, fs) = shadowed(sources(es, false, (aw, ah)));
                let fs = if es { format!("#extension GL_OES_standard_derivatives : enable\n{fs}") } else { fs };
                let solid = fs.replace(DISCARD, "");
                match (gl.program((v.clone(), solid.clone())), gl.program((v.clone(), fs.replace("vec4 o = vc;", STIPPLE))), gl.program(watery((v, solid)))) {
                    (Ok(a), Ok(b), Ok(c)) => gl.shadow = Some([a, b, c]),
                    (Err(e), ..) | (_, Err(e), _) | (.., Err(e)) => eprintln!("shaders indisponíveis: {e}"),
                }
            }
            if gl.shadow.is_some() {
                match gl.program(sunfx(es)) { Ok(p) => gl.flare = Some(p), Err(e) => eprintln!("efeitos do sol indisponíveis: {e}") }
            }
            if gl.shadow.is_some() {
                match gl.program(caster(es)) { Ok(p) => gl.caster = Some(p), Err(e) => eprintln!("sombra dos mobs indisponível: {e}") }
            }
            let g = &gl.f;
            (g.gen_textures)(1, &mut gl.mob_tex); (g.active_texture)(0x84C3); (g.bind_texture)(0x0DE1, gl.mob_tex);
            for (k, v) in [(0x2800, 0x2600), (0x2801, 0x2600), (0x2802, 0x812F), (0x2803, 0x812F)] { (g.tex_param)(0x0DE1, k, v) }
            for p in gl.shadow.iter().flatten() { (g.use_program)(p.id); let c = CString::new("mobs").unwrap(); (g.uniform_1i)((g.uniform_loc)(p.id, c.as_ptr()), 3) }
            (g.gen_textures)(1, &mut gl.vox); (g.active_texture)(0x84C4); (g.bind_texture)(0x0DE1, gl.vox);
            for (k, v) in [(0x2800, 0x2600), (0x2801, 0x2600), (0x2802, 0x812F), (0x2803, 0x812F)] { (g.tex_param)(0x0DE1, k, v) }
            (g.tex_image)(0x0DE1, 0, 0x1908, 512, 256, 0, 0x1908, 0x1401, vec![0u8; 512 * 256 * 4].as_ptr() as *const c_void);
            for p in gl.shadow.iter().flatten() { (g.use_program)(p.id); let c = CString::new("vox").unwrap(); (g.uniform_1i)((g.uniform_loc)(p.id, c.as_ptr()), 4) }
            (g.gen_textures)(1, &mut gl.scr); (g.active_texture)(0x84C2); (g.bind_texture)(0x0DE1, gl.scr);
            for (k, v) in [(0x2800, 0x2601), (0x2801, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F)] { (g.tex_param)(0x0DE1, k, v) }   // LINEAR, CLAMP
            for p in gl.shadow.iter().flatten().chain(gl.flare.iter()) { (g.use_program)(p.id); let c = CString::new("scr").unwrap(); (g.uniform_1i)((g.uniform_loc)(p.id, c.as_ptr()), 2) }
            (g.gen_textures)(1, &mut gl.hm); (g.active_texture)(0x84C1); (g.bind_texture)(0x0DE1, gl.hm);
            for (k, v) in [(0x2800, 0x2600), (0x2801, 0x2600), (0x2802, 0x2901), (0x2803, 0x2901)] { (g.tex_param)(0x0DE1, k, v) }   // NEAREST, REPEAT (mapa em toro)
            (g.tex_image)(0x0DE1, 0, 0x1908, 256, 256, 0, 0x1908, 0x1401, vec![0u8; 256 * 256 * 4].as_ptr() as *const c_void);
            for p in gl.shadow.iter().flatten() { (g.use_program)(p.id); let c = CString::new("hm").unwrap(); (g.uniform_1i)((g.uniform_loc)(p.id, c.as_ptr()), 1) }
            match gl.program(warp_src(es)) {
                Ok(p) => {
                    let u = |n: &str| { let c = CString::new(n).unwrap(); (g.uniform_loc)(p.id, c.as_ptr()) };
                    let h = [u("h0"), u("h1"), u("h2")];
                    (g.use_program)(p.id); (g.uniform_1i)(u("scr"), 5); gl.warp = Some((p, h));
                }
                Err(e) => eprintln!("gerador de quadros indisponível: {e}"),
            }
            (g.gen_textures)(1, &mut gl.fg_tex); (g.active_texture)(0x84C5); (g.bind_texture)(0x0DE1, gl.fg_tex);
            for (k, v) in [(0x2800, 0x2601), (0x2801, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F)] { (g.tex_param)(0x0DE1, k, v) }
            if !es {
                match gl.program(warp_depth_src()) {
                    Ok(p) => {
                        let g = &gl.f;
                        let u = |n: &str| { let c = CString::new(n).unwrap(); (g.uniform_loc)(p.id, c.as_ptr()) };
                        let r = [u("g0"), u("g1"), u("g2"), u("g3"), u("h0"), u("h1"), u("h2")];
                        (g.use_program)(p.id); (g.uniform_1i)(u("scr"), 5); (g.uniform_1i)(u("dep"), 6); gl.warp_d = Some((p, r)); gl.fg_depth = true;
                    }
                    Err(e) => eprintln!("gerador com profundidade indisponível: {e}"),
                }
            }
            let g = &gl.f;
            (g.gen_textures)(1, &mut gl.fg_dtex); (g.active_texture)(0x84C6); (g.bind_texture)(0x0DE1, gl.fg_dtex);
            for (k, v) in [(0x2800, 0x2600), (0x2801, 0x2600), (0x2802, 0x812F), (0x2803, 0x812F)] { (g.tex_param)(0x0DE1, k, v) }
            (g.active_texture)(0x84C0);
            (g.enable)(0x809D);   // GL_MULTISAMPLE (vale só se o visual do GLX tem amostras)
            (g.gen_buffers)(1, &mut gl.vbo); (g.gen_buffers)(1, &mut gl.ibo); (g.gen_textures)(1, &mut gl.tex);
            (g.bind_texture)(0x0DE1, gl.tex); (g.pixel_store)(0x0CF5, 1);
            for (k, v) in [(0x2800, 0x2600), (0x2801, 0x2600), (0x2802, 0x812F), (0x2803, 0x812F)] { (g.tex_param)(0x0DE1, k, v) }   // NEAREST, CLAMP_TO_EDGE
            (g.tex_image)(0x0DE1, 0, 0x1908, aw as i32, ah as i32, 0, 0x1908, 0x1401, img.as_ptr() as *const c_void);
            (g.clear_color)(0x78 as f32 / 255.0, 0xA7 as f32 / 255.0, 1.0, 1.0);   // mesmo céu do soft
            (g.front_face)(0x0901); (g.cull_face)(0x0405); (g.depth_func)(0x0201); (g.blend_func)(0x0302, 0x0303);
        }
        Ok(gl)
    }

    unsafe fn program(&self, (v, fs): (String, String)) -> Result<Prog, String> {
        let g = &self.f;
        let sh = |ty: u32, src: &str| -> Result<u32, String> {
            let id = (g.create_shader)(ty); let c = CString::new(src).unwrap();
            (g.shader_source)(id, 1, &c.as_ptr(), std::ptr::null()); (g.compile_shader)(id);
            let mut ok = 0; (g.get_shaderiv)(id, 0x8B81, &mut ok);
            if ok == 0 { let mut b = vec![0 as c_char; 1024]; (g.shader_log)(id, 1024, std::ptr::null_mut(), b.as_mut_ptr()); return Err(format!("shader: {}", std::ffi::CStr::from_ptr(b.as_ptr()).to_string_lossy())) }
            Ok(id)
        };
        let id = (g.create_program)();
        for (ty, s) in [(0x8B31, &v), (0x8B30, &fs)] { (g.attach_shader)(id, sh(ty, s)?) }
        for (i, n) in ["p", "uv", "c", "t"].iter().enumerate() { let c = CString::new(*n).unwrap(); (g.bind_attrib)(id, i as u32, c.as_ptr()) }
        (g.link_program)(id);
        let mut ok = 0; (g.get_programiv)(id, 0x8B82, &mut ok);
        if ok == 0 { let mut b = vec![0 as c_char; 1024]; (g.program_log)(id, 1024, std::ptr::null_mut(), b.as_mut_ptr()); return Err(format!("link: {}", std::ffi::CStr::from_ptr(b.as_ptr()).to_string_lossy())) }
        let u = |n: &str| { let c = CString::new(n).unwrap(); (g.uniform_loc)(id, c.as_ptr()) };
        Ok(Prog { id, ps: u("ps"), org: u("org"), m: u("m"), vp: u("vp"), tx: u("tx"), cut: u("cut"), mip: u("mip"), fog: u("fog"), eye: u("eye"), fogc: u("fogc"), day: u("day"), sun: u("sun"), maxh: u("maxh"), sunc: u("sunc"), ambc: u("ambc"), cam: u("cam"), ent: u("ent"), steps: u("steps"), time: u("time"), mv: u("mv"), res: u("res"), sunuv: u("sunuv"), mobs_on: u("mobsOn"), vorg: u("vorg"), nlamps: u("nlamps"), nbox: u("nbox"),
            lamps: std::array::from_fn(|i| u(&format!("lamps[{i}]"))), body: std::array::from_fn(|i| u(&format!("body[{i}]"))), kind: std::array::from_fn(|i| u(&format!("kind[{i}]"))), rain: u("rain"), flash: u("flash") })
    }

    /// Programa, estados e uniforms de um pipeline (iguais ao soft): Opaque/Cutout/Hand = z-test+z-write+cull · Translucent = z-test, sem z-write, blend · Ui = só blend.
    unsafe fn state(&self, pipe: Pipeline, l: &DrawList, mipv: f32) -> &Prog {
        let g = &self.f;
        let ui = pipe == Pipeline::Ui;
        let rt = self.shadow.as_ref().filter(|_| l.fx > 0.0 && !matches!(pipe, Pipeline::Ui | Pipeline::Translucent));
        let p = match (pipe, rt) { (Pipeline::Cutout | Pipeline::Ghost, Some(s)) => &s[1], (Pipeline::Water, Some(s)) => &s[2], (_, Some(s)) => &s[0], (Pipeline::Ui, _) => &self.ui, (Pipeline::Cutout | Pipeline::Ghost, _) => &self.cutout, _ => &self.world };
        (g.use_program)(p.id);
        let (blend, ztest) = (matches!(pipe, Pipeline::Ui | Pipeline::Translucent | Pipeline::Water), !ui);
        for (cap, on) in [(0x0BE2, blend), (0x0B71, ztest), (0x0B44, !blend)] { if on { (g.enable)(cap) } else { (g.disable)(cap) } }
        (g.depth_mask)((!blend || (pipe == Pipeline::Water && rt.is_some())) as u8);
        if ui { (g.uniform_2f)(p.vp, self.w as f32, self.h as f32); (g.uniform_1f)(p.tx, 0.0); (g.uniform_1f)(p.cut, 0.0); return p }
        if rt.is_some() {
            let (sc, mut ac) = sky_light(l.sun, l.day);
            let [rain, flash] = l.weather;
            let gray = (ac[0] + ac[1] + ac[2]) / 3.0;   // céu fechado: luz sem cor
            for v in &mut ac { *v += (gray * 0.96 - *v) * rain * 0.7 }
            (g.uniform_1f)(p.rain, if matches!(pipe, Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand) { 0.0 } else { rain }); (g.uniform_1f)(p.flash, flash);
            let c = camera(&l.view_proj);
            (g.uniform_3f)(p.sun, l.sun[0], l.sun[1], l.sun[2]); (g.uniform_3f)(p.sunc, sc[0], sc[1], sc[2]); (g.uniform_3f)(p.ambc, ac[0], ac[1], ac[2]);
            (g.uniform_3f)(p.cam, c[0], c[1], c[2]); (g.uniform_1f)(p.maxh, self.maxh); (g.uniform_1f)(p.time, l.fx);
            (g.uniform_1f)(p.mobs_on, (self.mobs_on && !matches!(pipe, Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand)) as u8 as f32);   // mob não sombreia mob (sem manchas)
            let (perf, lm) = (rc_core::settings::perf(), &l.lamps);   // governador: menos tochas com sombra
            let n = lm.list.len().min(match perf { 0 | 1 => 6, 2 | 3 => 3, _ => 0 });
            (g.uniform_1f)(p.nlamps, n as f32); (g.uniform_3f)(p.vorg, lm.org[0], lm.org[1], lm.org[2]);
            for (k, v) in lm.list.iter().take(n).enumerate() { (g.uniform_3f)(p.lamps[k], v[0], v[1], v[2]) }
            let nb = if matches!(pipe, Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand) { 0 } else { lm.bodies.len().min(6) };
            (g.uniform_1f)(p.nbox, nb as f32);
            for (k, b) in lm.bodies.iter().take(nb).enumerate() { (g.uniform_4f)(p.body[k], b[0], b[1], b[2], b[3]); (g.uniform_3f)(p.kind[k], b[4], b[5], b[6]) }
            (g.uniform_1f)(p.ent, matches!(pipe, Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand) as u8 as f32);
            (g.uniform_1f)(p.steps, if rc_core::settings::get().shlite { 0.0 } else { match rc_core::settings::perf() { 0 => 24.0, 1 => 16.0, 2 | 3 => 12.0, _ => 0.0 } });   // governador alivia a sombra
        }
        let m = colmajor(if pipe == Pipeline::Hand { &l.hand_proj } else { &l.view_proj });
        (g.uniform_m4)(p.m, 1, 0, m.as_ptr());
        if rt.is_some() && pipe == Pipeline::Water { (g.uniform_m4)(p.mv, 1, 0, m.as_ptr()); (g.uniform_2f)(p.res, self.w as f32, self.h as f32) }
        (g.uniform_1f)(p.ps, 1.0); (g.uniform_3f)(p.org, 0.0, 0.0, 0.0);
        (g.uniform_3f)(p.fogc, l.fog_rgb[0], l.fog_rgb[1], l.fog_rgb[2]);
        let e = eye_height(&l.view_proj);
        (g.uniform_4f)(p.eye, e[0], e[1], e[2], e[3]);
        (g.uniform_1f)(p.day, if matches!(pipe, Pipeline::Translucent | Pipeline::Entity | Pipeline::Ghost | Pipeline::Hand) { 1.0 } else { l.day });
        (g.uniform_1f)(p.tx, (pipe != Pipeline::Translucent) as u8 as f32);   // soft: translucente nunca usa textura
        (g.uniform_1f)(p.cut, match pipe { Pipeline::Cutout => 1.0, Pipeline::Ghost => 2.0, _ => 0.0 }); (g.uniform_1f)(p.mip, mipv);
        if pipe == Pipeline::Hand { (g.uniform_2f)(p.fog, 0.0, 0.0) }   // mão sem névoa
        else if pipe == Pipeline::Translucent && l.fog[1] > 0.0 { (g.uniform_2f)(p.fog, 180.0, 300.0) }
        else { (g.uniform_2f)(p.fog, l.fog[0], l.fog[1]) }
        p
    }

    /// Copia o que já foi desenhado para `scr` (textura 2).
    unsafe fn grab(&mut self) {
        let g = &self.f;
        (g.active_texture)(0x84C2);
        if self.scr_size != (self.w, self.h) {
            self.scr_size = (self.w, self.h);
            (g.tex_image)(0x0DE1, 0, 0x1907, self.w as i32, self.h as i32, 0, 0x1907, 0x1401, std::ptr::null());
        }
        (g.copy_sub)(0x0DE1, 0, 0, 0, 0, 0, self.w as i32, self.h as i32);
        (g.active_texture)(0x84C0);
    }

    /// Fim do mundo 3D: guarda a imagem e, com resolução reduzida, amplia para a janela inteira.
    unsafe fn finish(&mut self, l: &DrawList, full: Option<(u32, u32)>) {
        self.keep(l);
        let Some((w, h)) = full else { return };
        (self.w, self.h) = (w, h);
        (self.f.viewport)(0, 0, w as i32, h as i32);
        self.warp([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], None);
        (self.f.clear)(0x100);   // a profundidade pequena não vale para a mão
        self.fg_vp = None;
    }

    /// Guarda o mundo recém-desenhado (antes da mão e do HUD) para o próximo quadro gerado.
    unsafe fn keep(&mut self, l: &DrawList) {
        let g = &self.f;
        let resized = self.fg_size != (self.w, self.h);
        if self.fg_depth {
            (g.active_texture)(0x84C6);
            for _ in 0..8 { if (g.get_error)() == 0 { break } }
            if resized { (g.tex_image)(0x0DE1, 0, 0x81A6, self.w as i32, self.h as i32, 0, 0x1902, 0x1405, std::ptr::null()) }
            (g.copy_sub)(0x0DE1, 0, 0, 0, 0, 0, self.w as i32, self.h as i32);
            if (g.get_error)() != 0 { self.fg_depth = false; eprintln!("gerador de quadros: driver não copia a profundidade; usando só o giro") }
        }
        (g.active_texture)(0x84C5);
        if resized {
            self.fg_size = (self.w, self.h);
            (g.tex_image)(0x0DE1, 0, 0x1907, self.w as i32, self.h as i32, 0, 0x1907, 0x1401, std::ptr::null());
        }
        (g.copy_sub)(0x0DE1, 0, 0, 0, 0, 0, self.w as i32, self.h as i32);
        (g.active_texture)(0x84C0);
        self.fg_vp = Some(l.view_proj);
    }

    /// Quadro gerado: redesenha o último mundo, reprojetado para a câmera atual (um triângulo de tela cheia).
    unsafe fn warp(&mut self, h: [[f32; 3]; 3], full: Option<[[f32; 4]; 4]>) {
        let g = &self.f;
        match (full.filter(|_| self.fg_depth), self.warp_d.as_ref()) {
            (Some(m), Some((p, u))) => { (g.use_program)(p.id); for k in 0..4 { (g.uniform_4f)(u[k], m[k][0], m[k][1], m[k][2], m[k][3]) } for k in 0..3 { (g.uniform_3f)(u[4 + k], h[k][0], h[k][1], h[k][2]) } }
            _ => { let (p, u) = self.warp.as_ref().unwrap(); (g.use_program)(p.id); for k in 0..3 { (g.uniform_3f)(u[k], h[k][0], h[k][1], h[k][2]) } }
        }
        for cap in [0x0B71, 0x0B44, 0x0BE2] { (g.disable)(cap) }
        (g.depth_mask)(0);
        let tri: [f32; 9] = [-1.0, -1.0, 0.0, 3.0, -1.0, 0.0, -1.0, 3.0, 0.0];
        let ids: [u16; 3] = [0, 1, 2];
        for a in 1..4 { (g.disable_attrib)(a) }
        (g.bind_buffer)(0x8892, self.vbo); (g.buffer_data)(0x8892, 36, tri.as_ptr() as *const c_void, 0x88E0);
        (g.bind_buffer)(0x8893, self.ibo); (g.buffer_data)(0x8893, 6, ids.as_ptr() as *const c_void, 0x88E0);
        (g.attrib_ptr)(0, 3, 0x1406, 0, 12, std::ptr::null());
        (g.draw_elements)(4, 3, 0x1403, std::ptr::null());
        for a in 1..4 { (g.enable_attrib)(a) }
        (g.depth_mask)(1); (g.blend_func)(0x0302, 0x0303);
    }

    /// Desenha os mobs vistos do sol num canto da tela e copia para a textura 3 (antes de limpar o quadro; sem FBO).
    /// Sobe o mapa de alturas com o limite de sombra (`sun_bound`); só refaz se o mapa ou a inclinação do sol mudarem.
    unsafe fn bound(&mut self, l: &DrawList) {
        if self.shadow.is_none() || l.fx <= 0.0 { return }
        // inclinação arredondada para baixo (1/32): o limite fica um pouco acima do exato, nunca abaixo
        let k = (l.sun[1] / l.sun[0].abs().max(0.001)).clamp(0.0, 256.0);
        let key = (l.sun[0] >= 0.0, (k * 32.0) as i32);
        if !self.hdirty && key == self.hkey { return }
        (self.hdirty, self.hkey) = (false, key);
        sun_bound(&mut self.hmap, key.0, key.1 as f32 / 32.0);
        let g = &self.f;
        (g.active_texture)(0x84C1);
        (g.tex_sub)(0x0DE1, 0, 0, 0, 256, 256, 0x1908, 0x1401, self.hmap.as_ptr() as *const c_void);
        (g.active_texture)(0x84C0);
    }
    unsafe fn cast(&mut self, l: &DrawList) {
        self.mobs_on = false;
        let size = 512.min(self.w).min(self.h);
        let list = || l.batches.iter().filter(|b| matches!(b.pipeline, Pipeline::Entity | Pipeline::Ghost)).chain(l.casters.iter()).filter(|b| !b.vertices.is_empty() && b.indices.len() >= 3);
        if l.fx <= 0.0 || l.sun[2] <= 0.0 || self.caster.is_none() || rc_core::settings::perf() >= 3 || rc_core::settings::get().shlite || list().next().is_none() { return }
        let (g, p) = (&self.f, self.caster.as_ref().unwrap());
        (g.viewport)(0, 0, size as i32, size as i32);
        (g.disable)(0x809D); (g.disable)(0x0BE2); (g.disable)(0x0B44); (g.enable)(0x0B71); (g.depth_mask)(1);
        (g.clear_color)(0.0, 0.0, 0.0, 0.0); (g.clear)(0x4100);
        (g.use_program)(p.id);
        let c = camera(&l.view_proj);
        (g.uniform_3f)(p.cam, c[0], c[1], c[2]); (g.uniform_3f)(p.sun, l.sun[0], l.sun[1], l.sun[2]);
        (g.bind_buffer)(0x8892, self.vbo); (g.bind_buffer)(0x8893, self.ibo);
        (g.enable_attrib)(0);
        for a in 1..4 { (g.disable_attrib)(a) }
        for b in list() {
            let short = b.vertices.len() <= 65535;
            if !short && !self.u32_idx { continue }
            let n = b.indices.len() / 3 * 3;
            (g.buffer_data)(0x8892, (b.vertices.len() * 24) as isize, b.vertices.as_ptr() as *const c_void, 0x88E0);
            if short {
                self.idx.clear(); self.idx.extend(b.indices[..n].iter().map(|&i| i as u16));
                (g.buffer_data)(0x8893, (n * 2) as isize, self.idx.as_ptr() as *const c_void, 0x88E0);
            } else { (g.buffer_data)(0x8893, (n * 4) as isize, b.indices.as_ptr() as *const c_void, 0x88E0) }
            (g.attrib_ptr)(0, 3, 0x1406, 0, VERTEX_LAYOUT.0 as i32, std::ptr::null());
            (g.draw_elements)(4, n as i32, if short { 0x1403 } else { 0x1405 }, std::ptr::null());
        }
        (g.active_texture)(0x84C3);
        if self.mob_size != size {
            self.mob_size = size;
            (g.tex_image)(0x0DE1, 0, 0x1907, size as i32, size as i32, 0, 0x1907, 0x1401, std::ptr::null());
        }
        (g.copy_sub)(0x0DE1, 0, 0, 0, 0, 0, size as i32, size as i32);
        (g.active_texture)(0x84C0);
        (g.clear_color)(0x78 as f32 / 255.0, 0xA7 as f32 / 255.0, 1.0, 1.0);
        self.mobs_on = true;
    }

    /// Raios e clarão do sol, se ele estiver na tela. Desligado quando o governador aperta.
    unsafe fn flare(&mut self, l: &DrawList) {
        if l.fx <= 0.0 || self.flare.is_none() || rc_core::settings::perf() >= 2 { return }
        let seen = sun_screen(&l.view_proj, l.sun);
        let high = if seen.is_some() { ((l.sun[1] + 0.02) * 10.0).clamp(0.0, 1.0) * ((l.day - 0.3) * 2.0).clamp(0.0, 1.0) } else { 0.0 };
        let uv = seen.unwrap_or([0.5, 0.5]);
        self.grab();
        let (g, p) = (&self.f, self.flare.as_ref().unwrap());
        (g.use_program)(p.id);
        let c = sky_light(l.sun, l.day).0;
        (g.uniform_3f)(p.sunc, c[0] * high, c[1] * high, c[2] * high);
        (g.uniform_2f)(p.sunuv, uv[0], uv[1]); (g.uniform_2f)(p.res, self.w as f32, self.h as f32);
        for cap in [0x0B71, 0x0B44] { (g.disable)(cap) }
        (g.disable)(0x0BE2); (g.depth_mask)(0);
        let tri: [f32; 9] = [-1.0, -1.0, 0.0, 3.0, -1.0, 0.0, -1.0, 3.0, 0.0];
        let ids: [u16; 3] = [0, 1, 2];
        for a in 1..4 { (g.disable_attrib)(a) }
        (g.bind_buffer)(0x8892, self.vbo); (g.buffer_data)(0x8892, 36, tri.as_ptr() as *const c_void, 0x88E0);
        (g.bind_buffer)(0x8893, self.ibo); (g.buffer_data)(0x8893, 6, ids.as_ptr() as *const c_void, 0x88E0);
        (g.attrib_ptr)(0, 3, 0x1406, 0, 12, std::ptr::null());
        (g.draw_elements)(4, 3, 0x1403, std::ptr::null());
        for a in 1..4 { (g.enable_attrib)(a) }
        (g.blend_func)(0x0302, 0x0303);
    }

    /// Copia a malha, já compactada, para uma página da sua região (cria a página se nenhuma tiver espaço).
    unsafe fn store(&mut self, b: &Batch, n: usize) -> Slot {
        let (nv, ni, region) = (b.vertices.len() as u32, n as u32, arena::region(&b.vertices[0]));
        let mut at = None;
        for (k, p) in self.pages.iter_mut().enumerate() {
            let Some(p) = p.as_mut().filter(|p| p.region == region) else { continue };
            let Some(v) = p.v.alloc(nv) else { continue };
            match p.i.alloc(ni) { Some(i) => { at = Some((k, v, i)); break } None => p.v.free(v, nv) }
        }
        let g = &self.f;
        let (page, v, i) = at.unwrap_or_else(|| {
            let (cv, ci) = (nv.max(arena::PAGE_V), ni.max(arena::PAGE_I));
            let mut p = Page { region, vbo: 0, ibo: 0, v: Free::new(cv), i: Free::new(ci) };
            (g.gen_buffers)(1, &mut p.vbo); (g.gen_buffers)(1, &mut p.ibo);
            (g.bind_buffer)(0x8892, p.vbo); (g.buffer_data)(0x8892, cv as isize * arena::STRIDE as isize, std::ptr::null(), 0x88E4);
            (g.bind_buffer)(0x8893, p.ibo); (g.buffer_data)(0x8893, ci as isize * 4, std::ptr::null(), 0x88E4);
            let (v, i) = (p.v.alloc(nv).unwrap(), p.i.alloc(ni).unwrap());
            let k = self.pages.iter().position(|p| p.is_none()).unwrap_or_else(|| { self.pages.push(None); self.pages.len() - 1 });
            self.pages[k] = Some(p);
            (k, v, i)
        });
        let p = self.pages[page].as_ref().unwrap();
        let o = arena::origin(region);
        let verts: Vec<Packed> = b.vertices.iter().map(|x| arena::pack(x, o)).collect();
        let idx: Vec<u32> = b.indices[..n].iter().map(|&x| x + v).collect();   // GL 2.1 não tem BaseVertex: soma aqui
        (g.bind_buffer)(0x8892, p.vbo); (g.buffer_sub)(0x8892, v as isize * arena::STRIDE as isize, (verts.len() * arena::STRIDE) as isize, verts.as_ptr() as *const c_void);
        (g.bind_buffer)(0x8893, p.ibo); (g.buffer_sub)(0x8893, i as isize * 4, (idx.len() * 4) as isize, idx.as_ptr() as *const c_void);
        let s = Slot { page, v: (v, nv), i: (i, ni) };
        self.slots.insert(b.id, s);
        s
    }

    /// Desenha o que se acumulou da arena: opacos primeiro, depois recortes; dentro de cada um, a ordem frente→trás.
    unsafe fn flush(&mut self, runs: &mut Vec<Run>, l: &DrawList, mipv: f32) {
        runs.sort_by_key(|r| r.pipe == Pipeline::Cutout);
        let mut last = None;
        let mut cur: Option<(Pipeline, i32, i32)> = None;   // estado e uniforms só quando o pipeline muda
        for r in runs.drain(..) {
            let p = self.pages[r.page].as_ref().unwrap();
            let g = &self.f;
            let (ps, org) = match cur {
                Some((pipe, ps, org)) if pipe == r.pipe => (ps, org),
                _ => { let prog = self.state(r.pipe, l, mipv); let (ps, org) = (prog.ps, prog.org); cur = Some((r.pipe, ps, org)); (ps, org) }
            };
            let o = arena::origin(p.region);
            (g.uniform_1f)(ps, arena::SCALE); (g.uniform_3f)(org, o[0], o[1], o[2]);
            if last != Some(r.page) {
                last = Some(r.page);
                (g.bind_buffer)(0x8892, p.vbo); (g.bind_buffer)(0x8893, p.ibo);
                let st = arena::STRIDE as i32;
                (g.attrib_ptr)(0, 3, 0x1403, 0, st, 0 as *const c_void);
                (g.attrib_ptr)(3, 1, 0x1403, 0, st, 6 as *const c_void);
                (g.attrib_ptr)(1, 2, 0x1403, 0, st, 8 as *const c_void);
                (g.attrib_ptr)(2, 4, 0x1401, 1, st, 12 as *const c_void);
            }
            match self.multi {
                Some(m) => { m(4, r.counts.as_ptr(), 0x1405, r.offs.as_ptr(), r.counts.len() as i32); self.draws += 1 }
                None => for (&c, &o) in r.counts.iter().zip(&r.offs) { (g.draw_elements)(4, c, 0x1405, o); self.draws += 1 }
            }
        }
    }

    /// Lê o quadro atual (só p/ testes/capturas): ARGB de cima p/ baixo, como `Soft::framebuffer`.
    pub fn read(&self) -> (u32, u32, Vec<u32>) {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut raw = vec![0u8; w * h * 4];
        unsafe { (self.f.read_pixels)(0, 0, w as i32, h as i32, 0x1908, 0x1401, raw.as_mut_ptr() as *mut c_void) }
        let mut out = vec![0u32; w * h];
        for y in 0..h { for x in 0..w { let p = &raw[((h - 1 - y) * w + x) * 4..]; out[y * w + x] = 0xFF00_0000 | (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32 } }
        (self.w, self.h, out)
    }
}

impl Backend for Gl {
    fn name(&self) -> &'static str { "gl" }
    fn capture(&mut self) -> Option<(u32, u32, Vec<u32>)> { Some(self.read()) }
    fn info(&self) -> String { self.info.clone() }
    fn native_present(&self) -> bool { true }
    fn wants_heights(&self) -> bool { self.shadow.is_some() }
    fn shadow_heights(&mut self, cx: i32, cz: i32, h: &[u8]) {
        assert_eq!(h.len(), 1024);
        for c in h.chunks_exact(4) { self.maxh = self.maxh.max(c[0] as f32 + 1.0) }
        let (ox, oz) = (cx.rem_euclid(16) as usize * 16, cz.rem_euclid(16) as usize * 16);
        for (row, src) in h.chunks_exact(64).enumerate() { let at = ((oz + row) * 256 + ox) * 4; self.hmap[at..at + 64].copy_from_slice(src) }
        self.hdirty = true;   // sobe junto com o limite de sombra, no próximo quadro
    }
    fn shadow_voxels(&mut self, y: usize, rgba: &[u8]) {
        assert!(y < 32 && rgba.len() == 64 * 64 * 4);
        let g = &self.f;
        unsafe {
            (g.active_texture)(0x84C4);
            (g.tex_sub)(0x0DE1, 0, (y % 8 * 64) as i32, (y / 8 * 64) as i32, 64, 64, 0x1908, 0x1401, rgba.as_ptr() as *const c_void);
            (g.active_texture)(0x84C0);
        }
    }
    fn resident(&self, id: u64) -> bool { id != 0 && (self.cache.contains_key(&id) || self.slots.contains_key(&id)) }
    fn forget(&mut self, ids: &[u64]) { for id in ids {
        if let Some(s) = self.slots.remove(id) {
            if let Some(p) = self.pages[s.page].as_mut() {
                p.v.free(s.v.0, s.v.1); p.i.free(s.i.0, s.i.1);
                if p.v.empty() { unsafe { (self.f.del_buffers)(1, &p.vbo); (self.f.del_buffers)(1, &p.ibo) } self.pages[s.page] = None }
            }
        } if let Some((v, i, ..)) = self.cache.remove(id) { unsafe { (self.f.del_buffers)(1, &v); (self.f.del_buffers)(1, &i) } } } }
    fn resize(&mut self, w: u32, h: u32) { self.w = w.max(1); self.h = h.max(1) }
    fn video(&mut self, w: u32, h: u32, rgba: &[u32]) -> bool { unsafe {
        if self.video.is_none() {
            let head = if self.es { "" } else { "#version 120\n#define highp\n#define mediump\n" };
            let prec = if self.es { "precision mediump float;\n" } else { "" };
            let v = format!("{head}attribute vec3 p; attribute vec2 uv; uniform mat4 m; varying highp vec2 q;\nvoid main(){{ q = uv/4096.0; gl_Position = m*vec4(p,1.0); }}\n");
            let f = format!("{head}{prec}varying highp vec2 q; uniform sampler2D tex;\nvoid main(){{ gl_FragColor = texture2D(tex, q); }}\n");
            let p = match self.program((v, f)) { Ok(p) => p, Err(e) => { eprintln!("telão sem textura: {e}"); return false } };
            let mut t = 0;
            (self.f.gen_textures)(1, &mut t); (self.f.bind_texture)(0x0DE1, t);
            for (k, v) in [(0x2800, 0x2601), (0x2801, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F)] { (self.f.tex_param)(0x0DE1, k, v) }   // LINEAR, CLAMP
            self.video = Some((p, t));
        }
        let Some((_, t)) = &self.video else { return false };
        (self.f.bind_texture)(0x0DE1, *t);
        (self.f.tex_image)(0x0DE1, 0, 0x1908, w as i32, h as i32, 0, 0x1908, 0x1401, rgba.as_ptr() as *const c_void);
        (self.f.bind_texture)(0x0DE1, self.tex);
        true
    } }
    fn render(&mut self, l: &DrawList) -> usize {
        self.frame += 1;
        let (mut tris, st, perf) = (0, rc_core::settings::get(), rc_core::settings::perf());
        let mipv = (st.mips && perf < 3) as u8 as f32;   // governador: nível 3 tira o mipmap, 4 tira o MSAA
        let has_world = l.batches.iter().any(|b| !matches!(b.pipeline, Pipeline::Hand | Pipeline::Ui));
        // resolução 3D menor: o mundo é desenhado num canto e ampliado antes da mão e do HUD (dispensa o gerador)
        let full = (self.w, self.h);
        // Pi 3B: se a saída não pôde ir para 480p, o mundo 3D é desenhado em 480 linhas e ampliado
        let res = if rc_core::settings::PI3 && full.1 > 480 { 48000 / full.1 } else { st.res3d as u32 };
        let scaled = res < 100 && has_world && self.warp.is_some();
        let fg = st.framegen && !scaled;
        if scaled { let k = res; (self.w, self.h) = ((full.0 * k / 100).max(1), (full.1 * k / 100).max(1)) }
        // alterna: real, gerado, real... (só se houver um quadro anterior compatível)
        let gen = self.fg_vp.filter(|_| fg && has_world && !self.fg_gen && self.warp.is_some() && self.fg_size == (self.w, self.h))
            .and_then(|old| reproject(&old, &l.view_proj).map(|h| (h, between(&old, &l.view_proj))));
        self.fg_gen = gen.is_some();
        if !fg || !has_world { self.fg_vp = None }
        unsafe {
            if gen.is_none() { self.bound(l); self.cast(l) }
            let g = &self.f;
            (g.viewport)(0, 0, self.w as i32, self.h as i32);
            if st.aa > 0 && perf < 4 { (g.enable)(0x809D) } else { (g.disable)(0x809D) }   // MSAA liga/desliga na hora (mais amostras só após reiniciar)
            (g.depth_mask)(1); (g.clear)(0x4100);   // COLOR | DEPTH
            if let Some((h, m)) = gen { self.warp(h, m) }
            let g = &self.f;
            (g.bind_buffer)(0x8892, self.vbo); (g.bind_buffer)(0x8893, self.ibo); (g.bind_texture)(0x0DE1, self.tex);
            for a in 0..4 { (g.enable_attrib)(a) }
            let mut last: Option<Pipeline> = None;
            let mut runs: Vec<Run> = vec![];
            self.draws = 0;
            let (mut grabbed, mut flared) = (l.fx <= 0.0 || self.shadow.is_none(), gen.is_some());
            let mut kept = gen.is_some() || !(fg || scaled) || !has_world;
            // céu depois de tudo que é opaco e antes do que mistura cor: só os pixels que sobraram são pintados (mesma imagem)
            let mut order: Vec<&Batch> = l.batches.iter().collect();
            if order.first().is_some_and(|b| b.hide & crate::SKY != 0) {
                let sky = order.remove(0);
                let at = order.iter().position(|b| matches!(b.pipeline, Pipeline::Translucent | Pipeline::Water | Pipeline::Hand | Pipeline::Ui)).unwrap_or(order.len());
                order.insert(at, sky);
            }
            for b in order {
                if gen.is_some() && !matches!(b.pipeline, Pipeline::Hand | Pipeline::Ui) { continue }
                // malhas de chunk (têm seções) vão para a arena
                if self.arena && self.u32_idx && !b.secs.is_empty() && matches!(b.pipeline, Pipeline::Opaque | Pipeline::Cutout) {
                    let slot = match self.slots.get(&b.id) {
                        Some(&s) => s,
                        None if b.vertices.is_empty() || b.indices.len() < 3 => continue,
                        None => self.store(b, b.indices.len() / 3 * 3),
                    };
                    let k = runs.iter().position(|r| r.page == slot.page && r.pipe == b.pipeline).unwrap_or_else(|| { runs.push(Run { pipe: b.pipeline, page: slot.page, counts: vec![], offs: vec![] }); runs.len() - 1 });
                    for (s, e) in b.ranges(slot.i.1 as usize) { runs[k].counts.push((e - s) as i32); runs[k].offs.push(((slot.i.0 as usize + s) * 4) as *const c_void); tris += (e - s) / 3; }
                    continue;
                }
                if !runs.is_empty() { self.flush(&mut runs, l, mipv); last = None }
                if !grabbed && b.pipeline == Pipeline::Water { grabbed = true; self.grab() }
                if !flared && matches!(b.pipeline, Pipeline::Hand | Pipeline::Ui) { flared = true; self.flare(l); last = None }
                if !kept && matches!(b.pipeline, Pipeline::Hand | Pipeline::Ui) { kept = true; self.finish(l, scaled.then_some(full)); last = None }
                let g = &self.f;
                let hit = b.id != 0 && self.cache.contains_key(&b.id);
                if !hit && (b.vertices.is_empty() || b.indices.len() < 3) { continue }
                let (n, short) = match self.cache.get(&b.id).filter(|_| hit) { Some(e) => (e.3 as usize, e.4), None => (b.indices.len() / 3 * 3, b.vertices.len() <= 65535) };
                if !short && !self.u32_idx { continue }
                let sky = b.hide & crate::SKY != 0;
                if sky || last != Some(b.pipeline) {   // estado e uniforms só mudam quando o pipeline muda
                    last = (!sky).then_some(b.pipeline);
                    let p = self.state(b.pipeline, l, mipv);
                    if sky {   // empurra o céu p/ a profundidade máxima (z = w)
                        let mut m = colmajor(&l.view_proj);
                        for c in 0..4 { m[c * 4 + 2] = m[c * 4 + 3] }
                        (self.f.uniform_m4)(p.m, 1, 0, m.as_ptr());
                    }
                }
                let video = b.vertices.first().is_some_and(|v| v.tile == crate::VIDEO);
                if video {
                    let Some((p, t)) = &self.video else { continue };
                    (g.use_program)(p.id); (g.uniform_m4)(p.m, 1, 0, colmajor(&l.view_proj).as_ptr()); (g.bind_texture)(0x0DE1, *t);
                }
                (g.bind_buffer)(0x8892, self.vbo); (g.bind_buffer)(0x8893, self.ibo);
                let (vlen, ty) = ((b.vertices.len() * 24) as isize, if short { 0x1403 } else { 0x1405 });
                let up_idx = |s: &mut Vec<u16>, mode: u32| if short {   // índices u16 (GLES2 puro não garante u32)
                    s.clear(); s.extend(b.indices[..n].iter().map(|&i| i as u16));
                    (g.buffer_data)(0x8893, (n * 2) as isize, s.as_ptr() as *const c_void, mode)
                } else { (g.buffer_data)(0x8893, (n * 4) as isize, b.indices.as_ptr() as *const c_void, mode) };
                let cached = b.id != 0;
                let (vb, ib) = if !cached { (self.vbo, self.ibo) }
                    else if let Some(e) = self.cache.get_mut(&b.id) { e.2 = self.frame; (e.0, e.1) }
                    else {   // malha estática: sobe 1 vez (STATIC_DRAW) e fica na GPU; o jogo então solta a cópia da CPU (`resident`)
                        let (mut v, mut i) = (0u32, 0u32);
                        (g.gen_buffers)(1, &mut v); (g.gen_buffers)(1, &mut i);
                        (g.bind_buffer)(0x8892, v); (g.buffer_data)(0x8892, vlen, b.vertices.as_ptr() as *const c_void, 0x88E4);
                        (g.bind_buffer)(0x8893, i); up_idx(&mut self.idx, 0x88E4);
                        self.cache.insert(b.id, (v, i, self.frame, n as i32, short)); (v, i)
                    };
                (g.bind_buffer)(0x8892, vb); (g.bind_buffer)(0x8893, ib);
                if !cached { (g.buffer_data)(0x8892, vlen, b.vertices.as_ptr() as *const c_void, 0x88E0) }
                let (stride, o) = (VERTEX_LAYOUT.0 as i32, VERTEX_LAYOUT.1);
                (g.attrib_ptr)(0, 3, 0x1406, 0, stride, o[0] as *const c_void);   // FLOAT
                (g.attrib_ptr)(1, 2, 0x1403, 0, stride, o[1] as *const c_void);   // UNSIGNED_SHORT (1/16 texel)
                (g.attrib_ptr)(2, 4, 0x1401, 1, stride, o[2] as *const c_void);   // UNSIGNED_BYTE normalizado
                (g.attrib_ptr)(3, 1, 0x1403, 0, stride, o[3] as *const c_void);
                if !cached { up_idx(&mut self.idx, 0x88E0) }
                let size = if short { 2 } else { 4 };
                if sky { (g.depth_func)(0x0203) }   // LEQUAL: passa onde nada foi desenhado
                for (s, e) in b.ranges(n) { (g.draw_elements)(4, (e - s) as i32, ty, (s * size) as *const c_void); tris += (e - s) / 3; self.draws += 1; }
                if sky { (g.depth_func)(0x0201) }
                if video { (g.bind_texture)(0x0DE1, self.tex); last = None }
            }
            self.flush(&mut runs, l, mipv);
            if !flared { self.flare(l) }
            if !kept { self.finish(l, scaled.then_some(full)) }
        }
        tris
    }
}

#[cfg(test)]
mod framegen_test {
    #[test]
    fn limite_de_sombra_nunca_fica_abaixo_do_raio() {
        let mut m = vec![0u8; 256 * 4];
        for x in 0..256 { m[x * 4] = ((x * 37 + x * x * 11) % 90) as u8; m[x * 4 + 1] = if x % 5 == 0 { 255 } else { 0 } }
        for (east, k) in [(true, 0.0), (true, 0.4), (false, 0.4), (false, 3.0)] {
            super::sun_bound(&mut m, east, k);
            for x in 0..256 { for i in 0..24 {
                let c = if east { (x + i) % 256 } else { (x + 256 - i) % 256 };
                let h = m[c * 4] as f32 + if m[c * 4 + 1] > 0 { 0.5 } else { 0.0 };
                assert!(m[x * 4 + 2] as f32 >= h - k * (i as f32 - 1.0).max(0.0), "{east} {k} {x} {i}");
            } }
        }
    }
    #[test]
    fn andar_de_lado_desloca_o_que_esta_perto() {
        let old = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, -1.0, -0.2], [0.0, 0.0, -1.0, 0.0]];
        let mut new = old; new[0][3] = -0.5;   // câmera 0,5 para a direita
        let m = super::between(&old, &new).unwrap();
        let x = |z: f32| { let v = |r: usize| m[r][2] * z + m[r][3]; v(0) / v(3) };
        assert!(x(0.0) > x(0.9) && x(0.9) > 0.0 && x(1.0).abs() < 1e-5);   // perto desloca mais; no infinito, nada
    }
    #[test]
    fn camera_parada_da_identidade() {
        let m = [[1.2, 0.0, 0.0, 3.0], [0.0, 1.7, 0.0, -2.0], [0.0, 0.0, -1.0, -0.2], [0.0, 0.0, -1.0, 5.0]];
        let h = super::reproject(&m, &m).unwrap();
        for r in 0..3 { for c in 0..3 { assert!((h[r][c] - (r == c) as u8 as f32).abs() < 1e-5) } }
    }
}
