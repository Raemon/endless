//! What stands out in the country: farms, graves, quarries, beacons, shrines, ruins, and the camps of people passing through.
use crate::grow::{Decay, Pen, Space};
use crate::house::{Job, State};
use crate::kit::*;
use crate::mesh::*;
use crate::noise::*;
use crate::people::*;
use crate::room::{Ground, Rect};
use crate::sites::{Place, B, GIFTS};
use crate::town::lay;
use crate::world::World;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

/// Lays out a holding by a rule and builds what it asks for.
fn holding(b: &mut B, p: &mut Place, rule: &str, rad: f32, state: State) {
    let f = p.folk(); b.as_folk(f); let pen = b.m.pen(); let l = lay(&mut b.m, rule, rad, p.quarter, pen);
    for (i, lot) in l.lots.iter().enumerate() {
        let barn = lot.pen.tags & b.m.g.tag("barn") != 0; let (rule, tags): (&str, &[&str]) = if barn { ("barn", &["byre", "barn"]) } else { ("farmhouse", &["home", "farm"]) };
        let ruin = if state.ruin > 0. { (state.ruin + p.g.r(-0.2, 0.2)).clamp(0.05, 0.95) } else { 0. };
        b.build(&Job { plot: lot.r, face: lot.face, rule, tags, low: f, high: f, state: State { ruin, ..state }, party: [false; 4], closed: [false; 4], seed: p.s.seed ^ (i as u32 * 77 + 5) });
    }
    b.as_folk(f); let pen = b.m.pen(); let with = |tags| Pen { tags: pen.tags | tags, ..pen };
    for (r, own) in &l.greens { fill(b, "green_things", *r, p.quarter, 3., with(own.tags)); }
    for (r, own, _) in &l.ways { fill(b, "farmyard_things", *r, p.quarter, 4., with(own.tags)); }
}
/// Finds places in a piece of ground for what a rule wants there.
fn fill(b: &mut B, rule: &str, r: Rect, q: usize, h: f32, pen: Pen) { b.m.ground = Some(Ground::new(r, 0., q, 0.4)); b.grow(rule, Space::over(r, 0., h, q), pen); b.m.ground = None; }

pub fn farm(b: &mut B, p: &mut Place) {
    holding(b, p, "farmstead", 16.5, State { ruin: p.gone, lived: p.lived, ..Default::default() });
    let c = mul(b.m.look.stone, 0.72); drystone(b, 19., &mut p.g, c);
}

pub fn graves(b: &mut B, p: &mut Place) {
    let st = p.st; b.as_folk(&st.founders); let many = 14 + st.events.len() * 4; let mut y = st.born; let pen = b.m.pen();
    for i in 0..many {
        let (r, c) = ((i / 6) as f32, (i % 6) as f32); let (x, z) = ((c - 2.5) * 2.3 + p.g.r(-0.25, 0.25), -7.5 + r * 2.5); if x.hypot(z) > 10.6 { continue; }
        y += (st.age() as i32 / many as i32).max(1); let pen = if y < st.now - 150 { b.m.tagged(pen, &["old"]) } else { pen };
        b.grow("grave", Space::over([x - 0.45, z - 0.2, x + 0.45, z + 1.7], -0.02, 1.4, 0), pen);
    }
    if st.had(Event::Plague) { b.m.k.of(SOIL, [0.12, 0.1, 0.06]).stand(6., -0.5, 5., 3., 1.1, 1.8).stand(6., 0.6, 5., 2.2, 0.4, 1.2); }
    b.grow("lych_gate", Space::over([-1.7, 8.2, 1.7, 10.6], 0., 2.5, 0), pen); let c = mul(b.m.look.stone, 0.66); drystone(b, 11.4, &mut p.g, c);
}

