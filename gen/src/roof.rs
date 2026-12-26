//! Every roof is a curve carried round or along a rectangle. The curve is a run of `leg`s, each with a slope and a share of the way to
//! the middle, with a `lift` between them where the roof breaks and starts again.
use crate::grow::{Call, Maker, Pen, Space};
use crate::kit::*;
use crate::mesh::mul;
use crate::noise::mix;
use crate::people::*;

/// What the roof meets on a side: nothing, a wall it stops against, or another roof as high, which it runs into.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edge { Free, Flush, Into }
/// A stretch of the curve: how far in it starts and ends, and how high.
#[derive(Clone, Copy)]
struct Leg { s0: f32, s1: f32, y0: f32, y1: f32, wall: bool }
#[derive(Default, Clone)]
pub struct Shape { legs: Vec<(f32, f32)>, eave: f32, hip: f32, tile: f32, steps: bool, shed: bool, dome: bool, pub terrace: bool, gable_steps: f32, dormers: usize, /** cloth over poles */ sheet: bool }

impl Shape {
    pub fn read(calls: &[Call]) -> Shape {
        let mut s = Shape { tile: 0.42, ..Default::default() };
        for c in calls { let a = c.args; match c.word { "leg" => s.legs.push((a[0], a[1])), "lift" => s.legs.push((-a[0], 0.)), "eave" => s.eave = a[0], "hip" => s.hip = a[0], "tiles" => s.tile = a[0], "steps" => s.steps = true, "shed" => s.shed = true, "dome" => s.dome = true, "terrace" => s.terrace = true, "sheet" => s.sheet = true, "gable_steps" => s.gable_steps = a[0], "dormers" => s.dormers = a[0] as usize, _ => {} } }
        if s.legs.is_empty() { s.legs.push((0.6, 1.)); }
        s
    }
    /// The curve over a run of `half` metres, no higher than `most`.
    fn legs(&self, half: f32, most: f32) -> Vec<Leg> {
        let sum: f32 = self.legs.iter().map(|l| l.1).sum::<f32>().max(0.01); let rise: f32 = self.legs.iter().map(|l| if l.0 < 0. { -l.0 } else { l.0 * l.1 / sum * half }).sum(); let k = (most / rise.max(0.01)).min(1.);
        let (mut s, mut y) = (0., 0.); let mut v = vec![];
        for &(slope, share) in &self.legs {
            if slope < 0. { v.push(Leg { s0: s, s1: s, y0: y, y1: y - slope * k, wall: true }); y -= slope * k; s = (s - self.eave * 0.8).max(0.); continue; }
            let run = share / sum * half; let run = run.min(half - s); v.push(Leg { s0: s, s1: s + run, y0: y, y1: y + run * slope * k, wall: false }); s += run; y += run * slope * k;
        }
        if let Some(l) = v.last_mut() { if !l.wall { l.s1 = half; } }
        v
    }
}

/// Where a roof goes: its walls, how high it starts and may rise, which way the building faces, and what it meets on each side (+z, +x, -z, -x).
pub struct Site { pub r: [f32; 4], pub y: f32, pub most: f32, pub q: usize, pub edges: [Edge; 4], pub gable_front: bool }

/// The roof of something small, over the space it is given.
pub fn small(m: &mut Maker, at: Space, pen: Pen) {
    let pen = m.tagged(pen, &["small"]); let shape = Shape::read(&m.asks("roofing", at, pen)); let back = (at.q + 2) % 4;
    let mut edges = [Edge::Free; 4]; if pen.tags & m.g.tag("joined") != 0 { edges[back] = Edge::Flush; }
    cover(m, pen, &shape, Site { r: at.rect(), y: at.o[1], most: at.w.max(at.d) * 1.1, q: at.q, edges, gable_front: true });
}

/// Lays a roof. Gives the height of its top.
pub fn cover(m: &mut Maker, pen: Pen, shape: &Shape, at: Site) -> f32 {
    if shape.sheet { return cloth(m, pen, shape, &at); }
    let pen = m.named(pen, "roof");
    if shape.terrace { return terrace(m, pen, &at); }
    if shape.dome && !shape.shed { return domes(m, pen, shape, &at); }
    if shape.shed { return shed(m, pen, shape, at); }
    ridged(m, pen, shape, at)
}

