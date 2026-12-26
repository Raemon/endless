//! Every place that is not a town. What kind it is only leans on the rules: what stands there, what is shut, what opens it and what is behind are each chosen for themselves.
use crate::grow::{Call, Decay, Pen, Space};
use crate::house::{Job, State, Want};
use crate::mesh::*;
use crate::noise::*;
use crate::people::{self, *};
use crate::kit::AIR;
use crate::plan::{line, run, strip};
use crate::room::{meets, Ground, Rect};
use crate::sites::{Place, B};
use crate::town::{lay, Layout, Lot};
use crate::tricks::{self, Made};
use crate::world::{Kind, World};
use std::f32::consts::{PI, TAU};

pub fn place(b: &mut B, w: &mut World, p: &mut Place) {
    let (rule, tag) = match p.s.kind { Kind::Farm => ("farmstead", "farm"), Kind::Graves => ("graveyard", "dead"), Kind::Quarry => ("quarry", "mining"), Kind::Camp => ("camp", "loose"), Kind::Ruin => ("old_holding", "ruin"), Kind::Mill => ("place", "mill"), Kind::Shrine => ("place", "holy"), Kind::Sky => ("place", "sky"), Kind::Relic => ("place", "relic"), Kind::Landmark => ("place", "great"), _ => ("place", "vault") };
    let old = people::makers(w.seed, p.s.seed); let st = p.st; let mut folk: &Folk = if ["farm", "ruin", "vault"].contains(&tag) { p.folk() } else { &st.founders };
    // once what to expect has been learned, now and then it is wrong
    b.as_folk(folk); let pen = b.m.pen(); let odd = if b.level > 1 { b.m.word("breaks", pen) } else { "none" }; if tag == "relic" || odd == "made" { folk = &old; }
    if odd != "none" { b.say("odd", &format!("\"{odd}\"")); }
    let rule = if odd == "giant" && ["farm", "ruin"].contains(&tag) { "big_holding" } else { rule };
    b.as_folk(folk); let from = b.m.k.b.len(); compose(b, p, rule, tag, folk, odd);
    if odd == "giant" { giant(b, from); }
    if odd == "undone" { b.nobody(); }
    if folk.look.made.is_some() { let c = folk.look.lamp; b.say("maker", &format!("[{},{},{}]", c[0], c[1], c[2])); }
}

