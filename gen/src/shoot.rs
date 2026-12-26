//! Growing. One rule: a shoot goes on for a while, bending as weight and light tell it, and bears shoots of the next order along its sides.
//! A `Plan` is the numbers that rule is given; `flora.rs` decides them. Also the mesh all this ends up in.
use crate::habit::numbers;
use crate::mesh::*;
use crate::noise::*;
use crate::spray;
use std::f32::consts::{PI, TAU};

numbers! { /// The shape of a kind of plant. Lengths are shares of its height, angles are from the line of the parent.
Plan {
    tall, girth, taper, flare, swell, bend, wind, coil, turns, stems, splay, roots, // the stem: how it thins, swells, leans, wanders, winds, how many there are
    clear, lead, limbs, whorl, turn, open, close, reach, low, high, rise, sag, kink, // limbs: from where to where, how many, how set, and the outline they fill
    boughs, bough_open, bough, flat, twigs, // shoots off the limbs, and off those
    cards, card, spread, hang, sweep, puff, curtain, // sprays at the ends, in a clump `puff` across that way and that, and twigs that hang from it as long as `curtain`; or with `sweep` as long as the limb and all along it
} }

/// What a shoot ends in.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tip { Spray, Frond, Cap, Lantern, Clump, Nothing }

/// Twenty numbers to a vertex: place, normal, picture (u below 0 is a solid: -1 stone, else round and along bark), leaf colour and flutter, flower or
/// bark-dust colour and glow (for a solid, kind of bark, or glow from 0.5), then the limb it belongs to: where that joins, and which it is, 0 for none.
pub struct Green { pub v: Vec<f32>, pub i: Vec<u32>, pub c: V3, pub d: V3, pub k: f32, pub mid: V3, pub squash: f32, pub limb: (V3, f32), /** what share of the leaves to make, and how many have been asked for */ pub share: f32, pub cards: u32 }
impl Default for Green { fn default() -> Self { Green { v: vec![], i: vec![], c: [1.; 3], d: [0.12, 0.16, 0.05], k: 0., mid: [0., 1., 0.], squash: 1., limb: ([0.; 3], 0.), share: 1., cards: 0 } } }
pub const SIZE: usize = 20;
impl Green {
    pub fn count(&self) -> u32 { (self.v.len() / SIZE) as u32 }
    pub fn put(&mut self, p: V3, n: V3, u: f32, v: f32, sway: f32) { let (c, d, (q, id)) = (self.c, self.d, self.limb); self.v.extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], u, v, c[0], c[1], c[2], sway, d[0], d[1], d[2], self.k, q[0], q[1], q[2], id]); }
    /// Normals fan out from the middle of the crown, so many cards read as one soft mass.
    fn soft(&self, p: V3) -> V3 { let d = sub(p, self.mid); norm([d[0], d[1] * self.squash + 0.15, d[2]]) }
    /// A picture on a strip along a line of points, `side` half its width. Where only a share are made, those are larger, so a crown is as full and of the same shape.
    pub fn strip(&mut self, line: &[V3], side: &[V3], rect: [f32; 4], flip: bool, sway: f32) {
        self.cards += 1; if (self.cards as f32 * 0.618_034).fract() >= self.share { return; } let wide = self.share.powf(-0.42); let line: Vec<V3> = line.iter().map(|p| lerp(line[0], *p, wide)).collect();
        let rect = spray::card(rect); let (o, n) = (self.count(), line.len()); let (u0, u1) = if flip { (rect[2], rect[0]) } else { (rect[0], rect[2]) }; let c = self.c;
        for k in 0..n { let t = k as f32 / (n - 1) as f32; let v = mix(rect[1], rect[3], t); self.c = mul(c, mix(0.82, 1.08, t)); for (e, u) in [(-1., u0), (1., u1)] { let p = add(line[k], mul(side[k], e * wide)); let q = self.soft(p); self.put(p, q, u, v, sway * mix(0.6, 1.2, t)); } }
        self.c = c; for k in 0..n as u32 - 1 { let a = o + k * 2; self.i.extend_from_slice(&[a, a + 1, a + 3, a, a + 3, a + 2]); }
    }
    /// A round limb through points. The bark goes round a whole number of times, and along by the metre.
    pub fn tube(&mut self, pts: &[V3], rad: &[f32], n: usize, sway: f32) {
        let n = if self.share < 0.6 { if rad[0] < 0.035 { return; } (n * 2 / 3).max(3) } else { n };
        let o = self.count(); let mut d = norm(sub(pts[1], pts[0])); let mut u = norm(cross(d, if d[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 0., 1.] })); let big = rad.iter().copied().fold(0., f32::max); let round = (big * TAU / 0.9).round().clamp(1., 14.); let mut along = 0.;
        for k in 0..pts.len() {
            if k > 0 { along += len(sub(pts[k], pts[k - 1])); } d = norm(sub(pts[(k + 1).min(pts.len() - 1)], pts[k.saturating_sub(1)])); u = norm(sub(u, mul(d, u[0] * d[0] + u[1] * d[1] + u[2] * d[2]))); let w = cross(d, u);
            for j in 0..=n { let (s, c) = (j as f32 / n as f32 * TAU).sin_cos(); let q = add(mul(u, c), mul(w, s)); self.put(add(pts[k], mul(q, rad[k])), q, -(0.04 + 0.05 * round * j as f32 / n as f32), along / 32., sway * 0.03 * pts[k][1].max(0.)); }
        }
        let m = n as u32 + 1; for k in 0..pts.len() as u32 - 1 { for j in 0..n as u32 { let a = o + k * m + j; self.i.extend_from_slice(&[a, a + 1, a + m + 1, a, a + m + 1, a + m]); } }
    }
    /// A solid turned about a line up from `at`: pairs of radius and height.
    pub fn turned(&mut self, at: V3, up: V3, prof: &[(f32, f32)], n: usize, sway: f32) {
        let n = if self.share < 0.6 { (n * 2 / 3).max(5) } else { n };
        let o = self.count(); let u = norm(cross(up, if up[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 0., 1.] })); let w = cross(up, u); let last = prof.len() - 1;
        for k in 0..=last { let (a, b) = (prof[k.saturating_sub(1)], prof[(k + 1).min(last)]); let (dr, dy) = (b.0 - a.0, b.1 - a.1); let l = dr.hypot(dy).max(1e-5);
            for j in 0..=n { let (s, c) = (j as f32 / n as f32 * TAU).sin_cos(); let q = add(mul(u, c), mul(w, s)); let nn = norm(add(mul(q, dy / l), mul(up, -dr / l))); self.put(add(at, add(mul(q, prof[k].0), mul(up, prof[k].1))), nn, -(0.04 + 0.1 * j as f32 / n as f32), prof[k].1 / 32., sway); } }
        let m = n as u32 + 1; for k in 0..last as u32 { for j in 0..n as u32 { let a = o + k * m + j; self.i.extend_from_slice(&[a, a + m + 1, a + 1, a, a + m, a + m + 1]); } }
    }
    pub fn tris(&self) -> usize { self.i.len() / 3 }
}