fn terrace(m: &mut Maker, pen: Pen, at: &Site) -> f32 {
    for q in 0..4 { if at.edges[q] == Edge::Free { let s = Space::over(at.r, at.y, 1.1, q); let e = |k: usize| if q % 2 == 1 && at.edges[(q + k) % 4] == Edge::Free { 0.3 } else { 0. }; let (l, r) = (e(3), e(1)); m.grow("parapet", s.part(l, 0., s.d - 0.3, s.w - l - r, 1.1, 0.3), pen); } }
    at.y
}

fn domes(m: &mut Maker, pen: Pen, shape: &Shape, at: &Site) -> f32 {
    let s = Space::over(at.r, at.y, 0., 0); let n = (s.w.max(s.d) / s.w.min(s.d)).round().max(1.) as usize; let wide = s.w > s.d; let mut top = at.y;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32; let c = if wide { s.at(s.w * t, 0., s.d / 2.) } else { s.at(s.w / 2., 0., s.d * t) };
        let half = (if wide { (s.w / n as f32).min(s.d) } else { (s.d / n as f32).min(s.w) }) / 2. + shape.eave * 0.3; let p = m.named(pen, "dome");
        for l in shape.legs(half, at.most) {
            let k = (((l.y1 - l.y0) / 0.42).max((l.s1 - l.s0) / 0.42).ceil() as usize).max(1);
            for j in 0..k { let f = |t: f32| (half - mix(l.s0, l.s1, t), at.y + mix(l.y0, l.y1, t)); let ((r0, y0), (r1, y1)) = (f(j as f32 / k as f32), f((j + 1) as f32 / k as f32)); let r = (r0 + r1) / 2.; if r < 0.05 || y1 - y0 < 0.02 { continue; }
                covering(m, p, l.wall, c[0], c[2]); for a in [0., 0.7854] { m.k.stand(c[0], y0, c[2], r, y1 - y0, r); if a > 0. { m.k.how(AIR).turn(0, a); } } top = top.max(y1); }
        }
        m.grow("finial", Space { o: [c[0] - 0.2, top, c[2] - 0.2], q: 0, w: 0.4, h: 1.4, d: 0.4 }, pen);
    }
    top
}