/// Lays a place out by a rule, and builds what it asks for.
fn compose(b: &mut B, p: &mut Place, rule: &str, tag: &str, folk: &Folk, odd: &str) {
    let mut pen = b.m.tagged(b.m.pen(), &[tag]); let large = odd == "giant"; let half = p.s.r * 0.72 / if large { GIANT } else { 1. }; let wear = b.m.number("wear", pen); let ruin = if p.gone > 0.1 { (p.gone * wear).min(0.9) } else { 0. }; if ruin > 0. { pen = b.m.tagged(pen, &["old"]); }
    let around = if !large && ["farm", "ruin"].contains(&tag) { Some(p.s.r * 0.8) } else { None };
    b.m.k.g = Rng::new(p.s.seed); b.m.decay = Decay { ruin, seed: p.s.seed, mid: [0.; 2], half: [half; 2], turn: p.g.r(0., TAU), tall: 9. };
    let Layout { mut lots, ways, greens, calls } = lay(&mut b.m, rule, around.map_or(half, |r| r * 0.92), around, p.quarter, pen); b.m.decay = Decay::NONE; b.answer(calls);
    let held = std::mem::take(&mut b.m.waits);
    let mut hides = b.m.number("secrets", pen).round() as usize; if large { hides = 0; b.benches.clear(); } if b.benches.len() > hides { hides = b.benches.len().min(lots.len()); } let mut benches: Vec<Call> = std::mem::take(&mut b.benches); b.m.k.g.shuffle(&mut lots);
    let squat = tag == "ruin" && p.g.yes(0.35); 
    // no door opens on to something that already stands there
    let shut_in = |b: &B, lot: &Lot, k: usize| { let (lo, hi) = run(&lot.r, k); let s = strip(k, line(&lot.r, k), lo, hi, 0.05, 2.3); b.m.k.b.iter().any(|q| q.solid != AIR && q.p[1] + q.h[1] > 0.3 && q.p[1] - q.h[1] < 2. && { let h = if q.ang != 0. && q.axis == 0 { [q.h[0].max(q.h[2]); 2] } else { [q.h[0], q.h[2]] }; meets(&s, &[q.p[0] - h[0], q.p[2] - h[1], q.p[0] + h[0], q.p[2] + h[1]], 0.) }) };
    let closed: Vec<[bool; 4]> = lots.iter().map(|l| [0, 1, 2, 3].map(|k| l.closed[k] || k != l.face && shut_in(b, l, k))).collect(); let mut doors: Vec<Rect> = vec![];
    for (i, lot) in lots.iter().enumerate() {
        b.as_folk(folk); let rule = b.m.word("stands", lot.pen); let serves = b.m.word("serves", lot.pen); let home = serves == "home" || serves == "byre"; let mut tags = vec![serves, tag]; if serves == "byre" { tags.push("barn"); }
        let mine = squat && i == 0; let buried = lot.pen.tags & b.m.g.tag("heaped") != 0; let undone = odd == "undone"; let bad = if mine || buried || undone || home && p.lived && tag != "ruin" { 0. } else if tag == "ruin" { p.g.r(0.3, 0.95) } else if ruin > 0. && p.g.yes(0.6) { (ruin + p.g.r(-0.2, 0.2)).clamp(0.05, 0.9) } else { 0. };
        let state = State { ruin: bad, lived: mine || undone || p.lived && home && bad == 0., burnt: tag == "ruin" && p.g.yes(0.3), stained: tag == "mill" || p.st.had(Event::Flood) && p.g.yes(0.3), ..Default::default() };
        let hide = (i < hides && odd != "undone").then(|| { let mid = middle(&lot.r); let k = (0..benches.len()).min_by(|a, c| far(&benches[*a], mid).total_cmp(&far(&benches[*c], mid))); Want { level: b.level, bench: k.map(|k| benches.remove(k).at) } }); let bench = hide.and_then(|h| h.bench); let known = b.known.len();
        let done = b.build(&Job { plot: lot.r, face: lot.face, rule, tags: &tags, low: folk, high: folk, state, party: lot.party, closed: closed[i], seed: hash(p.s.seed, i as i32, 1, 11), hide });
        doors.extend(done.doors.iter().map(|d| [d[0] - 1.2, d[1] - 1.2, d[0] + 1.2, d[1] + 1.2]));
        if let Some(top) = done.peak { let q = b.m.pen(); if b.m.number("crowned", q) > 0.5 { b.finds.push(Call { word: "find", args: [0.; 2], at: Space::over([top[0] - 0.6, top[2] - 0.6, top[0] + 0.6, top[2] + 0.6], top[1], 1., p.quarter), pen: q }); } else { b.grow("mark_on_top", Space::over([top[0] - 0.9, top[2] - 0.9, top[0] + 0.9, top[2] + 0.9], top[1] - 0.05, 12., p.quarter), q); } }
        // the building had no use for the ground set aside
        if let Some(s) = bench { if !b.known[known..].iter().any(|k| ["mirrors", "shade", "flow", "wheels", "figure", "bells", "tally", "scales"].contains(&k.0)) || !worked(b, &s) { benches.push(Call { word: "workings", args: [0.; 2], at: s, pen: lot.pen }); } }
    }
    b.as_folk(folk); for c in benches { bench(b, &c); }
    b.m.waits = held; b.waiting(0);
    let wild = if ["farm", "ruin"].contains(&tag) { "green_things" } else { "wild_things" };
    for (r, pen) in &greens { fill(b, wild, *r, p.quarter, 3., &doors, *pen); }
    for (r, pen, _) in &ways { fill(b, "open_things", *r, p.quarter, 5., &doors, *pen); }
}
fn middle(r: &Rect) -> [f32; 2] { [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.] }
fn far(c: &Call, m: [f32; 2]) -> f32 { let p = c.at.middle(); (p[0] - m[0]).hypot(p[2] - m[1]) }
/// Whether some part of a secret stands on a piece of ground.
fn worked(b: &B, s: &Space) -> bool { b.stands_on(&s.rect()) }
/// Finds places in a piece of ground for what a rule wants there.
fn fill(b: &mut B, rule: &str, r: Rect, q: usize, h: f32, doors: &[Rect], pen: Pen) { let mut g = Ground::new(r, 0., q, 0.4); g.open.extend(doors); b.m.ground = Some(g); b.grow(rule, Space::over(r, 0., h, q), pen); b.m.ground = None; }

