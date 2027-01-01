//! Mão em 1ª pessoa, passo a passo como o ItemRenderer do vanilla 1.12.2:
//! mão vazia = braço do Steve; com bloco = o bloco na mão (sem braço). Golpe, troca de item (equip), atraso da câmera (sway) e balanço ao andar.
//! A cadeia de matrizes é a do vanilla (espaço da câmera: x direita, y cima, -z frente); no fim vira coordenada de mundo e
//! vai num lote `Pipeline::Hand` (profundidade espremida: nunca atravessa paredes).
use crate::{anim::Snap, hud::PAL, mesh::shade, skin::ARM_R, model::{skin_px, cuboid, paint, V3}, player::Player};
use rc_gfx::{atlas, Batch, Pipeline};
use rc_world::Blocks;
use std::f32::consts::PI;

pub(crate) type M = [[f32; 4]; 4];
pub(crate) const ID: M = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]];
pub(crate) fn mul(a: &M, b: &M) -> M { std::array::from_fn(|i| std::array::from_fn(|j| (0..4).map(|k| a[i][k] * b[k][j]).sum())) }
pub(crate) fn tr(x: f32, y: f32, z: f32) -> M { let mut m = ID; m[0][3] = x; m[1][3] = y; m[2][3] = z; m }
pub(crate) fn sc(s: f32) -> M { let mut m = ID; for i in 0..3 { m[i][i] = s } m }
/// glRotatef(graus, eixo) em torno de x (0), y (1) ou z (2).
pub(crate) fn rot(deg: f32, ax: usize) -> M {
    let (s, c) = deg.to_radians().sin_cos(); let mut m = ID;
    let (i, j) = ((ax + 1) % 3, (ax + 2) % 3);
    m[i][i] = c; m[i][j] = -s; m[j][i] = s; m[j][j] = c; m
}
pub(crate) fn ap(m: &M, p: V3) -> V3 { std::array::from_fn(|i| m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2] + m[i][3]) }

/// Matriz do "shader" da mão: a mesma da câmera, com a profundidade comprimida em 0..0.01 (sempre à frente do mundo).
pub fn hand_proj(vp: &[[f32; 4]; 4]) -> [[f32; 4]; 4] { let mut m = *vp; m[2] = m[2].map(|v| v * 0.01); m }