pub fn any(g: &mut Rng) -> V3 { let (z, a) = (g.r(-1., 1.), g.r(0., TAU)); let r = (1. - z * z).sqrt(); [r * a.cos(), z, r * a.sin()] }
/// `d`, tipped by `open` towards the side `s`.
fn tipped(d: V3, s: V3, open: f32) -> V3 { norm(add(mul(d, open.cos()), mul(s, open.sin()))) }
fn level(d: V3) -> V3 { norm(add(cross(d, [0., 1., 0.]), [1e-4, 0., 0.])) }

/// The colours of a kind, and what it carries.
pub struct Dress { pub leaf: V3, pub leaf2: V3, pub bark: V3, pub flower: V3, pub barks: f32, pub tip: Tip, pub glow: f32, /** how much blossom, 0 to 1 */ pub blossom: f32 }

/// Fewer limbs, and fewer sprays on each, for a kind that would have too many to draw.
fn within(mut p: Plan, tip: Tip) -> Plan {
    let last = |p: &Plan| match tip { Tip::Frond => p.cards * 8., Tip::Cap => 132., Tip::Lantern => 62. + p.cards * 4., _ if p.sweep >= 0.5 => p.cards * 4., _ => p.cards * 2.2 + 5. }; let cost = |p: &Plan| p.stems.max(1.) * (110. + p.limbs * (if p.sweep >= 0.5 { 4. } else { 18. } + if p.boughs >= 0.5 { (p.boughs + 1.) * (last(p) + 2.) } else { last(p) }));
    for _ in 0..40 { if cost(&p) < 1450. { break; } p.limbs = (p.limbs * 0.93).max(p.limbs.min(3.)); p.cards = if tip == Tip::Frond { (p.cards * 0.97).max(p.cards.min(12.)) } else { (p.cards * 0.95).max(p.cards.min(2.6)) }; p.boughs *= if tip == Tip::Frond { 0.85 } else { 0.97 }; if p.stems > 1. { p.stems = (p.stems * 0.95).max(2.); } }
    if tip == Tip::Spray && p.sweep < 0.5 && p.puff > 0. { // few or small sprays in a wide crown would each be seen for what it is
        let leaves = p.stems * p.limbs * (p.boughs.max(0.) + 1.) * p.cards * p.card * p.card * 0.53; let room = 1.5 * (p.reach + p.puff) * (p.lead + p.puff + 0.3 * p.reach - p.clear).max(0.2); let k = (FULL * room / leaves).sqrt().clamp(1., 1.6); p.card *= k; p.puff *= k.sqrt(); }
    p
}
/// How many times over the leaves of a tree would cover its outline, were they not mostly gaps.
const FULL: f32 = 12.;