/// A puzzle in the open, with nothing but the ground to open.
fn bench(b: &mut B, c: &Call) {
    let s = c.at; let front = 1.7; if s.d < 4.5 { return; } let back = Space { d: s.d - front, ..s };
    for _ in 0..12 {
        let word = b.m.word("bench_trick", c.pen); let whole = word == "rings"; let at = if whole { s } else { back }; let how = Made::new(word, b.level, at, &mut b.m.k.g); if !how.fits(&at) { continue; }
        let spot = if whole { let m = s.middle(); Space { o: [m[0] - 0.6, m[1], m[2] - 0.6], q: 0, w: 1.2, h: 1.2, d: 1.2 } } else { s.part(s.w / 2. - 0.6, 0., s.d - 1.3, 1.2, 1.1, 1.2) };
        if !is_free(b, &spot) { return; } let sid = b.secrets.len(); let gives = thing(b, "loose_outcome", c.pen); b.secrets.push(String::new());
        if !whole { lid(b, sid, "slab", &spot); } let clues = how.beside(&at); let more = tricks::stand(b, &how, sid, Some(at), &clues, c.pen); b.tell(sid, how.name(), gives, spot.middle(), &more); lay_down(b, gives, &spot, c.pen, Some(sid), !whole); return;
    }
}
/// Whether nothing stands in a space, nor right up against all of it.
fn is_free(b: &B, s: &Space) -> bool { let r = s.rect(); let y = s.o[1]; let r = [r[0] + 0.1, r[1] + 0.1, r[2] - 0.1, r[3] - 0.1]; !b.m.k.b.iter().any(|q| q.solid != AIR && q.p[1] + q.h[1] > y + 0.12 && q.p[1] - q.h[1] < y + 1. && { let h = if q.ang != 0. && q.axis == 0 { [q.h[0].max(q.h[2]) * 0.8; 2] } else { [q.h[0], q.h[2]] }; meets(&r, &[q.p[0] - h[0], q.p[2] - h[1], q.p[0] + h[0], q.p[2] + h[1]], 0.) }) }
fn thing(b: &mut B, rule: &str, pen: Pen) -> &'static str { b.m.word(rule, pen) }
/// Puts something to be found where it lies. If it is covered, none of it is there to be seen until the cover is off.
fn lay_down(b: &mut B, gives: &str, at: &Space, pen: Pen, sid: Option<usize>, covered: bool) { b.by_only(sid.into_iter().collect()); let n = b.m.k.b.len(); b.veil = sid.filter(|_| covered); b.grow(&format!("lies_{gives}"), *at, pen); b.by_only(vec![]); b.veil = None; let Some(s) = sid else { return }; if covered { let under = b.m.k.b.split_off(n); b.m.waits.push((true, under)); } b.waiting(s); }
/// Stones, or a slab, or earth, over something. It goes aside when its secret is done.
fn lid(b: &mut B, sid: usize, kind: &str, s: &Space) {
    let look = b.m.look.clone(); let m = s.middle(); let (w, h) = (s.w, s.h); let mut g = Rng::new(b.m.k.g.u()); let ry = s.q as f32 * PI / 2.;
    b.part_of(sid, match kind { "cairn" => "cairn", "earth" => "heap", _ => "lid" }, m, ry, |m| match kind {
        "cairn" => { for k in 0..5 { let n = 5 - k; let y = k as f32 * h * 0.2; for i in 0..n { let a = i as f32 / n as f32 * TAU + k as f32; let r = w * 0.09 * (n as f32 - 1.); m.col(mul(look.stone, g.r(0.6, 0.95))).at(Xf::ID.mv(a.cos() * r, y + h * 0.1, a.sin() * r), |m| m.blob(w * g.r(0.17, 0.24), h * 0.14, w * g.r(0.16, 0.23), 7, 0.15, g.u())); } } }
        "earth" => { m.col(look.turf).at(Xf::ID.mv(0., -0.05, 0.), |m| m.blob(w * 0.62, h * 0.6, w * 0.6, 10, 0.08, g.u())); }
        _ => { m.col(mul(look.trim, 0.8)).bx(w, h * 0.72, w); m.col(mul(look.trim, 0.95)).at(Xf::ID.mv(0., h * 0.72, 0.), |m| m.bx(w * 1.1, h * 0.14, w * 1.1)); m.glow(look.made.unwrap_or(look.lamp), 0.15).at(Xf::ID.mv(0., h * 0.86, 0.), |m| m.bx(w * 0.4, 0.02, w * 0.4)); }
    });
    let r = s.rect(); b.wait_box(sid, false, [r[0], m[1], r[1]], [r[2], m[1] + if kind == "earth" { h * 0.35 } else { h * 0.86 }, r[3]]);
}