/// A field wall laid without mortar, with a way in to the south, topped with stones on edge.
fn drystone(b: &mut B, r: f32, g: &mut Rng, c: V3) { let n = (r * 3.4) as usize; for i in 0..n { let a = (i as f32 + 0.5) / n as f32 * TAU; if (a - 1.571).abs() * r < 2.2 { continue; } let w = r * PI / n as f32 + 0.04; let (x, z) = (a.cos() * r, a.sin() * r); let h = if g.yes(0.06) { g.r(0.2, 0.55) } else { g.r(0.78, 0.92) }; b.m.k.of(RUBBLE, mul(c, g.r(0.84, 1.1))).stand(x, -0.8, z, 0.27, h + 0.8, w).turn(0, -a); if h > 0.7 { for e in [-0.5f32, 0.45] { let k = mul(c, g.r(0.8, 1.15)); let t = e * w; b.m.k.of(0, k).how(AIR).stand(x - a.sin() * t, h - 0.03, z + a.cos() * t, 0.2, g.r(0.14, 0.24), w * 0.36).turn(0, -a + g.r(-0.12, 0.12)); } } } }

pub fn quarry(b: &mut B, p: &mut Place) { // a face cut back in benches, with the marks of whoever last worked it
    let f = &p.st.founders; b.as_folk(f); let g = &mut p.g; let c = lerp(p.rock, [0.6; 3], 0.15); for i in 0..9 { for j in 0..4 { let x = -13. + i as f32 * 3. + g.r(-0.3, 0.3); let z = -14. + j as f32 * 2.6; let h = (7.5 - j as f32 * 2.1 - ((i as f32 - 4.) * 0.25).abs() + g.r(-0.7, 0.7)).max(0.); if h < 0.4 { continue; } let mut y = -1.; while y < h { let d = g.r(0.6, 1.15); let e = if g.yes(0.35) { g.r(0.05, 0.1) } else { 0. }; b.m.k.of(CARVED, mul(c, g.r(0.8, 1.05))).stand(x, y, z, 1.6 + e, d, 1.4 + e); y += d; } } }
    for i in 0..5 { let (x, z) = (-4. + i as f32 * 2.1, 2. + g.r(-0.6, 0.6)); b.m.k.of(CARVED, mul(c, g.r(0.9, 1.1))).stand(x, -0.05, z, 0.7, 0.75, 0.42).turn(0, g.r(-0.08, 0.08)); if i % 2 == 0 { b.m.k.of(CARVED, c).stand(x, 0.7, z, 0.6, 0.6, 0.4); } }
    let w = f.look.wood; for (x, z) in [(7., 1.), (10., 1.), (8.5, 4.)] { b.m.k.of(WOOD, w).beam([x, -0.2, z], [8.5, 6.2, z + (2. - z) * 0.4], 0.1); } b.m.k.of(WOOD, w).stand(8.5, -0.3, 2., 0.16, 7., 0.16).how(HAND).beam([8.5, 6.4, 2.], [3.6, 6.4, 2.], 0.1); b.m.k.of(CLOTH, [0.4, 0.33, 0.2]).how(AIR).stand(3.8, 1.9, 2., 0.02, 4.5, 0.02); b.m.k.of(CARVED, c).stand(3.8, 1.2, 2., 0.5, 0.7, 0.35);
    b.build(&Job { plot: [-13.4, 4.4, -6.6, 11.2], face: 1, rule: "farmhouse", tags: &["smithy"], low: f, high: f, state: State { ruin: if p.lived { 0. } else { 0.4 }, lived: p.lived, ..Default::default() }, party: [false; 4], closed: [false; 4], seed: p.s.seed });
    if p.lived { b.person(1., 4.4, 1.); }
}

