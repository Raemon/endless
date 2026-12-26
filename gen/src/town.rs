//! A town: its streets and squares by the rules, a building on every plot, and what fire, war and good years have done to each.
use crate::grow::{Call, Maker, Pen, Space};
use crate::house::{Job, State, Want};
use crate::kit::Hole;
use crate::tricks::Made;
use crate::mesh::mul;
use crate::noise::{hash, noise};
use crate::people::*;
use crate::plan::{border, line, run, strip};
use crate::room::{meets, Ground, Rect};
use crate::sites::{Place, B};
use crate::world::World;

pub struct Lot { pub r: Rect, pub face: usize, pub party: [bool; 4], pub closed: [bool; 4], pub pen: Pen, /** 0 in the middle, 1 at the edge */ pub out: f32 }
/// What the rules made of a piece of ground.
#[derive(Default)]
pub struct Layout { pub lots: Vec<Lot>, pub ways: Vec<(Rect, Pen, &'static str)>, pub greens: Vec<(Rect, Pen)>, /** what else the rules asked for */ pub calls: Vec<Call> }

/// Blocks in the houses of a town, and no more.
const MOST: usize = 12500;

/// A round town with square corners: the corners of its outline, in steps, as parts of its radius.
const STEPS: [(f32, f32); 3] = [(0.92, 0.38), (0.7, 0.7), (0.38, 0.92)];
fn within(x: f32, z: f32, rad: f32) -> bool { STEPS.iter().any(|s| x.abs() <= s.0 * rad + 0.01 && z.abs() <= s.1 * rad + 0.01) }
/// Draws a rectangle in until it fits the outline, or gives up.
fn fit(mut r: Rect, rad: f32, least: f32) -> Option<Rect> {
    for _ in 0..60 {
        let bad: Vec<(f32, f32)> = [(r[0], r[1]), (r[2], r[1]), (r[0], r[3]), (r[2], r[3])].into_iter().filter(|c| !within(c.0, c.1, rad)).collect();
        if bad.is_empty() { return (r[2] - r[0] >= least && r[3] - r[1] >= least).then_some(r); }
        let c = bad[0]; let (w, d) = (r[2] - r[0], r[3] - r[1]); if w < least && d < least { return None; }
        if w > d { if c.0 == r[0] { r[0] += 0.5 } else { r[2] -= 0.5 } } else if c.1 == r[1] { r[1] += 0.5 } else { r[3] -= 0.5 }
    }
    None
}

/// Lays out a square of ground by a rule, `half` its side from the middle, or what of it is within a round of so much; and turns every plot to face the best way beside it.
pub fn lay(m: &mut Maker, rule: &str, half: f32, round: Option<f32>, q: usize, pen: Pen) -> Layout {
    let rad = round.unwrap_or(half * 9.); let fit = |r, least| fit(r, rad, least); let mut l = Layout::default(); let mut plots = vec![];
    for c in m.asks(rule, Space::over([-half, -half, half, half], 0., 24., q), pen) {
        let r = c.at.rect();
        match c.word { "plot" => match fit(r, 5.4) { Some(r) => plots.push((r, c.pen)), None => if let Some(r) = fit(r, 2.) { l.greens.push((r, c.pen)) } }, "green" => if let Some(r) = fit(r, 2.) { l.greens.push((r, c.pen)) }, "street" | "lane" | "square" | "quay" => l.ways.push((r, c.pen, c.word)), _ => l.calls.push(c) }
    }
    let rects: Vec<Rect> = plots.iter().map(|p| p.0).collect();
    for (mut r, pen) in plots {
        let faced = |r: &Rect, k: usize| { let (a, b) = run(r, k); let s = strip(k, line(r, k), a, b, 0.02, 2.); rects.iter().any(|o| meets(&s, o, -0.02)) };
        let mut best = (0f32, 0); let mut most = 0f32; for k in 0..4 { let (a, b) = run(&r, k); let mut along = 0f32; for (w, _, word) in &l.ways { let s = strip(k, line(&r, k), a, b, 0., 0.8); if !meets(&s, w, -0.05) { continue; } let (c, d) = run(w, k); most = most.max(b.min(d) - a.max(c)); along = along.max((b.min(d) - a.max(c)) / (b - a) * match *word { "square" | "quay" => 2.4, "street" => 1.5, _ => 1. }); } if faced(&r, k) { along *= 0.4; } if along > best.0 + 0.01 { best = (along, k); } }
        if best.0 < 0.4 && most < 3. { l.greens.push((r, pen)); continue; }
        // with a neighbour before part of its front, it is built only as wide as what is open
        if faced(&r, best.1) { let k = best.1; let (a, b) = run(&r, k); let wide = l.ways.iter().filter(|(w, _, _)| meets(&strip(k, line(&r, k), a, b, 0., 0.8), w, -0.05)).map(|(w, _, _)| { let (c, d) = run(w, k); (a.max(c), b.min(d)) }).max_by(|p, q| (p.1 - p.0).total_cmp(&(q.1 - q.0))); let Some((lo, hi)) = wide.filter(|w| w.1 - w.0 > 5.) else { l.greens.push((r, pen)); continue; }; if k % 2 == 0 { (r[0], r[2]) = (lo, hi) } else { (r[1], r[3]) = (lo, hi) } }
        let mut party = [false; 4]; for o in &rects { if let Some((k, a, b)) = border(&r, o) { if b - a > 1. { party[k] = true; } } } party[best.1] = false;
        let closed = [0, 1, 2, 3].map(|k| { let (a, b) = run(&r, k); let s = strip(k, line(&r, k), a, b, 0., 2.2); k != best.1 && rects.iter().any(|o| meets(&s, o, -0.02)) });
        let mid = [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.]; l.lots.push(Lot { r, face: best.1, party, closed, pen, out: mid[0].hypot(mid[1]) / rad });
    }
    l.lots.sort_by(|a, b| a.out.total_cmp(&b.out)); l
}

/// Which way open water lies, if it is near.
fn shore(w: &mut World, p: &Place) -> Option<(usize, f32)> {
    let mut best = None;
    for (q, (x, z)) in [(0., 1.), (1., 0.), (0., -1.), (-1., 0.)].into_iter().enumerate() { for k in 0..8 { let d = p.s.r as f64 + 2. + k as f64 * 5.; let at = w.point(p.s.x + x * d, p.s.z + z * d, 0.); if at.h < at.level && at.pan < 0.5 { if best.map_or(true, |b: (usize, f32)| b.1 > d as f32) { best = Some((q, d as f32)); } break; } } }
    best
}

pub fn town(b: &mut B, w: &mut World, p: &mut Place) {
    let st = p.st; let walled = st.had(Event::Siege); let rad = p.s.r - if walled { 5. } else { 3. }; let shore = shore(w, p);
    // its main street follows the roads, or it turns to its water
    let q = match shore { Some((q, _)) if st.trade == Trade::Harbour => q, _ => { let along: i32 = roads(w, p.i, p.j).map(|r| (r.1 * r.1 - r.0 * r.0).signum()).sum(); if along == 0 { p.quarter } else if along > 0 { p.quarter / 2 * 2 } else { p.quarter / 2 * 2 + 1 } } };
    b.as_folk(&st.founders); let mut pen = b.m.tagged(b.m.pen(), &["town"]); if shore.is_some() { pen = b.m.tagged(pen, &["shore"]); } let mut l = lay(&mut b.m, "town", rad * STEPS[0].0, Some(rad), q, pen);
    let years = st.age().max(1.); let want = ((8. + years * 0.034) * if st.had(Event::Boom) { 1.35 } else { 1. }).clamp(10., 23.) as usize;
    // the hall takes the biggest of the plots that look on the square
    let on_square = |lot: &Lot| l.ways.iter().any(|(r, _, k)| *k == "square" && meets(&strip(lot.face, line(&lot.r, lot.face), run(&lot.r, lot.face).0, run(&lot.r, lot.face).1, 0., 0.5), r, -0.05)); let area = |r: &Rect| (r[2] - r[0]) * (r[3] - r[1]);
    let hall = (0..l.lots.len()).filter(|i| on_square(&l.lots[*i])).max_by(|a, b| area(&l.lots[*a].r).total_cmp(&area(&l.lots[*b].r))).unwrap_or(0); if !l.lots.is_empty() { let h = l.lots.remove(hall); l.lots.insert(0, h); }
    for lot in l.lots.drain(want.min(l.lots.len())..) { l.greens.push((lot.r, lot.pen)); }
    // a few houses have something in them that is shut off
    let many = b.m.number("secrets", pen).round() as usize; let mut shut: Vec<usize> = (0..l.lots.len().min(want * 3 / 4)).collect(); p.g.shuffle(&mut shut); shut.truncate(many);
    // enough is enough: past so many blocks, the plots at the edge stay gardens
    let mut built = l.lots.len(); for (i, lot) in l.lots.iter().enumerate() { if b.m.k.b.len() > MOST { built = i; break; } raise(b, p, i, lot, shut.contains(&i)); }
    for lot in l.lots.split_off(built) { l.greens.push((lot.r, lot.pen)); }
    b.as_folk(&st.founders); ground(b, p, &l, rad);
    if walled { rampart(b, w, p, &l, p.s.r - 1.5); }
    if let Some((q, d)) = shore { if st.trade == Trade::Harbour && p.lived { let s = Space::over(strip(q, if q < 2 { rad * 0.92 } else { -rad * 0.92 }, -1.6, 1.6, 0., d - rad * 0.92 + 16.), -0.1, 0.35, q); let pen = b.m.pen(); b.grow("pier", s, pen); } }
}

/// One building of a town, and what has happened to it since.
fn raise(b: &mut B, p: &mut Place, i: usize, lot: &Lot, shut: bool) {
    let st = p.st; let years = st.age().max(1.); let g = &mut p.g; let when = |e: Event| st.when(e).map(|y| (y - st.born) as f32 / years);
    let built = (lot.out * 0.95).min(0.98) * if i < 5 { 0.4 } else { 1. }; let seed = p.s.seed; let hit = |e: Event, part: f32, k: i32| when(e).map_or(false, |t| t > built && (hash(seed, i as i32, k, 9) % 100) < (part * 100.) as u32);
    let quarter = (lot.r[0] + lot.r[2] > 0.) as u32 * 2 + (lot.r[1] + lot.r[3] > 0.) as u32; let burnt = quarter == hash(seed, 0, 0, 8) % 4 && hit(Event::Fire, 1., 1); let hall = i == 0;
    let heirs = if hall { st.had(Event::Rule) } else { when(Event::Rule).map_or(false, |t| built > t) }; let low = if heirs { &st.heirs } else { &st.founders }; let high = if burnt && when(Event::Rule) > when(Event::Fire) { &st.heirs } else { low };
    let bricked = !hall && hit(Event::Plague, 0.28, 4);
    let ruin = match st.fate { Fate::Living => if g.yes(0.05) && !hall { 0.5 } else { 0. }, Fate::Fading => if g.yes(0.35) && !hall { g.r(0.15, 0.6) } else { 0. }, Fate::Empty => g.r(0.05, 0.6), Fate::Fallen => g.r(0.45, 0.95) }; let ruin = if !hall && hit(Event::Quake, 0.2, 5) { ruin.max(0.4) } else { ruin };
    let state = State { ruin, bricked, burnt, stained: st.had(Event::Flood) && lot.out < 0.75, robbed: hit(Event::Siege, 0.45, 2), raised: hit(Event::Boom, 0.5, 3), lived: p.lived && ruin == 0. && !bricked };
    b.as_folk(low); let pen = b.m.pen(); let u = if hall { "hall" } else { b.m.word("use", pen) }; let mut tags = vec![u]; if heirs { tags.push("heirs"); }
    let hide = (shut && !bricked && ruin < 0.5).then(|| Want { level: b.level, bench: None });
    let done = b.build(&Job { plot: lot.r, face: lot.face, rule: if hall { "hall" } else { "house" }, tags: &tags, low, high, state, party: lot.party, closed: lot.closed, seed: hash(seed, i as i32, 1, 10), hide });
    if state.lived { doorstep(b, lot, &done.doors, &tags); }
}
/// What stands about in front of a house, clear of its door.
fn doorstep(b: &mut B, lot: &Lot, doors: &[[f32; 2]], tags: &[&str]) {
    let (lo, hi) = run(&lot.r, lot.face); let s = strip(lot.face, line(&lot.r, lot.face), lo + 0.3, hi - 0.3, 0.1, 1.1); let mut g = Ground::new(s, 0., lot.face, 0.25);
    for d in doors { let u = if lot.face % 2 == 0 { d[0] } else { d[1] }; g.open.push(strip(lot.face, line(&lot.r, lot.face), u - 0.95, u + 0.95, -1., 3.)); }
    let pen = b.m.pen(); let pen = b.m.tagged(pen, tags); b.m.ground = Some(g); b.grow("doorstep", Space::over(s, 0., 2.4, lot.face), pen); b.m.ground = None;
}

/// Streets, squares and gardens.
fn ground(b: &mut B, p: &mut Place, l: &Layout, rad: f32) {
    let near = rad + 2.;
    for (r, pen, word) in &l.ways {
        for part in pieces(*r, 8.) { let c = [(part[0] + part[2]) / 2., (part[1] + part[3]) / 2.]; if c[0].hypot(c[1]) > near { continue; } b.grow(match *word { "square" => "square_floor", "quay" => "quay_floor", "lane" => "lane_floor", _ => "street_floor" }, Space::over(part, 0., 0.06, if part[2] - part[0] > part[3] - part[1] { 1 } else { 0 }), *pen); }
        if *word == "square" || *word == "quay" {
            let mut g = Ground::new(*r, 0., p.quarter, 0.4);
            for lot in &l.lots { let (lo, hi) = run(&lot.r, lot.face); let s = strip(lot.face, line(&lot.r, lot.face), lo, hi, 0., 2.); if meets(&s, r, 0.) { g.open.push(s); } }
            for (o, _, _) in &l.ways { if let Some((q, lo, hi)) = border(r, o) { g.ways.push(centre(&strip(q, line(r, q), lo, hi, -0.6, -0.4))); g.open.push(strip(q, line(r, q), lo, hi, -1.5, 0.)); } }
            b.m.ground = Some(g); b.grow(if *word == "quay" { "quay_things" } else { "square_things" }, Space::over(*r, 0., 6., p.quarter), *pen); b.m.ground = None;
        }
    }
    for (r, pen) in &l.greens { let g = Ground::new([r[0] + 0.4, r[1] + 0.4, r[2] - 0.4, r[3] - 0.4], 0., p.quarter, 0.4); b.m.ground = Some(g); b.grow("green_things", Space::over(*r, 0., 3., p.quarter), *pen); b.m.ground = None; }
}
fn centre(r: &Rect) -> [f32; 2] { [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.] }
fn pieces(r: Rect, size: f32) -> Vec<Rect> { let n = |a: f32| (a / size).round().max(1.) as usize; let (a, c) = (n(r[2] - r[0]), n(r[3] - r[1])); let (w, d) = ((r[2] - r[0]) / a as f32, (r[3] - r[1]) / c as f32); (0..a * c).map(|k| { let (i, j) = ((k % a) as f32, (k / a) as f32); [r[0] + i * w, r[1] + j * d, r[0] + (i + 1.) * w, r[1] + (j + 1.) * d] }).collect() }

/// The wall a town puts up in a hurry, open where roads and streets go through, and broken where it failed.
fn rampart(b: &mut B, w: &mut World, p: &mut Place, l: &Layout, rad: f32) {
    let look = b.m.look.clone(); let look = Style { wall: RUBBLE, wallc: mul(look.stone, 0.85), proud: look.proud.max(0.14), ..look }; let base = b.m.pen(); let pen = b.m.named(base, "town_wall"); let thick = 1.1; let high = 4.2;
    let mut runs: Vec<(usize, f32, f32, f32)> = vec![]; let [(c, a), (e, _), _] = STEPS;
    for q in 0..4 { let o = if q < 2 { rad } else { -rad }; runs.push((q, c * o, -a * rad, a * rad)); for s in [-1f32, 1.] { for (l, u0, u1) in [(e, a, e), (a, e, c)] { let (x, y) = (s * u0 * rad, s * u1 * rad); runs.push((q, l * o, x.min(y), x.max(y))); } } }
    let breach = p.g.n(runs.len()); let mut ways = b.m.number("posterns", base).round() as i32;
    for (k, (q, l0, lo, hi)) in runs.into_iter().enumerate() {
        // the parts of this stretch that somebody walks through
        let n = ((hi - lo) / 0.5) as usize; let open: Vec<bool> = (0..=n).map(|i| { let u = lo + (hi - lo) * i as f32 / n as f32; let r = strip(q, l0, u - 0.3, u + 0.3, -2., 1.); let m = centre(&r); w.path(p.s.x + m[0] as f64, p.s.z + m[1] as f64) < 1.9 || l.ways.iter().any(|(s, _, word)| *word == "street" && meets(s, &strip(q, l0, u - 0.1, u + 0.1, -9., 1.), -0.05) && { let (x, y) = run(s, q); y - x < 9. && u > x && u < y }) }).collect();
        let mut from = None; let mut spans = vec![]; for i in 0..=n + 1 { let on = open.get(i).copied(); if on == Some(false) && from.is_none() { from = Some(i); } if on != Some(false) { if let Some(f) = from.take() { let u = |i: usize| lo + (hi - lo) * i as f32 / n as f32; spans.push((u(f), u(i - 1), f == 0, i == n + 1)); } } }
        for (u0, u1, first, last) in spans {
            let (u0, u1) = (if first { lo } else { u0 }, if last { hi } else { u1 }); if u1 - u0 < 1.2 { continue; }
            let r = strip(q, l0, u0, u1, -thick, 0.); let v = if q < 2 { l0 - thick / 2. } else { l0 + thick / 2. }; let mid = (u0 + u1) / 2.; let broken = k == breach; let seed = p.s.seed;
            let stands = move |x: f32, z: f32| if broken { let u = if q % 2 == 0 { x } else { z }; let d = (u - mid).abs(); if d < 3. { 0.5 + d * 0.25 + noise(seed, u as f64 * 0.8, 3.) } else if d < 5. { d } else { f32::MAX } } else { f32::MAX };
            b.m.k.name = pen.path as usize; b.m.k.of(RUBBLE, look.wallc).span([r[0], -2., r[1]], [r[2], 0., r[3]]); let out = if q < 2 { 1. } else { -1. };
            // here and there a way through that nobody mentions, opened from inside, or by whoever knows which stones to push
            let u = p.g.r(0.25, 0.75) * (u1 - u0) + u0; let inside = strip(q, l0, u - 0.7, u + 0.7, -thick - 1.6, -thick); let way = !broken && ways > 0 && u1 - u0 > 5. && p.g.yes(0.4) && !l.lots.iter().any(|o| meets(&o.r, &inside, 0.)); let holes: Vec<Hole> = if way { ways -= 1; vec![Hole { u0: u - 0.52, u1: u + 0.52, y0: 0., y1: 2.15, blocked: false }] } else { vec![] };
            b.m.k.wall(q % 2 == 1, v, u0, u1, 0., high, thick, &look, &holes, out, &stands); b.m.k.stones(q % 2 == 1, v, u0, u1, 0., high, thick, &look, &holes, -out, &stands);
            if way { let how = if p.g.yes(0.6) { Made::Latch } else { Made::Push }; let side = if how.is_latch() { (q + 2) % 4 } else { q }; crate::places::postern(b, Space::over(strip(q, l0, u - 0.52, u + 0.52, -thick, 0.), 0., 2.15, side), how, pen); }
            if broken { let c = centre(&strip(q, l0, mid - 1., mid + 1., -3., -1.)); b.m.k.fallen(c[0], c[1], 3.5, 26, RUBBLE, look.wallc); for (x, y) in [(u0, mid - 5.), (mid + 5., u1)] { if y - x > 1. { b.grow("rampart_top", Space::over(strip(q, l0, x, y, -thick, 0.), high, 1.2, q), pen); } } } else { b.grow("rampart_top", Space::over(r, high, 1.2, q), pen); }
            for (end, u) in [(first, u0), (last, u1)] { if !end { b.grow("gate_post", Space::over(strip(q, l0, u - 0.9, u + 0.9, -thick - 0.35, 0.35), 0., high + 1.6, q), pen); } }
        }
    }
}

/// Whether a plan is sound: nothing on top of anything else. For the tests.
pub fn overlaps(rects: &[Rect]) -> usize { let mut n = 0; for (i, a) in rects.iter().enumerate() { for b in &rects[i + 1..] { if meets(a, b, -0.02) { n += 1; } } } n }
