//! Rock faces. Where a hillside is too steep to stand on, it breaks into stones: beds that tilt and fold are cut by joints into great blocks, and those are split again,
//! more in some stretches than in others. Every stone is a solid with flat faces, a little askew, with corners knocked off, and it stands out from the hill by an amount
//! of its own. What is drawn, what a body meets and what a hand takes are all read off the same list of stones: `skin` draws them, the same ones however far off, so that
//! nothing changes shape as someone comes closer; `rubble` builds up their faces, close by, of smaller stones of every size, whose edges are what hands take; `body` makes the boxes for the climber.
use crate::caves::Cave;
use crate::mesh::{add, cross, dot, len, lerp, mul, norm, sub, V3};
use crate::noise::*;
use crate::world::*;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

/// Slope, rise over run, past which feet slide.
const LOOSE: f32 = 0.86;
/// Metres along the side of the tiles that come with something to hold, and with boxes for the climber.
pub const NEAR: f64 = 16.;
/// Between the points at which the lie of the land is taken, and how many of them past the edge of a tile: stones just outside must come out as the next tile has them.
const STEP: f64 = 2.;
const RIM: usize = 10;
/// How far a face may look up or down, as the upright part of the way it faces, and still be built of smaller stones.
const STEEP: f32 = 0.4;
/// The planes of a slab that faces `n`: upright, give or take, with an upright corner knocked off here and there.
fn slab_faces(g: &mut Rng, mid: V3, n: [f32; 2], side: [f32; 2], [deep, tall, half]: [f32; 3]) -> Vec<(V3, f32)> {
    let plane = |v: V3, far: f32| { let v = norm(v); (v, dot(v, mid) + far) };
    let mut faces = vec![plane([n[0], g.r(-0.01, 0.05), n[1]], deep / 2.), plane([-n[0], 0., -n[1]], deep / 2.), plane([g.r(-0.03, 0.03), 1., g.r(-0.03, 0.03)], tall / 2.), plane([0., -1., 0.], tall / 2. + 0.3)];
    for s in [side, side.map(|v| -v)] {
        faces.push(plane([s[0], g.r(-0.04, 0.08), s[1]], half + 0.04)); if g.yes(0.4) { continue; }
        let corner = [n[0] * deep / 2. + s[0] * half, tall / 2. * g.r(-0.6, 0.6), n[1] * deep / 2. + s[1] * half];
        let off = norm([n[0] + s[0] * g.r(0.5, 1.4), g.r(-0.25, 0.4), n[1] + s[1] * g.r(0.5, 1.4)]); faces.push(plane(off, dot(off, corner) - g.r(0.15, 0.6)));
    } faces
}
/// The most faces a stone has.
const FACES: usize = 16;

/// The beddings of a kind of rock. Lengths in metres.
#[derive(Clone, Copy)]
struct Bedding { /** height of its great steps */ bed: f32, /** how far they step back, one from the next: 0 is a plain slope, 1 a stair of walls */ step: f32, /** how much its beds tilt */ fold: f32, /** how much they rise and fall along a face */ ramble: f32,
    /** its blocks: along the joints, into the hill, and up */ long: f32, deep: f32, tall: f32, /** the least they are split into */ least: f32, /** how far one stands out from the next */ jut: f32, /** width of buttresses and how far they stand out */ rib: f32, bulge: f32,
    /** how much of a corner is knocked off */ chip: f32, /** how readily blocks are split */ crowd: f32, /** whether it stands in columns */ column: f32 }
const fn bedding([bed, step, fold, ramble, long, deep, tall, least, jut, rib, bulge, chip, crowd, column]: [f32; 14]) -> Bedding { Bedding { bed, step, fold, ramble, long, deep, tall, least, jut, rib, bulge, chip, crowd, column } }
//                                    bed  step  fold  ramble long deep tall least jut  rib  bulge chip crowd col
const LIMESTONE: Bedding = bedding([       9., 0.85, 0.5,  0.5,  5.,  3.5, 2.1, 0.95, 0.5, 19., 1.2, 0.22, 0.5, 0.]);
const GRANITE: Bedding = bedding([        13., 0.75, 0.9,  1.,   5.5, 4.5, 4.2, 1.6,  0.8, 21., 2.,  0.35, 0.4, 0.]);
const SANDSTONE: Bedding = bedding([      11., 0.9,  0.15, 0.5,  7.,  4.5, 2.8, 1.1,  0.6, 24., 1.5, 0.18, 0.4, 0.]);
const BASALT: Bedding = bedding([         14., 0.9,  0.3,  0.8,  1.6, 1.6, 6.,  1.2,  0.6, 17., 1.4, 0.45, 0.1, 1.]);
const SLATE: Bedding = bedding([           8., 0.8,  1.4,  1.,   3.5, 2.6, 1.9, 1.15, 0.7, 15., 1.5, 0.3,  0.45, 0.]);
const KARST: Bedding = bedding([          12., 0.8,  0.3,  1.5,  4.5, 4.,  3.4, 1.1,  0.8, 13., 2.2, 0.4,  0.4, 0.]);
const GRIT: Bedding = bedding([            7., 0.9,  0.35, 0.7,  4.5, 3.5, 1.9, 0.95, 0.6, 16., 1.1, 0.25, 0.4, 0.]);
const SHALE: Bedding = bedding([           7., 0.85, 0.3,  0.6,  4.5, 3.,  1.4, 1.,  0.4, 14., 1.4, 0.18, 0.6, 0.]);

impl Bedding {
    /// What a region's rock is like: by its country, bent a little by the world and again by the region.
    fn of(world: u32, r: &Region) -> Bedding {
        let mut g = Rng::new(hash(r.seed, 0, 0, 90)); let mut w = Rng::new(hash(world, r.form as i32, 0, 91));
        let kinds: &[Bedding] = match r.form { 0 => &[LIMESTONE, GRIT], 1 => &[GRANITE, GRANITE, SLATE], 2 | 3 => &[SANDSTONE], 4 => &[LIMESTONE, BASALT, SLATE], 5 => &[SANDSTONE, SHALE], 6 => &[KARST], 8 => &[BASALT], 9 => &[GRIT, GRANITE], 10 => &[SHALE], 11 => &[SLATE, GRANITE], _ => &[GRIT] };
        let mut h = *g.pick(kinds); for v in [&mut h.bed, &mut h.fold, &mut h.ramble, &mut h.long, &mut h.deep, &mut h.tall, &mut h.jut, &mut h.rib, &mut h.bulge, &mut h.chip] { *v *= w.r(0.85, 1.2) * g.r(0.85, 1.2); }
        h
    }
}

/// A number from 0 to 1 that belongs to a thing.
fn odds(seed: u32, a: i32, b: i32, salt: u32) -> f32 { unit(name(seed, a, b, salt)) }
/// As `hash`, but quicker, for what is asked a million times over.
fn name(seed: u32, a: i32, b: i32, salt: u32) -> u32 { let mut h = (seed ^ salt.wrapping_mul(0x9E37_79B9) ^ a as u32).wrapping_mul(0xCC9E_2D51); h = (h ^ h >> 15 ^ b as u32).wrapping_mul(0x85EB_CA6B); h = (h ^ h >> 13).wrapping_mul(0xC2B2_AE35); h ^ h >> 16 }
/// Where a line is cut, about once in every unit but never evenly: the start of stretch `i`.
fn start(i: i32, seed: u32, salt: u32) -> f64 { i as f64 + 0.6 * odds(seed, i, 0, salt) as f64 }
/// Which stretch of such a line a place falls in; and how far it is to the cuts on either side.
fn cut(t: f64, seed: u32, salt: u32) -> (i32, f32, f32) { let mut i = t.floor() as i64 as i32; if t < start(i, seed, salt) { i = i.wrapping_sub(1); } (i, (t - start(i, seed, salt)) as f32, (start(i.wrapping_add(1), seed, salt) - t) as f32) }

/// Stirs a number: the page does the same sums in M.rock, for the faces it sees from too far off to be built.
fn stir(h: u32, k: u32) -> u32 { let mut h = (h ^ k.wrapping_mul(0x9E37_79B9)).wrapping_mul(0x85EB_CA6B); h ^= h >> 13; h = h.wrapping_mul(0xC2B2_AE35); h ^ h >> 16 }
/// A face is split in two, each half again, and so on, by chance: into stones as small as a hand, or left as broad slabs. A piece of it: from where, how wide and high, and its number.
type Piece = ([f32; 4], u32);
/// The most times over that it is split.
pub const SPLITS: u32 = 9;
/// Whether, and how, a piece is split: across or up, and how far along. How `sheer` the face is, 0 to 1, is how often a broad piece is left whole.
fn split([_, _, w, h]: [f32; 4], id: u32, sheer: f32) -> Option<(bool, f32)> {
    let f = |k: u32| unit(stir(id, k)); let across = w > h * (1.1 + 1.5 * f(1)); let (long, least) = if across { (w, 0.2) } else { (h, 0.15) }; if long < 2.2 * least { return None; }
    let stay = if broad(w, h) { sheer } else if w < 0.5 && h < 0.35 { 0.62 } else { 0.32 + 0.4 * sheer }; if f(2) < stay { None } else { Some((across, long * (0.32 + 0.36 * f(3)))) }
}
/// How far a small stone stands out: of any two, one plainly further than the other, or neither.
fn relief(chance: f32, r: &mut Rng) -> f32 { match chance { v if v < 0.4 => r.r(0.042, 0.058), v if v < 0.7 => r.r(0.115, 0.135), _ => r.r(0.2, 0.25) } }
/// Too large for a stone that a face is built of: what is left this big is the face itself, and bare.
fn broad(w: f32, h: f32) -> bool { w > 1.5 || h > 0.85 }
fn pieces(all: Piece, sheer: f32) -> Vec<Piece> {
    let (mut todo, mut out) = (vec![(all, 0)], vec![]); while let Some(((r, id), deep)) = todo.pop() { match if deep < SPLITS { split(r, id, sheer) } else { None } { None => out.push((r, id)), Some((across, t)) => { let [x, y, w, h] = r; let (a, b) = if across { ([x, y, t, h], [x + t, y, w - t, h]) } else { ([x, y, w, t], [x, y + t, w, h - t]) }; todo.push(((b, stir(id, 5)), deep + 1)); todo.push(((a, stir(id, 4)), deep + 1)); } } } out
}
/// How a steep face is laid out: along it and up it, where its corner is, how wide and high it is, and its number, of which the highest byte is how sheer it is.
struct Plan { side: V3, up: V3, corner: V3, w: f32, h: f32, id: u32 }
impl Plan { fn sheer(&self) -> f32 { (self.id >> 24) as f32 / 255. } }
/// What the page counts places on a face in.
pub const FINE: f32 = 512.;

/// What a stone is there for. The page shows the first from afar and the last two only from close by.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Use { Body, /** so deep in the hill that it seldom shows, and is left plain */ Core, /** one of those that faces are built up of */ Course, Rubble }
/// A stone: the planes its faces lie in, each with which way it looks and how far out it is, and what bounds it.
#[derive(Clone)]
pub struct Stone { mid: V3, lo: V3, hi: V3, n: usize, faces: Box<[(V3, f32)]>, what: Use, /** how far to push it, and which way, for it to be gone into the hill */ sink: V3, tone: f32, /** whether something grows on top of it */ turf: bool, /** one great smooth piece, with nothing on its faces */ slab: bool, /** if it is a hollow: how sheer each of its faces is, 0 to 1 */ sheers: Box<[f32]>, /** whether people built it, of courses */ wrought: bool, id: u32, /** the middle and the tone of the great stone it is part of, whose colour it has */ kin: Option<(V3, f32)> }
impl Stone {
    /// Nothing about it yet but where it is and its planes; `lo` and `hi` are for its maker to find.
    fn blank(mid: V3, faces: Box<[(V3, f32)]>, what: Use) -> Stone { Stone { mid, lo: [f32::MAX; 3], hi: [f32::MIN; 3], n: faces.len(), faces, what, sink: [0.; 3], tone: 1., turf: false, slab: false, sheers: [].into(), wrought: false, id: 0, kin: None } }
    /// From its planes; nothing if they leave no room between them.
    fn new(mid: V3, faces: &[(V3, f32)], what: Use) -> Option<Stone> {
        let mut s = Stone::blank(mid, faces.into(), what);
        let mut p = vec![]; for i in 0..s.n { s.face(i, &mut p); for v in &p { for q in 0..3 { s.lo[q] = s.lo[q].min(v[q]); s.hi[q] = s.hi[q].max(v[q]); } } } if s.lo[0] < s.hi[0] { Some(s) } else { None }
    }
    /// A solid of nothing, in the rock.
    pub fn hollow(mid: V3, faces: &[(V3, f32)], sheers: Vec<f32>, wrought: bool) -> Option<Stone> { let id = hash(0, (mid[0] * 50.) as i32, (mid[2] * 50.) as i32, 114); Some(Stone { sheers: sheers.into(), wrought, id, ..Stone::new(mid, faces, Use::Body)? }) }
    /// Something that people built and that still stands.
    pub fn built(mid: V3, faces: &[(V3, f32)], smooth: bool) -> Option<Stone> { let id = hash(1, (mid[0] * 50.) as i32, (mid[2] * 50.) as i32, 114); let s = Stone::new(mid, faces, Use::Body)?; Some(Stone { wrought: true, slab: smooth, id, sink: [0., -(s.hi[1] - s.lo[1] + 1.).min(15.9), 0.], tone: 0.9 + 0.15 * unit(id), ..s }) }
    /// The same, somewhere else.
    pub fn moved(&self, by: V3) -> Stone { let mut s = self.clone(); s.mid = add(s.mid, by); s.lo = add(s.lo, by); s.hi = add(s.hi, by); for (n, d) in s.faces.iter_mut() { *d += dot(*n, by); } s }
    pub fn touches(&self, p: &[V3]) -> bool { (0..3).all(|q| p.iter().any(|v| v[q] > self.lo[q]) && p.iter().any(|v| v[q] < self.hi[q])) && self.faces.iter().all(|(n, d)| p.iter().any(|v| dot(*n, *v) < *d)) }
    /// One of its walls as somebody inside it sees it: which way it looks. Its corners are left in `p`.
    fn wall(&self, i: usize, p: &mut Vec<V3>) -> V3 { self.face(i, p); p.reverse(); mul(self.faces[i].0, -1.) }
    /// Whether it is one of those set into the rest, or lying on them.
    fn small(&self) -> bool { matches!(self.what, Use::Course | Use::Rubble) }
    /// The corners of one of its faces, in order as seen from outside; none if the other faces leave nothing of it.
    fn face(&self, i: usize, p: &mut Vec<V3>) {
        let (n, d) = self.faces[i]; let a = norm(cross(n, if n[1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] })); let b = cross(n, a); let o = add(self.mid, mul(n, d - dot(n, self.mid))); const R: f32 = 40.;
        p.clear(); p.extend([(-R, -R), (R, -R), (R, R), (-R, R)].map(|(s, t)| add(o, add(mul(a, s), mul(b, t))))); let mut q: Vec<V3> = Vec::with_capacity(12);
        for (j, (m, e)) in self.faces[..self.n].iter().enumerate() { if j == i { continue; } q.clear(); for k in 0..p.len() { let (u, v) = (p[k], p[(k + 1) % p.len()]); let (s, t) = (dot(*m, u) - e, dot(*m, v) - e); if s <= 0. { q.push(u); } if (s < 0. && t > 0.) || (s > 0. && t < 0.) { q.push(add(u, mul(sub(v, u), s / (s - t)))); } } std::mem::swap(p, &mut q); if p.len() < 3 { p.clear(); return; } }
        q.clear(); for v in p.iter() { if q.last().is_none_or(|u| dot(sub(*u, *v), sub(*u, *v)) > 1e-4) { q.push(*v); } } if q.len() > 1 && dot(sub(q[0], q[q.len() - 1]), sub(q[0], q[q.len() - 1])) <= 1e-4 { q.pop(); } std::mem::swap(p, &mut q); if p.len() < 3 { p.clear(); }
    }
    /// The edges round its top, as they may be held: fingers lie on what is no steeper than this.
    fn tops(&self, p: &mut Vec<V3>, each: &mut dyn FnMut(Hold)) {
        const LEVEL: f32 = 0.55; const RISE: f32 = 0.6;
        for i in 0..self.n {
            let n = self.faces[i].0; if n[1] < LEVEL { continue; } self.face(i, p);
            for k in 0..p.len() { let (a, b) = (p[k], p[(k + 1) % p.len()]); let (d, out) = (sub(b, a), cross(sub(b, a), n)); let long = len(d); if long < 0.07 || d[1].abs() > RISE * long { continue; }
                let flat = out[0].hypot(out[2]); each(Hold { p: add(lerp(a, b, 0.5), [0., -0.01, 0.]), side: mul(d, 1. / long), w: long / 2., n: toward(out), face: [out[0] / flat, out[2] / flat] }); }
        }
    }
    /// How far outside it a point is, below 0 if inside; or `most` if it is further off than that.
    pub fn out(&self, p: V3, most: f32) -> f32 { for q in 0..3 { if p[q] <= self.lo[q] - most || p[q] >= self.hi[q] + most { return most; } } let mut d = f32::MIN; for (n, e) in &self.faces[..self.n] { d = d.max(dot(*n, p) - e); if d >= most { return most; } } d }
    /// The stretch of an upright line that is inside it.
    fn along(&self, x: f32, z: f32) -> Option<(f32, f32)> { if x < self.lo[0] || x > self.hi[0] || z < self.lo[2] || z > self.hi[2] { return None; } let (mut a, mut b) = (self.lo[1], self.hi[1]); for (n, e) in &self.faces[..self.n] { let r = e - n[0] * x - n[2] * z; if n[1].abs() < 1e-5 { if r < 0. { return None; } } else if n[1] > 0. { b = b.min(r / n[1]); } else { a = a.max(r / n[1]); } } if a < b { Some((a, b)) } else { None } }
}