/// Cloth over poles: strips sewn side by side, hanging a little between the ridge and the ground, with ropes to pegs. With `shed` it is one slope, held up in front.
fn cloth(m: &mut Maker, pen: Pen, shape: &Shape, at: &Site) -> f32 {
    let pen = m.named(pen, "tent"); let dull = [0.4, 0.35, 0.26]; let look = m.look.clone(); let (dye, other) = (mul(crate::mesh::lerp(look.paint, dull, 0.62), 0.9), mul(crate::mesh::lerp(look.second, dull, 0.7), 0.95)); let plain = mul(dull, 1.15);
    let f = Space::over(at.r, at.y, 0., at.q); let q = if shape.shed || f.d >= f.w { at.q } else { (at.q + 1) % 4 }; let s = Space::over(at.r, at.y, 0., q); // the ridge runs from front to back, or across a lean-to
    let rise = shape.legs.first().map_or(1.4, |l| l.0); let run = if shape.shed { s.d - 0.3 } else { s.w / 2. }; let top = (run * rise).clamp(1.4, 2.3); let long = if shape.shed { s.w } else { s.d }; let n = (long / 0.42).round().max(3.) as usize; let each = long / n as f32; let sag = m.k.g.r(0.08, 0.2); let way = m.k.g.n(3);
    let wood = |m: &mut Maker, a: [f32; 3], b: [f32; 3], r: f32| { m.k.of(WOOD, look.wood).how(AIR); m.k.name = pen.path as usize; m.k.beam(a, b, r); }; let rope = |m: &mut Maker, a: [f32; 3], b: [f32; 3]| { m.k.of(CLOTH, mul(dull, 0.8)).how(AIR); m.k.name = pen.path as usize; m.k.beam(a, b, 0.012); };
    for side in if shape.shed { vec![0usize] } else { vec![1, 3] } {
        // a slope seen from outside: `u` along it, `o` out from under the ridge
        let spot = |u: f32, o: f32, y: f32| if shape.shed { s.at(u, y, s.d - 0.3 - o) } else if side == 1 { s.at(s.w / 2. + o, y, u) } else { s.at(s.w / 2. - o, y, u) }; let deep = (if shape.shed { s.q } else { s.q + 1 }) % 2 == 0;
        for i in 0..n {
            if m.k.g.yes(shape.eave * 0.3) { continue; } let c = match way { 0 if i % 2 == 0 => plain, 1 if i % 4 == 0 => other, _ => dye }; let c = if m.k.g.yes(0.1) { [other, plain, mul(dye, 0.7)][m.k.g.n(3)] } else { c }; let c = mul(c, m.k.g.r(0.86, 1.08)); let low = m.k.g.r(0., 0.14); let hang = sag * (0.6 + 0.8 * ((i as f32 + 0.5) / n as f32 * std::f32::consts::PI).sin());
            for j in 0..4 { let p = |t: f32| (t * run, top * (1. - t) + low * t - hang * 4. * t * (1. - t)); let ((o0, y0), (o1, y1)) = (p(j as f32 / 4.), p((j + 1) as f32 / 4.)); let (a, b) = (spot((i as f32 + 0.5) * each, o0, y0), spot((i as f32 + 0.5) * each, o1, y1)); let mid = crate::mesh::lerp(a, b, 0.5); let flat = (b[0] - a[0]) + (b[2] - a[2]); let l = flat.abs().hypot(y1 - y0) / 2. + 0.03; let ang = (y0 - y1).atan2(flat.abs());
                let h = if deep { [each / 2. + 0.01, 0.012, l] } else { [l, 0.012, each / 2. + 0.01] }; m.k.of(CLOTH, c).how(if j == 3 { AIR } else { HAND }); m.k.name = pen.path as usize; m.k.span([mid[0] - h[0], mid[1] - h[1], mid[2] - h[2]], [mid[0] + h[0], mid[1] + h[1], mid[2] + h[2]]); let down = if flat > 0. { 1. } else { -1. }; m.k.turn(if deep { 1 } else { 2 }, if deep { ang * down } else { -ang * down }); }
        }
        for u in [0.05, long - 0.05] { let (a, b) = (spot(u, 0., top + 0.12), spot(u, run + 0.05, 0.)); if !shape.shed { wood(m, a, b, 0.035); } let e = spot(u, run + 0.8, 0.02); if !shape.shed { rope(m, spot(u, run * 0.45, top * 0.6), e); } m.k.of(WOOD, look.wood).how(AIR).stand(e[0], -0.05, e[2], 0.025, 0.22, 0.025); }
    }
    let ridge = |u: f32| if shape.shed { s.at(u, top, s.d - 0.3) } else { s.at(s.w / 2., top, u) }; wood(m, ridge(-0.2), ridge(long + 0.2), 0.04);
    if shape.shed { for u in [0.1, long - 0.1] { let p = ridge(u); wood(m, [p[0], at.y, p[2]], [p[0], p[1] + 0.15, p[2]], 0.04); let e = s.at(u, 0.02, s.d + 0.8); rope(m, p, e); } }
    else { // the back is closed, and one half of the front
        for (z, halves) in [(0.03, [true, true]), (long - 0.03, [true, false])] { for j in 0..5 { let t = (j as f32 + 0.5) / 5.; let w = run * (1. - t); for (k, on) in halves.iter().enumerate() { if *on && w > 0.1 { let x = s.w / 2. + if k == 0 { -w } else { 0. }; m.k.of(CLOTH, mul(plain, 0.8 + 0.06 * j as f32)).how(AIR); m.k.name = pen.path as usize; m.k.span(s.at(x, top * j as f32 / 5., z - 0.01), s.at(x + w, top * (j + 1) as f32 / 5., z + 0.01)); } } } }
    }
    at.y + top
}