pub fn beacon(b: &mut B, p: &mut Place) {
    let f = &p.st.founders; b.as_folk(f); let state = State { ruin: p.gone * 0.7, lived: false, ..Default::default() };
    let done = b.build(&Job { plot: [-2.8, -2.8, 2.8, 2.8], face: 0, rule: "beacon", tags: &[], low: f, high: f, state, party: [false; 4], closed: [false; 4], seed: p.s.seed });
    if p.gone < 0.3 { let pen = b.m.pen(); b.grow("brazier", Space::over([-0.6, -0.6, 0.6, 0.6], done.deck, 0.6, 0), pen); if p.lived { b.flame([0., done.deck + 0.55, 0.], 1.5); } }
    if (p.i, p.j) != (0, 0) { return; }
    let pen = b.m.pen(); let pen = b.m.tagged(pen, &["lived"]); b.grow("table", Space::over([5.4, 0.6, 6.6, 1.4], 0., 0.76, 0), pen);
    b.gift_on_plinth([-6., 0., 1.], 0, p.pale, p.acc); b.person(5., 5., PI); b.hot("rest", [6., 0.9, 1.], 3., "Rest here", "");
}

pub fn shrine(b: &mut B, p: &mut Place) {
    b.as_folk(&p.st.founders); let pen = b.m.pen(); b.m.k.g = Rng::new(p.s.seed);
    b.m.decay = Decay { ruin: p.gone * 0.8, seed: p.s.seed, mid: [0., -1.], half: [4., 6.], turn: p.g.r(0., TAU), tall: 3.2 };
    b.grow("shrine", Space::over([-3.6, -6., 3.6, 4.], -0.02, 3.4, 0), pen); b.m.decay = Decay::NONE;
    let pen = b.m.tagged(pen, &["lived"]); b.grow("altar", Space::over([-0.9, -4.6, 0.9, -3.6], 0.12, 1.4, 0), pen); b.grow("spring", Space::over([-2., 4.4, 2., 7.2], -0.02, 0.5, 0), pen);
    b.hot("rest", [0., 0.9, -4.], 3., "Rest here", ""); if p.g.yes(0.6) { let kind = p.g.n(3); b.carrier([1.9, 0.14, -3.2], kind); }
}

pub fn ruin(b: &mut B, p: &mut Place) {
    let (bad, burnt) = (p.g.r(0.35, 0.95), p.g.yes(0.3)); holding(b, p, "old_holding", 14., State { ruin: bad, burnt, ..Default::default() });
    if p.g.yes(0.4) { let kind = p.g.n(4); b.carrier([0.5, 0.1, 0.6], kind); } else if p.g.yes(0.35) { let id = p.g.n(GIFTS); b.gift_on_plinth([0.4, 0., 0.4], id, p.pale, p.acc); }
}