/// What is left of a flat piece outside all of some solids, in flat pieces.
pub fn less(piece: Vec<V3>, solids: &[&Stone]) -> Vec<Vec<V3>> {
    let mut left = vec![piece];
    for s in solids {
        left = left.into_iter().flat_map(|mut inside| {
            if !s.touches(&inside) { return vec![inside]; }
            let mut out = vec![];
            for (n, d) in s.faces.iter() { let (within, beyond) = parted(&inside, *n, *d); if beyond.len() > 2 { out.push(beyond); } inside = within; if inside.len() < 3 { break; } }
            out
        }).collect();
    }
    left
}
/// The parts of a flat piece on the near and the far side of a plane.
fn parted(p: &[V3], n: V3, d: f32) -> (Vec<V3>, Vec<V3>) {
    let (mut near, mut far) = (vec![], vec![]);
    for k in 0..p.len() { let (u, v) = (p[k], p[(k + 1) % p.len()]); let (s, t) = (dot(n, u) - d, dot(n, v) - d); if s <= 0. { near.push(u); } if s >= 0. { far.push(u); } if s * t < 0. { let m = lerp(u, v, s / (s - t)); near.push(m); far.push(m); } }
    if far.iter().all(|v| dot(n, *v) - d < 1e-4) { far.clear(); } if near.iter().all(|v| dot(n, *v) - d > -1e-4) { near.clear(); } (near, far)
}

/// Stones, and which are near each small cube of space: `list[from[k]..from[k + 1]]` for cube `k`.
#[derive(Default)]
struct Pile { all: Vec<Stone>, list: Vec<u32>, from: Vec<u32>, wide: f32, n: usize, low: f32, tall: usize }
/// Beyond the tile by this much stones are still felt.
const PAST: f32 = 4.;
impl Pile {
    fn new(all: Vec<Stone>, size: f32) -> Pile {
        const ROOM: f32 = 0.15; let wide = if size > 100. { 4. } else { 2. }; let n = ((size + 2. * PAST) / wide) as usize; let (low, high) = all.iter().fold((f32::MAX, f32::MIN), |a, s| (a.0.min(s.lo[1]), a.1.max(s.hi[1]))); if all.is_empty() { return Pile::default(); } let (low, tall) = (low - ROOM, ((high - low + 2. * ROOM) / wide) as usize + 1);
        let at = |v: f32, n: usize| ((v / wide).floor().max(0.) as usize).min(n - 1); let mut o = Pile { list: vec![], from: vec![0; n * n * tall + 1], wide, n, low, tall, all: vec![] };
        let each = |f: &mut dyn FnMut(usize, u32)| for (k, s) in all.iter().enumerate() { let r = |q: usize, o: f32, n: usize| at(s.lo[q] + o - ROOM, n)..=at(s.hi[q] + o + ROOM, n); if (0..3).step_by(2).any(|q| s.hi[q] < -PAST || s.lo[q] > size + PAST) { continue; } for a in r(0, PAST, n) { for b in r(2, PAST, n) { for y in r(1, -low, tall) { f((a * n + b) * tall + y, k as u32); } } } };
        each(&mut |c, _| o.from[c + 1] += 1); for k in 1..o.from.len() { o.from[k] += o.from[k - 1]; } o.list = vec![0; *o.from.last().unwrap() as usize]; let mut next = o.from.clone(); each(&mut |c, k| { o.list[next[c] as usize] = k; next[c] += 1; }); o.all = all; o
    }
    /// Those that may be within a hand's breadth of a place.
    fn about(&self, p: V3) -> &[u32] { if self.all.is_empty() { return &[]; } let q = |v: f32| (v / self.wide).floor(); let (a, b, y) = (q(p[0] + PAST), q(p[2] + PAST), q(p[1] - self.low)); if a < 0. || b < 0. || y < 0. || a >= self.n as f32 || b >= self.n as f32 || y >= self.tall as f32 { return &[]; } let k = (a as usize * self.n + b as usize) * self.tall + y as usize; &self.list[self.from[k] as usize..self.from[k + 1] as usize] }
    fn out(&self, p: V3, most: f32) -> f32 { self.about(p).iter().fold(most, |d, k| self.all[*k as usize].out(p, d)) }
    /// The stretches of an upright line that are inside any that bears a body.
    fn along(&self, x: f32, z: f32) -> Vec<(f32, f32)> { if self.all.is_empty() { return vec![]; } let q = |v: f32| (((v + PAST) / self.wide).floor().max(0.) as usize).min(self.n - 1); let k = (q(x) * self.n + q(z)) * self.tall; let mut l = self.list[self.from[k] as usize..self.from[k + self.tall] as usize].to_vec(); l.sort_unstable(); l.dedup(); l.into_iter().map(|k| &self.all[k as usize]).filter_map(|s| s.along(x, z)).collect() }
}

/// The rock under one square of the map, from its lowest to its highest. Lengths are from the square's corner, heights are the world's.
pub struct Rock { seed: u32, x0: f64, z0: f64, pub size: f64, m: usize, h: Vec<f32>, cover: Vec<f32>, lift: Vec<f32>, sway: [Vec<f32>; 2], kind: Vec<u8>, beddings: Vec<Local>, ps: Vec<Point>, /** the caves near it, and all their hollows in the tile's own places */ caves: Vec<(V3, Rc<Cave>)>, hollows: Vec<Stone>, /** from where to where each of them goes, which is all that the widest tiles know of them */ within: Vec<[V3; 2]>, /** what people built of stone there */ solids: Vec<Stone>, /** its stones, broken out when they are first asked for */ stones: OnceCell<Pile>, /** what `rubble` gave last, and for which height */ last: RefCell<Option<(f32, Rc<Pile>)>>, /** between what heights there may be any; none if the first is the higher */ pub span: [f32; 2] }
/// A block still to be split: from and to, along its bedding's joints and upwards.
type Cut = [[f32; 2]; 3];
/// A spot on a line across the hill: how far along it, where that is, and how high the ground is there among the beds.
#[derive(Clone, Copy)]
struct Spot { d: f32, x: f32, z: f32, h: f32 }
/// How far along the line it is that the ground gets to a level between one spot and the next.
fn crosses(a: Spot, b: Spot, level: f32) -> Option<f32> { ((a.h < level) != (b.h < level)).then(|| mix(a.d, b.d, (level - a.h) / (b.h - a.h))) }
/// Where a slab may be: which of the joints it faces along, its two ends, the foot and the head of its bed's wall, and its number.
struct Berth { way: usize, ends: [f32; 2], foot: f32, head: f32, id: u32 }
impl Berth { fn level(&self) -> f32 { mix(self.foot, self.head, 0.3) } }
/// The part of a block along one of its three ways.
fn with_part(b: &Cut, way: usize, part: [f32; 2]) -> Cut { let mut c = *b; c[way] = part; c }
/// The parts of a block that a slab leaves, to be cut on their own; None if it does not touch it. Blocks reach a little into a slab rather than leave slivers.
fn cut_round(b: &Cut, slab: &Cut) -> Option<Vec<Cut>> {
    const SLIVER: f32 = 0.35;
    if (0..3).any(|q| b[q][1] - slab[q][0] < SLIVER || slab[q][1] - b[q][0] < SLIVER) { return None; }
    for q in 0..3 { for edge in slab[q] {
        if edge - b[q][0] > SLIVER && b[q][1] - edge > SLIVER { return Some(vec![with_part(b, q, [b[q][0], edge]), with_part(b, q, [edge, b[q][1]])]); }
    } }
    Some(vec![])
}
/// The rock of one region: its bedding, which way its joints run, and its number.
#[derive(Clone, Copy)]
struct Local { rock: Bedding, angle: f64, seed: u32 }
/// How the joints of a tile lie: the bedding and which it is, the way they run, and where the tile's corner is among them.
struct Joints { kind: u8, /** the region's own number: `kind` is only the order in which this tile came to it */ seed: u32, k: Bedding, c: f32, s: f32, o: [f64; 2] }

impl Rock {
    /// Takes the lie of the land for a tile, and breaks what is steep of it into stones.
    pub fn new(w: &mut World, x0: f64, z0: f64, size: f64) -> Rock {
        let m = (size / STEP) as usize + 1 + 2 * RIM; let place = |k: usize| (x0 + ((k / m) as f64 - RIM as f64) * STEP, z0 + ((k % m) as f64 - RIM as f64) * STEP); let s = w.seed;
        let ps: Vec<Point> = (0..m * m).map(|k| { let (x, z) = place(k); w.point(x, z, STEP as f32 * 1.6) }).collect(); let h: Vec<f32> = ps.iter().map(|p| p.h).collect();
        let (mut beddings, mut cells): (Vec<Local>, Vec<(i32, i32)>) = (vec![], vec![]); let mut r = Rock { seed: s, x0, z0, size, m, h, cover: vec![0.; m * m], lift: vec![0.; m * m], sway: [vec![0.; m * m], vec![0.; m * m]], kind: vec![0; m * m], beddings: vec![], ps, caves: vec![], hollows: vec![], within: vec![], solids: vec![], stones: OnceCell::new(), last: RefCell::new(None), span: [1., 0.] }; let mut any = false;
        for k in 0..m * m {
            let p = &r.ps[k]; let g = &p.g.w[0].0; let kind = cells.iter().position(|c| *c == g.cell).unwrap_or_else(|| { cells.push(g.cell); let a = hash(g.seed, 0, 0, 93) as f64 / u32::MAX as f64; beddings.push(Local { rock: Bedding::of(s, g), angle: a * std::f64::consts::FRAC_PI_2, seed: g.seed }); cells.len() - 1 }); r.kind[k] = kind as u8;
            let (a, b) = ((k / m).clamp(1, m - 2), (k % m).clamp(1, m - 2)); let q = |i: usize, j: usize| r.h[i * m + j]; let most = |p: f32, n: f32| (p - q(a, b)).abs().max((n - q(a, b)).abs()) / STEP as f32; let steep = most(q(a - 1, b), q(a + 1, b)).hypot(most(q(a, b - 1), q(a, b + 1)));
            let (x, z) = place(k); let l = &beddings[kind].rock; r.lift[k] = l.fold * (22. * noise(s ^ 46, x / 420., z / 420.) + 4. * noise(s ^ 47, x / 110., z / 110.)) + l.ramble * 0.8 * noise(s ^ 58, x / 27., z / 27.); for (q, v) in r.sway.iter_mut().enumerate() { v[k] = 2.2 * noise(s ^ (50 + q as u32), x / 90., z / 90.); }
            if steep < 0.42 { continue; }
            // Steep ground is all rock. Less steep, rock shows on the ribs and in patches, with loose ground between.
            let out = q(a, b) - (q(a + 1, b) + q(a - 1, b) + q(a, b + 1) + q(a, b - 1)) / 4.; let shows = (steep - LOOSE) / 0.2 + noise(s ^ 48, x / 33., z / 33.) + 0.5 * noise(s ^ 49, x / 12., z / 12.) + (out * 0.4).clamp(-0.3, 0.4) + (w.laws.cliffs - 0.5) * 0.5;
            let clear = smooth(1., 7., p.edge) * smooth(p.level - 1.5, p.level + 0.5, p.h) * if p.edge < 170. { smooth(4., 10., w.path(x, z)) } else { 1. };
            r.cover[k] = smooth(-0.1, 0.55, shows) * clear; any |= r.cover[k] > 0.3;
        }
        r.beddings = beddings; if any { r.span = r.h.iter().zip(&r.cover).enumerate().fold([f32::MAX, f32::MIN], |a, (k, (h, c))| { let near = (-2..=2).any(|i: i32| (-2..=2).any(|j: i32| { let (p, q) = ((k / m) as i32 + i, (k % m) as i32 + j); p >= 0 && q >= 0 && p < m as i32 && q < m as i32 && r.cover[p as usize * m + q as usize] > 0.3 })); if *c > 0. || near { [a[0].min(h - 3.), a[1].max(h + 14.)] } else { a } }); }
        for c in w.caves_near(x0, z0, size) { let off = [(c.x - x0) as f32, 0., (c.z - z0) as f32]; let near = |h: &Stone| [0, 2].iter().all(|q| h.hi[*q] > -PAST && h.lo[*q] < size as f32 + PAST); r.solids.extend(c.solids.iter().map(|h| h.moved(off)).filter(near)); r.within.extend(c.hollows.iter().map(|h| h.moved(off)).filter(near).map(|h| [h.lo, h.hi])); if size < 100. { r.hollows.extend(c.hollows.iter().map(|h| h.moved(off)).filter(near)); r.caves.push((off, c)); } }
        for [lo, hi] in r.within.iter().copied().chain(r.solids.iter().map(|h| [h.lo, h.hi])) { let (low, high) = (lo[1] - 1., hi[1] + 1.); r.span = if r.span[0] < r.span[1] { [r.span[0].min(low), r.span[1].max(high)] } else { [low, high] }; }
        r
    }
    fn lattice(&self, x: f32, z: f32) -> (usize, usize, f32, f32) { let q = |v: f32| (v / STEP as f32 + RIM as f32).clamp(0., self.m as f32 - 1.001); let (u, v) = (q(x), q(z)); (u as usize, v as usize, u.fract(), v.fract()) }
    fn blend(&self, a: &[f32], x: f32, z: f32) -> f32 { let (i, j, u, v) = self.lattice(x, z); let k = i * self.m + j; mix(mix(a[k], a[k + 1], v), mix(a[k + self.m], a[k + self.m + 1], v), u) }
    /// How fast such a thing rises along x and along z, over a few metres.
    fn rise(&self, a: &[f32], x: f32, z: f32) -> [f32; 2] { const E: f32 = 1.6; [(self.blend(a, x + E, z) - self.blend(a, x - E, z)) / (2. * E), (self.blend(a, x, z + E) - self.blend(a, x, z - E)) / (2. * E)] }
    /// Height of the ground on the very triangles that are drawn.
    pub fn ground(&self, x: f32, z: f32) -> f32 { let (i, j, u, v) = self.lattice(x, z); let k = i * self.m + j; let h = |k: usize| self.h[k]; let (a, b) = (h(k + self.m), h(k + 1)); if u + v < 1. { let o = h(k); o + u * (a - o) + v * (b - o) } else { let o = h(k + self.m + 1); o + (1. - u) * (b - o) + (1. - v) * (a - o) } }
    fn joints(&self, kind: usize) -> Joints { let Local { rock: k, angle, seed } = self.beddings[kind]; let (s, c) = angle.sin_cos(); Joints { kind: kind as u8, seed, k, c: c as f32, s: s as f32, o: [self.x0 * c + self.z0 * s, self.z0 * c - self.x0 * s] } }
    fn pile(&self) -> &Pile { self.stones.get_or_init(|| if self.span[0] < self.span[1] { Pile::new(self.quarry(), self.size as f32) } else { Pile::default() }) }
    /// How many stones it holds in memory.
    pub fn weight(&self) -> usize { self.stones.get().map_or(0, |p| p.all.len()) + self.last.borrow().as_ref().map_or(0, |l| l.1.all.len()) }
    /// Where a place is among the joints, and the other way about. The joints wander a little.
    fn among(&self, j: &Joints, x: f32, z: f32) -> [f32; 2] { [x * j.c + z * j.s + self.blend(&self.sway[0], x, z), z * j.c - x * j.s + self.blend(&self.sway[1], x, z)] }
    fn place(&self, j: &Joints, u: f32, v: f32) -> [f32; 2] { let at = |u: f32, v: f32| [u * j.c - v * j.s, v * j.c + u * j.s]; let mut p = at(u, v); for _ in 0..2 { p = at(u - self.blend(&self.sway[0], p[0], p[1]), v - self.blend(&self.sway[1], p[0], p[1])); } p }

