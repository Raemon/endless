//! Each province has something that grazes and something that hunts it. Proportions, horns and coat follow climate and chance.
//! All face +z. Parts: 0 body, 1 upper leg, 2 lower leg, 3 neck and head, which pivots so it can graze, drink and look up.
use crate::mesh::*;
use crate::noise::*;
use crate::world::Region;
use std::fmt::Write;

pub struct Beast { pub parts: [Mesh; 4], pub json: String }

/// Body skin: rings along z, darker above and paler below, with an optional pattern.
fn skin(m: &mut Mesh, rings: &[(f32, f32, f32, f32)], c: V3, belly: V3, mark: usize, mc: V3) { // z, centre y, half width, half height
    let n = 14; let steps = 5; let mut all: Vec<(Vec<V3>, f32)> = vec![];
    for w in 0..rings.len() - 1 { let (a, b) = (rings[w], rings[w + 1]); let (p, q) = (rings[w.saturating_sub(1)], rings[(w + 2).min(rings.len() - 1)]);
        for s in 0..if w == rings.len() - 2 { steps + 1 } else { steps } { let t = s as f32 / steps as f32; let cr = |p: f32, a: f32, b: f32, q: f32| 0.5 * (2. * a + (b - p) * t + (2. * p - 5. * a + 4. * b - q) * t * t + (3. * a - p - 3. * b + q) * t * t * t); let (z, y, wx, wy) = (cr(p.0, a.0, b.0, q.0), cr(p.1, a.1, b.1, q.1), cr(p.2, a.2, b.2, q.2).max(0.004), cr(p.3, a.3, b.3, q.3).max(0.004));
            all.push(((0..n).map(|k| { let (s, co) = (k as f32 / n as f32 * std::f32::consts::TAU).sin_cos(); [s * wx, y + co * wy, z] }).collect(), z)); } }
    for w in all.windows(2) { for k in 0..n { let k2 = (k + 1) % n; let up = ((k as f32 + 0.5) / n as f32 * std::f32::consts::TAU).cos(); let mut q = lerp(belly, c, smooth(-0.75, -0.1, up)); let z = w[0].1;
        let on = match mark { 1 => (z * 34. + up * 1.5).sin() > 0.45 && up > -0.5, 2 => hash(3, k as i32, (z * 26.) as i32, 1) % 5 == 0 && up > -0.2, 3 => up > 0.86, 4 => z < -0.38 && up > -0.6, _ => false }; if on { q = lerp(q, mc, 0.8); }
        m.col(q).quad(w[0].0[k], w[0].0[k2], w[1].0[k2], w[1].0[k]); } }
}