/// One plant, growing.
pub struct Growth<'a> { p: Plan, dress: &'a Dress, g: Rng, m: Green, h: f32, heart: V3, ids: u32 }
impl<'a> Growth<'a> {
    /// `share` is how much of its leaves to make: the plant is the same whatever it is.
    pub fn new(p: Plan, dress: &'a Dress, seed: u32, share: f32) -> Self { let share = match dress.tip { Tip::Clump => 1., Tip::Frond => if share < 0.6 { 0.58 } else { 1. }, _ => share }; let h = p.tall; let p = within(p, dress.tip); Growth { p, dress, g: Rng::new(seed), m: Green { share, ..Default::default() }, h, heart: [0., h * (p.clear + p.lead.min(1.)) / 2., 0.], ids: 0 } }
    pub fn grow(mut self) -> Green {
        let p = self.p; if self.dress.tip == Tip::Clump { self.clumps(); return self.m; }
        let n = p.stems.round().max(1.) as usize; let turn = self.g.r(0., TAU);
        for k in 0..n { let a = turn + k as f32 * 2.4; let out = if n > 1 { p.splay * self.g.r(0.6, 1.1) } else { 0. }; let foot = if n > 1 { mul([a.cos(), 0., a.sin()], self.h * p.girth * 1.2 * (k as f32).sqrt()) } else { [0.; 3] };
            let share = if k == 0 { 1. } else { self.g.r(0.68, 1.) }; if n > 1 { self.limb(foot); } self.stem(foot, norm([a.cos() * out, 1., a.sin() * out]), share, n > 1); }
        self.m
    }
    fn limb(&mut self, at: V3) { self.ids += 1; self.m.limb = (at, 0.08 + 0.9 * (hash(self.ids, 3, 0, 5) & 1023) as f32 / 1023.); }
    fn bark(&mut self) { self.m.c = self.dress.bark; self.m.d = self.dress.leaf; self.m.k = self.dress.barks; }
    fn stem(&mut self, foot: V3, dir: V3, share: f32, many: bool) {
        const N: usize = 11; let p = self.p; let h = self.h * share; let rad = self.h * p.girth * if many { 0.75 * share } else { 1. }; let lead = p.lead.min(1.); let face = self.g.r(0., TAU);
        let (mut q, mut d) = (foot, dir); let mut pts = vec![]; let step = h * lead / N as f32;
        for k in 0..=N { let t = k as f32 / N as f32; let a = face + t * p.turns * TAU; let c = p.coil * h * (1. - 0.5 * t) * t.sqrt(); pts.push([q[0] + a.cos() * c, q[1] - if k == 0 { 0.7f32.min(h * 0.12) } else { 0. }, q[2] + a.sin() * c]);
            let w = any(&mut self.g); d = norm(add(d, add([face.cos() * p.bend / N as f32, 0.02, face.sin() * p.bend / N as f32], mul(w, p.wind * 0.35)))); q = add(q, mul(d, step)); }
        let thick = |t: f32| rad * (mix(1., p.taper, t.powf(0.85)) * (1. + p.swell * (PI * (t * 0.94 + 0.03)).sin().max(0.).powf(1.4)) + p.flare * (1. - t).powi(9));
        let r: Vec<f32> = (0..=N).map(|k| thick(k as f32 / N as f32)).collect(); self.bark(); self.m.tube(&pts, &r, if rad > 0.12 { 9 } else if rad > 0.04 { 6 } else { 4 }, 0.15);
        let at = |t: f32| { let u = (t * N as f32).clamp(0., N as f32 - 0.001); let k = u as usize; (lerp(pts[k], pts[k + 1], u - k as f32), norm(sub(pts[k + 1], pts[k])), thick(t)) };
        if !many { self.buttresses(foot, face, rad); } if self.dress.barks > 0.35 || (p.taper > 0.5 && self.dress.tip != Tip::Frond) { self.blunt(pts[N], d, r[N]); }
        self.crown(&at, h, many); let (e, d, _) = at(1.);
        if self.dress.tip == Tip::Frond || p.limbs < 0.5 { self.tip(e, d, 1., !many); } else if lead > 0.85 { if !many { self.m.limb = ([0.; 3], 0.); } self.tips(&[lerp(at(0.9).0, e, 0.3), e], d, 1.); }
    }
    /// A rounded end.
    fn blunt(&mut self, at: V3, d: V3, r: f32) { self.m.turned(at, d, &[(r, 0.), (r * 0.86, r * 0.5), (r * 0.5, r * 0.86), (0., r)], 7, 0.1); }
    fn buttresses(&mut self, foot: V3, face: f32, rad: f32) {
        for k in 0..self.p.roots.round() as usize { let a = face + k as f32 / self.p.roots * TAU + self.g.r(-0.2, 0.2); let s = rad * self.g.r(2.6, 4.2); let y = self.h * self.g.r(0.05, 0.12) + rad; self.limb([0.; 3]); let q = |r: f32, y: f32| [foot[0] + a.cos() * r, foot[1] + y, foot[2] + a.sin() * r]; self.m.tube(&[q(rad * 0.4, y), q(s * 0.5, y * 0.45), q(s, -0.5)], &[rad * 0.24, rad * 0.32, rad * 0.2], 5, 0.); }
        self.m.limb = ([0.; 3], 0.);
    }
    /// The limbs, each as long as the outline has room for at its height.
    fn crown(&mut self, at: &dyn Fn(f32) -> (V3, V3, f32), h: f32, many: bool) {
        let p = self.p; let n = p.limbs.round() as usize; let w = p.whorl.round().max(1.) as usize; if n == 0 { return; } let phase = self.g.r(0., TAU);
        let outline = |s: f32| (s + 0.05).powf(p.low) * (1.05 - s).powf(p.high); let most = (0..=20).map(|k| outline(k as f32 / 20.)).fold(0., f32::max); let nodes = n.div_ceil(w);
        for i in 0..n { let node = i / w; let s = (node as f32 + if w > 1 { 0.5 + if p.sweep >= 0.5 { self.g.r(-0.4, 0.4) } else { 0. } } else { self.g.r(0.2, 0.8) }) / nodes as f32; let t = p.clear + (1. - p.clear) * s; let (q, d, r) = at(t.min(1.)); let a = phase + node as f32 * p.turn + (i % w) as f32 / w as f32 * TAU + self.g.r(-0.22, 0.22);
            let l = h * p.reach * outline(s) / most * self.g.r(0.8, 1.14); if l < 0.04 { continue; } if !many { self.limb(q); }
            let u = norm(cross(d, [0.31, 0.1, 0.95])); let v = cross(d, u); let side = add(mul(u, a.cos()), mul(v, a.sin())); let open = mix(p.open, p.close, s) + self.g.r(-0.1, 0.1);
            self.shoot(q, tipped(d, side, open), l, (r * 0.72).min(l * 0.045 + 0.012), 1, a); }
    }
    /// The rule itself.
    fn shoot(&mut self, from: V3, dir: V3, l: f32, rad: f32, order: usize, seed: f32) {
        let p = self.p; let n = match order { 1 => if p.boughs < 0.5 { 2 } else if rad > 0.1 { 5 } else { 3 }, _ => if l > 2.4 { 2 } else { 1 } }; let (mut q, mut d) = (from, dir); let mut pts = vec![from]; let ease = 1. / order as f32;
        for k in 0..n { let t = k as f32 / n as f32; let w = any(&mut self.g); d = norm(add(d, add([0., (p.rise * (0.4 + t) - p.sag * (1. - 0.3 * t)) * ease * 1.4 / n as f32, 0.], mul(w, p.kink * 0.9 / n as f32)))); q = add(q, mul(d, l / n as f32)); pts.push(q); }
        let plump = self.dress.barks > 0.35; let rad = if plump { rad * 2.2 } else { rad }; let r: Vec<f32> = (0..=n).map(|k| rad * mix(1., if plump { 0.8 } else { 0.22 }, k as f32 / n as f32)).collect();
        if rad > if p.sweep >= 0.5 { 0.03 } else { 0.006 } && !(order > 1 && self.m.share < 0.6) { self.bark(); self.m.tube(&pts, &r, if rad > 0.09 { 6 } else if rad > 0.045 { 4 } else { 3 }, 0.25); if plump { self.blunt(pts[n], d, r[n]); } }
        let last = if p.twigs >= 0.5 { 3 } else if p.boughs >= 0.5 { 2 } else { 1 };
        let at = |t: f32| { let u = (t * n as f32).clamp(0., n as f32 - 0.001); let k = u as usize; (lerp(pts[k], pts[k + 1], u - k as f32), norm(sub(pts[k + 1], pts[k]))) };
        if order >= last { let (_, d) = at(1.); self.tips(&pts, d, seed); return; }
        let many = if order == 1 { p.boughs } else { p.twigs }.round() as usize; let start = if order == 1 { 0.28 } else { 0.2 };
        for i in 0..many { let t = start + (1. - start) * (i as f32 + 0.6) / many as f32; let (q, d) = at(t); let a = seed * 7. + i as f32 * 2.4;
            let s = l * p.bough * (1.12 - 0.62 * t) * self.g.r(0.78, 1.18); let open = p.bough_open * self.g.r(0.8, 1.15); self.shoot(q, tipped(d, self.side(d, i, a), open), s, rad * mix(0.55, 0.3, t), order + 1, a); }
        let (q, d) = at(1.); self.shoot(q, d, l * p.bough * 0.55, rad * 0.22, last, seed + 1.);
    }
    /// Which way the `i`th side shoot goes: by turns left and right in a flat spray, or round and round.
    fn side(&self, d: V3, i: usize, a: f32) -> V3 { let l = level(d); let up = cross(l, d); let f = self.p.flat; norm(add(mul(l, if i % 2 == 0 { f } else { -f }), mul(add(mul(l, a.cos()), mul(up, a.sin())), 1. - f))) }
    /// Whatever grows along the last shoots.
    fn tips(&mut self, pts: &[V3], end: V3, seed: f32) {
        let p = self.p; let e = pts[pts.len() - 1]; if self.dress.tip != Tip::Spray { self.tip(e, end, seed, false); return; }
        if p.sweep >= 0.5 { self.swept(pts, end); return; }
        let n = p.cards.round().max(1.) as usize; let size = p.card * self.h;
        for i in 0..n { let t = if n == 1 { 1. } else { mix(0.22, 1., i as f32 / (n - 1) as f32) }; let u = t * (pts.len() - 1) as f32; let k = (u as usize).min(pts.len() - 2); let q = lerp(pts[k], pts[k + 1], u - k as f32); let d = norm(sub(pts[k + 1], pts[k]));
            if p.puff > 0. { let o = any(&mut self.g); let r = self.h * p.puff * self.g.f().powf(0.4); let q = add(lerp(q, e, 0.6), [o[0] * r, o[1] * r * (1. - 0.62 * p.flat), o[2] * r]); let a = any(&mut self.g); let z = size * self.g.r(0.78, 1.25); self.spray(sub(q, mul(a, z * 0.5)), a, z, 0.); continue; }
            let d = tipped(d, self.side(d, i, seed * 3. + i as f32 * 2.4), if i == n - 1 { 0.1 } else { p.spread }); let z = size * self.g.r(0.76, 1.22); self.spray(q, norm(add(d, [0., -p.hang, 0.])), z, p.flat); }
        if p.curtain > 0.03 { for _ in 0..4 { let o = any(&mut self.g); let l = self.h * p.curtain * self.g.r(0.45, 1.3); let r = self.h * p.puff * 0.75; let q = add(e, [o[0] * r, r * 0.25, o[2] * r]); let t = self.g.r(0., TAU); self.tint(q); let w = l.min(self.h * 0.2) * 0.26; let s = [t.cos() * w, 0., t.sin() * w]; let flip = self.g.yes(0.5); self.m.strip(&[q, add(q, [0., -l, 0.])], &[s, s], spray::SPRIG, flip, 1.); } }
        let e = add(e, mul(norm(sub(e, self.heart)), self.h * p.puff * 0.8)); if self.g.yes(self.dress.blossom) { let d = norm(add(end, mul(any(&mut self.g), 0.5))); let z = size * if self.h < 4. { 0.17 } else { 0.24 }; let s = mul(norm(cross(d, any(&mut self.g))), z * 0.75); self.m.c = self.dress.leaf2; self.m.d = mul(self.dress.flower, self.g.r(0.85, 1.15)); self.m.k = 0.; self.m.strip(&[e, add(e, mul(d, z * 1.5))], &[s, s], spray::HEAD, false, 0.5); }
    }
    /// Sprays as long as the limb itself, lying along it and rolled about it, so that a limb is clothed from end to end.
    fn swept(&mut self, pts: &[V3], end: V3) {
        let p = self.p; let n = p.cards.round().max(1.) as usize; let (from, last) = (pts[0], pts[pts.len() - 1]); let l = len(sub(last, from)); let flat = level(end); let up = cross(flat, end);
        for i in 0..n { let a = if n == 1 { 0. } else { (i as f32 / (n - 1) as f32 - 0.5) * p.spread * 2. } + self.g.r(-0.2, 0.2); let size = l * self.g.r(1.05, 1.3); let side = norm(add(mul(flat, a.cos()), mul(up, a.sin()))); let mid = lerp(from, last, 0.5);
            let tip = add(last, add(mul(end, size - l), [0., -p.hang * l * 0.25, 0.])); let line = [lerp(from, mid, 0.05), add(pts[pts.len() / 2], mul(end, (size - l) * 0.4)), tip]; self.tint(lerp(mid, last, 0.5)); let w = mul(side, size * 0.3125); let flip = self.g.yes(0.5); self.m.strip(&line, &[w; 3], spray::SPRAY, flip, 0.3); }
    }
    fn tint(&mut self, q: V3) { let (a, b) = (self.dress.leaf, self.dress.leaf2); let out = (len(sub(q, self.heart)) / (self.h * 0.5)).min(1.); let k = self.g.f(); self.m.c = mul(lerp(a, b, k * k), 0.52 + 0.58 * out); self.m.d = self.dress.flower; self.m.k = self.dress.glow; self.m.mid = lerp(self.heart, q, 0.45); self.m.squash = 1.1; }
    fn spray(&mut self, q: V3, d: V3, size: f32, flat: f32) {
        self.tint(q); let s = norm(cross(d, any(&mut self.g))); let s = norm(add(mul(s, 1.02 - flat), mul(level(d), flat))); let small = self.g.yes(0.3) && self.p.curtain <= 0.03; let (r, l) = if small { (spray::SPRIG, size * 0.72) } else { (spray::SPRAY, size) };
        let flip = self.g.yes(0.5); let sway = 0.25 + 0.35 * q[1] / self.h.max(1.); let w = mul(s, l * (r[2] - r[0]) / (r[3] - r[1]) / 2.); self.m.strip(&[sub(q, mul(d, l * 0.04)), add(q, mul(d, l))], &[w, w], r, flip, sway);
    }
    /// The bigger things a shoot can end in. `own` when each frond may be moved by itself.
    fn tip(&mut self, q: V3, d: V3, seed: f32, own: bool) {
        let p = self.p; let size = p.card * self.h; let n = p.cards.round().max(1.) as usize;
        match self.dress.tip {
            Tip::Frond => for i in 0..n { const K: usize = 4; let a = seed + i as f32 * 2.39996; let t = i as f32 / n as f32; let u = norm(cross(d, [0.31, 0.1, 0.95])); let v = cross(d, u); let side = add(mul(u, a.cos()), mul(v, a.sin())); if own { self.limb(q); } let l = size * self.g.r(0.8, 1.1) * mix(1.05, 0.8, t);
                let mut dir = tipped(d, side, mix(p.spread, 0.25, t * t)); let mut e = q; let mut line = vec![q]; for k in 0..K { e = add(e, mul(dir, l / K as f32)); line.push(e); dir = norm(add(dir, [0., -p.hang * (0.5 + 0.5 * k as f32) * 1.6 / K as f32, 0.])); }
                let across = norm(cross(side, d)); self.tint(line[2]); self.m.mid = add(q, [0., -l * 0.7, 0.]); self.m.c = mul(self.m.c, mix(0.9, 1.15, t)); self.m.strip(&line, &[mul(across, l * 0.24); K + 1], spray::SPRAY, i % 2 == 0, 0.4); },
            Tip::Cap => { let w = size * self.g.r(0.6, 0.96); let dome = w * (0.25 + 0.5 * p.hang.clamp(0., 1.)); self.tint(q); self.m.c = lerp(self.dress.leaf, self.dress.leaf2, self.g.f()); self.m.k = 0.502 + self.dress.glow * 0.3; let up = norm(add(mul(d, 0.4), [0., 1., 0.]));
                self.m.turned(sub(q, mul(up, w * 0.1)), up, &[(w * 0.08, -w * 0.12), (w * 0.62, -w * 0.05), (w, -dome * 0.35), (w * 0.93, dome * 0.1), (w * 0.6, dome * 0.55), (w * 0.25, dome * 0.78), (0., dome * 0.82)], 11, 0.25); }
            Tip::Lantern => { let z = size * self.g.r(0.18, 0.32); let long = z * self.g.r(1.2, 2.6); self.tint(q); self.m.c = lerp(self.dress.flower, self.dress.leaf2, 0.3 * self.g.f()); self.m.k = 0.5 + self.dress.glow * 0.4; self.m.turned(sub(q, [0., long, 0.]), [0., 1., 0.], &[(0., 0.), (z * 0.55, long * 0.2), (z, long * 0.45), (z * 0.6, long * 0.85), (z * 0.12, long)], 7, 0.35);
                for _ in 0..n * 2 { let o = any(&mut self.g); let e = any(&mut self.g); let z = size * self.g.r(0.7, 1.1); let c = add(q, mul(o, size * 0.55)); self.spray(sub(c, mul(e, z * 0.5)), e, z, 0.); } }
            _ => if self.g.yes(0.6) { let e = norm(add(d, mul(any(&mut self.g), 0.3))); self.spray(q, e, size, 0.); }
        }
    }
    /// A plant that is a few pictures of itself, standing in each other.
    fn clumps(&mut self) {
        let n = self.p.cards.round().max(2.) as usize;
        for i in 0..n { let a = i as f32 * 2.4; let out = (i as f32 / n as f32).sqrt(); let (r, lean) = (self.h * self.p.reach * out, self.p.spread * out); let q = [a.cos() * r, -0.03, a.sin() * r]; self.limb(q); let l = self.h * self.g.r(0.72, 1.12); let t = self.g.r(0., TAU);
            let d = norm([a.cos() * lean, 1., a.sin() * lean]); let k = self.g.f(); self.m.c = lerp(self.dress.leaf, self.dress.leaf2, k); self.m.d = mul(self.dress.flower, self.g.r(0.85, 1.15)); self.m.k = self.dress.glow; self.m.mid = [q[0], -self.h * 2.5, q[2]]; self.m.squash = 1.;
            let s = mul([t.cos(), 0., t.sin()], l * 0.3125); let end = add(add(q, mul(d, l)), mul([a.cos(), 0., a.sin()], lean * l * 0.2)); let flip = self.g.yes(0.5); self.m.strip(&[q, add(q, mul(d, l * 0.5)), end], &[s; 3], spray::SPRAY, flip, 0.75); }
    }
}