pub fn camp(b: &mut B, p: &mut Place) {
    let (face, rock, trunk, acc, dark, f1) = (p.face(), p.rock, p.trunk, p.acc, p.dark, p.flower); let g = &mut p.g;
    let at = [2.1 * face.sin(), 0., 2.1 * face.cos()]; b.part("camp", [0.; 3], face, |m| { m.col(rock); for k in 0..9 { let a = k as f32 / 9. * TAU; m.at(Xf::ID.mv(a.cos() * 0.8, 0.05, a.sin() * 0.8), |m| m.blob(0.2, 0.16, 0.2, 6, 0.15, k)); } m.col(trunk); for k in 0..4 { let a = k as f32 * 1.57; m.beam([a.cos() * 0.55, 0.05, a.sin() * 0.55], [-a.cos() * 0.1, 0.42, -a.sin() * 0.1], 0.07, 5); }
        m.beam([-2.9, 0.28, -1.4], [-2.5, 0.28, 1.1], 0.27, 7); m.beam([2.9, 0.28, -1.4], [2.5, 0.28, 1.1], 0.27, 7);
        m.at(Xf::ID.mv(-0.6, 0., -4.4), |m| { m.col(acc).quad([-1.5, 0., -1.6], [-1.5, 0., 1.6], [0., 2.1, 1.6], [0., 2.1, -1.6]); m.quad([1.5, 0., -1.6], [1.5, 0., 1.6], [0., 2.1, 1.6], [0., 2.1, -1.6]); m.col(dark).tri([-1.5, 0., -1.55], [1.5, 0., -1.55], [0., 2.1, -1.55]); }); });
    b.flame([0., 0.2, 0.], 1.); let cloak = lerp(f1, dark, 0.35); b.part("traveller", at, face + PI, |m| { m.col(cloak).lathe(&[(0.66, 0.), (0.55, 0.45), (0.3, 0.95), (0.16, 1.05)], 8); m.col(hex(0xc98f6a)).at(Xf::ID.mv(0., 1.2, 0.03), |m| m.blob(0.2, 0.22, 0.2, 8, 0., 1)); m.col(trunk).at(Xf::ID.mv(0., 1.31, 0.).rx(0.12), |m| m.lathe(&[(0.5, 0.), (0.22, 0.05), (0.18, 0.28), (0., 0.3)], 9)); m.col(acc).beam([-0.55, 0., 0.3], [-0.42, 1.9, 0.12], 0.03, 5); }); b.cyl(at[0], at[2], 0.6, -1., 1.3);
    b.hot("rest", [0., 0.5, 0.], 3., "Rest by the fire", "");
    let pp = [2.7 * (face + 1.57).sin(), 0.5, 2.7 * (face + 1.57).cos()]; let (hand, form) = b.hand.clone(); b.part("parcel", pp, face + 0.4, |m| crate::tools::parcel(m, &hand, form)); b.hot("errand", [pp[0], 0.75, pp[2]], 3., "Carry it for them", ""); if g.yes(0.35) { b.carrier([-2.7 * (face + 1.57).sin(), 0.62, -2.7 * (face + 1.57).cos()], g.n(3)); }
}

/// The land around, as it lies, carved in stone, with a pin where something is buried.
pub fn table(b: &mut B, w: &mut World, p: &mut Place) {
    let (s, rock, dark, acc, pale, soil) = (p.s, p.rock, p.dark, p.acc, p.pale, p.soil); let g = &mut p.g;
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
    let y = ty - s.base; let tp = [tx as f32, y, tz as f32]; b.part("mound", tp, 0., |m| { m.col(soil).at(Xf::ID.mv(0., -0.12, 0.), |m| m.blob(0.95, 0.4, 0.85, 9, 0.08, 1)); m.col(lerp(pale, [1.; 3], 0.4)); for k in 0..7 { let a = k as f32 / 7. * TAU; m.at(Xf::ID.mv(a.cos() * 1.5, 0., a.sin() * 1.5), |m| m.blob(0.17, 0.13, 0.17, 6, 0.1, k)); } }); b.hot("dig", add(tp, [0., 0.3, 0.]), 3.6, "Dig", ""); b.say("treasure", &format!("[{},{y},{}]", tp[0], tp[2]));
}

pub fn geyser(b: &mut B, p: &mut Place) {
    let (face, sand, water) = (p.face(), p.sand, p.water); let g = &mut p.g;
    let n = 3 + g.n(3); let mut v = String::new(); for k in 0..n { let a = face + k as f32 / n as f32 * TAU; let d = if k == 0 { 0. } else { 5.5 }; let p = [a.cos() * d, 0., a.sin() * d]; let pw = g.r(12., 19.);
        b.part("vent", p, a, |m| { m.col(lerp(sand, [1.; 3], 0.3)).lathe(&[(1.9, -0.3), (1.5, 0.12), (1.0, 0.3), (0.75, 0.22), (0.7, -0.2)], 10); m.glow(water, 0.4).at(Xf::ID.mv(0., 0.1, 0.), |m| m.lathe(&[(0.75, 0.), (0., 0.)], 10)); });
        let _ = write!(v, "[{},{},{pw},{}],", p[0], p[2], g.r(7., 13.)); } b.say("vents", &format!("[{}]", v.trim_end_matches(',')));
}