/// Readies the kit with what the roof is covered in.
fn covering(m: &mut Maker, pen: Pen, wall: bool, x: f32, z: f32) -> bool {
    let k = m.k.g.r(0.87, 1.1) * pen.tone; let (mat, c) = if wall { (m.look.wall, m.look.wallc) } else { (m.look.roofm, m.look.roofc) }; m.k.of(mat, mul(c, k)); m.k.name = pen.path as usize;
    m.decay.ruin <= 0. || m.decay.stands(x, z) > m.decay.tall
}

/// How wide a stretch of a ruined roof falls or stays as one.
const CELL: f32 = 1.4;
/// Whether everything under a stretch of roof still stands, from its wall up to `s` metres in.
fn hangs(m: &Maker, p: &Space, u: f32, s: f32) -> bool { let u = u.clamp(0.1, (p.w - 0.1).max(0.1)); (0..=(s.max(0.) / 0.4) as usize + 1).all(|k| { let c = p.at(u, 0., -(k as f32 * 0.4).min(s.max(0.1))); m.decay.stands(c[0], c[2]) > m.decay.tall }) }

/// One row of tiles or stones over the wall `p`, from u0 to u1 along it and s0 to s1 in from it, rising from y0 to y1.
fn row(m: &mut Maker, pen: Pen, p: &Space, (u0, u1): (f32, f32), l: Leg, steps: bool) {
    if u1 - u0 < 0.05 { return; }
    let ruined = m.decay.ruin > 0.; let thick = match m.look.roofm { THATCH => 0.17, STONE => 0.075, _ => 0.05 }; let (run, rise) = (l.s1 - l.s0, l.y1 - l.y0); let slope = rise.atan2(run); let len = run.hypot(rise) * 0.56;
    // in a ruin the same stretches fall in every row, so that whatever is left still reaches down to its wall
    let (from, to) = if ruined { ((u0 / CELL).floor() as i32, (u1 / CELL).ceil() as i32) } else { (0, 1) };
    for i in from..to {
        let (a, b) = if ruined { (u0.max(i as f32 * CELL), u1.min((i + 1) as f32 * CELL)) } else { (u0, u1) }; let w = b - a; if w < if ruined { 0.4 } else { 0.05 } { continue; }
        let sm = (l.s0 + l.s1) / 2.; let c = p.at(a + w / 2., (l.y0 + l.y1) / 2., -sm); if ruined && !hangs(m, p, (i as f32 + 0.5) * CELL, l.s1) { continue; }
        covering(m, pen, false, c[0], c[2]);
        let deep = p.q % 2 == 0; // the slope runs along z
        if steps { let e = p.at(a, l.y0 - 0.12, -l.s0 + 0.04); let f = p.at(a + w, l.y1 + 0.02, -l.s1 - 0.1); m.k.span(e, f); continue; }
        let h = if deep { [w / 2., thick, len] } else { [len, thick, w / 2.] }; let c = [c[0], c[1] + thick * 0.4, c[2]];
        m.k.span([c[0] - h[0], c[1] - h[1], c[2] - h[2]], [c[0] + h[0], c[1] + h[1], c[2] + h[2]]);
        let ang = if p.q == 0 || p.q == 3 { slope } else { -slope }; m.k.turn(if deep { 1 } else { 2 }, ang);
    }
}

