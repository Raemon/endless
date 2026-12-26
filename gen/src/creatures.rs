//! Animals, tinted and proportioned by the region they come from. All face +z.
use crate::mesh::*;
use crate::noise::*;
use crate::world::Region;
use std::f32::consts::TAU;

pub fn parcel(m: &mut Mesh, acc: V3) { m.col(hex(0xc89a63)).bx(0.46, 0.34, 0.36); m.col(acc); m.at(Xf::ID.mv(0., -0.003, 0.), |m| { m.bx(0.07, 0.35, 0.37); m.bx(0.47, 0.35, 0.06); }); }

pub fn build(kind: usize, seed: u32, r: &Region) -> [Mesh; 4] {
    let mut g = Rng::new(seed);
    let mut o = [Mesh::new(), Mesh::new(), Mesh::new(), Mesh::new()];
    let (f1, f2, trunk, acc) = (r.pal[5], r.pal[6], r.pal[7], r.pal[8]);
    let dark = hex(0x221d28);
    match kind {
        3 => { // bird, wings along x so the renderer can flap them
            let m = &mut o[0]; let c = if g.yes(0.5) { hex(0xfdf8ee) } else { lerp(acc, dark, 0.25) };
            m.col(c).tri([0., 0., 0.5], [0.09, 0., -0.1], [0., 0.09, -0.1]); m.tri([0., 0., 0.5], [-0.09, 0., -0.1], [0., 0.09, -0.1]); m.tri([0.09, 0., -0.1], [-0.09, 0., -0.1], [0., 0., -0.55]);
            for s in [-1f32, 1.] { m.tri([0., 0.04, 0.2], [s * 0.6, 0.04, 0.05], [0., 0.04, -0.12]); m.tri([s * 0.6, 0.04, 0.05], [s * 1.15, 0.04, -0.25], [0., 0.04, -0.12]); }
        }
        7 => { // a stalk that lifts you: unit-high stem, and its leaf
            let m = &mut o[0]; let k = 14; let p: Vec<V3> = (0..=k).map(|i| { let t = i as f32 / k as f32; let a = t * 9.; [a.cos() * 0.35 * (1. - t), t, a.sin() * 0.35 * (1. - t)] }).collect(); let rs: Vec<f32> = (0..=k).map(|i| mix(0.55, 0.3, i as f32 / k as f32)).collect(); m.col(lerp(f1, hex(0x5aa845), 0.5)).tube(&p, &rs, 7);
            let m = &mut o[1]; let c = lerp(f2, hex(0x8ed05a), 0.5); for i in 0..9 { let (a, b) = (i as f32 / 9. * TAU, (i as f32 + 0.86) / 9. * TAU); m.col(if i % 2 == 0 { c } else { mul(c, 0.86) }).tri([0., -0.12, 0.], [a.cos() * 2.3, 0.12, a.sin() * 2.3], [b.cos() * 2.3, 0.12, b.sin() * 2.3]); } m.glow(acc, 0.4).at(Xf::ID.mv(0., -0.12, 0.), |m| m.blob(0.3, 0.12, 0.3, 8, 0., 1));
        }
        10 => parcel(&mut o[0], acc),
        9 => { // someone who lives here: boots, legs or a skirt, a coat, arms, a face, hair or a hat, all cut to their own measure
            let cloth = [0x5b4a3a, 0x3f4b45, 0x6a5a44, 0x4a4552, 0x72503c, 0x38485a, 0x7a6a50, 0x5a3a36]; let dye = |g: &mut Rng| mul(hex(*g.pick(&cloth)), g.r(0.8, 1.25));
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
