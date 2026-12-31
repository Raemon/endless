//! What there is between one place and the next, so that nobody walks for long without coming to something. None of it is much: it is what this country's own people would
//! put by a road, or what was left standing in a field. It is also how one can tell that one is getting somewhere. Every road leads to its town, and the stones beside it
//! have a course for each leg still to go; a town, or anything great, is known by what flanks the road just before it.
use crate::grow::{Pen, Space};
use crate::kit::AIR;
use crate::noise::*;
use crate::people;
use crate::sites::{Place, B};
use crate::world::{Kind, World};

/// Where on each leg of a road something stands: about half a minute apart at a walk.
const STOPS: [f64; 2] = [0.33, 0.67];
/// The most courses a waymark has.
const MOST: usize = 6;

/// How many legs of road there are from a cell to its town.
fn legs(w: &mut World, (mut i, mut j): (i32, i32)) -> usize { for n in 0..MOST { if w.kind(i, j) == Kind::Town { return n; } let Some((a, b)) = onward(w, i, j) else { return MOST }; i += a; j += b; } MOST }
/// The way from a cell toward its town.
fn onward(w: &mut World, i: i32, j: i32) -> Option<(i32, i32)> { let t = w.domain(i, j).town; people::roads(w, i, j).find(|q| *q == ((t.0 - i).signum(), (t.1 - j).signum())) }

/// Room for something so wide on open ground near a spot, looking the way asked: nothing if it is wet, steep, on a road, or on somebody's place.
fn room(w: &mut World, p: &Place, [x, z]: [f64; 2], face: [f64; 2], size: [f32; 3]) -> Option<Space> {
    let r = size[0].max(size[2]) as f64 / 2.; let mut low = f32::MAX; let mut high = f32::MIN; for (a, c) in [(0., 0.), (-r, -r), (-r, r), (r, -r), (r, r)] { let q = w.point(x + a, z + c, 0.); if q.h < q.level + 0.4 || q.h < 1. || q.edge < 2. || w.path(x + a, z + c) < 1.9 { return None; } low = low.min(q.h); high = high.max(q.h); } if high - low > 0.35 * size[0].max(size[2]) + if size[0] < 1.5 { 0.6 } else { 0.15 } { return None; }
    let quarter = if face[0].abs() > face[1].abs() { if face[0] > 0. { 1 } else { 3 } } else if face[1] > 0. { 0 } else { 2 }; let (cx, cz) = ((x - p.s.x) as f32, (z - p.s.z) as f32); let (hw, hd) = if quarter % 2 == 0 { (size[0] / 2., size[2] / 2.) } else { (size[2] / 2., size[0] / 2.) }; let at = [cx - hw, cz - hd, cx + hw, cz + hd];
    Some(Space::over(at, low - p.s.base - 0.08, size[1], quarter))
}

/// Builds something there, with a footing that goes down as far as the ground may fall away under it.
fn set(b: &mut B, rule: &str, s: Space, pen: Pen) { let from = b.m.k.b.len(); b.grow(rule, s, pen); for q in &mut b.m.k.b[from..] { if q.p[1] - q.h[1] < s.o[1] + 0.08 && q.axis == 0 && q.solid != AIR { q.p[1] -= 0.3; q.h[1] += 0.3; } } }

