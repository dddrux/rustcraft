//! Gerador de SPIR-V 1.0 em Rust (sem glslang/arquivos .spv): o mesmo "shader lógico" do soft/GL para Vulkan.
//! Vértice: `mix(M·p, pixels→NDC, ui)` + uv/256, cor RGBA (bytes ABGR), tile. Fragmento: atlas em grade (8 tiles/linha) com wrap por `fract`, corte alfa.
//! Push constants (84 B): m@0 (col-major) · vp@64 · ui@72 · tx@76 · cut@80. Descriptor set 0 binding 0 = atlas (combined image sampler).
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
    fn pcb(&mut self) -> (u32, [u32; 5]) {   // bloco de push constants (m, vp, ui, tx, cut) e os tipos dos membros
        let (f, v4) = { let f = self.f32(); (f, self.vec(f, 4)) }; let v2 = self.vec(f, 2); let m = self.t(24, &[v4, 4]);
        let s = self.t(30, &[m, v2, f, f, f]); self.dec(s, 2, &[]);
        self.mdec(s, 0, 35, &[0]); self.mdec(s, 0, 5, &[]); self.mdec(s, 0, 7, &[16]);
        for (i, o) in [(1, 64), (2, 72), (3, 76), (4, 80)] { self.mdec(s, i, 35, &[o]) }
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

/// Vértice: entradas 0 pos(vec3) 1 uv(uvec2, 1/16 texel) 2 rgba(vec4 UNORM, bytes ABGR) 3 tile(uint); saídas 0 uv 1 cor 2 tile.
pub fn vertex() -> Vec<u32> {
    let mut b = B::new();
    let (f, u) = (b.f32(), b.u32()); let (v2, v3, v4, uv2) = (b.vec(f, 2), b.vec(f, 3), b.vec(f, 4), b.vec(u, 2));
    let (pcv, [mat, _, _, _, _]) = b.pcb();
    let (ip, iu, ic, it) = (b.var(1, v3, Some(0)), b.var(1, uv2, Some(1)), b.var(1, v4, Some(2)), b.var(1, u, Some(3)));
    let (ou, oc, ot) = (b.var(3, v2, Some(0)), b.var(3, v4, Some(1)), b.var(3, f, Some(2)));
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
    let c = b.ld(v4, ic); let sh = b.r(79, v4, &[c, c, 3, 2, 1, 0]); b.e(62, &[oc, sh]);   // bytes ABGR -> RGBA
    let t = b.ld(u, it); let tf = b.r(112, f, &[t]); b.e(62, &[ot, tf]);
    b.end(); b.finish(0, main)
}

/// Fragmento: `atlas` = (largura, altura) em texels da grade; `tile` ≥ 1 amostra o atlas (nearest, lod 0), 0 = cor do vértice.
pub fn fragment(atlas: (u32, u32)) -> Vec<u32> {
    let mut b = B::new();
    let f = b.f32(); let (v2, v4) = (b.vec(f, 2), b.vec(f, 4)); let bo = b.t(20, &[]);
    let (pcv, _) = b.pcb();
    let (iu, ic, it) = (b.var(1, v2, Some(0)), b.var(1, v4, Some(1)), b.var(1, f, Some(2))); b.dec(it, 14, &[]);
    let oc = b.var(3, v4, Some(0));
    let img = b.t(25, &[f, 1, 0, 0, 0, 1, 0]); let si = b.t(27, &[img]); let tex = b.var(0, si, None); b.dec(tex, 34, &[0]); b.dec(tex, 33, &[0]);
    let (c0, ch, c1, c8, c16) = (b.cf(0.0), b.cf(0.5), b.cf(1.0), b.cf(8.0), b.cf(16.0));
    let (lo, hi) = (b.cf(0.001), b.cf(15.999)); let (cw, chh) = (b.cf(atlas.0 as f32), b.cf(atlas.1 as f32));
    let (vlo, vhi, vwh) = (b.cv(v2, &[lo, lo]), b.cv(v2, &[hi, hi]), b.cv(v2, &[cw, chh]));
    let (k3, k4) = (b.cu(3), b.cu(4)); let (pf, po4) = (b.ptr(9, f), b.ptr(7, v4)); let _ = k3; let k34 = [b.cu(3), k4];
    let main = b.begin();
    let o = b.r(59, po4, &[7]);   // var local (primeira instrução do bloco)
    let col = b.ld(v4, ic); b.e(62, &[o, col]);
    let a = b.r(65, pf, &[pcv, k34[0]]); let tx = b.ld(f, a); let vt = b.ld(f, it);
    let (g1, g2) = (b.r(186, bo, &[tx, ch]), b.r(186, bo, &[vt, ch])); let cond = b.r(167, bo, &[g1, g2]);
    let (then, kill, m2, merge) = (b.id(), b.id(), b.id(), b.id());
    b.e(247, &[merge, 0]); b.e(250, &[cond, then, merge]);
    b.e(248, &[then]);
    let t1 = b.r(129, f, &[vt, ch]); let t2 = b.r(12, f, &[b.glsl, 8, t1]); let i = b.r(131, f, &[t2, c1]);   // Floor
    let d = b.r(136, f, &[i, c8]); let row = b.r(12, f, &[b.glsl, 8, d]); let r8 = b.r(133, f, &[row, c8]); let colx = b.r(131, f, &[i, r8]);
    let uv = b.ld(v2, iu); let fr = b.r(12, v2, &[b.glsl, 10, uv]); let s = b.r(142, v2, &[fr, c16]);   // Fract
    let cl = b.r(12, v2, &[b.glsl, 43, s, vlo, vhi]);   // FClamp
    let cr = b.r(80, v2, &[colx, row]); let cr16 = b.r(142, v2, &[cr, c16]); let sum = b.r(129, v2, &[cr16, cl]); let coord = b.r(136, v2, &[sum, vwh]);
    let im = b.ld(si, tex); let texel = b.r(88, v4, &[im, coord, 2, c0]);   // SampleExplicitLod, Lod=0
    let a = b.r(65, pf, &[pcv, k4]); let cut = b.ld(f, a); let al = b.x(f, texel, 3);
    let (h1, h2) = (b.r(186, bo, &[cut, ch]), b.r(184, bo, &[al, ch])); let kc = b.r(167, bo, &[h1, h2]);
    b.e(247, &[m2, 0]); b.e(250, &[kc, kill, m2]);
    b.e(248, &[kill]); b.e(252, &[]);   // OpKill
    b.e(248, &[m2]); b.e(62, &[o, texel]); b.e(249, &[merge]);
    b.e(248, &[merge]); let fin = b.ld(v4, o); b.e(62, &[oc, fin]);
    b.end(); b.finish(4, main)
}