/// `s` = animação interpolada; `item` = id do bloco na mão (0 = mão vazia).
pub fn hand(p: &Player, eye: V3, s: &Snap, item: u16, bl: &Blocks) -> Batch {
    let mut b = Batch { secs: vec![], hide: 0, skip: 0, links: vec![], pipeline: Pipeline::Hand, vertices: vec![], indices: vec![], id: 0 };
    let [r, u, f] = Player::basis(p.yaw, p.pitch);
    let to_world = |v: V3| -> V3 { std::array::from_fn(|i| eye[i] + v[0] * r[i] + v[1] * u[i] - v[2] * f[i]) };
    // balanço ao andar + atraso do braço em relação à câmera
    let lag_yaw = crate::anim::wrap(p.yaw - s.arm_yaw.to_radians()).to_degrees().clamp(-60.0, 60.0);
    // subir/descer degrau ou bloco: a mão afunda e volta junto com a passada
    let (wu, wd) = ((s.up.clamp(0.0, 1.0) * PI).sin(), (s.down.clamp(0.0, 1.0) * PI).sin());
    let (sw, cw) = ((-s.walk * PI).sin(), (-s.walk * PI).cos());
    let st = s.age * 0.32;   // braçada em 1ª pessoa
    let mut m = tr(sw * s.bob * 0.5 + st.cos() * 0.09 * s.swim, -(cw * s.bob).abs() + st.sin() * 0.11 * s.swim - s.land * 0.16 - wu * 0.09 - wd * 0.13 + (s.age * 0.13).sin() * 0.018 * s.fly + s.air * 0.04 + (s.age * 0.078 + 0.35 * (s.age * 0.078).sin()).sin() * 0.008 * (1.0 - s.amt * 4.0).max(0.0), -st.sin().max(0.0) * 0.12 * s.swim);
    for t in [rot(sw * s.bob * 3.0, 2), rot((((-s.walk * PI - 0.2).cos()) * s.bob).abs() * 5.0, 0),
              rot(s.tilt, 0), rot(-s.bank * 2.5, 2), rot((s.age * 0.75).sin() * 6.0 * ((-s.vy - 0.3) * 1.8).clamp(0.0, 1.0) * s.air, 2),
              rot((p.pitch.to_degrees() - s.arm_pitch) * 0.1, 0), rot(lag_yaw * 0.13, 1),
              rot(lag_yaw * 0.05, 2), rot(s.lead * (wu + wd) * 2.5, 2)] { m = mul(&m, &t) }
    // comendo: o item vem ao centro, perto da boca, e balança a cada mordida
    if s.eat > 0.01 {
        let bite = (s.age * PI * 0.5).sin().abs() * 0.05;
        m = mul(&tr(-0.42 * s.eat, (0.17 + bite) * s.eat, 0.08 * s.eat), &m);
    }
    let (sp, eq) = (s.swing, 1.0 - s.equip);
    let f1 = sp.sqrt();
    // braços vazios: o direito (se não houver item) e o esquerdo sempre (espelho do direito, sem golpe nem troca)
    let pump = (s.limb * 0.6662).sin() * s.run * (1.0 - s.air);   // correndo: os braços vão e voltam alternados
    let light = |n: V3| {   // luz padrão de item do vanilla: de cima, levemente à frente
        let k = [n[0] * r[0] + n[1] * r[1] + n[2] * r[2], n[0] * u[0] + n[1] * u[1] + n[2] * u[2], -(n[0] * f[0] + n[1] * f[1] + n[2] * f[2])];
        let l = (k[0] * 0.15 + k[1] * 1.0 + k[2] * 0.6) / (k[0] * k[0] + k[1] * k[1] + k[2] * k[2]).sqrt().max(1e-6) / 1.17;
        0.45 + 0.55 * l.max(0.0)
    };
    if item == rc_world::block::BAZOOKA || item == rc_world::block::MEGA_BAZOOKA {
        // apoiada à direita, apontando para a mira, com recuo no disparo e as duas mãos nela
        let kick = (sp * PI).sin();
        let mut g = tr(0.36, -0.36 + eq * -0.6, -0.85 + kick * 0.16);
        for t in [rot(kick * 9.0, 0), rot(96.0, 1), sc(0.042)] { g = mul(&g, &t) }
        crate::items3d::bazooka(&mut b, &|q| to_world(ap(&m, ap(&g, q))), item, &|i, _| match i { 3 => 0, 2 => 3, 0 | 1 => 1, _ => 2 });
        // (ponto na arma, de onde vem o braço em relação a ele)
        for (grip, from) in [([0.0, -5.0, 0.0], [0.22, -0.42, 0.42]), ([4.8, -4.8, 0.0], [-0.46, -0.4, 0.34])] {
            let hand = ap(&g, grip);
            let s0: V3 = std::array::from_fn(|i| hand[i] + from[i]);
            let along: V3 = from.map(|v| -v / 12.0);
            let unit = |v: V3| { let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6); v.map(|c| c * 0.045 / n) };
            let wide = unit([along[1], -along[0], 0.0]);
            let thick = unit([along[1] * wide[2] - along[2] * wide[1], along[2] * wide[0] - along[0] * wide[2], along[0] * wide[1] - along[1] * wide[0]]);
            let at = |q: V3, k: f32| to_world(ap(&m, std::array::from_fn(|i| s0[i] + along[i] * q[1] + (wide[i] * (q[0] + 6.0) + thick[i] * q[2]) * k)));
            if let Some(arms) = crate::mods::arms(crate::skin::current().slim()) {
                crate::model::mod_arm(&mut b, &arms[0], f32::MAX, &|q, _| at([q[0] - 5.0, q[1] + 2.0, q[2]], 1.0), &light);
            } else {
                paint(&mut b, [-8.0, 0.0, -2.0], [-4.0, 12.0, 2.0], &|q| at(q, 1.0), &light, &skin_px(&ARM_R, false, -6.0, 0.0));
                paint(&mut b, [-8.0, 0.0, -2.0], [-4.0, 12.0, 2.0], &|q| at(q, 1.12), &light, &skin_px(&ARM_R, true, -6.0, 0.0));
            }
            if let Some(a) = crate::armor::worn(p, 1) { crate::armor::plate(&mut b, a, [-8.0, 0.0, -2.0], [-4.0, 8.0, 2.0], &|q| at(q, 1.22), &light, &|_| false) }
        }
        return b;
    }
    for side in [1.0f32, -1.0] {
        if side > 0.0 && item != 0 { continue }
        let (sp, f1, eq) = if side > 0.0 { (sp, f1, eq) } else { (0.0, 0.0, 0.0) };
        let mut mirror = ID; mirror[0][0] = side;
        let mut m = mul(&m, &tr(0.0, pump * side * 0.09, -pump * side * 0.07));
        // renderArmFirstPerson
        for t in [mirror, tr(-0.3 * (f1 * PI).sin() + 0.64000005, 0.4 * (f1 * 2.0 * PI).sin() - 0.6 + eq * -0.6, -0.4 * (sp * PI).sin() - 0.71999997),
                  rot(45.0, 1), rot((f1 * PI).sin() * 70.0, 1), rot((sp * sp * PI).sin() * -20.0, 2),
                  tr(-1.0, 3.6, 3.5), rot(120.0, 2), rot(200.0, 0), rot(-135.0, 1), tr(5.6, 0.0, 0.0), sc(0.0625)] { m = mul(&m, &t) }
        let tf = |q: V3| to_world(ap(&m, q));
        // braço: x -8..-4, y 0..12 (para baixo no espaço do modelo), z -2..2 px
        if let Some(arms) = crate::mods::arms(crate::skin::current().slim()) {
            crate::model::mod_arm(&mut b, &arms[0], f32::MAX, &|q, _| tf([q[0] - 5.0, q[1] + 2.0, q[2]]), &light);
        } else {
            paint(&mut b, [-8.0, 0.0, -2.0], [-4.0, 12.0, 2.0], &tf, &light, &skin_px(&ARM_R, false, -6.0, 0.0));
            let sleeve = |q: V3| tf([-6.0 + (q[0] + 6.0) * 1.12, q[1], q[2] * 1.12]);
            paint(&mut b, [-8.0, 0.0, -2.0], [-4.0, 12.0, 2.0], &sleeve, &light, &skin_px(&ARM_R, true, -6.0, 0.0));
        }
        if let Some(m) = crate::armor::worn(p, 1) {
            let plate = |q: V3| tf([-6.0 + (q[0] + 6.0) * 1.22, q[1], q[2] * 1.22]);
            crate::armor::plate(&mut b, m, [-8.0, 0.0, -2.0], [-4.0, 8.0, 2.0], &plate, &light, &|_| false);
        }
    }
    if item != 0 {
        // renderItemInFirstPerson (bloco) + transformação "firstperson_righthand" do modelo de bloco: rotY 45, escala 0.4
        let fs = (sp * sp * PI).sin(); let f2 = (f1 * PI).sin();
        let flat = is_flat(item);
        if s.combo > 0 && rc_world::block::is_sword(item) {
            let q = crate::slash::first(s.combo, sp);
            for t in [tr(q[0], q[1], q[2]), tr(0.56, -0.52 + eq * -0.6, -0.72), rot(45.0 + q[4], 1), rot(q[5], 2), rot(q[3], 0), rot(-45.0, 1)] { m = mul(&m, &t) }
        } else { for t in [tr(-0.4 * f2, 0.2 * (f1 * 2.0 * PI).sin(), -0.2 * (sp * PI).sin()), tr(0.56, -0.52 + eq * -0.6, -0.72),
                  rot(45.0 - 20.0 * fs, 1), rot(f2 * -20.0, 2), rot(f2 * -80.0, 0), rot(-45.0, 1),
                  ] { m = mul(&m, &t) } }
        // "firstperson_righthand" do vanilla: item plano (generated/handheld) ou bloco
        let grip = crate::items3d::grip(item);
        let disp = if item == rc_world::block::FISHING_ROD { [tr(0.0, 1.6 / 16.0, 0.8 / 16.0), rot(90.0, 1), rot(25.0, 2), sc(0.68)] }
            else if grip == Some(false) { [tr(-0.1, 0.23, 0.0), rot(-28.0, 1), rot(12.0, 0), sc(0.42)] }   // de frente, em 3/4
            else if grip == Some(true) { [tr(-0.04, 0.16, 0.0), rot(-62.0, 1), rot(20.0, 2), sc(0.6)] }   // ferramenta: mostra a espessura
            else if flat { [tr(1.13 / 16.0, 3.2 / 16.0, 1.13 / 16.0), rot(-90.0, 1), rot(25.0, 2), sc(0.68)] } else { [ID, ID, rot(45.0, 1), sc(0.4)] };
        for t in disp.into_iter().chain([tr(-0.5, -0.5, -0.5)]) { m = mul(&m, &t) }
        let tf = |q: V3| to_world(ap(&m, q));
        block_item(&mut b, &tf, item, bl, &|i, _| match i { 3 => 0, 2 => 3, 0 | 1 => 1, _ => 2 });
    }
    b
}