/// By the roads that leave a place, and out in the open between them.
pub fn between(b: &mut B, w: &mut World, p: &Place) {
    tend(b, w, p, (p.i, p.j)); for n in ABOUT { let c = (p.i + n.0, p.j + n.1); if w.kind(c.0, c.1) == Kind::Empty && ABOUT.iter().map(|q| (c.0 - q.0, c.1 - q.1)).find(|q| w.kind(q.0, q.1) != Kind::Empty) == Some((p.i, p.j)) { tend(b, w, p, c); } }
}
/// The cells round a cell. One with water where a place would stand has nobody to see to what is on its land, so the first of these that has a place does.
const ABOUT: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
fn tend(b: &mut B, w: &mut World, p: &Place, (i, j): (i32, i32)) {
    if w.is_wild(i, j) { return; }
    let own = (i, j) == (p.i, p.j); let seed = w.site(i, j).seed; let folk = if hash(seed, 0, 0, 121).is_multiple_of(2) { &p.st.founders } else { &p.st.heirs }; b.as_folk(folk); let great = own && matches!(p.s.kind, Kind::Landmark | Kind::Sky | Kind::Shrine | Kind::Relic | Kind::Beacon | Kind::Mill);
    let links: Vec<_> = people::roads(w, i, j).collect(); let home = onward(w, i, j);
    for (k, way) in links.into_iter().enumerate() { let mut g = Rng::new(hash(seed, k as i32, 0, 122)); let next = (i + way.0, j + way.1); let is_home = Some(way) == home; let left = if is_home { legs(w, next) + 1 } else { MOST }; let to_town = w.kind(next.0, next.1) == Kind::Town;
        for (s, t) in STOPS.into_iter().enumerate() { let (at, run) = w.along(i, j, way, t + g.r(-0.05, 0.05) as f64); let beside = |side: f64, off: f64| ([at[0] - run[1] * side * off, at[1] + run[0] * side * off], [run[1] * side, -run[0] * side]); let side = if g.yes(0.5) { 1. } else { -1. };
            let near = if left <= 2 { "near" } else { "far" }; let pen = b.m.pen(); let pen = b.m.tagged(pen, if p.lived { &["lived"] } else { &[] }); let pen = b.m.tagged(pen, &[near]);
            // a pair to pass between, just outside whatever is worth coming to
            if s == 0 && great || s == 1 && to_town { let rule = if s == 0 { "place_herald" } else { "town_herald" }; for side in [-1., 1.] { let (q, face) = beside(side, 3.3); if let Some(s) = room(w, p, q, face, [1.3, 4.2, 1.3]) { set(b, rule, s, pen); } } continue; }
            // the count of what is left to go
            if s == 1 && is_home || s == 0 && left == 1 { let (q, face) = beside(side, 3.); if let Some(s) = room(w, p, q, face, [0.8, 1., 0.8]) { set(b, "way_foot", Space { h: 0.3, ..s }, pen); let mut y = 0.3; for _ in 0..left.min(MOST) { b.grow("way_course", s.part(0.08, y, 0.08, s.w - 0.16, 0.3, s.d - 0.16), pen); y += 0.33; } b.grow("way_cap", s.part(0.16, y, 0.16, s.w - 0.32, 0.4, s.d - 0.32), pen); } }
            // looks up and down the road for somewhere it will go, smaller if need be
            let mut done = false; for k in 0..14 { let along = t + if k == 0 { 0. } else { g.r(-0.13, 0.13) as f64 }; let (at, run) = w.along(i, j, way, along); let side = if k % 2 == 0 { -side } else { side }; let off = 4.4 + (k / 4) as f64; let q = [at[0] - run[1] * side * off, at[1] + run[0] * side * off]; let less = 1. - 0.045 * (k / 2) as f32;
                if let Some(s) = room(w, p, q, [run[1] * side, -run[0] * side], [4.4 * less, 3.6, 3.2 * less]) { set(b, "way_piece", s, pen); done = true; break; } }
            // on a steep road there is only room for something narrow
            for k in 0..10 { if done { break; } let along = t + g.r(-0.14, 0.14) as f64; let (at, run) = w.along(i, j, way, along); let side = if k % 2 == 0 { -side } else { side }; let off = 3. + 0.3 * k as f64; if let Some(s) = room(w, p, [at[0] - run[1] * side * off, at[1] + run[0] * side * off], [run[1] * side, -run[0] * side], [1.1, 3., 1.1]) { set(b, "way_mark", s, pen); done = true; } }
        }
    }
    // and off the roads, half way to the cells beside this one and where four of them meet; here and there it is quiet
    let c = crate::world::CELL; for (k, (x, z)) in [(0.5, 0.5), (0.5, 0.), (0., 0.5)].into_iter().enumerate() { let mut g = Rng::new(hash(seed, k as i32, 1, 123)); if g.yes(0.12) { continue; }
        for _ in 0..12 { let at = [(i as f64 + x + g.r(-0.13, 0.13) as f64) * c, (j as f64 + z + g.r(-0.13, 0.13) as f64) * c]; let face = [[0., 1.], [1., 0.], [0., -1.], [-1., 0.]][g.n(4)]; if w.path(at[0], at[1]) < 13. { continue; } if let Some(s) = room(w, p, at, face, [5., 4.8, 5.]) { let pen = b.m.pen(); set(b, "wild_piece", s, pen); break; } } }
}

/// A cell nobody had any other use for.
pub fn stop(b: &mut B, w: &mut World, p: &Place) {
    b.as_folk(&p.st.founders); let by_road = w.path(p.s.x, p.s.z) < 9.; let pen = b.m.pen(); let mut tags = vec![if by_road { "by_road" } else { "apart" }]; if p.lived { tags.push("lived"); } let pen = b.m.tagged(pen, &tags); b.grow("wayside", Space::on(0., 0., 5., 0., 5., p.quarter), pen);
}