/// What the rules wanted found out in the open; what a puzzle reveals; and what reaches beyond the place itself.
pub fn finish(b: &mut B, w: &mut World, p: &mut Place) {
    for c in std::mem::take(&mut b.finds) {
        if !is_free(b, &c.at) { continue; }
        let mut gives = thing(b, "loose_outcome", c.pen); let trick = b.m.word("loose_trick", c.pen);
        if trick == "open" { while ["water", "lamps"].contains(&gives) { gives = thing(b, "loose_outcome", c.pen); } b.known.push(("open", gives)); lay_down(b, gives, &c.at, c.pen, None, false); continue; }
        let sid = b.secrets.len(); b.secrets.push(String::new()); let s = Space { w: c.at.w.min(1.3), d: c.at.d.min(1.3), h: c.at.h.clamp(0.5, 1.1), ..c.at.part((c.at.w - c.at.w.min(1.3)) / 2., 0., (c.at.d - c.at.d.min(1.3)) / 2., 0., 0., 0.) };
        lid(b, sid, trick, &s); let m = s.middle(); b.hot_of(sid, "work", [m[0], m[1] + s.h * 0.5, m[2]], 2.8, "0"); b.tell(sid, trick, gives, m, ""); lay_down(b, gives, &s, c.pen, Some(sid), true);
    }
    if p.s.kind != Kind::Town {
    // whatever stands on the ground goes a little way into it
    for q in &mut b.m.k.b { let low = q.p[1] - q.h[1]; if low.abs() < 0.06 && q.axis == 0 && q.h[1] > 0.12 && q.solid != AIR { q.p[1] -= 0.25; q.h[1] += 0.25; } }
    }
    if let Some(sid) = b.lamps { road_lamps(b, w, p, sid); }
    if b.views { // something worth going to see
        let mut all = vec![]; for i in -4i32..=4 { for j in -4i32..=4 { if i.abs().max(j.abs()) > 0 && matches!(w.kind(p.i + i, p.j + j), Kind::Vault | Kind::Sky | Kind::Landmark | Kind::Relic | Kind::Mill | Kind::Shrine) { all.push((i * i + j * j, p.i + i, p.j + j)); } } } all.sort();
        if !all.is_empty() { let (_, i, j) = all[p.g.n(all.len().min(4))]; let s = w.site(i, j); b.say("sight", &format!("[{},{},{}]", s.x, s.base, s.z)); }
    }
}
/// Lamps along the road that leads away, which light when a secret is done.
fn road_lamps(b: &mut B, w: &mut World, p: &Place, sid: usize) {
    let near = |w: &mut World, a: f32, d: f32| w.path(p.s.x + (a.cos() * d) as f64, p.s.z + (a.sin() * d) as f64); let look = b.m.look.clone(); let glow = look.made.unwrap_or(look.lamp);
    let d0 = p.s.r + 4.; let Some((mut a, _)) = (0..48).map(|k| k as f32 / 48. * TAU).map(|a| (a, near(w, a, d0))).min_by(|a, b| a.1.total_cmp(&b.1)) else { return };
    let mut spots = vec![];
    for k in 0..9 {
        let d = d0 + k as f32 * 10.; let (e, off) = (-6..=6).map(|i| a + i as f32 * 1.2 / d).map(|a| (a, near(w, a, d))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap(); if off > 2.5 { break; } a = e;
        let e = a + if k % 2 == 0 { 2.4 } else { -2.4 } / d; let (x, z) = (e.cos() * d, e.sin() * d); let g = w.point(p.s.x + x as f64, p.s.z + z as f64, 0.); if g.h > g.level { spots.push([x, g.h - p.s.base, z]); }
    }
    if spots.is_empty() { return; }
    let at = spots.clone(); b.part("post", [0.; 3], 0., |m| { m.col(mul(look.stone, 0.8)); for q in at { m.at(Xf::ID.mv(q[0], q[1] - 0.4, q[2]), |m| m.bx(0.24, 1.5, 0.24)); m.at(Xf::ID.mv(q[0], q[1] + 1.1, q[2]), |m| m.bx(0.36, 0.08, 0.36)); } });
    let at = spots.clone(); b.part_of(sid, "late", [0.; 3], 0., |m| { m.glow(glow, 1.); for q in at { m.at(Xf::ID.mv(q[0], q[1] + 1.18, q[2]), |m| m.bx(0.18, 0.3, 0.18)); } });
    b.say("lamps", &format!("[{sid},{}]", spots.iter().map(|q| format!("[{},{},{}]", q[0], q[1] + 1.4, q[2])).collect::<Vec<_>>().join(",")));
}
/// How much bigger they were.
const GIANT: f32 = 1.55;
/// The same place, built by somebody half as big again.
fn giant(b: &mut B, from: usize) { let k = GIANT; for q in &mut b.m.k.b[from..] { for i in 0..3 { q.p[i] *= k; q.h[i] *= k; } } b.scaled(k); }

/// A way through a wall that stands by itself, shut by something. For town walls and the like.
pub fn postern(b: &mut B, gate: Space, how: Made, pen: Pen) { b.keep(crate::house::Secret { how, outcome: "way_out", gate, at: None, clues: vec![], loose: false, pen }); }