/// Controle remoto em 3D: x = largura, y = espessura, z = comprimento (frente em -z). `press` 1..0 = apertando.
pub(crate) fn remote(b: &mut Batch, tf: &dyn Fn(V3) -> V3, press: f32) {
    let mut part = |lo: V3, hi: V3, c: u32, glow: bool| cuboid(b, lo, hi, tf, &|i, _| Some((if glow { c } else { shade(c, atlas::LEVELS[match i { 3 => 0, 2 => 3, 0 | 1 => 1, _ => 2 }]) }, 0)));
    let down = if press > 0.4 { 0.006 } else { 0.0 };   // botão afundado
    part([-0.045, -0.022, -0.15], [0.045, 0.018, 0.14], 0x26262EFF, false);   // corpo
    part([-0.035, 0.018, -0.145], [0.035, 0.022, 0.13], 0x3A3A46FF, false);   // face
    part([-0.028, 0.022, -0.13], [-0.004, 0.032, -0.105], 0xE03030FF, false);   // liga
    part([-0.018, 0.022, -0.07], [0.018, 0.032 - down, -0.034], 0x50C060FF, false);   // play/pausa
    for x in [-0.032, 0.012] { part([x, 0.022, -0.02], [x + 0.02, 0.03, 0.0], 0xC8C8D0FF, false) }   // voltar/avançar
    for k in 0..6 { let (x, z) = (-0.028 + (k % 3) as f32 * 0.022, 0.025 + (k / 3) as f32 * 0.03); part([x, 0.022, z], [x + 0.012, 0.028, z + 0.016], 0x8890A0FF, false) }
    let lit = press > 0.0;
    part([-0.014, -0.008, -0.158], [0.014, 0.008, -0.15], if lit { 0xFF5050FF } else { 0x601818FF }, lit);   // emissor
    if lit {   // três ondas de sinal saindo da ponta
        let t = 1.0 - press;
        for i in 0..3 {
            let k = t * 1.4 - i as f32 * 0.22;
            if !(0.0..=1.0).contains(&k) { continue }
            let (z, w) = (-0.17 - 0.3 * k, 0.012 + 0.05 * k);
            part([-w, 0.004, z], [w, 0.01, z + 0.008], 0x70E0FFFF, true);
        }
    }
}