    /// Every stone that shows, or nearly, of a tile and a little past it.
    fn quarry(&self) -> Vec<Stone> {
        let m = self.m; let mut out: Vec<Stone> = self.solids.clone(); let size = self.size as f32; let seed = self.seed;
        // for each point of the land, whether there is rock about it, and between what heights the hill is there
        let near: Vec<Option<[f32; 2]>> = (0..m * m).map(|k| { let mut o = [f32::MAX, f32::MIN]; let mut any = false; for a in (k / m).saturating_sub(2)..=(k / m + 2).min(m - 1) { for b in (k % m).saturating_sub(2)..=(k % m + 2).min(m - 1) { let q = a * m + b; any |= self.cover[q] > 0.3; o[0] = o[0].min(self.h[q]); o[1] = o[1].max(self.h[q]); } } any.then_some(o) }).collect();
        for kind in 0..self.beddings.len() { let j = self.joints(kind); let k = &j.k; if !near.iter().zip(&self.kind).any(|(n, q)| *q == j.kind && n.is_some()) { continue; }
            let slabs = self.slabs(&j, &mut out);
            let ends = [(-PAST, -PAST), (-PAST, size + PAST), (size + PAST, -PAST), (size + PAST, size + PAST)].map(|(x, z)| self.among(&j, x, z)); let range = |q: usize| ends.iter().fold([f32::MAX, f32::MIN], |a, e| [a[0].min(e[q] - 3.), a[1].max(e[q] + 3.)]); let (us, vs) = (range(0), range(1));
            let ys = (0..m * m).filter_map(|q| near[q].map(|n| [n[0] + self.lift[q], n[1] + self.lift[q]])).fold([f32::MAX, f32::MIN], |a, n| [a[0].min(n[0] - 4.), a[1].max(n[1] + 14.)]);
            let cuts = |r: [f32; 2], o: f64, wide: f32, seed: u32, salt: u32| { let (a, b) = (((r[0] as f64 + o) / wide as f64).floor() as i64 - 1, ((r[1] as f64 + o) / wide as f64).ceil() as i64); (a..b).map(move |i| { let i = i as i32; (i, [(start(i, seed, salt) * wide as f64 - o) as f32, (start(i.wrapping_add(1), seed, salt) * wide as f64 - o) as f32]) }) };
            for (r, y) in cuts(ys, 0., k.tall, seed, 95) { let bed = name(j.seed, r, 0, 96); for (i, u) in cuts(us, j.o[0], k.long, bed, 97) { let row = name(bed, i, 0, 98); for (q, v) in cuts(vs, j.o[1], k.deep, row, 99) {
                let (cu, cv) = ((u[0] + u[1]) / 2., (v[0] + v[1]) / 2.); let (x, z) = (cu * j.c - cv * j.s, cv * j.c + cu * j.s); if x < -PAST - 4. || z < -PAST - 4. || x > size + PAST + 4. || z > size + PAST + 4. { continue; } let (a, b, _, _) = self.lattice(x, z); let at = a * m + b; let Some(hill) = near[at] else { continue }; let y0 = y[0] - self.lift[at]; if y0 > hill[1] + 26. || y0 + (y[1] - y[0]) < hill[0] - 4. { continue; }
                self.split(&j, [u, v, y], name(row, q, 0, 100), 0, &slabs, &mut out);
            } } }
        } out
    }
    /// Splits a block along its longest side, and again, or leaves it whole: more readily where joints crowd together.
    fn split(&self, j: &Joints, b: Cut, id: u32, deep: i32, slabs: &[Cut], out: &mut Vec<Stone>) {
        if let Some(rest) = slabs.iter().find_map(|s| cut_round(&b, s)) { for (q, c) in rest.into_iter().enumerate() { self.split(j, c, name(id, q as i32, deep, 108), deep, slabs, out); } return; }
        let k = &j.k; let mut g = Rng::new(id); let long = [b[0][1] - b[0][0], (b[1][1] - b[1][0]) * 1.15, (b[2][1] - b[2][0]) * if k.column > 0. { 0.3 } else { 1.5 }]; let i = (0..3).max_by(|p, q| long[*p].total_cmp(&long[*q])).unwrap();
        let (n, mass) = { let [x, z] = self.place(j, (b[0][0] + b[0][1]) / 2., (b[1][0] + b[1][1]) / 2.); let y = (b[2][0] + b[2][1]) / 2. - self.blend(&self.lift, x, z); (noise3(self.seed ^ 63, (self.x0 + x as f64) / 13., b[2][0] as f64 / 10., (self.z0 + z as f64) / 13.), self.massiveness([x, y, z])) };
        let yes = k.crowd - 1.4 * mass + 1.1 * n + 0.45 * (long[i] / (k.least * 3.5) - 1.) - 0.12 * deep as f32; // what lies half on rock and half off it comes in smaller pieces, that end where the rock does
        let edge = deep < 7 && long[i] > if self.size > 100. { 2.2 } else { 1.5 } && { let c = [(0., 0.), (0., 1.), (1., 0.), (1., 1.), (0.5, 0.5)].map(|(p, q)| { let [x, z] = self.place(j, mix(b[0][0], b[0][1], p), mix(b[1][0], b[1][1], q)); self.blend(&self.cover, x, z) }); c.iter().any(|c| *c > 0.6) && c.iter().any(|c| *c < 0.4) };
        let some = g.f() < yes; if edge || long[i] > (k.least * 1.9).max(if self.size > 100. { 6. } else { 0. }) && deep < 5 && some { let t = mix(b[i][0], b[i][1], g.r(0.34, 0.66)); for q in 0..2 { let mut c = b; c[i][1 - q] = t; self.split(j, c, name(id, q as i32, deep, 101), deep + 1, slabs, out); } return; }
        if let Some(s) = self.stone(j, b, &mut g) { out.push(Stone { id, ..s }); }
    }
    /// How far the hill is held back at some height, for it to climb in walls with ledges on top of them.
    fn held(&self, k: &Bedding, b: f32, steep: f32) -> f32 {
        let (i, lo, hi) = cut(b as f64 / k.bed as f64, self.seed, 102); let whole = (lo + hi) * k.bed; let t = lo / (lo + hi); let shelf = self.shelf(i); let much = (k.step + 0.4 * (odds(self.seed, i, 0, 104) - 0.6)).clamp(0., 1.);
        let back = whole * much * if t < 1. - shelf { t * 0.96 } else { (1. - t) / shelf * (1. - shelf) * 0.96 }; let most = steep * (1.5 + k.bed * 0.3); let back = if back > most * 0.5 { most * (1. - 0.25 * most / back) } else { back }; back * smooth(0.5, 1.2, steep) // toward a crest the hill gives out, and what stands on it with it
    }
    /// How much of a bed is ledge, on top of its wall.
    fn shelf(&self, bed: i32) -> f32 { 0.12 + 0.22 * odds(self.seed, bed, 0, 103) }
    /// How massive the rock is at a spot, 0 to 1: where it is, blocks are left whole and lie flush, and their faces are bare. Only walls are: on a slope the hill would come out between such large stones.
    fn massiveness(&self, p: V3) -> f32 { let at = |q: f32, o: f64, wide: f64| (o + q as f64) / wide; let q = self.rise(&self.h, p[0], p[2]); smooth(0.08, 0.26, noise3(self.seed ^ 73, at(p[0], self.x0, 21.), at(p[1], 0., 13.), at(p[2], self.z0, 21.))) * smooth(1.2, 1.9, q[0].hypot(q[1])) }
    /// How high the hill goes on rising from a spot, no further off than `far`: where it gives out, nothing should stand above it.
    fn crest(&self, x: f32, z: f32, up: [f32; 2], far: f32) -> f32 {
        const STRIDE: f32 = 2.;
        let at = |t: f32| self.ground(x + up[0] * t, z + up[1] * t); let (mut t, mut high) = (0., at(0.));
        while t < far { t += STRIDE; let next = at(t); if next - high < 0.35 * STRIDE { return high.max(next); } high = next; } f32::MAX
    }

    /// Slabs: here and there the whole wall of a bed is one smooth face, too tall to reach over and as long as a short run. Gives where they are, for the blocks to be cut round.
    fn slabs(&self, j: &Joints, out: &mut Vec<Stone>) -> Vec<Cut> {
        const FAR: f32 = PAST + 9.; const WIDE: f32 = 10.;
        let (k, size) = (&j.k, self.size as f32); let mut found = vec![]; if k.column > 0. { return found; }
        let corners = [(-FAR, -FAR), (-FAR, size + FAR), (size + FAR, -FAR), (size + FAR, size + FAR)].map(|(x, z)| self.among(j, x, z));
        let range = |q: usize| corners.iter().fold((f64::MAX, f64::MIN), |a, c| (a.0.min(c[q] as f64 + j.o[q]), a.1.max(c[q] as f64 + j.o[q])));
        let beds = { let lift = |f: fn(f32, f32) -> f32, o: f32| self.lift.iter().copied().fold(o, f); ((self.span[0] + lift(f32::min, f32::MAX)) / k.bed).floor() as i32 - 1..=((self.span[1] + lift(f32::max, f32::MIN)) / k.bed).ceil() as i32 };
        for way in 0..2 { // which of the joints it faces along; its length is along the other
            let (across, along) = (range(1 - way), range(way));
            for cell in (across.0 / WIDE as f64).floor() as i32 - 1..=(across.1 / WIDE as f64).ceil() as i32 {
                let salt = 109 + way as u32; let ends = [start(cell, self.seed, salt), start(cell.wrapping_add(1), self.seed, salt)].map(|t| (t * WIDE as f64 - j.o[1 - way]) as f32); if ends[1] - ends[0] < 5. || ends[1] - ends[0] > 13. { continue; }
                // the ground along lines from one side of the tile to the other, a metre at a time: through the slab's middle and near its ends
                let (first, steps) = (along.0.floor(), (along.1.ceil() - along.0.floor()) as usize);
                let line = |t: f32| (0..=steps).map(|q| { let d = (first + q as f64 - j.o[way]) as f32; let [x, z] = self.place_along(j, way, d, mix(ends[0], ends[1], t)); Spot { d, x, z, h: self.ground(x, z) + self.blend(&self.lift, x, z) } }).collect::<Vec<_>>();
                let lines = [0.5, 0.08, 0.92].map(line);
                for bed in beds.clone() {
                    let id = name(j.seed, bed, cell, salt); if unit(id) > 0.6 { continue; }
                    let start_of = |bed: i32| (start(bed, self.seed, 102) * k.bed as f64) as f32; let foot = start_of(bed);
                    let berth = Berth { way, ends, foot, head: mix(foot, start_of(bed.wrapping_add(1)), 1. - self.shelf(bed)), id }; if berth.head - foot < 2.6 { continue; }
                    for q in 1..=steps { if let Some((room, stone)) = self.slab(j, &berth, &lines, q) { found.push(room); out.push(stone); } }
                }
            }
        } found
    }
    fn place_along(&self, j: &Joints, way: usize, d: f32, across: f32) -> [f32; 2] { if way == 0 { self.place(j, d, across) } else { self.place(j, across, d) } }

    /// One of them, if the hill crosses its level in the middle at step `q` of `lines`; nothing if the hill bends, turns away or is not all rock there.
    fn slab(&self, j: &Joints, berth: &Berth, lines: &[Vec<Spot>; 3], q: usize) -> Option<(Cut, Stone)> {
        let level = berth.level(); let middle = crosses(lines[0][q - 1], lines[0][q], level)?;
        let Spot { x, z, .. } = lines[0][q]; let (a, b, _, _) = self.lattice(x, z); if self.kind[a * self.m + b] != j.kind { return None; }
        let rises = lines[0][q].h > lines[0][q - 1].h; let out = if rises { -1f32 } else { 1. }; // which way along the line it faces
        let mut front = middle * out;
        for l in &lines[1..] {
            let near = (q.saturating_sub(2).max(1)..(q + 3).min(l.len())).filter(|i| (l[*i].h > l[*i - 1].h) == rises).find_map(|i| crosses(l[i - 1], l[i], level))?;
            if (near - middle).abs() > 1.7 { return None; } front = front.max(near * out);
        }
        if lines.iter().any(|l| [q - 1, q].iter().any(|i| self.blend(&self.cover, l[*i].x, l[*i].z) < 0.85)) { return None; }

        let [gx, gz] = self.rise(&self.h, x, z); let steep = gx.hypot(gz); let (u, v) = ([j.c, j.s], [-j.s, j.c]); let (n, side) = if berth.way == 0 { (u, v) } else { (v, u) };
        if steep < 1.2 || -(gx * n[0] + gz * n[1]) * out < 0.75 * steep { return None; }
        let mut g = Rng::new(berth.id); let lift = self.blend(&self.lift, x, z);
        let foot = berth.foot; let head = berth.head.min(self.crest(x, z, [gx / steep, gz / steep], 12.) + lift + g.r(-0.2, 0.1)); let tall = head - foot; if tall < 2.4 { return None; }
        let front = front + 0.5 + 0.9 * g.f(); let deep = (2.5 + tall / steep).min(9.); let [a, b] = berth.ends; let half = (b - a) / 2.;

        // room is left in front of it too, and a little less over and under it, where blocks rise and fall more than it does
        let (back, clear) = ((front - deep) * out, (front + 3.) * out); let mut room = [[foot + 0.4, head - 0.1]; 3]; room[berth.way] = [back.min(clear), back.max(clear)]; room[1 - berth.way] = berth.ends;
        let [x, z] = self.place_along(j, berth.way, (front - deep / 2.) * out, (a + b) / 2.); let mid = [x, (foot + head) / 2. - lift, z];
        let faces = slab_faces(&mut g, mid, n.map(|v| v * out), side, [deep, tall, half]);
        Some((room, Stone { slab: true, id: berth.id, tone: g.r(0.9, 1.08), sink: mul(norm([-gx, 1., -gz]), -(tall + 3.).min(15.9)), ..Stone::new(mid, &faces, Use::Body)? }))
    }

