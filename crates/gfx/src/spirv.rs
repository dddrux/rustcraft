//! Gerador de SPIR-V 1.0 em Rust (sem glslang/arquivos .spv): o mesmo "shader lógico" do soft/GL para Vulkan.
//! Vértice: `mix(M·p, pixels→NDC, ui)` + uv/256, cor RGBA (bytes ABGR), tile. Fragmento: atlas em grade (8 tiles/linha) com wrap por `fract`, corte alfa.
//! Push constants (84 B): m@0 (col-major) · vp@64 · ui@72 · tx@76 · cut@80 · day@84 · fog@88 · fogc@96 · mip@108 (112 B). Descriptor set 0 binding 0 = atlas (combined image sampler).
use std::collections::HashMap;

struct B { n: u32, ty: Vec<u32>, an: Vec<u32>, cd: Vec<u32>, memo: HashMap<Vec<u32>, u32>, io: Vec<u32>, glsl: u32 }
fn ins(v: &mut Vec<u32>, op: u32, w: &[u32]) { v.push(((w.len() as u32 + 1) << 16) | op); v.extend_from_slice(w) }
fn st(t: &str) -> Vec<u32> { let mut b = t.as_bytes().to_vec(); b.push(0); while b.len() % 4 != 0 { b.push(0) } b.chunks(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() }

impl B {
    fn new() -> B { let mut b = B { n: 0, ty: vec![], an: vec![], cd: vec![], memo: HashMap::new(), io: vec![], glsl: 0 }; b.glsl = b.id(); b }
    fn id(&mut self) -> u32 { self.n += 1; self.n }
    /// tipo/constante memoizado: `key` identifica; `w` = palavras da instrução com o id do resultado no lugar `at`.
    fn mk(&mut self, op: u32, args: &[u32], res_at: usize) -> u32 {
        let mut k = vec![op]; k.extend(args); if let Some(&i) = self.memo.get(&k) { return i }
        let i = self.id(); let mut w = args.to_vec(); w.insert(res_at, i); ins(&mut self.ty, op, &w); self.memo.insert(k, i); i }
    fn t(&mut self, op: u32, a: &[u32]) -> u32 { self.mk(op, a, 0) }
    fn f32(&mut self) -> u32 { self.t(22, &[32]) }
    fn u32(&mut self) -> u32 { self.t(21, &[32, 0]) }
    fn vec(&mut self, c: u32, n: u32) -> u32 { self.t(23, &[c, n]) }
    fn ptr(&mut self, sc: u32, t: u32) -> u32 { self.t(32, &[sc, t]) }
    fn cf(&mut self, v: f32) -> u32 { let f = self.f32(); self.mk(43, &[f, v.to_bits()], 1) }
    fn cu(&mut self, v: u32) -> u32 { let u = self.u32(); self.mk(43, &[u, v], 1) }
    fn cv(&mut self, t: u32, c: &[u32]) -> u32 { let mut a = vec![t]; a.extend(c); self.mk(44, &a, 1) }
    fn var(&mut self, sc: u32, t: u32, loc: Option<u32>) -> u32 {
        let p = self.ptr(sc, t); let i = self.id(); ins(&mut self.ty, 59, &[p, i, sc]);
        if let Some(l) = loc { ins(&mut self.an, 71, &[i, 30, l]); self.io.push(i) } i }
    fn r(&mut self, op: u32, ty: u32, a: &[u32]) -> u32 { let i = self.id(); let mut w = vec![ty, i]; w.extend(a); ins(&mut self.cd, op, &w); i }
    fn e(&mut self, op: u32, a: &[u32]) { ins(&mut self.cd, op, a) }
    fn dec(&mut self, id: u32, d: u32, x: &[u32]) { let mut w = vec![id, d]; w.extend(x); ins(&mut self.an, 71, &w) }
    fn mdec(&mut self, id: u32, m: u32, d: u32, x: &[u32]) { let mut w = vec![id, m, d]; w.extend(x); ins(&mut self.an, 72, &w) }
    fn ld(&mut self, t: u32, p: u32) -> u32 { self.r(61, t, &[p]) }
    fn x(&mut self, t: u32, v: u32, i: u32) -> u32 { self.r(81, t, &[v, i]) }
    fn pcb(&mut self) -> (u32, [u32; 5]) {   // bloco de push constants (m, vp, ui, tx, cut, day, fog, fogc, mip) e tipos
        let (f, v4) = { let f = self.f32(); (f, self.vec(f, 4)) }; let v2 = self.vec(f, 2); let v3 = self.vec(f, 3); let m = self.t(24, &[v4, 4]);
        let s = self.t(30, &[m, v2, f, f, f, f, v2, v3, f]); self.dec(s, 2, &[]);
        self.mdec(s, 0, 35, &[0]); self.mdec(s, 0, 5, &[]); self.mdec(s, 0, 7, &[16]);
        for (i, o) in [(1, 64), (2, 72), (3, 76), (4, 80), (5, 84), (6, 88), (7, 96), (8, 108)] { self.mdec(s, i, 35, &[o]) }
        (self.var(9, s, None), [m, v2, f, f, f]) }
    fn finish(mut self, model: u32, main: u32) -> Vec<u32> {
        let mut o = vec![0x0723_0203, 0x0001_0000, 0, self.n + 1, 0];
        ins(&mut o, 17, &[1]);
        let mut g = vec![self.glsl]; g.extend(st("GLSL.std.450")); ins(&mut o, 11, &g);
        ins(&mut o, 14, &[0, 1]);
        let mut ep = vec![model, main]; ep.extend(st("main")); ep.extend(&self.io); ins(&mut o, 15, &ep);
        if model == 4 { ins(&mut o, 16, &[main, 7]) }   // OriginUpperLeft
        o.extend(&self.an); o.extend(&self.ty); o.extend(&self.cd); self.io.clear(); o
    }
    fn begin(&mut self) -> u32 {   // OpFunction void main() + primeiro bloco
        let v = self.t(19, &[]); let ft = self.t(33, &[v]); let m = self.id();
        ins(&mut self.cd, 54, &[v, m, 0, ft]); let l = self.id(); self.e(248, &[l]); m }
    fn end(&mut self) { self.e(253, &[]); self.e(56, &[]) }
}

/// Vértice: entradas 0 pos(vec3) 1 uv(uvec2, 1/16 texel) 2 rgba(vec4 UNORM, bytes ABGR) 3 tile(uint); saídas 0 uv 1 cor 2 tile 3 posição de câmera.
pub fn vertex() -> Vec<u32> {
    let mut b = B::new();
    let (f, u) = (b.f32(), b.u32()); let (v2, v3, v4, uv2) = (b.vec(f, 2), b.vec(f, 3), b.vec(f, 4), b.vec(u, 2));
    let (pcv, [mat, _, _, _, _]) = b.pcb();
    let (ip, iu, ic, it) = (b.var(1, v3, Some(0)), b.var(1, uv2, Some(1)), b.var(1, v4, Some(2)), b.var(1, u, Some(3)));
    let (ou, oc, ot) = (b.var(3, v2, Some(0)), b.var(3, v4, Some(1)), b.var(3, f, Some(2)));
    let (ov, bo, pv3) = (b.var(3, v3, Some(3)), b.t(20, &[]), v3);
    let (cm, ch, k5) = (b.cf(0.001), b.cf(0.5), b.cu(5));
    let op = b.var(3, v4, None); b.dec(op, 11, &[0]); b.io.push(op); b.dec(ot, 14, &[]);   // Position · Flat
    let (c0, c1, c2, ci) = (b.cf(0.0), b.cf(1.0), b.cf(2.0), b.cf(1.0 / 256.0));
    let (k0, k1, k2) = (b.cu(0), b.cu(1), b.cu(2)); let (pm, p2, pf) = (b.ptr(9, mat), b.ptr(9, v2), b.ptr(9, f));
    let main = b.begin();
    let p = b.ld(v3, ip); let (px, py, pz) = (b.x(f, p, 0), b.x(f, p, 1), b.x(f, p, 2));
    let p4 = b.r(80, v4, &[px, py, pz, c1]);
    let a = b.r(65, pm, &[pcv, k0]); let m = b.ld(mat, a); let w = b.r(145, v4, &[m, p4]);   // M·p
    let a = b.r(65, p2, &[pcv, k1]); let vp = b.ld(v2, a); let (vx, vy) = (b.x(f, vp, 0), b.x(f, vp, 1));
    let a = b.r(65, pf, &[pcv, k2]); let ui = b.ld(f, a);
    let (dx, dy) = (b.r(136, f, &[px, vx]), b.r(136, f, &[py, vy]));   // pixels -> NDC (y p/ baixo, como o Vulkan)
    let (mx, my) = (b.r(133, f, &[dx, c2]), b.r(133, f, &[dy, c2]));
    let (ux, uy) = (b.r(131, f, &[mx, c1]), b.r(131, f, &[my, c1]));
    let up = b.r(80, v4, &[ux, uy, c0, c1]);
    let om = b.r(131, f, &[c1, ui]); let (s1, s2) = (b.r(142, v4, &[w, om]), b.r(142, v4, &[up, ui]));
    let res = b.r(129, v4, &[s1, s2]); b.e(62, &[op, res]);
    let uv = b.ld(uv2, iu); let fl = b.r(112, v2, &[uv]); let sc = b.r(142, v2, &[fl, ci]); b.e(62, &[ou, sc]);
    let c = b.ld(v4, ic); let sh = b.r(79, v4, &[c, c, 3, 2, 1, 0]);   // bytes ABGR -> RGBA
    let t = b.ld(u, it); let tf = b.r(112, f, &[t]); b.e(62, &[ot, tf]);
    // dia (igual ao GL): com tile e R != G, R é o céu e G a tocha
    let a = b.r(65, pf, &[pcv, k5]); let day = b.ld(f, a);
    let (r, g, bl, al) = (b.x(f, sh, 0), b.x(f, sh, 1), b.x(f, sh, 2), b.x(f, sh, 3));
    let d = b.r(131, f, &[r, g]); let ad = b.r(12, f, &[b.glsl, 4, d]);
    let (q1, q2) = (b.r(186, bo, &[tf, ch]), b.r(186, bo, &[ad, cm])); let two = b.r(167, bo, &[q1, q2]);
    let (rd, gd, bd) = (b.r(133, f, &[r, day]), b.r(133, f, &[g, day]), b.r(133, f, &[bl, day]));
    let lit = b.r(12, f, &[b.glsl, 40, rd, g]);
    let (fr, fg, fb) = (b.r(169, f, &[two, lit, rd]), b.r(169, f, &[two, lit, gd]), b.r(169, f, &[two, lit, bd]));
    let col = b.r(80, v4, &[fr, fg, fb, al]); b.e(62, &[oc, col]);
    // xy sem a escala da projeção + w = distância até a câmera
    let len: Vec<u32> = (0..2).map(|row| { let v: Vec<u32> = (0..3).map(|j| b.r(81, f, &[m, j, row])).collect(); let v = b.r(80, pv3, &[v[0], v[1], v[2]]); b.r(12, f, &[b.glsl, 66, v]) }).collect();
    let (wx, wy, ww) = (b.x(f, w, 0), b.x(f, w, 1), b.x(f, w, 3));
    let (ex, ey) = (b.r(136, f, &[wx, len[0]]), b.r(136, f, &[wy, len[1]]));
    let cam = b.r(80, v3, &[ex, ey, ww]); b.e(62, &[ov, cam]);
    b.end(); b.finish(0, main)
}

/// Fragmento: `atlas` = tamanho de `atlas::grid_mips`; `tile` ≥ 1 amostra o atlas (nearest; 2 níveis misturados), 0 = cor do vértice. Névoa como no GL.
pub fn fragment(atlas: (u32, u32)) -> Vec<u32> {
    let mut b = B::new();
    let f = b.f32(); let (v2, v3, v4) = (b.vec(f, 2), b.vec(f, 3), b.vec(f, 4)); let bo = b.t(20, &[]);
    let (pcv, _) = b.pcb();
    let (iu, ic, it, iv) = (b.var(1, v2, Some(0)), b.var(1, v4, Some(1)), b.var(1, f, Some(2)), b.var(1, v3, Some(3))); b.dec(it, 14, &[]);
    let oc = b.var(3, v4, Some(0));
    let img = b.t(25, &[f, 1, 0, 0, 0, 1, 0]); let si = b.t(27, &[img]); let tex = b.var(0, si, None); b.dec(tex, 34, &[0]); b.dec(tex, 33, &[0]);
    let (c0, ch, c1, c8, c16) = (b.cf(0.0), b.cf(0.5), b.cf(1.0), b.cf(8.0), b.cf(16.0));
    let (lo, bias, c4, tiny, fx) = (b.cf(0.001), b.cf(0.35), b.cf(4.0), b.cf(1e-8), b.cf(256.0));
    let (cw, chh) = (b.cf(atlas.0 as f32), b.cf(atlas.1 as f32));
    let (vlo, vwh) = (b.cv(v2, &[lo, lo]), b.cv(v2, &[cw, chh]));
    let (k3, k4, k6, k7, k8) = (b.cu(3), b.cu(4), b.cu(6), b.cu(7), b.cu(8));
    let (pf, p2, p3, po4) = (b.ptr(9, f), b.ptr(9, v2), b.ptr(9, v3), b.ptr(7, v4));
    let main = b.begin();
    let o = b.r(59, po4, &[7]);   // var local (primeira instrução do bloco)
    let vc = b.ld(v4, ic); b.e(62, &[o, vc]);
    // derivadas e nível fora dos desvios (fluxo uniforme)
    let uv = b.ld(v2, iu);
    let t = b.r(142, v2, &[uv, c16]); let (dx, dy) = (b.r(207, v2, &[t]), b.r(208, v2, &[t]));
    let (xx, yy) = (b.r(148, f, &[dx, dx]), b.r(148, f, &[dy, dy]));
    let m2 = b.r(12, f, &[b.glsl, 40, xx, yy]); let m2 = b.r(12, f, &[b.glsl, 40, m2, tiny]);
    let lg = b.r(12, f, &[b.glsl, 30, m2]); let half = b.r(133, f, &[lg, ch]); let lv = b.r(131, f, &[half, bias]);
    let lv = b.r(12, f, &[b.glsl, 43, lv, c0, c4]);
    let a = b.r(65, pf, &[pcv, k8]); let mip = b.ld(f, a); let lv = b.r(133, f, &[lv, mip]);
    let a = b.r(65, pf, &[pcv, k3]); let tx = b.ld(f, a); let vt = b.ld(f, it);
    let (g1, g2) = (b.r(186, bo, &[tx, ch]), b.r(186, bo, &[vt, ch])); let cond = b.r(167, bo, &[g1, g2]);
    let (then, kill, live, merge) = (b.id(), b.id(), b.id(), b.id());
    b.e(247, &[merge, 0]); b.e(250, &[cond, then, merge]);
    b.e(248, &[then]);
    let t1 = b.r(129, f, &[vt, ch]); let t2 = b.r(12, f, &[b.glsl, 8, t1]); let i = b.r(131, f, &[t2, c1]);   // Floor
    let d = b.r(136, f, &[i, c8]); let row = b.r(12, f, &[b.glsl, 8, d]); let r8 = b.r(133, f, &[row, c8]); let colx = b.r(131, f, &[i, r8]);
    let fr = b.r(12, v2, &[b.glsl, 10, uv]);   // Fract
    let im = b.ld(si, tex);
    // amostra o tile no nível `m` (faixa própria à direita da anterior)
    let sample = |b: &mut B, m: u32| {
        let neg = b.r(127, f, &[m]); let e = b.r(12, f, &[b.glsl, 29, neg]); let s = b.r(133, f, &[c16, e]);
        let hi = b.r(131, f, &[s, lo]); let vhi = b.r(80, v2, &[hi, hi]);
        let q = b.r(142, v2, &[fr, s]); let q = b.r(12, v2, &[b.glsl, 43, q, vlo, vhi]);
        let rest = b.r(131, f, &[c1, e]); let ox = b.r(133, f, &[fx, rest]);
        let cx = b.r(133, f, &[colx, s]); let x = b.r(129, f, &[ox, cx]); let y = b.r(133, f, &[row, s]);
        let base = b.r(80, v2, &[x, y]); let sum = b.r(129, v2, &[base, q]); let coord = b.r(136, v2, &[sum, vwh]);
        b.r(88, v4, &[im, coord, 2, c0])   // SampleExplicitLod, Lod=0
    };
    let l0 = b.r(12, f, &[b.glsl, 8, lv]); let frac = b.r(131, f, &[lv, l0]);
    let up = b.r(129, f, &[l0, c1]); let l1 = b.r(12, f, &[b.glsl, 37, up, c4]);
    let (s0, s1) = (sample(&mut b, l0), sample(&mut b, l1));
    let vf = b.r(80, v4, &[frac, frac, frac, frac]); let texel = b.r(12, v4, &[b.glsl, 46, s0, s1, vf]);
    let texel = b.r(133, v4, &[texel, vc]);
    let base = sample(&mut b, c0); let al = b.x(f, base, 3);
    let a = b.r(65, pf, &[pcv, k4]); let cut = b.ld(f, a);
    let (h1, h2) = (b.r(186, bo, &[cut, ch]), b.r(184, bo, &[al, ch])); let kc = b.r(167, bo, &[h1, h2]);
    b.e(247, &[live, 0]); b.e(250, &[kc, kill, live]);
    b.e(248, &[kill]); b.e(252, &[]);   // OpKill
    b.e(248, &[live]); b.e(62, &[o, texel]); b.e(249, &[merge]);
    b.e(248, &[merge]); let c = b.ld(v4, o);
    let a = b.r(65, p2, &[pcv, k6]); let fog = b.ld(v2, a); let (f0, f1) = (b.x(f, fog, 0), b.x(f, fog, 1));
    let cam = b.ld(v3, iv); let dist = b.r(12, f, &[b.glsl, 66, cam]);
    // fim <= 0 = sem névoa (smoothstep com bordas iguais é indefinido: o select descarta)
    let on = b.r(186, bo, &[f1, c0]); let end = b.r(169, f, &[on, f1, c1]);
    let k = b.r(12, f, &[b.glsl, 49, f0, end, dist]); let k = b.r(169, f, &[on, k, c0]);
    let a = b.r(65, p3, &[pcv, k7]); let fc = b.ld(v3, a);
    let rgb = b.r(79, v3, &[c, c, 0, 1, 2]); let vk = b.r(80, v3, &[k, k, k]); let mixed = b.r(12, v3, &[b.glsl, 46, rgb, fc, vk]);
    let (r, g, bl, al) = (b.x(f, mixed, 0), b.x(f, mixed, 1), b.x(f, mixed, 2), b.x(f, c, 3));
    let fin = b.r(80, v4, &[r, g, bl, al]); b.e(62, &[oc, fin]);
    b.end(); b.finish(4, main)
}