pub fn build(r: &Region, role: usize) -> Beast {
    let mut g = Rng::new(hash(r.seed, 9 + role as i32, 9, 81));
    let mut parts = [Mesh::new(), Mesh::new(), Mesh::new(), Mesh::new()];
    let hunt = role == 1; let giant = !hunt && (r.feature == 3 || g.yes(0.06));
    let size = if giant { g.r(5.5, 8.5) } else if hunt { g.r(0.9, 1.5) } else { *g.pick(&[0.6, 1.1, 1.3, 1.5, 1.9, 2.4]) * g.r(0.9, 1.1) }; // body length, metres
    let heavy = if hunt { g.r(0.75, 0.95) } else { g.r(0.8, 1.45) }; let leg = if hunt { g.r(0.5, 0.62) } else if giant { g.r(0.8, 1.2) } else { g.r(0.5, 0.95) * mix(1.1, 0.8, (heavy - 0.8) / 0.65) };
    let neck = if giant { g.r(1.1, 1.9) } else if hunt { 0.3 } else { (leg * g.r(0.6, 0.8)).max(0.36) };
    let coats: &[u32] = if r.t > 0.68 { &[0xb98c56, 0xc6a271, 0x9c6f45, 0x8a7a66, 0xa85f36] } else if r.t < 0.45 { &[0x6d5a48, 0x8c8378, 0x4e4038, 0xb7aea0, 0x77624a] } else { &[0x86684c, 0x6d5743, 0x9a8060, 0x5f554c, 0x8b7560] };
    let c = mul(hex(*g.pick(coats)), g.r(0.85, 1.15)); let belly = lerp(c, hex(0xe6dcc8), g.r(0.35, 0.8)); let dark = mul(c, 0.3); let mark = if g.yes(0.5) { 1 + g.n(4) } else { 0 }; let mc = if g.yes(0.65) { dark } else { hex(0xe8dfcc) };
    let (w, h) = (0.17 * heavy, 0.2 * heavy); let hump = if !hunt && g.yes(0.25) { 0.09 } else { 0. };
    skin(&mut parts[0], &[(-0.52, 0.06, 0.02, 0.03), (-0.47, 0.05, w * 0.72, h * 0.72), (-0.3, 0.05, w * 0.98, h * 0.95), (-0.02, 0.02 + hump * 0.3, w * 1.04, h * 1.02), (0.25, 0.05 + hump, w * 1.02, h * 1.12 + hump * 0.4), (0.42, 0.08 + hump * 0.4, w * 0.78, h * 0.9), (0.52, 0.12, w * 0.35, h * 0.5)], c, belly, mark, mc);
    let tail = if hunt { 3 } else { g.n(3) }; let m = &mut parts[0]; m.col(c);
    match tail { 0 => { m.tube(&[[0., 0.12, -0.48], [0., 0.0, -0.58], [0., -0.24, -0.6]], &[0.025, 0.015, 0.012], 7); m.col(dark).at(Xf::ID.mv(0., -0.28, -0.6), |m| m.blob(0.03, 0.09, 0.03, 8, 0., 1)); } 1 => { m.col(hex(0xe8dfcc)).at(Xf::ID.mv(0., 0.12, -0.5), |m| m.blob(0.04, 0.06, 0.05, 8, 0., 1)); } 2 => { m.tube(&[[0., 0.14, -0.48], [0., 0.12, -0.6], [0., -0.05, -0.7]], &[0.03, 0.045, 0.015], 8); } _ => { m.tube(&[[0., 0.1, -0.47], [0., 0.02, -0.66], [0., -0.1, -0.84], [0., -0.08, -0.98]], &[0.035, 0.045, 0.05, 0.012], 8); } }
    // neck and head, pivoting about the withers
    let m = &mut parts[3]; let up = if hunt { 0.45f32 } else { g.r(0.75, 1.15) }; let hs = if giant { 0.13 } else if hunt { 0.15 } else { mix(0.17, 0.14, (neck - 0.36).min(1.)) }; let e = [0., neck * up.sin(), neck * up.cos()];
    let thick = if giant { 0.09 } else { 0.085 * heavy }; m.col(c).tube(&[[0., -0.05, -0.08], [0., e[1] * 0.3, e[2] * 0.36], [0., e[1] * 0.68, e[2] * 0.7], e], &[thick * 1.9, thick * 1.35, thick, thick * 0.85], 11);
    if !hunt && g.yes(0.35) { m.col(dark); for i in 0..9 { let t = i as f32 / 8.; let p = [0., e[1] * t + thick * (1.5 - 0.7 * t), e[2] * t - 0.04]; m.leaf([0., p[1] - 0.05, p[2] + 0.02], [0., p[1] + 0.06, p[2] - 0.08], 0.022, 0.01); } }
    let tilt = if hunt { 0.15 } else { 0.55 }; let long = if hunt { 1.35 } else { g.r(1.25, 1.75) };
    m.at(Xf::ID.mv(e[0], e[1], e[2]).rx(tilt).sc(hs, hs, hs), |m| {
        skin(m, &[(-0.42, 0.05, 0.06, 0.08), (-0.2, 0.08, 0.42, 0.45), (0.15, 0.04, 0.44, 0.45), (long * 0.55, -0.1, 0.27, 0.3), (long * 0.9, -0.16, 0.22, 0.22), (long, -0.17, 0.08, 0.1)], c, belly, 0, dark);
        m.col(dark).at(Xf::ID.mv(0., -0.1, long * 0.97), |m| m.blob(0.13, 0.11, 0.07, 8, 0., 1));
        for s in [-1f32, 1.] { m.col(hex(0x120d0c)).at(Xf::ID.mv(s * if hunt { 0.27 } else { 0.38 }, 0.17, if hunt { 0.42 } else { 0.25 }), |m| m.blob(0.075, 0.085, 0.085, 8, 0., 1)); }
    });
    let horns = if hunt { 9 } else { g.n(7) }; let ear = if hunt { 0.9 } else { g.r(0.7, 1.5) };
    m.at(Xf::ID.mv(e[0], e[1], e[2]).sc(hs, hs, hs), |m| for s in [-1f32, 1.] {
        m.col(c); if hunt { m.tri([s * 0.12, 0.38, 0.05], [s * 0.42, 0.3, 0.05], [s * 0.36, 0.38 + ear * 0.6, 0.02]); m.tri([s * 0.12, 0.38, 0.05], [s * 0.36, 0.38 + ear * 0.6, 0.02], [s * 0.28, 0.3, -0.16]); m.tri([s * 0.42, 0.3, 0.05], [s * 0.28, 0.3, -0.16], [s * 0.36, 0.38 + ear * 0.6, 0.02]); } else { m.leaf([s * 0.33, 0.25, -0.12], [s * (0.5 + 0.55 * ear), 0.4 + 0.12 * ear, -0.3], 0.2, 0.03); }
        let bone = hex(0x8f7f66); let b = hex(0x3a322c);
        match horns { 0 => { m.col(bone).tube(&[[s * 0.17, 0.42, -0.05], [s * 0.5, 1.2, -0.4], [s * 1.05, 2., -0.3], [s * 1.1, 2.9, 0.15]], &[0.09, 0.075, 0.06, 0.02], 6); m.tube(&[[s * 0.42, 1.0, -0.32], [s * 0.5, 1.35, 0.25]], &[0.05, 0.015], 5); m.tube(&[[s * 0.85, 1.7, -0.36], [s * 0.72, 2.35, 0.1]], &[0.05, 0.015], 5); m.tube(&[[s * 1.07, 2.3, -0.15], [s * 1.5, 2.8, -0.2]], &[0.045, 0.012], 5); }
            1 => m.col(b).tube(&[[s * 0.18, 0.4, 0.], [s * 0.3, 1.2, -0.25], [s * 0.42, 1.7, -0.9], [s * 0.5, 1.6, -1.6]], &[0.13, 0.11, 0.08, 0.02], 7), 2 => m.col(b).tube(&[[s * 0.16, 0.42, 0.], [s * 0.24, 1.4, -0.3], [s * 0.32, 2.7, -0.8]], &[0.085, 0.065, 0.012], 7), 3 => m.col(b).tube(&[[s * 0.2, 0.36, -0.02], [s * 0.75, 0.3, -0.05], [s * 1.15, 0.6, 0.05], [s * 1.1, 1.1, 0.15]], &[0.15, 0.13, 0.09, 0.02], 7), _ => {} } });
    // legs: each one unit long, hanging down
    let t = 0.052 * heavy.max(0.8) * if giant { 1.35 } else { 1. };
    parts[1].col(c).lathe(&[(0., 0.12), (t * 1.7, 0.02), (t * 1.75, -0.2), (t * 1.05, -0.65), (t * 0.75, -0.97), (0., -1.02)], 10);
    let m = &mut parts[2]; m.col(lerp(c, dark, 0.35)).lathe(&[(0., 0.03), (t * 0.78, 0.), (t * 0.55, -0.3), (t * 0.5, -0.8), (t * 0.68, -0.9)], 9); m.col(if hunt { mul(c, 0.7) } else { hex(0x2a2320) }).lathe(&[(t * 0.68, -0.9), (t * 0.95, -1.), (0., -1.)], 9);

    let shade = if c[0] < 0.11 { "dark" } else if c[0] > 0.42 { "pale" } else if r.t > 0.68 { "sandy" } else { "brown" };
    let look = if giant { "enormous, long-necked" } else { match (horns, mark) { (0, _) => "antlered", (1, _) => "curl-horned", (2, _) => "straight-horned", (3, _) => "heavy-horned", (_, 1) => "striped", (_, 2) => "spotted", _ => if neck > 0.6 { "long-necked" } else if heavy > 1.2 { "thickset" } else { "slender" } } };
    let name = if hunt { format!("a {shade}{} hunter", match mark { 1 => ", striped", 2 => ", spotted", _ => "" }) } else { format!("{} {look} {shade} grazer", if look.starts_with(['a', 'e']) { "an" } else { "a" }) };
    let count = if hunt { 1 + g.n(3) } else if giant { 2 + g.n(3) } else { 5 + g.n(6) };
    let call: Vec<usize> = (0..1 + g.n(3)).map(|_| g.n(5)).collect();
    // how far the neck must swing for the mouth to reach the ground
    let reach = neck + hs * long * 0.6; let down = up + ((leg + 0.02).min(reach * 0.98) / reach).asin();
    let mut json = format!("{{\"role\":{role},\"size\":{size},\"leg\":{leg},\"wide\":{w},\"back\":{},\"count\":{count},\"walk\":{},\"run\":{},\"call\":{call:?},\"down\":{down},\"neck\":[{},0.4],\"name\":\"{name}\",\"hips\":[", 0.06 + h + hump, 0.75 + 0.35 * size.sqrt(), if hunt { 11.5 } else { 7.5 + 1.8 * size.sqrt() }, 0.13 + hump * 0.5);
    for (i, (x, z, p)) in [(-1., 0.34, 0.), (1., 0.34, 0.5), (-1., -0.36, 0.75), (1., -0.36, 0.25)].iter().enumerate() { let _ = write!(json, "{}[{},{z},{p}]", if i > 0 { "," } else { "" }, x * w * 0.62); }
    json += "]}";
    Beast { parts, json }
}