    /// Cuts one stone to shape and sets it against the hill; nothing if it would stand clear of it, or lie too deep to show.
    fn stone(&self, j: &Joints, b: Cut, g: &mut Rng) -> Option<Stone> {
        let k = &j.k; let half = [0, 1, 2].map(|q| (b[q][1] - b[q][0]) / 2.); let [u, v, _] = b.map(|q| (q[0] + q[1]) / 2.); let [x, z] = self.place(j, u, v); let (la, lb, _, _) = self.lattice(x, z); if self.kind[la * self.m + lb] != j.kind { return None; } let cover = self.blend(&self.cover, x, z); if cover < 0.4 { return None; } let whole = smooth(0.4, 0.95, cover); // toward where rock gives out it stands no further out than the hill
        let (eu, ev) = ([j.c, j.s], [-j.s, j.c]); let lift = self.blend(&self.lift, x, z); let hs = [(0., 0.), (-1., -1.), (-1., 1.), (1., -1.), (1., 1.)].map(|(a, c): (f32, f32)| self.ground(x + eu[0] * half[0] * a + ev[0] * half[1] * c, z + eu[1] * half[0] * a + ev[1] * half[1] * c)); let (low, high) = hs.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h)));
        let (gx, gz) = { let q = self.rise(&self.h, x, z); (q[0], q[1]) }; let steep = gx.hypot(gz); let (y0, mut y1) = (b[2][0] - lift, b[2][1] - lift); let calm = 1. - 0.85 * self.massiveness([x, (y0 + y1) / 2., z]); if y1 < low - 2.5 { return None; }
        // how far this stretch of the hill stands out: buttresses with broad backs, and squarer masses within them
        let rib = noise(self.seed ^ 53, (self.x0 + x as f64) / k.rib as f64, (self.z0 + z as f64) / k.rib as f64); let out = |u: f32, v: f32| { let (wu, wv) = (u as f64 + j.o[0], v as f64 + j.o[1]); let (p, ..) = cut(wu / (k.long as f64 * 2.4).max(6.), self.seed, 105); let (q, ..) = cut(wv / (k.deep as f64 * 2.8).max(6.), self.seed, 106); 0.45 + k.bulge * (0.55 * odds(self.seed, p, q, 107) + 0.9 * (rib + 0.15).max(0.)) };
        let stand = steep.min(4.) * smooth(0.35, 1.1, steep) * whole; let more = stand * out(u, v); let least = stand * [(1.6, 0.), (-1.6, 0.), (0., 1.6), (0., -1.6)].iter().map(|(a, b)| out(u + a, v + b)).fold(out(u, v), f32::min); // and how far where that is least about it
        let need = |y: f32| y - self.held(k, y + lift, steep) * whole; let top = high + more; if need(y0) + 0.1 > top { return None; }
        let rest = top + 0.25 + 0.5 * g.f() + 0.5 * (1. - calm); // what is left whole stands out a little more, for the hill bends and it does not
        let brow = { let up = [gx / steep.max(1e-3), gz / steep.max(1e-3)]; let far = (eu[0] * up[0] + eu[1] * up[1]).abs() * half[0] + (ev[0] * up[0] + ev[1] * up[1]).abs() * half[1]; self.crest(x, z, up, far + 5.5 + k.bed * 0.3).max(high) + 0.2 * g.f() - 0.02 };
        y1 = y1.min(brow); if y1 - y0 < 0.22 { return None; } if need(y1) > rest { y1 = halve(y0, y1, 7, |y| need(y) <= rest); if y1 - y0 < 0.22 { return None; } } // at a crest nothing stands much over the hill behind it
        let (yc, hy) = ((y0 + y1) / 2., (y1 - y0) / 2.); let mid = [x, yc, z]; if need(y1) < low + least - 0.8 * steep - 0.8 { let wide = [(eu[0] * half[0]).abs() + (ev[0] * half[1]).abs() + 0.05, hy + 0.05, (eu[1] * half[0]).abs() + (ev[1] * half[1]).abs() + 0.05]; let mut s = Stone { lo: sub(mid, wide), hi: add(mid, wide), ..Stone::blank(mid, vec![([0.; 3], 0.); 6].into(), Use::Core) };
            for (q, (n, half)) in [(eu, half[0]), (ev, half[1])].into_iter().enumerate() { for (e, sign) in [1f32, -1.].into_iter().enumerate() { let n = [sign * n[0], 0., sign * n[1]]; s.faces[q * 2 + e] = (n, dot(n, mid) + half + 0.05); } } for (q, up) in [1f32, -1.].into_iter().enumerate() { s.faces[4 + q] = ([0., up, 0.], up * yc + hy + 0.05); } s.sink = mul(norm([-gx, 1., -gz]), -(2.5 + (y1 - low).max(0.)).min(15.9)); return Some(s); } let small = half[0].min(half[1]).min(hy) * 2.;
        let mut faces: Vec<(V3, f32)> = Vec::with_capacity(FACES); let mut reach = [[0f32; 2]; 2]; let up = { let q = self.rise(&self.lift, x, z); let c = |v: f32| v.clamp(-0.3, 0.3); norm([c(q[0]) + g.r(-0.05, 0.05), 1., c(q[1]) + g.r(-0.05, 0.05)]) };
        // the four sides: as far as its joints go, but where it looks down the hill no further out than the hill there, give or take
        let foot = need(y0 + hy * 0.3); for a in 0..2 { let (n, side) = if a == 0 { (eu, ev) } else { (ev, eu) }; let across = (gx * side[0] + gz * side[1]).abs() * half[1 - a] * 0.4; for (e, reach) in reach[a].iter_mut().enumerate() { let s = 1. - 2. * e as f32; let down = -(gx * n[0] + gz * n[1]) * s; let mut o = half[a] + 0.04 + 0.1 * g.f();
            let proud = k.jut * calm * (g.f() + g.f() - 0.95) + 0.5 * (1. - calm); if down > 0.3 { let t = (hs[0] + across + more - foot) / down;
                // nor so far in that the hill comes out in front of it
                let hill = (0..7).map(|q| half[a] * (1. - q as f32 / 3.)).find(|d| [-0.85, 0., 0.85].iter().any(|l| { let l = l * half[1 - a]; self.ground(x + s * n[0] * d + side[0] * l, z + s * n[1] * d + side[1] * l) > y0 + 0.05 })).map_or(-half[a], |d| d + 0.2 + half[a] / 6.);
                if t.max(hill) < -half[a] + 0.12 { return None; } o = o.min((t + proud).max(hill).max(-half[a] + 0.3)); } *reach = o;
            let lean = g.r(-0.03, 0.09) * calm; let turn = g.r(-0.09, 0.09) * calm; let q = norm([s * n[0] + turn * side[0], lean, s * n[1] + turn * side[1]]); faces.push((q, dot(q, [x + s * n[0] * o, yc, z + s * n[1] * o]))); } }
        for s in [1f32, -1.] { let q = mul(up, s); faces.push((q, dot(q, mid) + hy * up[1] + if s < 0. { 0.12 } else { 0.03 + 0.06 * g.f() })); }
        // corners and edges knocked off; a column has all its upright ones cut, and so looks round
        let corner = |a: f32, c: f32, d: f32| { let p = |q: usize, s: f32| if s > 0. { reach[q][0] } else if s < 0. { -reach[q][1] } else { 0. }; let (p, q) = (p(0, a), p(1, c)); [x + eu[0] * p + ev[0] * q, yc + hy * d, z + eu[1] * p + ev[1] * q] };
        let mut chip = |a: f32, c: f32, d: f32, deep: f32, g: &mut Rng| { let w = [a * g.r(0.5, 1.), d * g.r(0.5, 1.) + if d == 0. { g.r(-0.2, 0.2) } else { 0. }, c * g.r(0.5, 1.)]; let n = norm([eu[0] * w[0] + ev[0] * w[2], w[1], eu[1] * w[0] + ev[1] * w[2]]); if faces.len() < FACES { faces.push((n, dot(n, corner(a, c, d)) - deep)); } };
        for (a, c) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] { if k.column > 0. { let l = half[0].min(half[1]) * g.r(0.25, 0.42); chip(a, c, 0., l, g); } else if g.yes(0.5) { let l = small * k.chip * (0.25 + g.f() * g.f()); chip(a, c, 0., l, g); } }
        for (a, c) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] { if g.yes(0.42) { let l = small * k.chip * (0.2 + 0.6 * g.f() * g.f()); chip(a, c, 1., l, g); } } for _ in 0..2 { if g.yes(0.6) { let s = |g: &mut Rng| if g.yes(0.5) { 1. } else { -1. }; let (a, c, d) = (s(g), s(g), s(g)); let l = small * k.chip * g.r(0.6, 1.6); chip(a, c, d, l, g); } }
        if self.size > 100. { faces.truncate(6); }
        let mut s = Stone::blank(mid, std::mem::take(&mut faces).into(), Use::Body); for a in [-1., 1.] { for c in [-1., 1.] { for d in [-1., 1.] { let p = corner(a, c, d); for q in 0..3 { let room = 0.1 + 0.1 * hy; s.lo[q] = s.lo[q].min(p[q] - room); s.hi[q] = s.hi[q].max(p[q] + room); } } } }
         s.tone = g.r(0.84, 1.12);
        // back along the slope until nothing of it stands over the hill
        let n = norm([-gx, 1., -gz]); let far = [0, 1, 2, 3].iter().map(|q| { let p = [if q & 1 == 0 { s.lo[0] } else { s.hi[0] }, s.hi[1], if q & 2 == 0 { s.lo[2] } else { s.hi[2] }]; (p[1] - self.ground(p[0], p[2])) * n[1] }).fold(0f32, f32::max); s.sink = mul(n, -(far + 2.5).min(15.9));
        s.turf = half[0] * half[1] > 0.5 && noise(self.seed ^ 64, (self.x0 + x as f64) / 9., (self.z0 + z as f64) / 9.) + g.r(-0.35, 0.35) > 0.12; Some(s)
    }

    /// Metres out from the stones, roughly, or 9 if there are none close by; below 0 is inside one. Without what is set into them.
    fn rock(&self, p: V3) -> f32 { self.pile().out(p, 9.) }
    /// The same of the hill and the stones together.
    pub fn bare(&self, p: V3) -> f32 { self.whole(p).max(-self.hollow(p, 9.)) }
    /// The same as if there were no caves.
    fn whole(&self, p: V3) -> f32 { self.rock(p).min((p[1] - self.ground(p[0], p[2])) * 0.6) }
    /// Metres from the nearest hollow, below 0 in one, or `most` if there is none so near.
    fn hollow(&self, p: V3, most: f32) -> f32 { self.hollows.iter().fold(most, |d, h| h.out(p, d)) }
    /// How open to the sky a spot in a cave is, or 1 if it is in none.
    fn daylight(&self, p: V3) -> f32 { if self.hollow(p, 0.3) >= 0.3 { return 1.; } self.caves.iter().map(|(off, c)| c.light(sub(p, *off))).fold(0.03, f32::max) }
    fn feel(&self, holds: &Pile, p: V3) -> f32 { let d = self.bare(p); if d < -0.4 { d } else { holds.out(p, d) } }
    /// Whether there is rock over a spot.
    pub fn stands(&self, x: f32, z: f32) -> bool { let h = self.ground(x, z); self.pile().along(x, z).iter().any(|a| a.1 > h + 0.2) }

    /// The rough stones that the faces of a near tile are built up of: stones as small as a hand and as long as an arm, close together, some further out than others.
    /// Where one stands out from what is above it there is something to hold. And what lies loose on the ledges.
    fn rubble(&self, low: f32) -> Rc<Pile> {
        if let Some((at, r)) = &*self.last.borrow() { if *at == low { return r.clone(); } }
        const GAP: f32 = 0.8; let (s, size) = (self.seed, self.size as f32); let (mut set, mut p) = (vec![], vec![]); let within = |s: &Stone, room: f32| s.hi[1] > low - room && s.lo[1] < low + size + room && s.hi[0] > -room && s.lo[0] < size + room && s.hi[2] > -room && s.lo[2] < size + room;
        for b in self.pile().all.iter().chain(&self.hollows).filter(|s| within(s, 1.)) { let inward = !b.sheers.is_empty(); for i in 0..b.n { let mut n = b.faces[i].0; if n[1].abs() > STEEP { continue; } if inward { n = b.wall(i, &mut p); } else { b.face(i, &mut p); } let Some(plan) = self.plan(b, i, n, &p) else { continue }; let Plan { side, up, corner: o, w, h, .. } = plan;
            let shut = |q: V3| if inward { self.bare(add(q, mul(n, -0.05))) > -0.02 || self.bare(add(q, mul(n, 0.05))) < 0. } else { self.pile().out(add(q, mul(n, 0.05)), 0.01) < 0. || q[1] < self.ground(q[0], q[2]) - 0.3 || self.hollow(q, 0.05) < 0.05 }; let mid = add(o, add(mul(side, w / 2.), mul(up, h / 2.))); if shut(mid) && p.iter().all(|q| shut(lerp(*q, mid, 0.05))) { continue; }
            let sides: Vec<(V3, f32)> = (0..p.len()).map(|k| { let e = norm(cross(sub(p[(k + 1) % p.len()], p[k]), n)); (e, dot(e, p[k])) }).collect();
            if inward { self.knobs(&plan, n, &sides, b.wrought, &shut, &mut |stone| if within(&stone, 0.5) { set.push(stone); }); if !b.wrought { continue; } }
            for ([x, y, w, h], id) in pieces(([0., 0., w, h], plan.id), plan.sheer()) { let f = |k: u32| unit(stir(id, k)); if broad(w, h) || f(6) < 0.07 { continue; }
                    let mut r = Rng::new(id); let (xa, xb, ya, yb) = (x, x + w, y + r.r(0., 0.03), y + h - 0.05 * r.f() * r.f());
                    let at = |a: f32, b: f32, c: f32| add(o, add(add(mul(side, a), mul(up, b)), mul(n, c))); let (ca, cb) = ((xa + xb) / 2., (ya + yb) / 2.); let mid = at(ca, cb, 0.); if sides.iter().any(|(e, d)| dot(*e, mid) > d - 0.05) || shut(mid) { continue; }
                    let out = relief(f(7), &mut r); let plane = |v: V3, q: V3| { let v = norm(v); (v, dot(v, q)) }; let slip = |r: &mut Rng, by: f32| r.r(-by, by); let gap = 0.006;
                    let mut faces = vec![plane(add(n, add(mul(side, slip(&mut r, 0.12)), mul(up, slip(&mut r, 0.05).max(-0.03)))), at(ca, cb, out)), plane(add(up, add(mul(side, slip(&mut r, 0.07)), mul(n, slip(&mut r, 0.06)))), at(ca, yb - gap, out)), plane(add(mul(up, -1.), add(mul(side, slip(&mut r, 0.07)), mul(n, r.r(0., 0.3)))), at(ca, ya + gap, out * 0.5)), plane(add(side, add(mul(up, slip(&mut r, 0.14)), mul(n, r.r(0., 0.2)))), at(xb - gap, cb, out)), plane(add(mul(side, -1.), add(mul(up, slip(&mut r, 0.14)), mul(n, r.r(0., 0.2)))), at(xa + gap, cb, out)), plane(mul(n, -1.), at(ca, cb, -0.1))];
                    if r.yes(0.4) { let (a, b) = (if r.yes(0.5) { 1. } else { -1. }, if r.yes(0.35) { 1. } else { -1. }); faces.push(plane(add(mul(side, a * r.r(0.5, 1.)), add(mul(up, b * r.r(0.5, 1.)), mul(n, r.r(0.2, 0.9)))), at(ca + a * (xb - xa) * 0.4, cb + b * (yb - ya) * 0.4, out * 0.9))); }
                    let box_ = [0, 1, 2, 3, 4, 5, 6, 7].map(|k| at(if k & 1 == 0 { xa } else { xb }, if k & 2 == 0 { ya } else { yb }, if k & 4 == 0 { -0.1 } else { out })); for (e, d) in &sides { if box_.iter().any(|q| dot(*e, *q) > d + 0.01) && faces.len() < FACES { faces.push((*e, *d)); } }
                    let mut t = Stone { sink: mul(n, -(out + 0.03)), tone: 0.86 + 0.28 * f(9), kin: Some((b.mid, b.tone)), ..Stone::blank(at(ca, cb, out / 2.), faces.into(), Use::Course) }; for q in box_ { for k in 0..3 { t.lo[k] = t.lo[k].min(q[k] - 0.04); t.hi[k] = t.hi[k].max(q[k] + 0.04); } }
                    if within(&t, 0.5) { set.push(t); } }
        } }
        let n = (size / GAP) as i32; let [ox, oz] = [self.x0, self.z0].map(|q| (q / GAP as f64).round() as i64 as i32); for a in 0..n { for b in 0..n { let mut g = Rng::new(hash(s, ox.wrapping_add(a), oz.wrapping_add(b), 111)); self.litter((a as f32 + 0.5) * GAP, (b as f32 + 0.5) * GAP, &mut g, &mut set); } } set.retain(|s| within(s, 0.5));
        let r = Rc::new(Pile::new(set, size)); *self.last.borrow_mut() = Some((low, r.clone())); r
    }
    /// What stands out of the wall of a cave that water made: knobs and flakes of every size, each with a top to hold it by, crowded where the wall is to be climbed. With `few`, only as many as it takes to get up.
    fn knobs(&self, l: &Plan, n: V3, sides: &[(V3, f32)], few: bool, shut: &dyn Fn(V3) -> bool, put: &mut dyn FnMut(Stone)) {
        const APART: f32 = 0.42; let (across, up) = ((l.w / APART).ceil() as i32, (l.h / APART).ceil() as i32); let sheer = l.sheer(); if sheer >= 0.9 { return; }
        // up a wall that is to be climbed there is always one good hold over another, though never in a line
        let line = |b: i32| ((l.w / 2. + 0.45 * (b as f32 * 1.9 + (l.id & 63) as f32).sin()) / APART) as i32;
        for a in 0..across { for b in 0..up { let id = name(l.id, a, b, 115); let mut g = Rng::new(id); let sure = sheer < 0.2 && ((a - line(b)).abs() + (b % 3 - 1).abs()) < 2; if (few || g.f() < 0.12 + 0.95 * sheer) && !sure { continue; }
            let size = (0.07 + 0.19 * g.f() * g.f() + 0.03 * g.f()).max(if few { 0.2 } else if sure { 0.11 } else { 0. }); let (half, tall, out) = (size * g.r(0.9, 1.7), size * g.r(0.5, 1.1), size * g.r(0.45, 0.8));
            let mid = add(l.corner, add(mul(l.side, (a as f32 + g.r(0.1, 0.9)) * APART), mul(l.up, (b as f32 + g.r(0.1, 0.9)) * APART))); if sides.iter().any(|(e, d)| dot(*e, mid) > d - half * 0.8) || shut(mid) { continue; }
            let tilt = g.r(-0.22, 0.22); let (side, up) = (norm(add(l.side, mul(l.up, tilt))), norm(sub(l.up, mul(l.side, tilt)))); let plane = |v: V3, far: f32| { let v = norm(v); (v, dot(v, mid) + far) }; let slip = |g: &mut Rng| g.r(-0.25, 0.25);
            let mut faces = vec![plane(add(up, mul(n, g.r(-0.1, 0.12))), tall), plane(add(n, add(mul(side, slip(&mut g)), mul(up, slip(&mut g)))), out), plane(add(mul(up, -1.), mul(n, g.r(0.5, 1.2))), tall * 0.8), plane(mul(n, -1.), 0.15)];
            for s in [1f32, -1.] { faces.push(plane(add(mul(side, s), add(mul(n, g.r(0.2, 0.9)), mul(up, slip(&mut g)))), half)); faces.push(plane(add(mul(side, s), add(mul(up, -g.r(0.4, 1.1)), mul(n, g.r(0.2, 0.8)))), half * 0.85)); }
            if let Some(mut s) = Stone::new(mid, &faces, Use::Course) { s.sink = mul(n, -(out + 0.03)); s.tone = g.r(0.92, 1.1); s.id = id; put(s); }
        } }
    }
    /// How the face of a great stone is laid out, if it is steep and large enough to be built of others. Some stretches of a hill are sheer, a few strides across or a whole cliff.
    fn plan(&self, b: &Stone, i: usize, n: V3, p: &[V3]) -> Option<Plan> {
        if b.small() || p.is_empty() || n[1].abs() > STEEP { return None; } let (side, up) = self.lie(b, i, n); let ends = |d: V3| p.iter().map(|q| dot(sub(*q, b.mid), d)).fold([f32::MAX, f32::MIN], |a, v| [a[0].min(v), a[1].max(v)]); let (a, c) = (ends(side), ends(up)); let fine = |v: f32| (v * FINE).round() / FINE; let (w, h) = (fine(a[1] - a[0]), fine(c[1] - c[0])); if w < 0.3 || h < 0.25 { return None; }
        let out = dot(sub(p[0], b.mid), n); let corner = add(b.mid, add(mul(n, out), add(mul(side, a[0]), mul(up, c[0])))); let (wx, wy, wz) = (self.x0 + b.mid[0] as f64, b.mid[1] as f64, self.z0 + b.mid[2] as f64); let id = hash(b.id, i as i32, 0, 107);
        let bare = noise3(self.seed ^ 71, wx / 15., wy / 11., wz / 15.) + 0.7 * noise3(self.seed ^ 72, wx / 70., wy / 60., wz / 70.); let sheer = if let Some(own) = b.sheers.get(i) { *own } else if b.slab { 1. } else { (0.85 * smooth(-0.12, 0.12, bare)).max(0.97 * self.massiveness(b.mid)) }; let sheer = (sheer * 255.) as u32; Some(Plan { side, up, corner, w, h, id: (id & 0xFF_FFFF | 1) | sheer << 24 })
    }
    /// Which way beds run across a face, and which way they are piled: they dip, the same way for some distance about. Smooth faces are measured level.
    fn lie(&self, b: &Stone, i: usize, n: V3) -> (V3, V3) {
        let side = norm(cross([0., 1., 0.], n)); let up = cross(n, side);
        if b.slab || b.wrought || b.sheers.get(i).is_some_and(|s| *s >= 0.9) { return (side, up); }
        let (x, z) = (self.x0 + b.mid[0] as f64, self.z0 + b.mid[2] as f64); let dip = |salt: u32| 0.5 * noise(self.seed ^ salt, x / 75., z / 75.) + 0.1 * noise(self.seed ^ salt, x / 11., z / 11.);
        let t = (dip(74) * side[0] + dip(75) * side[2]).clamp(-0.3, 0.3); let (s, c) = t.sin_cos();
        (add(mul(side, c), mul(up, s)), sub(mul(up, c), mul(side, s)))
    }
    /// What has come down and lodged on the ledges over a spot: grit mostly, stones here and there, seldom a block, thickest in patches.
    fn litter(&self, a: f32, b: f32, g: &mut Rng, out: &mut Vec<Stone>) {
        let much = smooth(-0.1, 0.5, noise(self.seed ^ 70, (self.x0 + a as f64) / 6., (self.z0 + b as f64) / 6.)); let (x, z) = (a + g.r(-0.4, 0.4), b + g.r(-0.4, 0.4)); if g.f() > much { return; }
        for top in self.pile().along(x, z).into_iter().map(|s| s.1).filter(|t| self.bare([x, t + 0.12, z]) > 0.05 && (self.hollows.is_empty() || self.bare([x, t - 0.06, z]) < 0.)) { let mut g = Rng::new(hash(self.seed, ((self.x0 + x as f64) * 50.) as i64 as i32, (top * 50.) as i32, 112));
            let r = 0.07 + 0.12 * g.f() + 0.3 * g.f().powi(6); let squat = g.r(0.6, 0.95); let mid = [x, top + r * squat * 0.4, z]; let mut at = g.r(0., 6.); let faces: [(V3, f32); 9] = std::array::from_fn(|k| { let up = 1. - 2. * (k as f32 + 0.5) / 9.; at += 2.4 + g.r(-0.4, 0.4); let w = (1. - up * up).sqrt(); let n = norm([w * at.cos(), up / squat, w * at.sin()]); (n, dot(n, mid) + r * g.r(0.75, 1.)) });
            if let Some(mut s) = Stone::new(mid, &faces, Use::Rubble) { s.sink = [0., -(s.hi[1] - top + 0.03).min(0.59), 0.]; s.tone = g.r(0.85, 1.1); out.push(s); }
        }
    }
}
/// A stretch along the top of a stone, where there may be an edge for a hand: the middle of it, which way it runs and half its length; which way along x or z it is held from, and which way it really faces.
#[derive(Clone, Copy)]
struct Hold { p: V3, side: V3, w: f32, n: [f32; 2], face: [f32; 2] }

