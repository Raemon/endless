//! Animals, tinted and proportioned by the region they come from. All face +z.
use crate::mesh::*;
use crate::noise::*;
use crate::sites::figurine;
use crate::world::Region;
use std::f32::consts::TAU;

pub fn build(kind: usize, seed: u32, r: &Region) -> [Mesh; 4] {
    let mut g = Rng::new(seed);
    let mut o = [Mesh::new(), Mesh::new(), Mesh::new(), Mesh::new()];
    let (rock, f1, f2, trunk, acc) = (r.pal[3], r.pal[5], r.pal[6], r.pal[7], r.pal[8]);
    let hide = lerp(lerp(rock, trunk, g.f() * 0.6), hex(0xe8dcc8), 0.3);
    let dark = hex(0x221d28);
    match kind {
        0 => { // strider: body, thigh, shin (both one unit long, hanging down), and lamp-lit cargo
            let m = &mut o[0];
            m.col(hide).blob(3.2, 2., 5.6, 12, 0.06, 3);
            m.at(Xf::ID.mv(0., 0.6, 5.2).rx(-0.5), |m| { m.lathe(&[(1.1, -1.), (0.7, 2.), (0.6, 4.2)], 7); });
            m.at(Xf::ID.mv(0., 4.4, 7.6), |m| { m.blob(0.95, 0.9, 1.7, 9, 0.03, 4); for s in [-1f32, 1.] { m.glow(hex(0xfff0c0), 0.9).at(Xf::ID.mv(s * 0.8, 0.25, 0.5), |m| m.blob(0.2, 0.24, 0.2, 7, 0., 1)); m.col(trunk).tube(&[[s * 0.4, 0.6, -0.4], [s * 1.2, 2.1, -0.9], [s * 2.1, 2.7, 0.], [s * 2., 3.7, 0.7]], &[0.2, 0.16, 0.12, 0.05], 5); m.beam([s * 1.2, 2.1, -0.9], [s * 0.9, 3.4, -1.3], 0.09, 4); m.col(hide); } });
            m.at(Xf::ID.mv(0., 0., -5.4).rx(2.2), |m| m.lathe(&[(0.6, 0.), (0.12, 4.)], 6));
            m.col(f1).at(Xf::ID.mv(0., 1.35, -0.4), |m| m.blob(3., 0.75, 4.4, 12, 0.08, 6));
            let m = &mut o[3];
            m.col(hex(0xf2e6cf)).at(Xf::ID.mv(0.2, 2., -2.4), |m| { m.bx(1.8, 1.5, 1.7); m.col(acc); m.quad([-1.2, 1.4, -1.1], [-1.2, 1.4, 1.1], [0., 2.7, 1.1], [0., 2.7, -1.1]); m.quad([1.2, 1.4, -1.1], [1.2, 1.4, 1.1], [0., 2.7, 1.1], [0., 2.7, -1.1]); m.col(hex(0xf2e6cf)).tri([-0.9, 1.5, 0.84], [0.9, 1.5, 0.84], [0., 2.5, 0.84]); m.glow(hex(0xffc46b), 1.).at(Xf::ID.mv(0., 0.5, 0.86), |m| m.bx(0.5, 0.6, 0.03)); m.at(Xf::ID.mv(0.91, 0.5, 0.), |m| m.bx(0.03, 0.5, 0.5)); m.at(Xf::ID.mv(-0.91, 0.5, 0.), |m| m.bx(0.03, 0.5, 0.5)); });
            m.col(trunk).at(Xf::ID.mv(-1.3, 1.9, 1.8), |m| { m.cyl(0.15, 0.1, 1.7, 5); m.col(f2).at(Xf::ID.mv(0., 2.3, 0.), |m| m.blob(1., 1., 1., 8, 0.1, 2)); });
            o[1].col(hide).lathe(&[(0., 0.02), (0.075, 0.), (0.05, -0.5), (0.04, -1.), (0., -1.02)], 7);
            o[2].col(mul(hide, 0.85)).lathe(&[(0., 0.03), (0.05, 0.), (0.03, -0.6), (0.026, -0.93), (0.07, -0.97), (0.08, -1.), (0., -1.)], 7);
        }
        1 => { // whale: body, tail, one fin
            let skin = lerp(hex(0x3d4f78), acc, 0.12);
            let m = &mut o[0];
            m.col(skin); m.blob(4.4, 3.8, 12., 14, 0.02, 1);
            m.col(hex(0xdfe4ee)).at(Xf::ID.mv(0., -0.9, 2.), |m| m.blob(3.9, 3.2, 9.6, 12, 0.01, 2));
            m.col(f1).at(Xf::ID.mv(0., 3., 0.), |m| m.blob(2.7, 1., 6.4, 12, 0.08, 3));
            for k in 0..5 { let z = -4. + 2. * k as f32; m.col(trunk).at(Xf::ID.mv(if k % 2 == 0 { 2.1 } else { -2.1 }, 2.9, z), |m| { m.cyl(0.12, 0.08, 1.3, 4); m.glow(f2, 0.12).at(Xf::ID.mv(0., 1.8, 0.), |m| m.blob(0.7, 0.8, 0.7, 7, 0.1, k)); }); }
            for s in [-1f32, 1.] { m.glow(hex(0xfff6d8), 0.8).at(Xf::ID.mv(s * 3.3, -0.2, 7.6), |m| m.blob(0.35, 0.35, 0.35, 7, 0., 1)); for k in 0..6 { m.glow(hex(0x9fe8ff), 1.).at(Xf::ID.mv(s * (4.25 - 0.09 * (k * k) as f32), 0.5, 4. - 2. * k as f32), |m| m.blob(0.2, 0.2, 0.2, 6, 0., 1)); } }
            let m = &mut o[1]; m.col(skin).tube(&[[0., 0., 3.], [0., 0.2, -2.], [0., 0.4, -7.]], &[2.4, 1.3, 0.4], 8); for s in [-1f32, 1.] { m.tri([0., 0.4, -6.], [s * 5., 0.7, -10.], [0., 0.5, -8.2]); m.tri([0., 0.4, -6.], [s * 3.4, 0.7, -7.4], [s * 5., 0.7, -10.]); }
            let m = &mut o[2]; m.col(skin).tri([0., 0., 1.4], [6.5, -0.5, -2.4], [0., 0., -1.4]); m.tri([0., -0.25, 1.4], [6.5, -0.5, -2.4], [0., -0.25, -1.4]);
        }
        2 => { // hare: body, one leg
            let m = &mut o[0]; let c = hex(0xfff0cf);
            m.glow(c, 0.75).blob(0.17, 0.18, 0.32, 8, 0.02, 1); m.at(Xf::ID.mv(0., 0.22, 0.3), |m| { m.blob(0.12, 0.13, 0.16, 8, 0., 1); for s in [-1f32, 1.] { m.leaf([s * 0.05, 0.1, -0.02], [s * 0.1, 0.5, -0.16], 0.05, 0.); m.col(dark).at(Xf::ID.mv(s * 0.095, 0.03, 0.07), |m| m.blob(0.022, 0.028, 0.022, 5, 0., 1)); m.glow(c, 0.75); } }); m.at(Xf::ID.mv(0., 0.06, -0.33), |m| m.blob(0.09, 0.09, 0.09, 6, 0., 1));
            o[1].glow(c, 0.6).tube(&[[0., 0., 0.], [0., -0.15, 0.03], [0., -0.17, 0.14]], &[0.055, 0.035, 0.03], 5);
        }
        3 => { // bird, wings along x so the renderer can flap them
            let m = &mut o[0]; let c = if g.yes(0.5) { hex(0xfdf8ee) } else { lerp(acc, dark, 0.25) };
            m.col(c).tri([0., 0., 0.5], [0.09, 0., -0.1], [0., 0.09, -0.1]); m.tri([0., 0., 0.5], [-0.09, 0., -0.1], [0., 0.09, -0.1]); m.tri([0.09, 0., -0.1], [-0.09, 0., -0.1], [0., 0., -0.55]);
            for s in [-1f32, 1.] { m.tri([0., 0.04, 0.2], [s * 0.6, 0.04, 0.05], [0., 0.04, -0.12]); m.tri([s * 0.6, 0.04, 0.05], [s * 1.15, 0.04, -0.25], [0., 0.04, -0.12]); }
        }
        4 => figurine(&mut o[0], if g.yes(0.5) { 1 + g.n(2) } else { 3 + (seed % 9999) as usize }, lerp(f1, hide, 0.4), acc, true), // a shy one
        5 => { // a stone that fell
            o[0].col(hex(0x3a3348)).blob(1.5, 1.2, 1.4, 8, 0.2, seed); for k in 0..9 { let a = k as f32 * 2.4; o[0].glow(hex(0xffd98a), 1.).at(Xf::ID.mv(a.cos() * 1.1, 0.2 + 0.5 * (a * 3.).sin(), a.sin() * 1.), |m| m.blob(0.3, 0.3, 0.3, 5, 0.2, k)); }
        }
        6 => { // the duck
            let y = hex(0xffd23f); let m = &mut o[0]; m.col(y).blob(1.3, 0.85, 1.75, 16, 0., 1); m.at(Xf::ID.mv(0., 0.55, -1.5).rx(-0.7), |m| m.blob(0.6, 0.3, 0.7, 9, 0., 1)); m.at(Xf::ID.mv(0., 1.35, 0.95), |m| { m.blob(0.8, 0.8, 0.8, 14, 0., 1); m.col(hex(0xff8a2a)).at(Xf::ID.mv(0., -0.1, 0.85), |m| m.blob(0.36, 0.12, 0.42, 9, 0., 1)); for s in [-1f32, 1.] { m.col(dark).at(Xf::ID.mv(s * 0.42, 0.2, 0.62), |m| m.blob(0.1, 0.13, 0.08, 7, 0., 1)); } }); for s in [-1f32, 1.] { m.col(mul(y, 0.9)).at(Xf::ID.mv(s * 1.2, 0.15, -0.2), |m| m.blob(0.2, 0.45, 0.85, 9, 0., 1)); }
        }
        7 => { // a stalk that lifts you: unit-high stem, and its leaf
            let m = &mut o[0]; let k = 14; let p: Vec<V3> = (0..=k).map(|i| { let t = i as f32 / k as f32; let a = t * 9.; [a.cos() * 0.35 * (1. - t), t, a.sin() * 0.35 * (1. - t)] }).collect(); let rs: Vec<f32> = (0..=k).map(|i| mix(0.55, 0.3, i as f32 / k as f32)).collect(); m.col(lerp(f1, hex(0x5aa845), 0.5)).tube(&p, &rs, 7);
            let m = &mut o[1]; let c = lerp(f2, hex(0x8ed05a), 0.5); for i in 0..9 { let (a, b) = (i as f32 / 9. * TAU, (i as f32 + 0.86) / 9. * TAU); m.col(if i % 2 == 0 { c } else { mul(c, 0.86) }).tri([0., -0.12, 0.], [a.cos() * 2.3, 0.12, a.sin() * 2.3], [b.cos() * 2.3, 0.12, b.sin() * 2.3]); } m.glow(acc, 0.4).at(Xf::ID.mv(0., -0.12, 0.), |m| m.blob(0.3, 0.12, 0.3, 8, 0., 1));
        }
        10 => { let m = &mut o[0]; m.col(hex(0xc89a63)).bx(0.46, 0.34, 0.36); m.col(acc); m.at(Xf::ID.mv(0., -0.003, 0.), |m| { m.bx(0.07, 0.35, 0.37); m.bx(0.47, 0.35, 0.06); }); } // a parcel
        9 => { // someone who lives here: boots, legs or a skirt, a coat, arms, a face, hair or a hat, all cut to their own measure
            let cloth = [0x5b4a3a, 0x3f4b45, 0x6a5a44, 0x4a4552, 0x72503c, 0x38485a, 0x7a6a50, 0x5a3a36]; let mut dye = |g: &mut Rng| mul(hex(*g.pick(&cloth)), g.r(0.8, 1.25));
            let (coat, legs, hat) = (dye(&mut g), dye(&mut g), dye(&mut g)); let skin = hex(*g.pick(&[0xc98f6a, 0x8a5a3c, 0xe0b490, 0x5a3826, 0xa8714c, 0x6e4630])); let hair = hex(*g.pick(&[0x2a1f1a, 0x4a3222, 0x8a8078, 0x6b3f22, 0x15120f, 0xb0a898]));
            let t = g.r(0.9, 1.07); let w = g.r(0.88, 1.2); let skirt = g.yes(0.45); let m = &mut o[0]; m.at(Xf::ID.sc(t, t, t), |m| {
                for s in [-1f32, 1.] { m.col(hex(0x2e2520)).at(Xf::ID.mv(s * 0.1, 0., 0.03), |m| m.blob(0.065, 0.075, 0.14, 8, 0., 1)); m.col(legs).tube(&[[s * 0.1, 0.04, 0.], [s * 0.1, 0.45, 0.02], [s * 0.09, 0.86, 0.]], &[0.062, 0.07, 0.095], 8); }
                if skirt { m.col(legs).lathe(&[(0.3 * w, 0.12), (0.24 * w, 0.5), (0.17 * w, 0.92)], 12); }
                let hem = if skirt { 0.78 } else { g.r(0.62, 0.8) }; m.col(coat).at(Xf::ID.sc(1., 1., 0.72), |m| m.lathe(&[(0.215 * w, hem), (0.18 * w, 0.95), (0.19 * w, 1.12), (0.215 * w, 1.3), (0.17 * w, 1.41), (0.065, 1.47)], 14)); m.col(hex(0x3a2a20)).at(Xf::ID.mv(0., 0.95, 0.).sc(1., 1., 0.74), |m| m.lathe(&[(0.188 * w, -0.025), (0.195 * w, 0.), (0.188 * w, 0.03)], 14));
                let pose = g.n(3); for s in [-1f32, 1.] { let (e, h) = match (pose, s > 0.) { (0, _) => ([s * 0.3 * w, 1.1, 0.02], [s * 0.27 * w, 0.84, 0.1]), (1, true) => ([0.31 * w, 1.12, 0.05], [0.2, 1.12, 0.27]), (1, false) => ([-0.3 * w, 1.1, 0.02], [-0.28 * w, 0.84, 0.1]), _ => ([s * 0.29 * w, 1.1, 0.08], [s * 0.07, 1.05, 0.23]) }; m.col(mul(coat, 0.94)).tube(&[[s * 0.17 * w, 1.37, 0.], [s * 0.24 * w, 1.3, 0.], e, h], &[0.07, 0.072, 0.058, 0.046], 8); m.col(skin).at(Xf::ID.mv(h[0], h[1] - 0.03, h[2] + 0.01), |m| m.blob(0.042, 0.055, 0.045, 7, 0., 1)); if pose == 1 && s > 0. { m.col(trunk).beam([h[0], 0., h[2] + 0.02], [h[0], 1.5, h[2] + 0.02], 0.017, 6); } }
                m.col(skin).beam([0., 1.42, 0.], [0., 1.54, 0.01], 0.052, 9); m.at(Xf::ID.mv(0., 1.635, 0.02), |m| { m.blob(0.092, 0.122, 0.108, 14, 0., 1); m.at(Xf::ID.mv(0., -0.012, 0.106), |m| m.blob(0.017, 0.028, 0.022, 6, 0., 1)); m.col(dark); for s in [-1f32, 1.] { m.at(Xf::ID.mv(s * 0.036, 0.018, 0.094), |m| m.blob(0.011, 0.009, 0.007, 6, 0., 1)); } m.col(mul(skin, 0.6)).at(Xf::ID.mv(0., -0.055, 0.097), |m| m.blob(0.026, 0.006, 0.008, 6, 0., 1));
                    m.col(hair).at(Xf::ID.mv(0., 0.035, -0.022), |m| m.blob(0.102, 0.115, 0.11, 12, 0.03, 2)); if g.yes(0.3) { m.at(Xf::ID.mv(0., -0.085, 0.06), |m| m.blob(0.066, 0.06, 0.055, 9, 0.1, 5)); } else if g.yes(0.5) { m.at(Xf::ID.mv(0., -0.1, -0.09), |m| m.blob(0.075, 0.13, 0.045, 9, 0.05, 6)); }
                    m.col(hat); match g.n(5) { 0 => m.at(Xf::ID.mv(0., 0.085, 0.).rx(-0.06), |m| m.lathe(&[(0.2, -0.012), (0.205, 0.), (0.1, 0.014), (0.094, 0.09), (0., 0.1)], 16)), 1 => m.at(Xf::ID.mv(0., 0.06, -0.015), |m| m.blob(0.112, 0.085, 0.12, 12, 0.02, 3)), 2 => { m.at(Xf::ID.mv(0., -0.03, -0.045), |m| m.blob(0.13, 0.17, 0.12, 12, 0.02, 4)); m.at(Xf::ID.mv(0., -0.17, 0.), |m| m.lathe(&[(0.17, -0.04), (0.1, 0.05)], 12)); }, _ => {} } });
                if g.yes(0.35) { m.col(hex(0x8d7f66)).at(Xf::ID.mv(0., 0.6, 0.02).sc(1., 1., 0.3), |m| m.at(Xf::ID.mv(0., 0., 0.42), |m| m.bx(0.26, 0.42, 0.05))); } }); }
        _ => { // a flower for a footprint
            let m = &mut o[0]; m.col(f1).beam([0.; 3], [0., 0.3, 0.], 0.014, 3); let c = *g.pick(&[acc, f2, hex(0xfff7ea)]); m.at(Xf::ID.mv(0., 0.3, 0.), |m| { for k in 0..6 { let b = k as f32 / 6. * TAU; m.glow(c, 0.25).leaf([0.; 3], [b.cos() * 0.15, 0.06, b.sin() * 0.15], 0.05, 0.03); } m.glow(hex(0xffd76e), 0.5).blob(0.04, 0.04, 0.04, 5, 0., 1); });
        }
    }
    o
}