/// The plane of a roof that goes up from side `q`. `ends` says where its rows start and stop, for each distance in.
fn plane(m: &mut Maker, pen: Pen, shape: &Shape, legs: &[Leg], at: &Site, q: usize, ends: &dyn Fn(f32) -> (f32, f32)) {
    let p = Space::over(at.r, at.y, 0., q).side(0);
    let first = legs[0]; let slope = (first.y1 - first.y0) / (first.s1 - first.s0).max(0.01); let eave = if at.edges[q] == Edge::Free { shape.eave } else { 0. };
    let mut all = vec![]; if eave > 0.05 { all.push(Leg { s0: -eave, s1: 0., y0: -eave * slope, y1: 0., wall: false }); }
    all.extend(legs);
    for l in all {
        if l.wall { let x = l.s0; let (a, b) = ends(x); if b - a > 0.2 { let c = p.at((a + b) / 2., 0., -x); if (m.decay.ruin <= 0. || [0.1, 0.35, 0.6, 0.9].iter().all(|t| hangs(m, &p, mix(a, b, *t), x))) && covering(m, pen, true, c[0], c[2]) { m.k.span(p.at(a, l.y0 - 0.3, -x), p.at(b, l.y1, -x - 0.25)); } } continue; }
        let n = ((l.s1 - l.s0) / shape.tile).ceil().max(1.) as usize;
        for i in 0..n {
            let f = |k: usize| { let t = k as f32 / n as f32; (mix(l.s0, l.s1, t), mix(l.y0, l.y1, t)) }; let ((s0, y0), (s1, y1)) = (f(i), f(i + 1));
            row(m, pen, &p, ends((s0 + s1) / 2.), Leg { s0, s1, y0, y1, wall: false }, shape.steps);
        }
    }
}

/// The end wall under a roof, up to the curve.
fn gable(m: &mut Maker, pen: Pen, shape: &Shape, legs: &[Leg], at: &Site, q: usize, half: f32, upto: f32, one: Option<bool>) {
    let face = Space::over(at.r, at.y, 0., q).side(0); let pen = m.named(pen, "gable"); let stepped = shape.gable_steps > 0.;
    let top = legs.iter().filter(|l| l.s0 < upto).map(|l| if l.s1 <= upto { l.y1 } else { mix(l.y0, l.y1, (upto - l.s0) / (l.s1 - l.s0)) }).fold(0., f32::max); if top < 0.15 { return; }
    let inward = |y: f32| legs.iter().find(|l| y < l.y1 - 1e-4).map_or(half, |l| if l.wall { l.s0 } else { mix(l.s0, l.s1, ((y - l.y0) / (l.y1 - l.y0).max(0.01)).clamp(0., 1.)) });
    // one-sided: true when the low edge is on the left
    let across = |s: f32| match one { None => (s, face.w - s), Some(true) => (s, face.w), Some(false) => (0., face.w - s) };
    let mut whole = true; let n = (top / if stepped { shape.gable_steps } else { 0.55 }).ceil().max(1.) as usize; let h = top / n as f32;
    for i in 0..n {
        let y = i as f32 * h; let (a, b) = across(if stepped { inward(y) - 0.05 } else { inward(y + h - 0.01) }); if b - a < 0.12 { continue; }
        let c = face.at((a + b) / 2., 0., 0.); if m.decay.ruin > 0. && m.decay.stands(c[0], c[2]) < at.y + y + h { whole = false; break; }
        covering(m, pen, true, 0., 0.); if m.look.wall == PLASTER && m.look.frame { m.k.mat = PLASTER; }
        if stepped { m.k.span(face.at(a, y, 0.02), face.at(b, y + h + 0.25, -0.42)); let t = m.named(pen, "step"); for e in if b - a > 1.2 { vec![(a - 0.06, a + 0.5), (b - 0.5, b + 0.06)] } else { vec![(a - 0.06, b + 0.06)] } { m.block(Space { h: 0.1, w: e.1 - e.0, d: 0.56, ..face.part(e.0, y + h + 0.25, -0.48, 0., 0., 0.) }, Pen { paint: 1, ..t }); } }
        else { m.k.span(face.at(a, y, 0.), face.at(b, y + h, -0.3)); }
    }
    if !whole { return; }
    if !stepped { for l in legs { if !l.wall && l.s0 < upto - 0.05 { let s1 = l.s1.min(upto); let y1 = mix(l.y0, l.y1, (s1 - l.s0) / (l.s1 - l.s0)); let sides: &[f32] = match one { None => &[1., -1.], Some(true) => &[1.], Some(false) => &[-1.] }; for &e in sides { rake(m, pen, &face, e, (l.s0, l.y0), (s1, y1)); } } } }
    let ornament = Space { d: 0., ..face.part(face.w * 0.25, 0.25, 0.012, face.w * 0.5, top * 0.62 - 0.1, 0.) }; if one.is_none() && ornament.h > 0.5 { m.grow("gable_face", ornament, pen); }
}
/// A strip of wall that follows the slope, hiding the steps of the courses under it.
fn rake(m: &mut Maker, pen: Pen, face: &Space, e: f32, (s0, y0): (f32, f32), (s1, y1): (f32, f32)) {
    let (run, rise) = (s1 - s0, y1 - y0); let len = run.hypot(rise) / 2. + 0.04; let slope = rise.atan2(run); let u = |s: f32| if e > 0. { s } else { face.w - s }; let thick = 0.21;
    let c = face.at(u((s0 + s1) / 2.) + e * slope.sin() * thick * 0.9, (y0 + y1) / 2. - slope.cos() * thick * 0.9, -0.14); if !m.brush(Space { o: [c[0], c[1] - 0.5, c[2]], w: 0., h: 0., d: 0., ..*face }, Pen { paint: if m.look.frame { 23 } else { 1 }, solid: AIR, ..pen }) { return; }
    let z = face.q % 2 == 1; let h = if z { [0.17, thick, len] } else { [len, thick, 0.17] };
    m.k.span([c[0] - h[0], c[1] - h[1], c[2] - h[2]], [c[0] + h[0], c[1] + h[1], c[2] + h[2]]); let way = if face.q < 2 { e } else { -e }; m.k.turn(if z { 1 } else { 2 }, slope * way);
}