/// The nearest to it of the four ways that an edge can be held from.
fn toward(n: V3) -> [f32; 2] { if n[0].abs() > n[2].abs() { [n[0].signum(), 0.] } else { [0., n[2].signum()] } }

/// The stones of a tile to be drawn: places, which way they face, thirty-two bytes for each corner, and triangles.
/// The bytes: colour of what lies or grows on the ground there, and whether that grows on top of it; colour of the stone, and how far over the ground it is; snow, how open to the sky, wet, and how light it is beside the rest (128 is the same); then which way it goes into the hill, about 128, and 0 if it is part of the hill or 1 if it is set into it or lies on it; how far it is from four edges of its face, of `EDGE`; and, two bytes each and of `FINE`, how far along and up the face it is and how wide and high that is, and the four of the face's number, as `Plan` has them, or 0.
#[derive(Default)]
pub struct Skin { pub pos: Vec<f32>, pub nor: Vec<f32>, pub mat: Vec<u8>, pub idx: Vec<u32>, /** which of the 64 tiles a quarter as wide has any of it, 1 or 0 */ pub parts: Vec<f32>, /** where in `idx` begin the stones whose middles lie in each of those, and where the last end */ pub from: Vec<f32> }
/// What `Rock::over_ground` counts from and in, in metres.
pub const BELOW: f32 = 8.;
pub const OVER: f32 = 13.;
/// How far, in metres, the furthest that a stone may go into the hill: for those of the hill, and for the small ones.
pub const SINK: [f32; 2] = [16., 0.6];
/// What an edge for a hand counts the turn of its stone's face in, from the way it is held, in radians.
pub const SLANT: f32 = 0.05;
/// And what it counts from: that much is no turn at all.
pub const STRAIGHT: f32 = 32.;
/// How far back from an edge its box for hands goes, and how far down.
pub const DEEP: f32 = 0.16;
pub const TALL: f32 = 0.09;
/// What a box is, as the climber counts it: an edge to hold, the body of the rock, an edge with room for fingertips only; and no box, but a face to run along.
pub const EDGE_TOP: f32 = 2.;
const BODY: f32 = 4.;
const CRIMP: f32 = 5.;
/// None of these is made here: the box of a turned block of masonry, which is only roughly where that is.
pub const ROUGH: f32 = 0.;
/// Nor this: the same for a step of one that slopes.
pub const SLAT: f32 = 8.;
const RUN: f32 = 6.;
/// Nor this: a column of the map where the ground is not solid all the way down, and is told in boxes.
const PIERCED: f32 = 7.;
/// How far about a cave that is so: further than a body is wide.
const BESIDE: f32 = 1.2;
/// How far from an edge, in metres, is as far as it goes.
pub const EDGE: f32 = 8.;

impl Rock {
    /// Draws the stones whose middles lie between `low` and as much higher as the tile is wide. Near tiles have only the small ones, to be drawn over the wider tile that has the great. In the widest tiles, seen from far off, blocks are split less, but for where the rock ends, and have only their six great faces.
    pub fn skin(&self, w: &mut World, low: f32) -> Skin {
        let mut out = Skin { parts: vec![0.; 64], ..Default::default() }; let size = self.size as f32; let mine = |s: &&Stone| s.mid[0] >= 0. && s.mid[0] < size && s.mid[2] >= 0. && s.mid[2] < size && s.mid[1] >= low && s.mid[1] < low + size; if self.span[0] >= self.span[1] || low > self.span[1] || low + size < self.span[0] { return out; }
        let far = self.size > 100.; let near = if self.size <= NEAR { self.rubble(low) } else { Rc::default() }; let set = &*near; let mut p = vec![];
        let great: &[Stone] = if self.size <= NEAR { &[] } else { &self.pile().all }; let hollows: &[Stone] = if self.size <= NEAR { &[] } else { &self.hollows };
        // a stone, or a cave, reaches into parts and tiles that its middle is not in, and what is there is asked for by these
        for [lo, hi] in great.iter().chain(&set.all).map(|s| [s.lo, s.hi]).chain(self.within.iter().copied()) { let reach = [0, 1, 2].map(|k| { let from = if k == 1 { low } else { 0. }; [lo[k] - 0.5, hi[k] + 0.5].map(|v| ((v - from) / size * 4.).floor() as i32) }); let [a, b, c] = reach.map(|[lo, hi]| lo.max(0)..=hi.min(3)); for a in a { for b in b.clone() { for c in c.clone() { out.parts[(a + 4 * b + 16 * c) as usize] = 1.; } } } }
        let cell = |s: &Stone| { let q = |v: f32| ((v / size * 4.) as usize).min(3); q(s.mid[0]) + 4 * q(s.mid[1] - low) + 16 * q(s.mid[2]) }; let mut own: Vec<&Stone> = great.iter().chain(hollows).chain(&set.all).filter(mine).collect(); own.sort_by_key(|s| cell(s));
        for s in own { while out.from.len() <= cell(s) { out.from.push(out.idx.len() as f32); }
            let (x, y, z) = (s.mid[0], s.mid[1], s.mid[2]); let mut mat: Option<[u8; 16]> = None;
            let inward = !s.sheers.is_empty(); let cutting: Vec<&Stone> = self.hollows.iter().filter(|h| !std::ptr::eq(*h, s) && (0..3).all(|q| h.lo[q] < s.hi[q] && h.hi[q] > s.lo[q])).collect();
            if !inward && cutting.is_empty() && s.hi[1] < self.ground(x, z) - 1. - 2. * (s.hi[0] - s.lo[0]).max(s.hi[2] - s.lo[2]) { continue; } for i in 0..s.n { let mut n = s.faces[i].0; if !s.small() && far && n[1] < -0.5 { continue; } /* too far off to be seen from beneath */
                if inward { n = s.wall(i, &mut p); } else { s.face(i, &mut p); } if p.is_empty() { continue; } let mid = mul(p.iter().fold([0.; 3], |a, q| add(a, *q)), 1. / p.len() as f32);
                // what is against another stone or under the ground is never seen
                let shut = |q: V3| self.pile().out(add(q, mul(n, 0.03)), 0.01) < 0. || q[1] < self.ground(q[0], q[2]) - 0.8; if !inward && !s.small() && (cutting.is_empty() || !cutting.iter().any(|h| h.touches(&p))) && shut(mid) && p.iter().all(|q| shut(lerp(*q, mid, 0.02))) && p.iter().enumerate().all(|(k, q)| shut(lerp(mul(add(*q, p[(k + 1) % p.len()]), 0.5), mid, 0.02))) { continue; } if s.what == Use::Course && (i == 5 || { let against = |q: V3| { let q = add(lerp(q, mid, 0.12), mul(n, 0.045)); set.out(q, 0.01) < 0. || self.bare(q) < 0. }; against(mid) && p.iter().all(|q| against(*q)) }) { continue; }
                let base = mat.get_or_insert_with(|| self.stuff(w, s, x, y, z)); let area = (2..p.len()).map(|k| len(cross(sub(p[k - 1], p[0]), sub(p[k], p[0]))) / 2.).sum::<f32>(); if area < if far { 0.8 } else if self.size > NEAR && !s.small() { 0.06 } else { 0. } { continue; }
                // how far each corner is from the four longest edges: the page finds from that how far any spot is from the nearest
                let mut edges: Vec<(f32, V3, f32)> = (0..p.len()).map(|k| { let v = sub(p[(k + 1) % p.len()], p[k]); let e = norm(cross(n, v)); (len(v), e, dot(e, p[k])) }).collect(); edges.sort_by(|a, b| b.0.total_cmp(&a.0));
                let off = if s.small() { 0.12 } else { 0.5 }; let open: Vec<f32> = p.iter().map(|q| smooth(-0.4, 0.9, self.feel(set, add(add(*q, mul(sub(mid, *q), 0.05)), add(mul(n, off), [0., 0.1 * off, 0.]))) / off)).collect(); let mean = open.iter().sum::<f32>() / open.len() as f32; // corners in a nook are darker, but not so much that a flat face looks bent
                let plan = if inward && !s.wrought { None } else { self.plan(s, i, n, &p) }; let two = |v: f32| ((v * FINE).round().clamp(0., 65535.) as u16).to_le_bytes();
                let pieces = if inward { self.in_rock(self.own(s, n, &p, &cutting)) } else if cutting.is_empty() || s.small() /* it stands out of the wall, in the hollow, and is held there */ { vec![p.clone()] } else { less(p.clone(), &cutting) }; let is_whole = pieces.len() == 1 && pieces[0].len() == p.len(); let sheltered = inward || s.small() && !cutting.is_empty(); // nothing grows or lies there
                for piece in pieces { let first = (out.pos.len() / 3) as u32;
                    for (k, q) in piece.iter().enumerate() { out.pos.extend(q); out.nor.extend(n); let mut m = *base; let open = if is_whole { open[k] } else { mean }; m[7] = if sheltered { 255 } else { self.over_ground(*q) }; m[9] = (mix(0.35, 1., mix(mean, open, 0.4)) * self.daylight(*q) * 255.) as u8; if sheltered { m[8] = 0; } out.mat.extend(m); out.mat.extend::<[u8; 4]>(std::array::from_fn(|c| edges.get(c).map_or(255, |(_, e, d)| ((dot(*e, *q) - d) / EDGE * 255.).round().clamp(0., 255.) as u8)));
                        match &plan { None => out.mat.extend([0; 12]), Some(l) => { let at = sub(*q, l.corner); for v in [dot(at, l.side), dot(at, l.up), l.w, l.h] { out.mat.extend(two(v)); } out.mat.extend(l.id.to_le_bytes()); } } }
                    for k in 2..piece.len() as u32 { out.idx.extend([first, first + k - 1, first + k]); }
                }
            }
        } while out.from.len() < 65 { out.from.push(out.idx.len() as f32); } out
    }
    /// What is a hollow's own of one of its walls, that looks along `n`. Where it lies in one plane with another's, it is the earlier one's.
    fn own(&self, s: &Stone, n: V3, wall: &[V3], cutting: &[&Stone]) -> Vec<Vec<V3>> {
        const HAIR: f32 = 0.002;
        let (first, rest): (Vec<&Stone>, Vec<&Stone>) = cutting.iter().partition(|h| std::ptr::from_ref::<Stone>(**h) < std::ptr::from_ref(s));
        let shifted = |p: Vec<V3>, by: f32| p.into_iter().map(|v| add(v, mul(n, by))).collect::<Vec<V3>>();
        less(shifted(wall.to_vec(), HAIR), &first).into_iter().flat_map(|p| less(shifted(p, -2. * HAIR), &rest)).map(|p| shifted(p, HAIR)).collect()
    }
    /// Of the walls of hollows, what has rock behind it: where a cave opens on the world its walls end. Pieces are halved toward there until they are as small as a hand.
    fn in_rock(&self, pieces: Vec<Vec<V3>>) -> Vec<Vec<V3>> {
        const HAND: f32 = 0.22;
        let (mut todo, mut out) = (pieces, vec![]);
        while let Some(p) = todo.pop() {
            let mid = mul(p.iter().fold([0.; 3], |a, q| add(a, *q)), 1. / p.len() as f32);
            let wide = p.iter().map(|q| len(sub(*q, mid))).fold(0., f32::max); let deep = self.whole(mid);
            if deep < -0.6 * wide || deep < 0. && wide < HAND { out.push(p); continue; }
            if deep > wide || wide < HAND { continue; }
            let q = (0..3).max_by(|a, b| { let long = |q: usize| p.iter().map(|v| (v[q] - mid[q]).abs()).fold(0., f32::max); long(*a).total_cmp(&long(*b)) }).unwrap();
            let mut n = [0f32; 3]; n[q] = 1.; let (a, b) = parted(&p, n, mid[q]);
            for part in [a, b] { if part.len() > 2 { todo.push(part); } }
        }
        out
    }
    /// How far a spot is over ground that something lies or grows on, as a byte: from `BELOW` metres under it, of `OVER` in all. On steep ground nothing does.
    fn over_ground(&self, p: V3) -> u8 { let q = self.rise(&self.h, p[0], p[2]); ((p[1] - self.ground(p[0], p[2]) + BELOW + 4. * smooth(0.8, 1.4, q[0].hypot(q[1]))) / OVER * 255.).clamp(0., 255.) as u8 }
    /// What a stone is made of, as `Skin` packs it.
    fn stuff(&self, w: &mut World, s: &Stone, x: f32, y: f32, z: f32) -> [u8; 16] {
        let (wx, wz) = (self.x0 + x as f64, self.z0 + z as f64); let (a, b, _, _) = self.lattice(x, z); let p = &self.ps[a * self.m + b]; let ground = w.surface(wx, wz, p, 0.9); let (own, y) = match s.kin { Some((mid, tone)) => (tone, mid[1]), None if s.small() => (1., y), None => (s.tone, y) }; let (wx, wz) = match s.kin { Some((mid, _)) => (self.x0 + mid[0] as f64, self.z0 + mid[2] as f64), None => (wx, wz) }; let (c, _) = w.stone(&p.g, wx, wz, y); let c = mul(c, own * (1. + 0.2 * noise(self.seed ^ 65, (wx + wz) / 9., y as f64 / 6.)));
        let top = lerp(ground.grass, ground.loose, if s.turf { 0. } else { ground.bare.max(ground.sand) }); let q = |v: f32| (v.clamp(0., 1.).sqrt() * 255.) as u8; let l = |v: f32| (v.clamp(0., 1.) * 255.) as u8; let much = SINK[(s.small()) as usize]; let to = s.sink.map(|v| (v / much * 127. + 128.).clamp(0., 255.) as u8);
        [q(top[0]), q(top[1]), q(top[2]), if s.turf { l(ground.turf) } else { 0 }, q(c[0]), q(c[1]), q(c[2]), 0, l(ground.snow), 0, l(ground.wet), if s.small() { (s.tone * 128.).min(255.) as u8 } else { 128 }, to[0], to[1], to[2], (s.small()) as u8]
    }

    /// Bare upright faces long enough to run along: from one end at the foot to the other at the top, the open side on the right of whoever goes from the first to the second.
    fn faces_to_run_along(&self, foot: f32, out: &mut Vec<f32>) {
        let (size, mut p) = (self.size as f32, vec![]);
        for s in self.pile().all.iter().chain(&self.hollows) { for i in 0..s.n {
            let mut n = s.faces[i].0; if n[1].abs() > 0.15 { continue; }
            if s.sheers.is_empty() { s.face(i, &mut p); } else { n = s.wall(i, &mut p); } let Some(l) = self.plan(s, i, n, &p) else { continue }; if l.sheer() < 0.9 || l.w < 1.4 || l.h < 1. { continue; }
            let at = |a: f32, b: f32| add(l.corner, add(mul(l.side, a * l.w), mul(l.up, b * l.h))); let mid = at(0.5, 0.5);
            if !(0. ..size).contains(&mid[0]) || !(0. ..size).contains(&mid[2]) || at(0.5, 1.)[1] < foot || at(0.5, 0.)[1] >= foot + size { continue; } // a tall one in every cube it goes through
            if [0.3, 0.5, 0.7].iter().any(|a| { let q = add(at(*a, 0.85), mul(n, 0.3)); self.bare(q) < 0. }) { continue; }
            let (a, b, low, high) = (at(0., 0.5), at(1., 0.5), at(0.5, 0.)[1], at(0.5, 1.)[1]); out.extend([a[0], low, a[2], b[0], high, b[2], RUN]);
        } }
    }

