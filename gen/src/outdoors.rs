//! What there is in the country that is not laid out by the rules in `places.rs`: beacons, tables with the land carved on them, and hot springs.
use crate::grow::{Call, Space};
use crate::house::{Job, State};
use crate::mesh::*;
use crate::sites::{Place, B};
use crate::world::World;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

pub fn beacon(b: &mut B, p: &mut Place) {
    let f = &p.st.founders; b.as_folk(f); let state = State { ruin: p.gone * 0.7, lived: false, ..Default::default() };
    let done = b.build(&Job { plot: [-2.8, -2.8, 2.8, 2.8], face: 0, rule: "beacon", tags: &[], low: f, high: f, state, party: [false; 4], closed: [false; 4], seed: p.s.seed, hide: None });
    if p.gone < 0.3 { let pen = b.m.pen(); b.grow("brazier", Space::over([-0.6, -0.6, 0.6, 0.6], done.deck, 0.6, 0), pen); if p.lived { b.flame([0., done.deck + 0.55, 0.], 1.5); } }
    if (p.i, p.j) != (0, 0) { let pen = b.m.pen(); if p.gone >= 0.3 && p.gone < 0.6 { b.finds.push(Call { word: "find", args: [0.; 2], at: Space::over([-0.5, -0.5, 0.5, 0.5], done.deck, 0.9, 0), pen }); } return; }
    let pen = b.m.pen(); let pen = b.m.tagged(pen, &["lived"]); b.grow("table", Space::over([5.4, 0.6, 6.6, 1.4], 0., 0.76, 0), pen);
    b.grow("plinth", Space::over([-6.4, 0.6, -5.6, 1.4], 0., 0.9, 0), pen); b.gift_at([-6., 0.9, 1.], 0); b.person(5., 5., PI, 0.); b.hot("rest", [6., 0.9, 1.], 3., "");
}

/// The land around, as it lies, carved in stone, with a pin where something is buried.
pub fn table(b: &mut B, w: &mut World, p: &mut Place) {
    let (s, rock, dark, acc, pale) = (p.s, p.rock, p.dark, p.acc, p.pale); let g = &mut p.g;
    let half = 80f64; let n = 22; let (mut tx, mut tz) = (30., 0.);
    for _ in 0..60 { let a = g.r(0., TAU) as f64; let d = g.r(34., 72.) as f64; tx = a.cos() * d; tz = a.sin() * d; let p = w.point(s.x + tx, s.z + tz, 0.); if p.h > p.level + 0.5 && p.h > 1.2 && p.edge > 4. { break; } }
    let mut hs = vec![0f32; (n + 1) * (n + 1)]; let mut cs = vec![[0f32; 3]; hs.len()]; let mut lo = f32::MAX;
    for a in 0..=n { for c in 0..=n { let (x, z) = (s.x + (a as f64 / n as f64 * 2. - 1.) * half, s.z + (c as f64 / n as f64 * 2. - 1.) * half); let (h, gg, _) = w.full(x, z); let h2 = w.height(x + 1.5, z); let ny = 1. / (1. + ((h2 - h) / 1.5).powi(2)).sqrt(); let k = a * (n + 1) + c; hs[k] = h.max(0.); cs[k] = if h < 0. { World::blend(&gg, 12) } else { w.cover(x, z, h, ny).0 }; lo = lo.min(hs[k]); } }
    let sc = 1.15 / half as f32; let ty = w.height(s.x + tx, s.z + tz);
    let top = |h: f32| 0.72 + (h - lo) * sc * 1.25;
    b.part("table", [0.; 3], 0., |m| { m.col(rock).at(Xf::ID.mv(0., -0.4, 0.), |m| m.lathe(&[(1.15, 0.), (0.7, 0.3), (0.6, 0.7), (1.3, 1.02), (1.3, 1.06)], 8));
        let pt = |a: usize, c: usize| [(a as f32 / n as f32 * 2. - 1.) * 1.15, top(hs[a * (n + 1) + c]), (c as f32 / n as f32 * 2. - 1.) * 1.15];
        for a in 0..n { for c in 0..n { m.col(cs[a * (n + 1) + c]).quad(pt(a, c), pt(a, c + 1), pt(a + 1, c + 1), pt(a + 1, c)); } }
        m.col(dark); for (a, e) in [((0, 0), (n, 0)), ((n, 0), (n, n)), ((n, n), (0, n)), ((0, n), (0, 0))] { for t in 0..n { let f = |t: usize| { let u = t as f32 / n as f32; ((a.0 as f32 + (e.0 as f32 - a.0 as f32) * u).round() as usize, (a.1 as f32 + (e.1 as f32 - a.1 as f32) * u).round() as usize) }; let (p, r) = (f(t), f(t + 1)); let (p, r) = (pt(p.0, p.1), pt(r.0, r.1)); m.quad([p[0], 0.62, p[2]], p, r, [r[0], 0.62, r[2]]); } }
        m.col([1.; 3]).beam([0., top(s.base), 0.], [0., top(s.base) + 0.2, 0.], 0.012, 4);
        let (bx, bz) = (tx as f32 * sc, tz as f32 * sc); m.glow(acc, 1.).at(Xf::ID.mv(bx, top(ty) + 0.03, bz), |m| m.blob(0.045, 0.045, 0.045, 7, 0., 1)); }); b.cyl(0., 0., 1.35, -1., 1.05); 
    let y = ty - s.base; let tp = [tx as f32, y, tz as f32]; b.part("mound", tp, 0., |m| { m.col(lerp(pale, [1.; 3], 0.4)); for k in 0..7 { let a = k as f32 / 7. * TAU; m.at(Xf::ID.mv(a.cos() * 1.5, 0., a.sin() * 1.5), |m| m.blob(0.17, 0.13, 0.17, 6, 0.1, k)); } }); let pen = b.m.pen(); let at = Space::over([tp[0] - 0.6, tp[2] - 0.6, tp[0] + 0.6, tp[2] + 0.6], y, 0.8, 0); b.finds.push(Call { word: "find", args: [0.; 2], at, pen: b.m.tagged(pen, &["marked"]) });
}

pub fn geyser(b: &mut B, p: &mut Place) {
    let (face, sand, water) = (p.face(), p.sand, p.water); let g = &mut p.g;
    let n = 3 + g.n(3); let mut v = String::new(); for k in 0..n { let a = face + k as f32 / n as f32 * TAU; let d = if k == 0 { 0. } else { 5.5 }; let p = [a.cos() * d, 0., a.sin() * d]; let pw = g.r(12., 19.);
        b.part("vent", p, a, |m| { m.col(lerp(sand, [1.; 3], 0.3)).lathe(&[(1.9, -0.3), (1.5, 0.12), (1.0, 0.3), (0.75, 0.22), (0.7, -0.2)], 10); m.glow(water, 0.4).at(Xf::ID.mv(0., 0.1, 0.), |m| m.lathe(&[(0.75, 0.), (0., 0.)], 10)); });
        let _ = write!(v, "[{},{},{pw},{}],", p[0], p[2], g.r(7., 13.)); } b.say("vents", &format!("[{}]", v.trim_end_matches(',')));
}