fn shed(m: &mut Maker, pen: Pen, shape: &Shape, at: Site) -> f32 {
    let s = Space::over(at.r, at.y, 0., at.q); let legs = shape.legs(s.d, at.most); let q = at.q; let over = |k: usize| if at.edges[(q + k) % 4] == Edge::Free { shape.eave * 0.6 } else { 0. };
    let (right, left) = (over(1), over(3)); let top = legs.iter().map(|l| l.y1).fold(0., f32::max);
    plane(m, pen, shape, &legs, &at, q, &|_| (-left, s.w + right));
    for (k, low_left) in [(1, true), (3, false)] { gable(m, pen, shape, &legs, &at, (q + k) % 4, s.d, s.d, Some(low_left)); }
    if at.edges[(q + 2) % 4] == Edge::Free && top > 0.2 && m.decay.ruin <= 0. { covering(m, pen, true, 0., 0.); m.k.span(s.at(0.3, 0., 0.004), s.at(s.w - 0.3, top - 0.02, 0.25)); }
    at.y + top
}

fn ridged(m: &mut Maker, pen: Pen, shape: &Shape, at: Site) -> f32 {
    let f = Space::over(at.r, at.y, 0., at.q); let long = f.w.max(f.d) / f.w.min(f.d); let front = if long > 1.3 || shape.hip > 0.5 { f.d > f.w } else { at.gable_front }; // whether its gables face the front
    let q = if front { (at.q + 1) % 4 } else { at.q }; let s = Space::over(at.r, at.y, 0., q); let half = s.d / 2.; let legs = shape.legs(half, at.most); let top = legs.iter().map(|l| l.y1).fold(0., f32::max);
    let hip = shape.hip.clamp(0., 1.); let verge = if shape.gable_steps > 0. { 0. } else { shape.eave * 0.55 };
    // how far in from an end of the ridge a row starts
    let end = |edge: Edge, i: f32| match edge { Edge::Flush => 0., Edge::Into => -i.max(0.), Edge::Free if hip > 0.98 => i, Edge::Free => { let from = (1. - hip) * half; if i > from { i - from } else { -verge } } };
    for (k, qq) in [(0, q), (2, (q + 2) % 4)] {
        let (l, r) = if k == 0 { (at.edges[(q + 3) % 4], at.edges[(q + 1) % 4]) } else { (at.edges[(q + 1) % 4], at.edges[(q + 3) % 4]) };
        plane(m, pen, shape, &legs, &at, qq, &|i| (end(l, i), s.w - end(r, i)));
    }
    for qq in [(q + 1) % 4, (q + 3) % 4] {
        let e = at.edges[qq]; if e == Edge::Into { continue; }
        let from = if e == Edge::Free { (1. - hip) * half } else { half };
        if e == Edge::Free && hip > 0. { let back = if hip > 0.98 { 0. } else { from }; let shifted: Vec<Leg> = legs.iter().filter(|l| l.s1 > back + 0.01).map(|l| { let s0 = l.s0.max(back); let y0 = if l.wall { l.y0 } else { mix(l.y0, l.y1, (s0 - l.s0) / (l.s1 - l.s0)) }; Leg { s0: s0 - back, s1: l.s1 - back, y0, ..*l } }).collect();
            if !shifted.is_empty() { plane(m, pen, &Shape { eave: if back > 0. { shape.eave * 0.4 } else { shape.eave }, ..shape.clone() }, &shifted, &at, qq, &|i| (i + back, s.d - i - back)); } }
        if hip < 0.98 || e == Edge::Flush { gable(m, pen, shape, &legs, &at, qq, half, from, None); }
    }
    let (a, b) = { let i = |e: Edge| match e { Edge::Free if hip > 0. => hip * half, Edge::Free => -verge, Edge::Into => -half, Edge::Flush => 0. }; (i(at.edges[(q + 3) % 4]), s.w - i(at.edges[(q + 1) % 4])) };
    let ridge = s.part(a, top + 0.02, half - 0.15, (b - a).max(0.), 0.6, 0.3); let mid = ridge.middle();
    if m.decay.ruin <= 0. || [0.05, 0.3, 0.5, 0.7, 0.95].iter().all(|t| hangs(m, &s, mix(a, b, *t), s.d)) { if ridge.w > 0.6 { m.grow("ridge", ridge, pen); } else { m.grow("finial", Space { o: [mid[0] - 0.2, mid[1], mid[2] - 0.2], q: 0, w: 0.4, h: 1.2, d: 0.4 }, pen); } }
    if shape.dormers > 0 && m.decay.ruin <= 0. && s.w > 3.4 { dormers(m, pen, shape, &legs, &at, q, half); }
    at.y + top
}