    /// What a body meets and a hand takes, for a near tile: x0 y0 z0 x1 y1 z1 and how solid, as `Ground.addBoxes` in the climber takes them.
    pub fn body(&self, foot: f32) -> Vec<f32> {
        const CELLS: usize = 64; const SIDE: usize = CELLS + 3; let mut out = vec![]; if self.size != NEAR || self.span[0] >= self.span[1] { return out; }
        let (n, size) = (SIDE, self.size as f32); let cell = size / CELLS as f32; let head = foot + size; let at = |a: usize| (a as f32 - 1.) * cell; let mut ground: Vec<f32> = (0..n * n).map(|k| self.ground(at(k / n), at(k % n))).collect(); let hill = ground.clone();
        // over and under a cave the hill is no longer solid all the way down: there its ground is told in boxes too, by squares of four lines
        let pierced: Vec<bool> = (0..n * n).map(|k| { let mid = [k / n, k % n].map(|a| (((a.max(1) - 1) / 2 * 2 + 1) as f32 - 0.5) * cell); self.hollows.iter().any(|h| [0, 2].iter().zip(mid).all(|(q, v)| v > h.lo[*q] - BESIDE && v < h.hi[*q] + BESIDE)) }).collect();
        for k in 0..n * n { if pierced[k] { ground[k] = foot - 50.; } }
        for a in (1..=CELLS).step_by(2) { for b in (1..=CELLS).step_by(2) { if pierced[a * n + b] { let [x, z] = [a, b].map(|a| (a as f32 - 1.5) * cell); out.extend([x, foot, z, x + 2. * cell, head, z + 2. * cell, PIERCED]); } } }
        let near = self.rubble(foot); let set = &*near;
        // upright lines through the rock, and the stretches of each that are inside it, from the top down
        let runs: Vec<Vec<(f32, f32)>> = (0..n * n).map(|k| { let (x, z) = (at(k / n), at(k % n)); let mut all: Vec<(f32, f32)> = self.pile().along(x, z); if pierced[k] { all.push((foot - 60., hill[k])); all = self.hollows.iter().filter_map(|h| h.along(x, z)).fold(all, |all, (a, b)| all.into_iter().flat_map(|(lo, hi)| [(lo, hi.min(a)), (lo.max(b), hi)]).filter(|r| r.1 - r.0 > 0.02).collect()); } all.extend(set.along(x, z)); all.retain(|r| r.1 > ground[k] + 0.05); all.sort_by(|p, q| q.1.total_cmp(&p.1)); let mut v: Vec<(f32, f32)> = vec![]; for r in all { match v.last_mut() { Some(l) if r.1 > l.0 - 0.15 => l.0 = l.0.min(r.0), _ => v.push(r) } }
            if let Some(l) = v.last_mut() { if l.0 < ground[k] + 0.4 { l.0 = foot.min(ground[k] - 1.); } } v.into_iter().filter(|r| r.1 > foot && r.0 < head).map(|r| (r.0.max(foot), r.1.min(head))).collect() }).collect(); if runs.iter().all(|r| r.is_empty()) { return out; }
        let mut whole = [false; CELLS * CELLS / 4]; // what is rock from the top of the tile to the bottom, put in below as few boxes as will do
        for a in (1..=CELLS).step_by(2) { for b in (1..=CELLS).step_by(2) {
            let four = [(a, b), (a + 1, b), (a, b + 1), (a + 1, b + 1)]; let low = four.iter().map(|c| ground[c.0 * n + c.1]).fold(f32::MAX, f32::min);
            if low >= head { continue; } if four.iter().all(|c| runs[c.0 * n + c.1].first() == Some(&(foot, head))) { whole[(a / 2) * (CELLS / 2) + b / 2] = true; continue; }
            let mut all: Vec<(f32, f32)> = four.iter().flat_map(|c| runs[c.0 * n + c.1].iter().copied()).collect(); if all.is_empty() { continue; } let tops: Vec<f32> = four.iter().filter_map(|c| runs[c.0 * n + c.1].first().map(|r| r.1)).collect(); let (t0, t1) = tops.iter().fold((f32::MAX, f32::MIN), |a, t| (a.0.min(*t), a.1.max(*t)));
            let (x, z) = ((a as f32 - 1.5) * cell, (b as f32 - 1.5) * cell); let mut put = |x: f32, z: f32, w: f32, (y0, y1): (f32, f32)| if y1 > low { out.extend([x, y0.max(low - 0.5).min(y1 - 0.1), z, x + w, y1, z + w, BODY]) };
            if tops.len() < 4 || t1 - t0 > 0.12 { for c in four { for r in &runs[c.0 * n + c.1] { put((c.0 as f32 - 1.5) * cell, (c.1 as f32 - 1.5) * cell, cell, *r); } } continue; }
            all.sort_by(|p, q| q.1.total_cmp(&p.1)); let mut cur = all[0]; for r in &all[1..] { if r.1 >= cur.0 - 0.3 { cur.0 = cur.0.min(r.0); } else { put(x, z, cell * 2., cur); cur = *r; } } put(x, z, cell * 2., cur);
        } }
        const HALF: usize = CELLS / 2; for a in 0..HALF { for b in 0..HALF { if !whole[a * HALF + b] { continue; } let mut w = 1; while b + w < HALF && whole[a * HALF + b + w] { w += 1; } let mut l = 1; while a + l < HALF && (b..b + w).all(|b| whole[(a + l) * HALF + b]) { l += 1; }
            for i in a..a + l { for j in b..b + w { whole[i * HALF + j] = false; } } let at = |k: usize| (k as f32 * 2. - 0.5) * cell; out.extend([at(a), foot, at(b), at(a + l), head, at(b + w), BODY]); } }
        // Edges with room for fingers: round the tops of all stones, as they are drawn, and wherever else a ledge has a lip, as at the brink of a pit.
        let mine = |p: &V3| p[0] >= 0. && p[2] >= 0. && p[0] < size && p[2] < size && p[1] >= foot && p[1] < head; let feel = |p: V3| self.feel(set, p); let floor = |p: V3| if self.hollows.is_empty() || self.hollow(p, 0.5) >= 0.5 { self.ground(p[0], p[2]) } else { f32::MIN };
        let mut put = |i: usize, s: f32, e: f32, y: f32, (lo, hi): (f32, f32), slant: f32, crimp: bool| { let mut a = [0f32; 3]; let mut b = [0f32; 3]; let back = e - s * if crimp { 0.03 } else { DEEP }; a[i * 2] = e.min(back); b[i * 2] = e.max(back); a[1] = y - TALL; b[1] = y; a[2 - i * 2] = lo; b[2 - i * 2] = hi; out.extend(a); out.extend(b); out.push(if crimp { CRIMP } else { EDGE_TOP } + 8. * (1 << (i * 2 + (s < 0.) as usize)) as f32 + 128. * (slant / SLANT + STRAIGHT).round()); };
        // whatever lies along an edge that is told already is not told again
        let mut told = Told::default();
        let mut tell = |hold: &Hold, apart: f32, own: &dyn Fn(&V3) -> bool| { let Some(row) = Row::new(hold, apart) else { return }; let i = hold.across(); let is_open = |p: &V3| own(p) && p[1] > floor(*p) + 0.2 && feel(add(*p, [hold.face[0] * 0.06, -0.03, hold.face[1] * 0.06])) > 0.;
            let spots: Vec<_> = row.spots(&feel, is_open).map(|s| s.filter(|(at, l)| l.y > floor(*at) + 0.3 && !told.is(*at, hold.n))).collect();
            for (from, to, l) in row.edges(&feel, &spots) { put(i, hold.n[i], l.e, l.y, (from, to), hold.slant(), l.crimp); let end = |c: f32| { let mut p = [0., l.y, 0.]; p[2 - i * 2] = c; p[i * 2] = l.e + row.lean(c - (from + to) / 2.); p }; told.note(end(from), end(to), hold.n); } };
        let mut p = vec![]; let here = |s: &&Stone| (0..3).all(|q| { let from = if q == 1 { foot } else { 0. }; s.hi[q] > from && s.lo[q] < from + size }); for s in self.pile().all.iter().filter(here).chain(set.all.iter().filter(here)) { s.tops(&mut p, &mut |hold| tell(&hold, 0.13, &mine)); }
        let mut edge = |p: V3, n: [f32; 2], w: f32| tell(&Hold { p, side: [n[1].abs(), 0., n[0].abs()], w, n, face: n }, 0.08, &|_| true);
        for a in 1..=CELLS { for b in 1..=CELLS { for &(_, top) in &runs[a * n + b] { for (da, db) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let next = &runs[(a as i32 + da) as usize * n + (b as i32 + db) as usize]; if top >= head || next.iter().any(|r| r.0 < top && r.1 > top - 0.3) { continue; } if runs[(a as i32 - da) as usize * n + (b as i32 - db) as usize].iter().any(|r| r.0 < top + 0.3 && r.1 > top + 0.35) { continue; } // too steep behind it
            edge([at(a), top, at(b)], [da as f32, db as f32], cell / 2.); } } } }
        self.faces_to_run_along(foot, &mut out); out
    }
}

impl Hold {
    /// Which of its two numbers in `n` says how it is held: 0 from along x, 1 from along z.
    fn across(&self) -> usize { (self.n[0] == 0.) as usize }
    /// How far its stone's face is turned from the way it is held, as near as the climber is told.
    fn slant(&self) -> f32 { let (n, face) = (self.n, self.face); ((n[0] * face[1] - n[1] * face[0]).atan2(n[0] * face[0] + n[1] * face[1]) / SLANT).round() * SLANT }
}
/// What edges are told of already, and which way each is held from, by the cubes of space it goes through.
#[derive(Default)]
struct Told(std::collections::HashMap<[i32; 3], Vec<(V3, V3, [f32; 2])>>);
impl Told {
    /// As near as this to an edge is on it.
    const ON: f32 = 0.035; const WIDE: f32 = 0.5;
    fn is(&self, p: V3, n: [f32; 2]) -> bool { self.0.get(&p.map(|v| (v / Self::WIDE).floor() as i32)).is_some_and(|all| all.iter().any(|(a, b, m)| *m == n && len(sub(p, nearest_on(*a, *b, p))) < Self::ON)) }
    fn note(&mut self, a: V3, b: V3, n: [f32; 2]) {
        let [x, y, z] = std::array::from_fn::<_, 3, _>(|q| { let cell = |v: f32| (v / Self::WIDE).floor() as i32; cell(a[q].min(b[q]) - Self::ON)..=cell(a[q].max(b[q]) + Self::ON) });
        for x in x { for y in y.clone() { for z in z.clone() { self.0.entry([x, y, z]).or_default().push((a, b, n)); } } }
    }
}
fn nearest_on(a: V3, b: V3, p: V3) -> V3 { let d = sub(b, a); lerp(a, b, (dot(sub(p, a), d) / dot(d, d).max(1e-9)).clamp(0., 1.)) }
/// The top of a stone, felt for all along, so that whatever looks as if it could be held can be, and no further than it goes: at so many spots, a step apart.
struct Row<'a> { hold: &'a Hold, many: usize, step: f32 }
impl Row<'_> {
    fn new(hold: &Hold, apart: f32) -> Option<Row<'_>> { let long = 2. * hold.w * hold.side[2 - hold.across() * 2].abs(); let many = (long / apart).round().max(1.); (long >= 0.07).then_some(Row { hold, many: many as usize, step: long / many }) }
    /// So many steps along it.
    fn at(&self, steps: f32) -> V3 { let h = self.hold; add(h.p, mul(h.side, (steps / self.many as f32 - 0.5) * 2. * h.w * h.side[2 - h.across() * 2].signum())) }
    /// The lip in the middle of each step, if there is one, and where it is.
    fn spots<'b>(&'b self, feel: &'b dyn Fn(V3) -> f32, is_own: impl Fn(&V3) -> bool + 'b) -> impl Iterator<Item = Option<(V3, Lip)>> + 'b {
        (0..self.many).map(move |k| { let mut p = self.at(k as f32 + 0.5); if !is_own(&p) { return None; } let l = lip(feel, p, self.hold.n)?; p[self.hold.across() * 2] = l.e; p[1] = l.y; Some((p, l)) })
    }
    /// The edges there are along it: from where, to where, and the lip in the middle. A stone that lies askew gets a row of shorter ones, for boxes do not lie so.
    fn edges(&self, feel: &dyn Fn(V3) -> f32, spots: &[Option<(V3, Lip)>]) -> Vec<(f32, f32, Lip)> {
        const LONGEST_ASKEW: f32 = 0.6;
        let most = if self.hold.slant().abs() > 0.12 { LONGEST_ASKEW } else { f32::MAX }; let along = |at: &V3| at[2 - self.hold.across() * 2]; let mut all = vec![]; let mut from = 0;
        while from < spots.len() {
            let Some((first, l)) = &spots[from] else { from += 1; continue }; let goes_on = |k: usize| spots.get(k).and_then(Option::as_ref).is_some_and(|(at, m)| along(at) - along(first) + self.step <= most && l.goes_on_as(m, self.lean(along(at) - along(first))));
            let mut last = from; while goes_on(last + 1) { last += 1; }
            let end = spots[last].as_ref().unwrap(); let (a, b) = (along(first) - self.goes_on(feel, spots, from, -1.), along(&end.0) + self.goes_on(feel, spots, last, 1.));
            let middle = (from + last) / 2; let (at, m) = spots[middle].as_ref().unwrap(); all.push((a, b, Lip { e: m.e + self.lean((a + b) / 2. - along(at)), y: (l.y + end.1.y) / 2., crimp: l.crimp })); from = last + 1;
        }
        all
    }
    /// How much further out its stone is so far along it.
    fn lean(&self, along: f32) -> f32 { along * self.hold.slant().tan() * if self.hold.across() == 0 { -1. } else { 1. } }
    /// How far the edge goes on to one side of a spot: half a step, unless the stone ends sooner or has a corner off.
    fn goes_on(&self, feel: &dyn Fn(V3) -> f32, spots: &[Option<(V3, Lip)>], k: usize, way: f32) -> f32 {
        const NEARLY_HALF: f32 = 0.45;
        if spots.get(k.wrapping_add_signed(way as isize)).is_some_and(Option::is_some) { return self.step / 2.; }
        let lean = self.lean(way * NEARLY_HALF * self.step);
        let is_same = |l: &Lip| lip(feel, self.at(k as f32 + 0.5 + way * NEARLY_HALF), self.hold.n).is_some_and(|m| l.goes_on_as(&m, lean));
        if spots[k].is_some_and(|(_, l)| is_same(&l)) { self.step / 2. } else { (self.step * 0.2).max(0.025) }
    }
}

/// An edge fingers fit over: where across it, and how high, it is; and whether there is room for no more than their tips.
#[derive(Clone, Copy)]
struct Lip { e: f32, y: f32, crimp: bool }
impl Lip {
    /// Whether another lip is the same edge further along, where that is so much further out.
    fn goes_on_as(&self, next: &Lip, lean: f32) -> bool { self.crimp == next.crimp && (next.e - self.e - lean).abs() < 0.02 && (next.y - self.y).abs() < 0.02 }
}
/// How far back from an edge there must be room over it: for fingers, and for their tips.
const FINGERS: f32 = 0.045;
const TIPS: f32 = 0.012;