/// Itens, tochas e plantas são desenhados como sprite com espessura, não como cubo.
pub fn is_flat(id: u16) -> bool { rc_world::block::is_item(id) || rc_world::block::is_torch(id) || rc_world::block::is_plant(id) }

/// Bloco 1×1×1 do modelo vanilla (grama = topo/lado/terra). `lvl_of(face, normal)` escolhe o nível de brilho do atlas.
pub fn block_item(b: &mut Batch, tf: &dyn Fn(V3) -> V3, item: u16, bl: &Blocks, lvl_of: &dyn Fn(usize, V3) -> usize) {
    if crate::items3d::draw(b, tf, item, lvl_of) { return }
    if is_flat(item) {
        let px: [u32; 256] = if rc_world::block::is_plant(item) {
            let tile = atlas::tile(bl.get(item).tex, 0) as usize;
            if tile == 0 { return }
            std::array::from_fn(|k| { let c = atlas::pixels()[(tile - 1) * atlas::STRIDE + k]; if c >> 24 != 0 { c << 8 | 255 } else { 0 } })
        } else { crate::hud::sprite(item) };
        for (k, c) in px.into_iter().enumerate() {
            if c == 0 { continue }
            let (x, y) = ((k % 16) as f32 / 16.0, 1.0 - (k / 16 + 1) as f32 / 16.0);
            cuboid(b, [x, y, 0.47], [x + 0.0625, y + 0.0625, 0.53], tf, &|i, n| Some((shade(c, atlas::LEVELS[lvl_of(i, n)]), 0)));
        }
        return;
    }
    let name = bl.get(item).tex;
    let grass = name == "grass_top";
    let (bx, count) = rc_world::block::boxes(item);
    for c in &bx[..count] {
        cuboid(b, [c[0], c[1], c[2]], [c[3], c[4], c[5]], tf, &|i, n| {
            let lvl = lvl_of(i, n);
            let nm = match i { 3 if grass => name, 2 if grass => "dirt", _ if grass => "grass_side", 2 | 3 if name.starts_with("log_") || name.starts_with("crafting") || name.starts_with("furnace") => atlas::top_of(name), _ => name };
            let tile = atlas::tile(nm, lvl);
            Some((if tile == 0 { shade(PAL.get(rc_world::block::like(item) as usize).copied().unwrap_or(0xFF00FFFF), atlas::LEVELS[lvl]) } else { 0xFFFF_FFFF }, tile))
        });
    }
}