/// Little houses on the slopes, roofed by the same rules.
fn dormers(m: &mut Maker, pen: Pen, shape: &Shape, legs: &[Leg], at: &Site, q: usize, half: f32) {
    let height = |s: f32| legs.iter().find(|l| !l.wall && s < l.s1).map_or(0., |l| mix(l.y0, l.y1, ((s - l.s0) / (l.s1 - l.s0)).clamp(0., 1.))); let s0 = half * 0.22; let h = 1.15; let Some(s1) = (1..20).map(|i| s0 + i as f32 * 0.05 * (half - s0)).find(|s| height(*s) > height(s0) + h) else { return };
    let pen = m.named(m.tagged(pen, &["small", "joined"]), "dormer"); let small = Shape::read(&m.asks("dormer_roof", Space::over(at.r, at.y, 0., q), pen));
    for qq in [q, (q + 2) % 4] {
        if at.edges[qq] != Edge::Free { continue; }
        let s = Space::over(at.r, at.y, 0., qq); let n = shape.dormers.min((s.w / 2.4) as usize).max(1);
        for i in 0..n {
            let u = s.w * (i as f32 + 0.5) / n as f32; let b = s.part(u - 0.55, height(s0) - 0.1, s.d - s1, 1.1, h + 0.1, s1 - s0);
            m.block(b, pen); m.grow("dormer_face", b.side(0), pen);
            let mut edges = [Edge::Free; 4]; edges[(qq + 2) % 4] = Edge::Flush; cover(m, pen, &small, Site { r: b.rect(), y: b.o[1] + b.h, most: 0.9, q: qq, edges, gable_front: true });
        }
    }
}