/// The edge at a spot: for whole fingers if there is room, or else for their tips.
fn lip(feel: &dyn Fn(V3) -> f32, p: V3, n: [f32; 2]) -> Option<Lip> {
    let held = |deep: f32, crimp: bool| edge_with_room(feel, p, n, deep).map(|(e, y)| Lip { e, y, crimp });
    held(FINGERS, false).or_else(|| held(TIPS, true))
}
/// Feels outward from a spot on top of an edge for where it ends, and how high it is there; nothing if there is less room over it than `deep`.
fn edge_with_room(feel: &dyn Fn(V3) -> f32, p: V3, n: [f32; 2], deep: f32) -> Option<(f32, f32)> {
    const UNDER: f32 = 0.035;
    let i = (n[0] == 0.) as usize * 2;
    let s = n[i / 2];
    let inside = |o: f32, y: f32| { let mut q = p; q[i] += s * o; q[1] = y; feel(q) < 0. };
    let (mut y, mut far) = (p[1], 0.);
    for _ in 0..2 { // out to the front, then up or down to the top of it
        let mut o = -0.12;
        if !inside(o, y - UNDER) { return None; }
        while o < 0.36 && inside(o + 0.06, y - UNDER) { o += 0.06; }
        if o >= 0.36 { return None; }
        far = halve(o, o + 0.06, 5, |m| inside(m, y - UNDER));
        let (low, high) = (y - 0.12, y + 0.16);
        if !inside(far - deep, low) || inside(far - deep, high) { return None; }
        y = halve(low, high, 5, |m| inside(far - deep, m));
    }
    let leans_back = deep == TIPS && !inside(far - 0.004, y - 0.01); // there is room for tips only because the face slopes away, not because there is an edge
    let blocked = inside(far + 0.05, y - 0.04) || inside(far + 0.08, y + 0.03) || inside(far - deep + 0.005, y + 0.045);
    if blocked || leans_back { return None; }
    // it is at the brink that it is drawn and held, and a top may slope down to that
    let brink = if inside(far - 0.008, y - 0.06) { halve(y - 0.06, y + 0.02, 4, |m| inside(far - 0.008, m)) } else { y };
    Some((p[i] + s * far, brink))
}
/// Where between `a`, for which something holds, and `b`, for which it does not, it stops holding.
fn halve(mut a: f32, mut b: f32, times: u32, holds: impl Fn(f32) -> bool) -> f32 {
    for _ in 0..times { let m = (a + b) / 2.; if holds(m) { a = m } else { b = m } }
    (a + b) / 2.
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Steep places of a world: where the foot is, the way up, and how tall.
    fn cliffs(w: &mut World, most: usize) -> Vec<([f64; 4], f32)> {
        let mut v: Vec<([f64; 4], f32)> = vec![]; for k in 0..6400 { let (x, z) = ((k % 80) as f64 * 83. - 3300., (k / 80) as f64 * 83. - 3300.); let p = w.point(x, z, 6.); let (gx, gz) = (w.point(x + 6., z, 6.).h - p.h, w.point(x, z + 6., 6.).h - p.h); let s = gx.hypot(gz); if s < 7.5 || p.edge < 40. || v.len() >= most { continue; }
            let (ux, uz) = ((gx / s) as f64, (gz / s) as f64); let mut at = |t: f64| w.height(x + ux * t, z + uz * t); let (mut a, mut b) = (0., 0.); while a > -30. && at(a) - at(a - 2.) > 1.8 { a -= 2.; } while b < 30. && at(b + 2.) - at(b) > 1.8 { b += 2.; } let tall = at(b) - at(a); if tall < 8. || v.iter().any(|c| (c.0[0] - x).hypot(c.0[1] - z) < 400.) { continue; }
            let (fx, fz) = (x + ux * a, z + uz * a); let p = w.point(fx, fz, 0.); if p.h > p.level + 1. && [a, 0., b].iter().all(|t| w.path(x + ux * t, z + uz * t) > 14.) { v.push(([fx, fz, ux, uz], tall)); } } v
    }
    /// The boxes for hands and feet about a line up a hill, in the world's own places.
    fn boxes(w: &mut World, [x, z, ux, uz]: [f64; 4], wide: f64, tall: f32) -> Vec<[f64; 7]> {
        let mut out = vec![]; let mut done = std::collections::HashSet::new(); let foot = w.height(x, z); let run = tall + 4.;
        for a in 0..=(run as i32 + 12) { for b in -(wide as i32)..=wide as i32 { let (px, pz) = (x + ux * (a - 12) as f64 - uz * b as f64, z + uz * (a - 12) as f64 + ux * b as f64); done.insert(((px / NEAR).floor() as i32, (pz / NEAR).floor() as i32)); } }
        for (i, j) in done { let r = Rock::new(w, i as f64 * NEAR, j as f64 * NEAR, NEAR); for y in ((foot - 4.) as f64 / NEAR).floor() as i32..=((foot + tall + 6.) as f64 / NEAR).floor() as i32 { for b in r.body(y as f32 * NEAR as f32).chunks(7).filter(|b| b[6] != RUN && b[6] != PIERCED) { let o = [i as f64 * NEAR, 0., j as f64 * NEAR]; out.push(std::array::from_fn(|q| b[q] as f64 + if q < 6 { o[q % 3] } else { 0. })); } } } out
    }
    /// Whether someone could get up: from the open ground at the foot, over every ledge feet fit on and every hold hands reach, as high as that goes.
    fn highest(w: &mut World, at: [f64; 4], foot: f32, all: &[[f64; 7]]) -> f64 {
        type Near = std::collections::HashMap<(i32, i32), Vec<usize>>; let cell = |x: f64, z: f64| (x.floor() as i32, z.floor() as i32); let about = |m: &Near, x: f64, z: f64| -> Vec<usize> { let c = cell(x, z); (0..9).filter_map(|q| m.get(&(c.0 + q % 3 - 1, c.1 + q / 3 - 1))).flatten().copied().collect() };
        let (mut rock, mut spots): (Near, Near) = Default::default(); let mut v: Vec<([f64; 3], bool)> = vec![]; for (k, b) in all.iter().enumerate() { if b[6] == 4. { rock.entry(cell(b[0], b[2])).or_default().push(k); } else { v.push(([(b[0] + b[3]) / 2., b[4], (b[2] + b[5]) / 2.], false)); } }
        let mut stand: Vec<[f64; 3]> = all.iter().filter(|b| b[6] == 4.).map(|b| [(b[0] + b[3]) / 2., b[4], (b[2] + b[5]) / 2.]).collect(); for i in -28..90 { for j in -20..=20 { let (x, z) = (at[0] + at[2] * i as f64 * 0.5 - at[3] * j as f64 * 0.5, at[1] + at[3] * i as f64 * 0.5 + at[2] * j as f64 * 0.5); let h = w.height(x, z) as f64; if (w.height(x + 1., z) as f64 - h).hypot(w.height(x, z + 1.) as f64 - h) < 0.95 { stand.push([x, h, z]); } } }
        for p in stand { let free = !about(&rock, p[0], p[2]).into_iter().any(|k| { let b = &all[k]; b[0] < p[0] + 0.2 && b[3] > p[0] - 0.2 && b[2] < p[2] + 0.2 && b[5] > p[2] - 0.2 && b[4] > p[1] + 0.52 && b[1] < p[1] + 1.75 }); if free { v.push((p, true)); } }
        for (k, p) in v.iter().enumerate() { spots.entry(cell(p.0[0], p.0[2])).or_default().push(k); }
        let mut got: Vec<bool> = v.iter().map(|(p, feet)| *feet && p[1] < foot as f64 + 1.5).collect(); let mut todo: Vec<usize> = (0..v.len()).filter(|k| got[*k]).collect(); let mut high = 0f64;
        while let Some(k) = todo.pop() { let (p, feet) = v[k]; high = high.max(p[1] - foot as f64); for q in about(&spots, p[0], p[2]) { if got[q] { continue; } let (o, on) = v[q]; let (d, up) = ((o[0] - p[0]).hypot(o[2] - p[2]), o[1] - p[1]);
            let can = match (feet, on) { (true, true) => d < 0.6 && up.abs() < 0.5, (true, false) => d < 0.85 && up > 0.6 && up < 2.25, (false, false) => d < 1.1 && up.abs() < 0.82, (false, true) => d < 0.6 && up.abs() < 0.35 }; if can { got[q] = true; todo.push(q); } } }
        high
    }
    /// Of every spot in a cube, on lines so far apart, where fingers fit over an edge: whether there is a hold within 5 cm.
    fn lips(r: &Rock, foot: f32, apart: f32) -> Vec<bool> {
        const STEP: f32 = 0.06; let near = r.rubble(foot); let set = &*near; let feel = |p: V3| r.feel(set, p); let size = NEAR as f32; let floor = |p: V3| if r.hollows.is_empty() || r.hollow(p, 0.5) >= 0.5 { r.ground(p[0], p[2]) } else { f32::MIN };
        let tops = |x: f32, z: f32| -> Vec<(f32, f32)> { let mut all = r.pile().along(x, z); all.push((-1e3, r.ground(x, z))); all = r.hollows.iter().filter_map(|h| h.along(x, z)).fold(all, |all, (a, b)| all.into_iter().flat_map(|(lo, hi)| [(lo, hi.min(a)), (lo.max(b), hi)]).filter(|r| r.1 - r.0 > 0.02).collect()); all.extend(set.along(x, z)); all.retain(|t| t.1 > foot && t.1 < foot + size); all };
        let held = edges_of(r, foot); let mut out = vec![]; let (lines, steps) = ((size / apart) as usize, (size / STEP) as usize);
        for i in 0..2 { for line in 0..lines { let c = (line as f32 + 0.5) * apart; let at = |k: usize| { let a = (k as f32 + 0.5) * STEP; if i == 0 { (a, c) } else { (c, a) } }; let all: Vec<Vec<(f32, f32)>> = (0..steps).map(|k| { let (x, z) = at(k); tops(x, z) }).collect(); let mut last: Vec<(V3, f32)> = vec![];
            for k in 1..steps - 1 { for &(_, y) in &all[k] { for s in [1f32, -1.] { let next = &all[if s > 0. { k + 1 } else { k - 1 }]; if next.iter().any(|t| t.0 < y - 0.05 && t.1 > y - 0.06) { continue; } let (x, z) = at(k); let n = if i == 0 { [s, 0.] } else { [0., s] };
                let Some(l) = lip(&feel, [x, y - 0.01, z], n) else { continue }; let mut p = [x, l.y, z]; p[i * 2] = l.e; let in_rock = |back: f32, y: f32| { let mut q = p; q[i * 2] -= s * back; q[1] = y; feel(q) < 0. }; let behind = halve(l.y - 0.02, l.y + 0.1, 6, |y| in_rock(FINGERS, y)); if !l.crimp && !in_rock(0.015, behind - 0.025) /* a slope, which has no edge anywhere */ || l.y < floor(p) + 0.3 || last.iter().any(|(q, t)| *t == s && len(sub(*q, p)) < 0.07) { continue; } last.push((p, s)); out.push(held.iter().any(|h| h.far(p) < 0.05)); } } } } }
        out
    }
    /// An edge that `body` gives: from where to where it runs, as it lies, and which side it is held from.
    struct Given(V3, V3, usize);
    impl Given { fn far(&self, p: V3) -> f32 { len(sub(p, nearest_on(self.0, self.1, p))) } }
    fn edges_of(r: &Rock, foot: f32) -> Vec<Given> {
        r.body(foot).chunks(7).filter(|b| b[6] >= 8. && matches!(b[6] % 8., EDGE_TOP | CRIMP)).map(|b| { let bit = (b[6] / 8.) as usize % 16; let i = (bit > 2) as usize; let s = if bit == 1 || bit == 4 { 1. } else { -1. }; let slant = ((b[6] / 128.).floor() - STRAIGHT) * SLANT; let k = 2 - i * 2; let (lo, hi) = (b[k], b[k + 3]); let e = if s > 0. { b[i * 2 + 3] } else { b[i * 2] };
            let end = |c: f32| { let mut p = [0., b[4], 0.]; p[k] = c; p[i * 2] = e + (c - (lo + hi) / 2.) * slant.tan() * if i == 0 { -1. } else { 1. }; p }; Given(end(lo), end(hi), bit) }).collect()
    }
    /// Cubes of rock to try things in: of some worlds and mountains, low and high on faces, and in caves.
    fn cubes(most: usize) -> Vec<(u32, bool, [i32; 3])> {
        let mut all = vec![]; for (seed, mountain) in [(7, false), (3, false), (12, false), (7, true), (1561482829, true)] { let mut w = World::new(seed); if mountain { w.raise_mountain(); } let cube = |x: f64, y: f64, z: f64| [x, y, z].map(|v| (v / NEAR).floor() as i32);
            for (k, ([x, z, ux, uz], tall)) in cliffs(&mut w, most).into_iter().enumerate() { let t = [0.2, 0.8, 0.5][k % 3] * tall.min(60.) as f64; let (x, z) = (x + ux * t * 0.4, z + uz * t * 0.4); all.push((seed, mountain, cube(x, w.height(x, z) as f64 + 2., z))); }
            if mountain { for c in w.caves_near(-1500., -1500., 3000.).iter().filter(|c| c.hollows.len() > 4).take(most / 2) { let m = c.hollows[c.hollows.len() / 2].mid; all.push((seed, true, cube(c.x + m[0] as f64, m[1] as f64, c.z + m[2] as f64))); } } }
        all
    }
    /// Whatever edge fingers fit over can be held, nearly all along it, and is told of once.
    #[test] fn drawn_edges_can_be_held() {
        let jobs = cubes(3); let n = 4; let rows: Vec<[usize; 4]> = (0..n).map(|k| { let mine: Vec<_> = jobs.iter().skip(k).step_by(n).copied().collect(); std::thread::spawn(move || mine.into_iter().map(|(seed, mountain, [i, j, l])| { let mut w = World::new(seed); if mountain { w.raise_mountain(); }
            let r = Rock::new(&mut w, i as f64 * NEAR, l as f64 * NEAR, NEAR); if r.span[0] >= r.span[1] { return [0; 4]; } let foot = j as f32 * NEAR as f32; let all = lips(&r, foot, 0.25); let held = all.iter().filter(|held| **held).count(); let given = edges_of(&r, foot);
            let twice = given.iter().enumerate().filter(|(k, a)| { let mid = lerp(a.0, a.1, 0.5); given.iter().enumerate().any(|(q, b)| q != *k && b.2 == a.2 && b.far(mid) < 0.02) }).count(); println!("seed {seed}{} at {i},{j},{l}: {held} of {} spots on edges can be held; {} edges, {twice} of them told twice", if mountain { ", a mountain," } else { "" }, all.len(), given.len()); [all.len(), held, given.len(), twice] }).collect::<Vec<_>>()) }).collect::<Vec<_>>().into_iter().flat_map(|t| t.join().unwrap()).collect();
        let [all, held, given, twice] = std::array::from_fn(|q| rows.iter().map(|r| r[q]).sum::<usize>()); println!("{held} of {all} can be held; {twice} of {given} edges told twice"); assert!(all > 3000 && held * 100 > all * 85 && twice * 100 < given);
    }
    /// Wherever somebody may be in a cave or a cleft, by stepping, falling, crouching and climbing alone: how many places there are inside, how many of them there is no way out of to open ground,
    /// one of those, and whether one can get from where it is entered to where it comes out.
    fn ways_out(w: &mut World, c: &Cave) -> (usize, usize, Option<[f64; 3]>, String) {
        const STEP: f64 = 0.4; type At = (i32, i32);
        let (lo, hi) = c.hollows.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |a, h| (std::array::from_fn(|q| a.0[q].min(h.lo[q] - 3.)), std::array::from_fn(|q| a.1[q].max(h.hi[q] + 3.))));
        let tile = |v: f64| (v / NEAR).floor() as i32; let mut all: Vec<[f64; 7]> = vec![];
        for i in tile(c.x + lo[0] as f64)..=tile(c.x + hi[0] as f64) { for j in tile(c.z + lo[2] as f64)..=tile(c.z + hi[2] as f64) { let r = Rock::new(w, i as f64 * NEAR, j as f64 * NEAR, NEAR); for y in tile(lo[1] as f64)..=tile(hi[1] as f64) { for b in r.body(y as f32 * NEAR as f32).chunks(7).filter(|b| b[6] != RUN) { let o = [i as f64 * NEAR, 0., j as f64 * NEAR]; all.push(std::array::from_fn(|q| b[q] as f64 + if q < 6 { o[q % 3] } else { 0. })); } } } }
        let cell = |x: f64, z: f64| -> At { ((x / STEP).floor() as i32, (z / STEP).floor() as i32) };
        let mut solid: std::collections::HashMap<At, Vec<usize>> = Default::default(); let mut holes = std::collections::HashSet::new(); let mut spots: Vec<([f64; 3], bool)> = vec![];
        for (k, b) in all.iter().enumerate() { if b[6] == BODY as f64 || b[6] == PIERCED as f64 { let (p, q) = (cell(b[0], b[2]), cell(b[3], b[5])); for i in p.0..=q.0 { for j in p.1..=q.1 { if b[6] == BODY as f64 { solid.entry((i, j)).or_default().push(k); } } } if b[6] == PIERCED as f64 { holes.insert(((b[0] / 0.5 + 0.25).floor() as i32, (b[2] / 0.5 + 0.25).floor() as i32)); } } else { spots.push(([(b[0] + b[3]) / 2., b[4], (b[2] + b[5]) / 2.], false)); } }
        let from = cell(c.x + lo[0] as f64, c.z + lo[2] as f64); let to = cell(c.x + hi[0] as f64, c.z + hi[2] as f64);
        for i in from.0..=to.0 { for j in from.1..=to.1 { let (x, z) = ((i as f64 + 0.5) * STEP, (j as f64 + 0.5) * STEP); let near: Vec<&[f64; 7]> = (0..9).filter_map(|q| solid.get(&(i + q % 3 - 1, j + q / 3 - 1))).flatten().map(|k| &all[*k]).collect();
            let under = |b: &[f64; 7]| b[0] <= x && b[3] > x && b[2] <= z && b[5] > z; let mut tops: Vec<f64> = near.iter().filter(|b| under(b)).map(|b| b[4]).collect(); if !holes.contains(&((x / 0.5 + 0.25).floor() as i32, (z / 0.5 + 0.25).floor() as i32)) { tops.push(w.height(x, z) as f64); } tops.sort_by(f64::total_cmp); tops.dedup_by(|a, b| (*a - *b).abs() < 0.05);
            for y in tops { if !near.iter().any(|b| b[0] < x + 0.18 && b[3] > x - 0.18 && b[2] < z + 0.18 && b[5] > z - 0.18 && b[4] > y + 0.5 && b[1] < y + 1.2) { spots.push(([x, y, z], true)); } } } }
        let mut at: std::collections::HashMap<At, Vec<usize>> = Default::default(); let wide = |p: &[f64; 3]| (p[0].floor() as i32, p[2].floor() as i32); for (k, (p, _)) in spots.iter().enumerate() { at.entry(wide(p)).or_default().push(k); }
        let mut back: Vec<Vec<u32>> = vec![vec![]; spots.len()]; let mut on: Vec<Vec<u32>> = back.clone();
        for (k, (p, feet)) in spots.iter().enumerate() { let c = wide(p); for q in (0..9).filter_map(|q| at.get(&(c.0 + q % 3 - 1, c.1 + q / 3 - 1))).flatten() { let (o, stands) = spots[*q]; let (d, up) = ((o[0] - p[0]).hypot(o[2] - p[2]), o[1] - p[1]);
            if *q != k && match (*feet, stands) { (true, true) => d < 0.6 && up < 0.5 && up > -7., (true, false) => d < 0.85 && up > 0.6 && up < 2.25, (false, false) => d < 1.1 && up.abs() < 0.82, (false, true) => d < 0.7 && up < 0.35 && up > -7. } { back[*q].push(k as u32); on[k].push(*q as u32); } } }
        let flood = |start: Vec<usize>, ways: &[Vec<u32>]| { let mut got = vec![false; spots.len()]; let mut todo = start; for k in &todo { got[*k] = true; } while let Some(k) = todo.pop() { for q in &ways[k] { if !got[*q as usize] { got[*q as usize] = true; todo.push(*q as usize); } } } got };
        let place = |p: &[f64; 3]| [(p[0] - c.x) as f32, p[1] as f32 + 0.3, (p[2] - c.z) as f32]; let inside: Vec<bool> = spots.iter().map(|(p, _)| c.hollows.iter().any(|h| h.out(place(p), 0.1) < 0.)).collect();
        let open: Vec<usize> = (0..spots.len()).filter(|k| spots[*k].1 && !inside[*k] && (spots[*k].0[1] - w.height(spots[*k].0[0], spots[*k].0[2]) as f64).abs() < 0.6).collect(); let out = flood(open.clone(), &back);
        let stuck: Vec<usize> = (0..spots.len()).filter(|k| spots[*k].1 && inside[*k] && !out[*k]).collect(); let n = (0..spots.len()).filter(|k| spots[*k].1 && inside[*k]).count();
        let near = |p: &[f64; 3], v: V3, r: f64| (p[0] - c.x - v[0] as f64).hypot(p[2] - c.z - v[2] as f64) < r && (p[1] - v[1] as f64).abs() < 2.5; let come = flood((0..spots.len()).filter(|k| spots[*k].1 && near(&spots[*k].0, c.mouths[0], 2.)).collect(), &on);
        // how much of each hollow, from the first to the last, is come to from the entrance without going round outside: # all of it, + some, . none
        let within: Vec<Vec<u32>> = on.iter().enumerate().map(|(k, v)| if inside[k] { v.iter().copied().filter(|q| inside[*q as usize]).collect() } else { vec![] }).collect(); let come = flood((0..spots.len()).filter(|k| come[*k] && inside[*k] && near(&spots[*k].0, c.mouths[0], 3.)).collect(), &within);
        let rooms: String = c.hollows.iter().map(|h| { let all: Vec<usize> = (0..spots.len()).filter(|k| spots[*k].1 && h.out(place(&spots[*k].0), 0.1) < 0.).collect(); let got = all.iter().filter(|k| come[**k]).count(); if got * 10 > all.len() * 9 { '#' } else if got > 0 { '+' } else { '.' } }).collect();
        if rooms.contains('.') { let k = rooms.find('.').unwrap(); let k = if k == 0 { rooms[1..].find('.').map_or(0, |k| k + 1) } else { k }; for k in k.max(1) - 1..=k { let h = &c.hollows[k]; let at = std::array::from_fn::<f32, 3, _>(|q| (h.lo[q] + h.hi[q]) / 2.); println!("   {k}: at {:.1} {:.1} {:.1}, {:.1} x {:.1} x {:.1}", at[0], h.lo[1], at[2], h.hi[0] - h.lo[0], h.hi[1] - h.lo[1], h.hi[2] - h.lo[2]); } }
        (n, stuck.len(), stuck.first().map(|k| spots[*k].0), rooms)
    }
    /// Nobody can fall anywhere in a cave or a cleft and be left there; and a cave leads through.
    #[test] fn nobody_is_left_in_a_cave() {
        let found: Vec<_> = [(7, true), (11, true), (3, true), (7, false)].map(|(seed, climb)| std::thread::spawn(move || {
            let mut w = World::new(seed); if climb { w.raise_mountain(); } let all = w.caves_near(-1500., -1500., 3000.); let mut o = vec![]; let few = std::env::var("FEW").is_ok(); let (caves, clefts): (Vec<_>, Vec<_>) = all.into_iter().partition(|c| c.deeds[0] != "cleft");
            for c in caves.iter().take(if few { 2 } else { 5 }).chain(clefts.iter().take(if few { 0 } else { 5 })) { let (n, stuck, one, rooms) = ways_out(&mut w, c); println!("seed {seed} at {:.0},{:.0} {}: {stuck} of {n} places with no way out{} {rooms}", c.x, c.z, c.deeds.join(" "), one.map_or(String::new(), |p| format!(", as {:.1} {:.1} {:.1}", p[0], p[1], p[2]))); o.push((n, stuck, !rooms.ends_with('.') || c.deeds[0] == "cleft")); } o
        })).into_iter().flat_map(|t| t.join().unwrap()).collect();
        let lost: usize = found.iter().map(|f| f.1).sum(); let n: usize = found.iter().map(|f| f.0).sum(); let blocked = found.iter().filter(|f| !f.2).count(); println!("{lost} of {n} places; {blocked} of {} do not lead through", found.len());
        assert!(n > 4000 && lost * 500 < n && blocked * 10 < found.len());
    }
    /// Most steep faces can be climbed somewhere along them, from foot to top, by holds no further apart than an arm will go and ledges feet fit on, and none can be walked up.
    /// The page asks for a narrow tile only if a wide one says there is something in it: a cave under turf shows nowhere else.
    #[test] fn wide_tiles_know_of_caves() {
        let mut w = World::new(7); w.raise_mountain(); let caves = w.caves_near(-3000., -1500., 3000.); assert!(caves.len() > 20);
        for c in caves.iter().step_by(3).take(8) { for h in c.hollows.iter().step_by(3) { let at = [c.x + h.mid[0] as f64, h.mid[1] as f64, c.z + h.mid[2] as f64]; for size in [64., 256.] {
            let corner = at.map(|v| (v / size).floor() * size); let part = [0, 1, 2].map(|q| ((at[q] - corner[q]) / size * 4.) as usize);
            let all = Rock::new(&mut w, corner[0], corner[2], size).skin(&mut w, corner[1] as f32).parts; assert!(all[part[0] + 4 * part[1] + 16 * part[2]] > 0., "{size} {at:?}"); } } }
    }
    #[test] fn faces_can_be_climbed() {
        let runs: Vec<_> = [(7, [0.8, 0.9]), (3, [-1., 0.6]), (12, [-1., 0.9])].map(|(seed, set)| std::thread::spawn(move || { let mut w = World::rolled(seed, &[set[0], set[1], -1., -1., -1., -1., -1., -1.]); let mut o = vec![]; for (at, tall) in cliffs(&mut w, 6) { let tall = tall.min(40.); let foot = w.height(at[0], at[1]); let all = boxes(&mut w, at, 9., tall);
            let high = highest(&mut w, at, foot, &all); let bare: Vec<_> = all.iter().filter(|b| b[6] == 4.).copied().collect(); let afoot = highest(&mut w, at, foot, &bare); println!("seed {seed} form {} at {:.0},{:.0} ({:.2},{:.2}): {tall:.0} m tall, hands get to {high:.0}, feet alone to {afoot:.0}; {} holds, {} boxes", w.ground(at[0], at[1]).w[0].0.form, at[0], at[1], at[2], at[3], all.len() - bare.len(), bare.len()); o.push((high as f32 / tall, afoot as f32 / tall)); } o })).into_iter().flat_map(|t| t.join().unwrap()).collect();
        let up = runs.iter().filter(|r| r.0 > 0.9).count(); println!("{up} of {} have a way up", runs.len()); assert!(runs.len() > 12 && up * 10 > runs.len() * 7, "too few faces that can be climbed"); assert!(runs.iter().filter(|r| r.1 > 0.7).count() * 4 < runs.len(), "faces that can be walked up");
    }
    /// Where a hill is all rock its ground is under the stones, and does not come out between them.
    #[test] fn stones_cover_the_hill() {
        for (seed, set) in [(7, [0.8, 0.9]), (3, [-1., 0.6])] { let mut w = World::rolled(seed, &[set[0], set[1], -1., -1., -1., -1., -1., -1.]); let (mut n, mut out) = (0, 0); for (at, _) in cliffs(&mut w, 6) { for up in 0..2 { let (i, j) = (((at[0] + at[2] * up as f64 * 12.) / NEAR).floor(), ((at[1] + at[3] * up as f64 * 12.) / NEAR).floor()); let r = Rock::new(&mut w, i * NEAR, j * NEAR, NEAR); let (mut a, mut b) = (0, 0);
            for k in 0..1024 { let (x, z) = ((k / 32) as f32 * 0.5, (k % 32) as f32 * 0.5); let q = r.rise(&r.h, x, z); if r.blend(&r.cover, x, z) < 0.9 || q[0].hypot(q[1]) < 1. { continue; } a += 1; b += (r.rock([x, r.ground(x, z) + 0.05, z]) > 0.) as i32; } n += a; out += b; println!("seed {seed} at {:.0},{:.0}: {b} of {a}", at[0], at[1]); } } println!("{out} of {n} come out"); /* other chances in the same rules give anything from 2.2% to 3.1% */ assert!(n > 500 && out * 28 < n, "bare hill between the stones"); }
    }
    /// And no more of it comes out in the wide tiles that are seen from far off: what they leave bare a narrower one would cover as somebody came closer.
    #[test] fn far_stones_cover_the_hill_too() {
        let mut w = World::rolled(7, &[0.8, 0.9, -1., -1., -1., -1., -1., -1.]); for (x, z) in [(3417., 674.), (1106., -780.), (-3223., 2148.)] { let bare = |w: &mut World, size: f64| { let at = [(x / 256f64).floor() * 256., (z / 256f64).floor() * 256.]; let n = (256. / size) as i32; let (mut a, mut b) = (0, 0); for q in 0..n * n { let r = Rock::new(w, at[0] + (q / n) as f64 * size, at[1] + (q % n) as f64 * size, size); let m = (size / 2.) as usize; for k in 0..m * m { let (x, z) = ((k / m) as f32 * 2. + 0.7, (k % m) as f32 * 2. + 0.7); let s = r.rise(&r.h, x, z); if r.blend(&r.cover, x, z) < 0.9 || s[0].hypot(s[1]) < 1. { continue; } a += 1; b += (r.rock([x, r.ground(x, z) + 0.05, z]) > 0.) as i32; } } (a, b) };
            let (near, far) = (bare(&mut w, 64.), bare(&mut w, 256.)); println!("{x},{z}: {} of {} out close by, {} of {} far off", near.1, near.0, far.1, far.0); assert!(far.1 * 25 < far.0, "far rock with holes in it"); }
    }
    /// Most of the rock is sheer: broad slabs with nothing on them. A good part of it is not.
    #[test] fn some_faces_are_sheer() {
        let mut w = World::rolled(7, &[0.8, 0.9, -1., -1., -1., -1., -1., -1.]); let (mut bare, mut built) = (0f32, 0f32); for (at, _) in cliffs(&mut w, 8) { let r = Rock::new(&mut w, (at[0] / 64.).floor() * 64., (at[1] / 64.).floor() * 64., 64.); let mut p = vec![]; for s in &r.pile().all { for i in 0..s.n { s.face(i, &mut p); if let Some(l) = r.plan(s, i, s.faces[i].0, &p) { for ([_, _, w, h], _) in pieces(([0., 0., l.w, l.h], l.id), l.sheer()) { if broad(w, h) { bare += w * h; } else { built += w * h; } } } } } }
        let part = bare / (bare + built); println!("{:.0}% of the rock is sheer", part * 100.); assert!((0.45..0.75).contains(&part));
    }
    /// Where two regions meet, a narrow tile and the wide one it is in agree on what is solid, though they come to the regions in a different order.
    #[test] fn rock_is_one_where_regions_meet() {
        let mut w = World::rolled(7, &[0.8, 0.9, -1., -1., -1., -1., -1., -1.]); let (mut tiles, mut n, mut differ) = (0, 0, 0);
        for k in 0..60000 { if tiles >= 12 { break; } let (i, j) = ((k % 245 - 122) as f64, (k / 245 - 122) as f64); let own = |w: &mut World, x: f64, z: f64| w.ground(x, z).w[0].0.cell; let (x, z) = (i * 64., j * 64.); if own(&mut w, x, z) == own(&mut w, x + 56., z + 56.) { continue; }
            let p = w.point(x + 56., z + 56., 6.); if (w.point(x + 62., z + 56., 6.).h - p.h).hypot(w.point(x + 56., z + 62., 6.).h - p.h) < 8. { continue; }
            let (wide, narrow) = (Rock::new(&mut w, x, z, 64.), Rock::new(&mut w, x + 48., z + 48., NEAR)); if narrow.span[0] >= narrow.span[1] { continue; } tiles += 1;
            for q in 0..4000 { let mut g = Rng::new(q); let (a, b) = (g.r(1., 15.), g.r(1., 15.)); let y = narrow.ground(a, b) + g.r(-1., 5.); let (u, v) = (narrow.rock([a, y, b]), wide.rock([a + 48., y, b + 48.])); if u.min(v) > 0.5 { continue; } n += 1; differ += ((u < 0.) != (v < 0.) && (u - v).abs() > 0.02) as i32; } }
        println!("{tiles} tiles on borders: {differ} of {n} spots differ"); assert!(tiles > 5 && differ * 1000 < n);
    }
    /// Whatever has lodged on a ledge lies on a stone that the wide tile draws too, and neither tile leaves the other's stones hanging.
    #[test] fn nothing_hangs_in_the_air() {
        let mut w = World::rolled(7, &[0.8, 0.9, -1., -1., -1., -1., -1., -1.]); let (mut n, mut hung) = (0, 0);
        for (at, _) in cliffs(&mut w, 4) { let (i, j) = ((at[0] / 64.).floor(), (at[1] / 64.).floor()); let wide = Rock::new(&mut w, i * 64., j * 64., 64.);
            for q in 0..16 { let (a, b) = ((q % 4) as f64, (q / 4) as f64); let r = Rock::new(&mut w, i * 64. + a * NEAR, j * 64. + b * NEAR, NEAR); let y = (w.height(i * 64. + a * NEAR + 8., j * 64. + b * NEAR + 8.) / 16.).floor() * 16.;
                for s in &r.rubble(y).all { if !(0. ..16.).contains(&s.mid[0]) || !(0. ..16.).contains(&s.mid[2]) { continue; } n += 1; let p = [s.mid[0] + a as f32 * 16., s.mid[1], s.mid[2] + b as f32 * 16.]; let under = if s.what == Use::Rubble { 0.45 } else { 0.35 }; if wide.bare(p).min(wide.bare([p[0], p[1] - 0.15, p[2]])) > under { hung += 1; if hung < 12 { println!("{:?} hangs at {p:?}: {:.2} from the wide tile's, {:.2} from its own", s.what, wide.bare(p), r.bare(s.mid)); } } } } }
        println!("{hung} of {n} hang"); assert!(n > 1000 && hung == 0);
    }
    /// Standing in front of a wall, there is mostly something to take hold of.
    #[test] fn walls_offer_holds() {
        let (mut n, mut some, mut many) = (0, 0, 0); let mut hands_made: Vec<bool> = vec![]; let mut w = World::rolled(7, &[-1., 0.9, -1., -1., -1., -1., -1., -1.]);
        for (at, tall) in cliffs(&mut w, 14) { let tall = tall.min(16.); let all = boxes(&mut w, at, 9., tall); let rock: Vec<_> = all.iter().filter(|b| b[6] == 4.).collect(); let hands: Vec<_> = all.iter().filter(|b| b[6] % 8. != 4. && b[6] != RUN as f64).collect(); hands_made.extend(hands.iter().map(|b| b[6] % 8. == CRIMP as f64)); let mut g = Rng::new(5); let mut here = (0, 0, 0f64, 0f64);
            for _ in 0..4000 { let (a, b) = (g.r(-4., 12.) as f64, g.r(-8., 8.) as f64); let (x, z) = (at[0] + at[2] * a - at[3] * b, at[1] + at[3] * a + at[2] * b); let gy = w.height(x, z) as f64; let slope = (w.height(x + 1., z) as f64 - gy).hypot(w.height(x, z + 1.) as f64 - gy); if slope > 0.8 { continue; }
                let near: Vec<_> = rock.iter().filter(|b| b[0] < x + 3. && b[3] > x - 3. && b[2] < z + 3. && b[5] > z - 3.).collect(); let hit = |x: f64, y: f64, z: f64, r: f64, up: f64| near.iter().any(|b| b[0] < x + r && b[3] > x - r && b[2] < z + r && b[5] > z - r && b[4] > y && b[1] < y + up); if hit(x, gy + 0.05, z, 0.28, 1.7) { continue; }
                let (dx, dz) = [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)][g.n(4)]; let Some(k) = (0..60).find(|k| hit(x + dx * *k as f64 * 0.05, gy + 1.5, z + dz * *k as f64 * 0.05, 0.01, 0.1)) else { continue }; let k = k as f64 * 0.05 - 0.55; if k < 0. || !hit(x + dx * (k + 1.5), gy + 2.6, z + dz * (k + 1.5), 0.9, 0.1) { continue; } let (x, z) = (x + dx * k, z + dz * k); let y = w.height(x, z) as f64; if (y - gy).abs() > 0.8 || hit(x, y + 0.05, z, 0.28, 1.7) { continue; }
                n += 1; here.0 += 1; let reach = |far: f64| hands.iter().any(|b| { let (hx, hz) = ((b[0] + b[3]) / 2., (b[2] + b[5]) / 2.); let up = b[4] - (y + 1.42); (hx - x).hypot(hz - z).hypot(up) < far && up > -0.1 && (hx - x) * dx + (hz - z) * dz > 0.1 }); if reach(0.98) { some += 1; here.1 += 1; } if reach(1.4) { many += 1; }
                let zone: Vec<_> = hands.iter().filter(|b| { let (hx, hz) = ((b[0] + b[3]) / 2., (b[2] + b[5]) / 2.); let up = b[4] - (y + 1.42); (0.1..2.2).contains(&((hx - x) * dx + (hz - z) * dz)) && ((hx - x) * dz).abs() + ((hz - z) * dx).abs() < 0.8 && (-0.1..0.8).contains(&up) }).collect(); here.2 += zone.len() as f64; here.3 += zone.iter().map(|b| ((b[0] + b[3]) / 2. - x) * dx + ((b[2] + b[5]) / 2. - z) * dz).sum::<f64>(); }
            println!("form {} : {} walls, {} with a hold; {:.1} each in the strip ahead, {:.2} m off", w.ground(at[0], at[1]).w[0].0.form, here.0, here.1, here.2 / here.0.max(1) as f64, here.3 / here.2.max(1.)); }
        println!("{some} of {n} walls, {many} with a longer arm"); let tips = hands_made.iter().filter(|c| **c).count(); println!("{tips} of {} holds are for fingertips only", hands_made.len()); assert!(n > 60 && some * 2 > n); assert!(tips * 2 < hands_made.len());
    }
    /// The same tile comes out the same whoever asks and whatever was asked before; tiles side by side, and wide ones and narrow ones, agree on every stone; and no two stretches of rock are alike.
    #[test] fn rock_is_one_and_never_repeats() {
        let set = [0.8, 0.9, -1., -1., -1., -1., -1., -1.]; let (mut w, mut v) = (World::rolled(7, &set), World::rolled(7, &set)); let (i, j) = (70, -51); let y = (w.height(i as f64 * NEAR + 8., j as f64 * NEAR + 8.) / 16.).floor() * 16.;
        let get = |w: &mut World, i: i32, y: f32| { let r = Rock::new(w, i as f64 * NEAR, j as f64 * NEAR, NEAR); let s = r.skin(w, y); (r, s) }; let _ = get(&mut v, i + 3, y); let (a, b, c) = (get(&mut w, i, y), get(&mut v, i, y), get(&mut w, i + 1, y)); assert!(a.1.pos.len() > 3000); assert!(a.1.pos == b.1.pos && a.1.idx == b.1.idx && a.1.mat == b.1.mat && a.0.body(y) == b.0.body(y));
        // every stone near the middle of the seam is in both lists, the same; and every one of the tile is among those of the wide tile it is part of
        let same = |p: &Stone, off: V3, all: &[Stone]| all.iter().any(|q| len(sub(sub(p.mid, off), q.mid)) < 0.01 && p.n == q.n && len(sub(sub(p.hi, off), q.hi)) < 0.02); let seam: Vec<&Stone> = a.0.pile().all.iter().filter(|s| (s.mid[0] - 16.).abs() < 1.5 && s.mid[2] > 0. && s.mid[2] < 16.).collect(); assert!(seam.len() > 5); assert!(seam.iter().all(|s| same(s, [16., 0., 0.], &c.0.pile().all)), "a seam that does not meet");
        let wide = Rock::new(&mut w, (i as f64 / 4.).floor() * 64., (j as f64 / 4.).floor() * 64., 64.); let off = [(i as f64 / 4.).floor() * 64. - i as f64 * 16., 0., (j as f64 / 4.).floor() * 64. - j as f64 * 16.].map(|v| v as f32); let own: Vec<&Stone> = a.0.pile().all.iter().filter(|s| (0. ..16.).contains(&s.mid[0]) && (0. ..16.).contains(&s.mid[2])).collect(); assert!(own.iter().all(|s| same(s, off, &wide.pile().all)), "stones that change with distance");
        let shapes: std::collections::HashSet<[i32; 3]> = own.iter().map(|s| std::array::from_fn(|q| ((s.hi[q] - s.lo[q]) * 100.) as i32)).collect(); assert!(own.len() > 20 && shapes.len() * 10 > own.len() * 9, "stones alike");
    }
}
