//! Rock faces. Where a hillside is too steep to stand on, the rock under it shows, as one unbroken surface: `Rock::solid` says of any point in space whether it is
//! in the rock or out in the air, from beds that tilt and fold, the joints that cut them, buttresses, cracks, flakes and seams, each cut again by smaller ones.
//! What is drawn, what a body meets and what a hand takes are all read off that one function: `skin` meshes it, finer the closer it is, and `holds` feels along it
//! for edges with room for fingers. Each kind of country has rock with habits of its own, and each world and region bends them.
use crate::mesh::{mul, V3};
use crate::noise::*;
use crate::world::*;
use std::cell::RefCell;

/// Slope, rise over run, past which feet slide.
const LOOSE: f32 = 0.86;
/// Cells along the side of a tile, whatever its size.
pub const CELLS: usize = 64;
/// Metres along the side of the tiles that come with something to stand on and hold.
pub const NEAR: f64 = 16.;

/// The habits of a kind of rock. Lengths in metres.
#[derive(Clone, Copy)]
struct Habit { /** thickness of its great beds */ bed: f32, /** how far they step back, one from the next: 0 is a plain slope, 1 a stair of walls */ step: f32, /** how much they tilt */ fold: f32, /** how much their edges rise and fall along a face */ ramble: f32,
    /** spacing of its joints along and into the hill, and how far one block stands out from the next */ long: f32, deep: f32, jut: f32, /** thickness of the least beds, and how far they stand out */ thin: f32, leaf: f32, /** width of buttresses and how far they stand out */ rib: f32, bulge: f32,
    /** how many joints have opened */ cracks: f32, /** how broken its faces are */ rough: f32, /** how steep the side of a block is: high for sharp corners, low for worn ones */ sharp: f32, /** how much it stands in columns */ column: f32, /** upright grooves cut by rain */ flute: f32 }
const fn habit([bed, step, fold, ramble, long, deep, jut, thin, leaf, rib, bulge, cracks, rough, sharp, column, flute]: [f32; 16]) -> Habit { Habit { bed, step, fold, ramble, long, deep, jut, thin, leaf, rib, bulge, cracks, rough, sharp, column, flute } }
//                                    bed  step  fold ramble long deep  jut  thin  leaf  rib  bulge cracks rough sharp col flute
const LIMESTONE: Habit = habit([       7., 0.92,  0.8, 0.5,   6.,  3.5,  0.6, 0.55, 0.3,  19., 1.4,  0.3,   0.6,  3.5,  0., 0.]);
const GRANITE: Habit = habit([        11., 0.84, 1.4, 5.0,   7.5, 4.5,  1.3, 2.6,  0.12, 21., 2.4,  0.6,   0.38, 5.,   0., 0.]);
const SANDSTONE: Habit = habit([       9., 0.95,  0.15, 0.6,  8.,  5.,   0.9, 0.75, 0.32, 24., 1.8,  0.4,   0.4,  1.6,  0., 0.]);
const BASALT: Habit = habit([         13., 0.95, 0.3, 1.2,   6.,  4.,   0.8, 3.0,  0.08, 17., 1.6,  0.2,   0.5,  4.,   1., 0.]);
const SLATE: Habit = habit([           6., 0.82,  2.2, 2.4,   4.,  2.6,  0.9, 0.5,  0.2,  15., 1.7,  0.45,  0.8,  5.,   0., 0.]);
const KARST: Habit = habit([          12., 0.84,  0.3, 3.0,   6.,  4.,   0.8, 1.9,  0.12, 13., 2.4,  0.5,   0.4,  1.4,  0., 1.]);
const GRIT: Habit = habit([            5., 0.92,  0.35, 0.8,  5.,  4.,   0.9, 0.95, 0.3,  16., 1.2,  0.4,   0.35, 1.3,  0., 0.]);
const SHALE: Habit = habit([           5., 0.88, 0.3, 0.7,   5.,  3.,   0.5, 0.36, 0.25, 14., 1.6,  0.15,  0.6,  2.5,  0., 0.4]);

impl Habit {
    /// What a region's rock is like: by its country, bent a little by the world and again by the region.
    fn of(world: u32, r: &Region) -> Habit {
        let mut g = Rng::new(hash(r.seed, 0, 0, 90)); let mut w = Rng::new(hash(world, r.form as i32, 0, 91));
        let kinds: &[Habit] = match r.form { 0 => &[LIMESTONE, GRIT], 1 => &[GRANITE, GRANITE, SLATE], 2 | 3 => &[SANDSTONE], 4 => &[LIMESTONE, BASALT, SLATE], 5 => &[SANDSTONE, SHALE], 6 => &[KARST], 8 => &[BASALT], 9 => &[GRIT, GRANITE], 10 => &[SHALE], 11 => &[SLATE, GRANITE], _ => &[GRIT] };
        let mut h = *g.pick(kinds); for v in [&mut h.bed, &mut h.fold, &mut h.ramble, &mut h.long, &mut h.deep, &mut h.jut, &mut h.thin, &mut h.leaf, &mut h.rib, &mut h.bulge, &mut h.cracks] { *v *= w.r(0.85, 1.2) * g.r(0.8, 1.25); }
        h
    }
}

/// A number from 0 to 1 that belongs to a thing.
fn odds(seed: u32, a: i32, b: i32, salt: u32) -> f32 { (name(seed, a, b, salt) >> 8) as f32 / 16_777_216. }
/// As `hash`, but quicker, for what is asked a million times over.
fn name(seed: u32, a: i32, b: i32, salt: u32) -> u32 { let mut h = (seed ^ salt.wrapping_mul(0x9E37_79B9) ^ a as u32).wrapping_mul(0xCC9E_2D51); h = (h ^ h >> 15 ^ b as u32).wrapping_mul(0x85EB_CA6B); h = (h ^ h >> 13).wrapping_mul(0xC2B2_AE35); h ^ h >> 16 }
/// Which stretch of a line a place falls in, when the line is cut about once in every unit but never evenly; and how far it is to the cuts on either side.
fn cut(t: f64, seed: u32, salt: u32) -> (i32, f32, f32) {
    let f = t.floor(); let i = f as i64 as i32; let u = (t - f) as f32; let at = |i: i32| 0.7 * odds(seed, i, 0, salt);
    let a = at(i); if u < a { (i.wrapping_sub(1), u + 1. - at(i.wrapping_sub(1)), a - u) } else { (i, u - a, 1. + at(i.wrapping_add(1)) - u) }
}
/// There and back again between 0 and 1.
fn fold(t: f64) -> f32 { ((t - t.floor()) as f32 * 2. - 1.).abs() }

/// Everything about a spot on the map that does not depend on how high up you ask.
#[derive(Clone, Copy, Default)]
pub struct Spot { /** ground */ pub h: f32, /** steepness */ steep: f32, /** how much of the rock shows, 0 to 1 */ pub cover: f32, step: f32, lift: f32, turn: [f64; 2], kind: usize, flute: f32, column: [f32; 2] }

impl Spot { /** as far over the ground as rock ever stands */ fn high(&self) -> f32 { 14. + 8. * self.steep } }

/// One edge for a hand: the middle of its front, half its length, how far it stands out and hangs down, and which way it faces along x or z.
#[derive(Clone, Copy)]
pub struct Hold { pub p: V3, pub w: f32, pub d: f32, pub tall: f32, pub n: [f32; 2], skew: f32 }

/// The rock under one square of the map. Lengths are from the square's corner, heights are the world's.
pub struct Rock { seed: u32, x0: f64, z0: f64, pub size: f64, step: f32, m: usize, h: Vec<f32>, cover: Vec<f32>, kind: Vec<u8>, habits: Vec<(Habit, f64)>, ps: Vec<Point>, spots: Vec<Spot>, slow: RefCell<Slow>, cell: f32, /** the least thing worth working out */ fine: f32, /** between what heights there is any; none if the first is the higher */ pub span: [f32; 2] }
/// What is set into the faces of one tile, and which of it is near each metre square of the map.
#[derive(Default)]
pub struct Holds { pub all: Vec<Hold>, near: Vec<Vec<u16>>, rubble: Vec<Stone>, about: Vec<Vec<u16>> }
/// A stone lying on a ledge: its middle, how big, and the planes it is broken along.
pub struct Stone { p: V3, r: f32, planes: [(V3, f32); 9] }
/// The three noises that change too slowly to be worth working out at every point, for the cube being made: known every two metres and blended between.
#[derive(Default)]
struct Slow { low: f32, tall: usize, v: Vec<[f32; 3]> }
const APART: f32 = 2.;
const RIM: usize = 3;
/// Corners along the side of a tile: a cell to spare all round, so that tiles overlap.
const SIDE: usize = CELLS + 3;

impl Rock {
    /// Takes the lie of the land for a tile: the ground's height on the points the ground itself is drawn from, and how much of its rock shows.
    pub fn new(w: &mut World, x0: f64, z0: f64, size: f64) -> Rock {
        let step = if size > 96. { 4. } else { 2. }; let m = (size / step) as usize + 1 + 2 * RIM; let place = |k: usize| (x0 + ((k / m) as f64 - RIM as f64) * step, z0 + ((k % m) as f64 - RIM as f64) * step);
        let ps: Vec<Point> = (0..m * m).map(|k| { let (x, z) = place(k); w.point(x, z, step as f32 * 1.6) }).collect(); let h: Vec<f32> = ps.iter().map(|p| p.h).collect();
        let (mut habits, mut cells): (Vec<(Habit, f64)>, Vec<(i32, i32)>) = (vec![], vec![]); let (s, st) = (w.seed, step as f32);
        let mut kind = vec![0u8; m * m]; let mut cover = vec![0f32; m * m]; let mut any = false;
        for k in 0..m * m {
            let p = &ps[k]; let r = &p.g.w[0].0; kind[k] = cells.iter().position(|c| *c == r.cell).unwrap_or_else(|| { cells.push(r.cell); let g = hash(r.seed, 0, 0, 93) as f64 / u32::MAX as f64; habits.push((Habit::of(s, r), (g - 0.5) * 0.7)); cells.len() - 1 }) as u8;
            let (a, b) = ((k / m).clamp(1, m - 2), (k % m).clamp(1, m - 2)); let q = |i: usize, j: usize| h[i * m + j]; let most = |p: f32, n: f32| (p - q(a, b)).abs().max((n - q(a, b)).abs()) / st; let steep = most(q(a - 1, b), q(a + 1, b)).hypot(most(q(a, b - 1), q(a, b + 1))); if steep < 0.42 { continue; }
            // Steep ground is all rock. Less steep, rock shows on the ribs and in patches, with loose ground between.
            let (x, z) = place(k); let out = q(a, b) - (q(a + 1, b) + q(a - 1, b) + q(a, b + 1) + q(a, b - 1)) / 4.;
            let shows = (steep - LOOSE) / 0.2 + noise(s ^ 48, x / 33., z / 33.) + 0.5 * noise(s ^ 49, x / 12., z / 12.) + (out * 0.4).clamp(-0.3, 0.4) + (w.laws.cliffs - 0.5) * 0.5;
            let clear = smooth(1., 6., p.edge) * smooth(p.level - 1.5, p.level + 0.5, p.h) * if p.edge < 170. { smooth(4., 9., w.path(x, z)) } else { 1. };
            cover[k] = smooth(-0.1, 0.55, shows) * clear; let (i, j) = (k / m, k % m); any |= cover[k] > 0.05 && i > 1 && j > 1 && i + 2 < m && j + 2 < m;
        }
        let cell = size as f32 / CELLS as f32; let mut r = Rock { seed: s, x0, z0, size, step: st, m, h, cover, kind, habits, ps, spots: vec![], slow: Default::default(), cell, fine: cell.max(0.25), span: [1., 0.] };
        if any { r.spots = (0..SIDE * SIDE).map(|k| r.feel(((k / SIDE) as f32 - 1.) * cell, ((k % SIDE) as f32 - 1.) * cell)).collect(); r.span = r.spots.iter().filter(|s| s.cover > 0.02).fold([f32::MAX, f32::MIN], |a, s| [a[0].min(s.h - 2.), a[1].max(s.h + s.high())]); } r
    }
    fn lattice(&self, x: f32, z: f32) -> (usize, usize, f32, f32) { let q = |v: f32| (v / self.step + RIM as f32).clamp(1., self.m as f32 - 2.001); let (u, v) = (q(x), q(z)); (u as usize, v as usize, u.fract(), v.fract()) }
    fn blend(&self, a: &[f32], x: f32, z: f32) -> f32 { let (i, j, u, v) = self.lattice(x, z); let k = i * self.m + j; mix(mix(a[k], a[k + 1], v), mix(a[k + self.m], a[k + self.m + 1], v), u) }
    /// Height of the ground on the very triangles that are drawn.
    pub fn ground(&self, x: f32, z: f32) -> f32 { let (i, j, u, v) = self.lattice(x, z); let k = i * self.m + j; let h = |k: usize| self.h[k]; let (a, b) = (h(k + self.m), h(k + 1)); if u + v < 1. { let o = h(k); o + u * (a - o) + v * (b - o) } else { let o = h(k + self.m + 1); o + (1. - u) * (b - o) + (1. - v) * (a - o) } }
    /// Height and slope of the ground with its corners rounded off.
    fn round(&self, x: f32, z: f32) -> (f32, f32, f32) {
        let (i, j, u, v) = self.lattice(x, z); let w = |t: f32| [((2. - t) * t - 1.) * t / 2., ((3. * t - 5.) * t * t + 2.) / 2., ((4. - 3. * t) * t + 1.) * t / 2., (t - 1.) * t * t / 2.]; let d = |t: f32| [(-3. * t * t + 4. * t - 1.) / 2., (9. * t * t - 10. * t) / 2., (-9. * t * t + 8. * t + 1.) / 2., (3. * t * t - 2. * t) / 2.];
        let (a, b, da, db) = (w(u), w(v), d(u), d(v)); let mut o = (0., 0., 0.); for p in 0..4 { for q in 0..4 { let h = self.h[(i + p - 1).min(self.m - 1) * self.m + (j + q - 1).min(self.m - 1)]; o.0 += h * a[p] * b[q]; o.1 += h * da[p] * b[q]; o.2 += h * a[p] * db[q]; } } (o.0, o.1 / self.step, o.2 / self.step)
    }
    /// How much of a feature so large there is in a tile this coarse.
    fn seen(&self, size: f32) -> f32 { smooth(self.fine * 1.2, self.fine * 2.4, size) }
    pub fn spot(&self, x: f32, z: f32) -> Spot {
        let (u, v) = (x / self.cell + 1., z / self.cell + 1.); if self.spots.is_empty() || u < 0. || v < 0. || u >= SIDE as f32 - 1. || v >= SIDE as f32 - 1. { return self.feel(x, z); }
        let k = u as usize * SIDE + v as usize; let (u, v) = (u.fract(), v.fract()); let q = [&self.spots[k], &self.spots[k + 1], &self.spots[k + SIDE], &self.spots[k + SIDE + 1]]; if q.iter().any(|p| p.cover <= 0. || p.kind != q[0].kind) { return self.feel(x, z); }
        let w = [(1. - u) * (1. - v), (1. - u) * v, u * (1. - v), u * v]; let f = |g: fn(&Spot) -> f32| g(q[0]) * w[0] + g(q[1]) * w[1] + g(q[2]) * w[2] + g(q[3]) * w[3]; let t = |i: usize| q[0].turn[i] + (0..4).map(|k| (q[k].turn[i] - q[0].turn[i]) * w[k] as f64).sum::<f64>();
        Spot { h: f(|s| s.h), steep: f(|s| s.steep), cover: f(|s| s.cover), step: f(|s| s.step), lift: f(|s| s.lift), turn: [t(0), t(1)], kind: q[0].kind, flute: f(|s| s.flute), column: [f(|s| s.column[0]), f(|s| s.column[1])] }
    }
    fn feel(&self, x: f32, z: f32) -> Spot {
        let (h, gx, gz) = self.round(x, z); let cover = self.blend(&self.cover, x, z); let steep = gx.hypot(gz); let (i, j, u, v) = self.lattice(x, z); let kind = self.kind[(i + (u > 0.5) as usize) * self.m + j + (v > 0.5) as usize] as usize;
        if cover <= 0. { return Spot { h, steep, cover, kind, ..Default::default() }; }
        let (k, angle) = &self.habits[kind]; let (wx, wz, s) = (self.x0 + x as f64, self.z0 + z as f64, self.seed);
        let (c, t) = ((angle + 0.35 * noise(s ^ 52, wx / 190., wz / 190.) as f64).cos(), (angle + 0.35 * noise(s ^ 52, wx / 190., wz / 190.) as f64).sin()); let turn = [wx * c + wz * t, wz * c - wx * t];
        let flute = if k.flute > 0. { let n = noise(s ^ 55, wx / 1.1, wz / 1.1); let q = noise(s ^ 56, wx / 3.1, wz / 3.1); k.flute * (0.34 * (1. - 3. * n.abs()) + 0.5 * (1. - 3. * q.abs())) } else { 0. };
        let column = if k.column > 0. { self.columns(turn) } else { [0.; 2] };
        Spot { h, steep, cover, kind, turn, flute, column, step: (k.step + 0.35 * noise(s ^ 57, wx / 37., wz / 37.)).clamp(0.1, 1.), lift: k.fold * (26. * noise(s ^ 46, wx / 420., wz / 420.) + 5. * noise(s ^ 47, wx / 110., wz / 110.)) + k.ramble * (0.7 * noise(s ^ 58, wx / 23., wz / 23.) + 0.45 * noise(s ^ 59, wx / 8.5, wz / 8.5)) }
    }
    /// Which of the crowded columns a spot is in: how far it is from that column's edge, and a number of its own.
    fn columns(&self, [u, v]: [f64; 2]) -> [f32; 2] {
        const WIDE: f64 = 1.25; let (u, v) = (u / WIDE, v / WIDE * 1.1547); let (iu, iv) = (u.floor(), v.floor()); let mut best = [(9f32, 0f32); 2];
        for a in -1..=1 { for b in -1..=1 { let (i, j) = ((iu as i64 as i32).wrapping_add(a), (iv as i64 as i32).wrapping_add(b)); let o = hash(self.seed ^ 60, i, j, 94); let du = a as f32 + 0.25 + 0.5 * (j & 1) as f32 + 0.3 * ((o & 255) as f32 / 255. - 0.5) - (u - iu) as f32; let dv = b as f32 + 0.5 + 0.3 * ((o >> 8 & 255) as f32 / 255. - 0.5) - (v - iv) as f32; let d = du.hypot(dv * 0.866); if d < best[0].0 { best[1] = best[0]; best[0] = (d, (o >> 16) as f32 / 65535.); } else if d < best[1].0 { best[1] = (d, 0.); } } }
        [(best[1].0 - best[0].0) * WIDE as f32 * 0.5, best[0].1]
    }

    /// Which stretch of a face has no more than a few marks on it, where lesser joints crowd together, and where the buttresses are.
    fn slow(&self, kind: usize, x: f32, y: f32, z: f32) -> [f32; 3] {
        let k = &self.habits[kind].0; let (wx, wy, wz) = (self.x0 + x as f64, y as f64, self.z0 + z as f64); let n = |salt: u32, l: f64, h: f64| noise3(self.seed ^ salt, wx / l, wy / h, wz / l); [n(63, 17., 13.), n(66, 29., 21.), n(53, k.rib as f64, k.rib as f64 * 2.2)]
    }
    /// Gets those ready for the cube that stands on `low`. Only where the whole square is of one kind of rock.
    fn ready(&self, low: f32) {
        let mut s = self.slow.borrow_mut(); s.v.clear(); if self.size > 64. || self.habits.len() > 1 { return; } let n = (self.size as f32 / APART) as usize + 5; s.low = low - 2. * APART; s.tall = n + 3;
        s.v = (0..n * n * s.tall).map(|k| self.slow(0, ((k / s.tall / n) as f32 - 2.) * APART, s.low + (k % s.tall) as f32 * APART, ((k / s.tall % n) as f32 - 2.) * APART)).collect();
    }
    fn slowly(&self, kind: usize, x: f32, y: f32, z: f32) -> [f32; 3] {
        let s = self.slow.borrow(); let n = self.size as f32 / APART + 4.; let (u, t, v) = (x / APART + 2., (y - s.low) / APART, z / APART + 2.); if s.v.is_empty() || u < 0. || v < 0. || t < 0. || u >= n || v >= n || t >= s.tall as f32 - 1. { return self.slow(kind, x, y, z); }
        let (n, a, b) = (n as usize + 1, u as usize, v as usize); let k = (a * n + b) * s.tall + t as usize; let (u, t, v) = (u.fract(), t.fract(), v.fract()); let at = [k, k + s.tall, k + n * s.tall, k + (n + 1) * s.tall].map(|k| (&s.v[k], &s.v[k + 1])); let w = [(1. - u) * (1. - v), (1. - u) * v, u * (1. - v), u * v];
        std::array::from_fn(|q| (0..4).map(|c| mix(at[c].0[q], at[c].1[q], t) * w[c]).sum())
    }

    /// How near a point is to one of the hairline joints that cross a face, 0 to 1: two upright sets, one to either side of the way the great joints run, and the beds between them. They come and go.
    fn crack(&self, s: &Spot, x: f32, y: f32, z: f32) -> f32 {
        if s.cover <= 0. { return 0.; } let k = &self.habits[s.kind].0; let (wx, wy, wz) = (self.x0 + x as f64, y as f64, self.z0 + z as f64); let n = noise3(self.seed ^ 67, wx / 3.1, wy / 3.1, wz / 3.1); let much = smooth(-0.35, 0.25, noise3(self.seed ^ 68, wx / 7., wy / 7., wz / 7.)); let wide = self.cell * 0.9;
        let near = |t: f64, apart: f32, salt: u32| { let (_, lo, hi) = cut(t / apart as f64, self.seed, salt); smooth(wide, wide * 0.2, lo.min(hi) * apart) }; let lean = 0.35 * wy; (near(s.turn[0] + 0.25 * n as f64 + lean * 0.4, k.long * 0.4, 112).max(near(s.turn[1] - 0.25 * n as f64 - lean, k.deep * 0.6, 113)).max(0.8 * near(wy + (s.lift + 0.3 * n) as f64, k.thin * 2.2, 114))) * much
    }

    /// Metres out from the rock, roughly: below 0 is inside it. Without the holds that have been set into it.
    pub fn bare(&self, s: &Spot, x: f32, y: f32, z: f32) -> f32 {
        let cos = 1. / (1. + s.steep * s.steep).sqrt(); if s.cover <= 0. { return (y - s.h) * cos + 1.2; }
        let k = &self.habits[s.kind].0; let seed = self.seed; let (wx, wy, wz) = (self.x0 + x as f64, y as f64, self.z0 + z as f64);
        let n = |salt: u32, l: f64, h: f64| noise3(seed ^ salt, wx / l, wy / h, wz / l); let n1 = n(61, 5.3, 5.3) * self.seen(5.); let n2 = if self.fine < 1. { n(62, 1.45, 1.45) } else { 0. }; let [n3, n4, q] = self.slowly(s.kind, x, y, z); // where the lesser joints crowd together, and where they leave the face in one piece
       
        let rib = 1. - 2.4 * (q * q + 0.004).sqrt(); // broad backs with sharp gullies between
        let blank = smooth(0.12, 0.36, n3); let worn = 1. - 0.82 * blank; // stretches with next to nothing on them
        // Beds: each is a wall with a ledge on top of it, by holding the hill back until near the top of the bed. Lesser beds do the same within the great ones.
        let b = y + s.lift + 0.5 * n1 + 0.1 * n2; let (mut back, mut left) = (0., 1.12); // together they may lean out a little, but not make a roof
        for (o, (thick, much)) in [(k.bed, 1f32), (k.bed * 0.31, 0.6 * worn)].into_iter().enumerate() { let much = much * self.seen(thick * 0.5); if much <= 0. { continue; }
            let (i, lo, hi) = cut(b as f64 / thick as f64, seed, 95 + o as u32); let (t, whole) = (lo / (lo + hi), (lo + hi) * thick); let shelf = 0.1 + 0.25 * odds(seed, i, 0, 97 + o as u32); let much = (much * (s.step + 0.5 * (odds(seed, i, 0, 99 + o as u32) - 0.5) + 0.5 * n1)).clamp(0., 1f32.min(left)); left -= much;
            back += whole * much * if t < 1. - shelf { t * 0.96 } else { (1. - t) / shelf * (1. - shelf) * 0.96 };
        }
        // toward a crest the hill gives out, and what stands on it with it, or fins and towers would be left along the skyline
        let most = s.steep * (2. + k.bed * 0.4); let back = if back > most * 0.5 { most * (1. - 0.25 * most / back) } else { back }; let crest = mix(0.25, 1., smooth(0.35, 1.1, s.steep));
        let mut d = (y - back * s.cover - s.h) * cos;
        // Joints: blocks that stand out from their neighbours or lie back, great ones and small, and here and there a joint that has opened.
        let (u, v) = (s.turn[0] + (0.9 * n1 + 0.14 * n2 + 2.6 * n3) as f64, s.turn[1] + (1.7 * n3 - 0.6 * n1 + 0.14 * n2) as f64); let mut out = k.bulge * rib + s.flute * worn + 0.3 * n1 + 0.9 * n3;
        for (o, (long, deep, tall, jut)) in [(k.long * 3.4, k.deep * 3.7, k.bed * 3.1, k.jut * 1.7), (k.long, k.deep, k.bed * 1.3, k.jut * mix(0.15, 1., smooth(-0.05, 0.3, n4))), (k.long * 0.32, k.deep * 0.36, k.bed * 0.27, k.jut * 0.26 * worn * smooth(-0.1, 0.3, n1 * 0.7 + n3 - n4 * 0.6))].into_iter().enumerate() { let jut = jut * self.seen(deep.min(tall)); if jut <= 0.01 { continue; }
            let salt = 101 + 8 * o as u32; let (r, b0, b1) = cut(b as f64 / tall as f64, seed, salt); let near = if b0 < b1 { (r.wrapping_sub(1), b0 * tall) } else { (r.wrapping_add(1), b1 * tall) }; let mut best = -9f32;
            let near = (near.0, near.1 * if o < 2 { 1.2 / k.sharp } else { 1. }); // a great block leans out over the next, rather than roofing it
            for (r, dr) in [(r, 0.), near] { if dr * k.sharp > jut * 2. { continue; } let own = name(seed, r, o as i32, 103); let (i, u0, u1) = cut(u / long as f64, if o < 2 { seed } else { own }, salt + 1); let side = if u0 < u1 { (i.wrapping_sub(1), u0 * long) } else { (i.wrapping_add(1), u1 * long) };
                for (i, du) in [(i, 0.), side] { if (dr + du) * k.sharp > jut * 2. { continue; } let id = name(own, i, 0, salt + 2); let (j, v0, v1) = cut(v / deep as f64, id, salt + 3); let beside = if v0 < v1 { (j.wrapping_sub(1), v0 * deep) } else { (j.wrapping_add(1), v1 * deep) };
                    for (j, dv) in [(j, 0.), beside] { let e = jut * (2. * odds(id, j, 0, salt + 4) - 1.) - k.sharp * (dr.max(du).max(dv)); best = best.max(e); } } }
            out += best;
            if o == 1 { let (i, u0, u1) = cut(u / long as f64, seed, salt + 1); let (i, e) = if u0 < u1 { (i, u0 * long) } else { (i.wrapping_add(1), u1 * long) }; let q = odds(seed, i, 0, 104); if q < k.cracks { let q = q / k.cracks; let wide = 0.05 + 0.5 * q * q * q + 0.1 * n1; out -= (0.35 + 1.3 * q) * smooth(-0.3, 0.2, n3 + 0.4) * smooth(wide + 0.16, wide * 0.6, e); } }
        }
        // Thin beds, standing out or weathered back all along the hill, and giving out here and there.
        let leaf = k.leaf * worn * self.seen(k.thin * 1.4); if leaf > 0.01 { let (i, lo, hi) = cut(b as f64 / k.thin as f64, seed, 105); let o = |i: i32| 2. * odds(seed, i, 0, 106) - 1.; let e = o(i).max(o(i.wrapping_sub(1)) - lo * k.thin * 3. / k.leaf.max(0.1)).max(o(i.wrapping_add(1)) - hi * k.thin * 3. / k.leaf.max(0.1)); out += leaf * (0.75 + 0.9 * n1).clamp(0.1, 1.3) * e; }
        if k.column > 0. { out += k.column * (0.42 * smooth(0., 0.24, s.column[0]) + 0.75 * (s.column[1] - 0.5) + 0.12 * n2); }
        // Broken faces: planes at all angles that meet in edges.
        if k.rough > 0. { let mut a = 0.34 * k.rough * mix(1., 0.4, blank); let mut l = 2.7f64; for o in 0..3 { let much = self.seen(l as f32); if much <= 0. { break; } let q = (o * 5) as f64; let w = (n1 * 0.9 + n2 * 0.35 * (1 + o) as f32) as f64; out += much * a * (fold((wx * 0.71 + wy * 0.33 - wz * 0.62) / l + w + q) + fold((wx * -0.45 + wy * 0.42 - wz * 0.79) / (l * 1.27) - w + q) + fold((wx * 0.3 - wy * 0.83 + wz * 0.47) / (l * 0.83) + w * 0.7) - 1.5); l *= 0.43; a *= 0.44; } } else { out += 0.1 * n2; }
        out += 0.04 * n2 + 0.7; // and nowhere so far back that the ground shows through
        let out = out * crest; let out = 0.2 + (out + (out * out + 0.3).sqrt()) / 2.; d -= mix(-1.3, out, smooth(0., 0.55, s.cover)); d
    }
    fn solid(&self, holds: &Holds, s: &Spot, x: f32, y: f32, z: f32) -> f32 {
        let d = self.bare(s, x, y, z); if (holds.all.is_empty() && holds.rubble.is_empty()) || !(-0.4..0.9).contains(&d) { return d; } let bin = self.bin(x, z); let d = holds.about[bin].iter().fold(d, |e, k| e.min(holds.rubble[*k as usize].out(x, y, z))); if d > 0.4 { return d; }
        holds.near[bin].iter().fold(d, |e, k| e.min(holds.all[*k as usize].shape(d, x, y, z)))
    }
    fn bins(&self) -> usize { self.size as usize + 2 }
    fn bin(&self, x: f32, z: f32) -> usize { let n = self.bins(); let q = |v: f32| (v.floor() as i32 + 1).clamp(0, n as i32 - 1) as usize; q(x) * n + q(z) }

    /// Sets flakes, seams and knobs into the faces of a small tile: thick along the lines a climb would follow, fewer beside them, none where the rock is blank.
    fn holds(&self, base: f32) -> Holds {
        const GAP: f32 = 0.8; let (s, n) = (self.seed, (self.size as f32 / GAP) as i32); let (mut v, mut rubble) = (vec![], vec![]); let [ox, oz] = [self.x0, self.z0].map(|q| (q / GAP as f64).round() as i64 as i32);
        // the corners of a rough grid, to see which of its cells the surface passes through
        let (low, tall, wide) = ((base / GAP).round() as i32 - 2, n + 5, (n + 3) as usize); let felt: Vec<f32> = (0..wide * wide).flat_map(|k| { let (x, z) = (((k / wide) as f32 - 1.) * GAP, ((k % wide) as f32 - 1.) * GAP); let sp = self.spot(x, z); (0..tall).map(move |y| { let y = (low + y) as f32 * GAP; if y > sp.h + sp.high() { 9. } else { self.bare(&sp, x, y, z) } }).collect::<Vec<_>>() }).collect();
        for a in -1..=n { for b in -1..=n {
            let (x, z) = ((a as f32 + 0.5) * GAP, (b as f32 + 0.5) * GAP); let sp = self.spot(x, z); if sp.cover < 0.15 { continue; } let (wx, wz) = (self.x0 + x as f64, self.z0 + z as f64);
            for y in low + 1..low + tall { let corner = |c: i32| felt[(((a + 1 + (c & 1)) as usize) * wide + (b + 1 + (c >> 1 & 1)) as usize) * tall as usize + (y - low - (c >> 2)) as usize]; let inside = (0..8).filter(|c| corner(*c) < 0.).count(); if inside == 0 || inside == 8 { continue; }
                let mut g = Rng::new(hash(s ^ y as u32, ox.wrapping_add(a), oz.wrapping_add(b), 107)); let bare = noise3(s ^ 63, wx / 17., (y as f32 * GAP) as f64 / 13., wz / 17.);
                { let mut g = Rng::new(hash(s ^ y as u32, ox.wrapping_add(a), oz.wrapping_add(b), 111)); self.litter((x, z, (y as f32 - 0.5) * GAP), &mut g, &mut rubble); }
                // Some upright planes run through the hill both ways, a few strides apart, and where one comes out at a face there is always the next thing to hold: every face is crossed by some of them, from foot to top.
                let k = &self.habits[sp.kind].0; let line = (0..2).any(|q| { let wide = [k.long, k.deep * 1.5][q].max(5.); let (_, lo, hi) = cut((sp.turn[q] + 2. * bare as f64) / wide as f64, s, 108 + q as u32); lo.min(hi) * wide < 0.7 });
                let some = if line { 1. } else { mix(0.5, 0.02, smooth(0.12, 0.34, bare)) }; let any = |g: &mut Rng, part: i32| { let o = [(a as f32 + g.f()) * GAP, (y as f32 - ((part % 2) as f32 + g.f()) / 2.) * GAP, (b as f32 + g.f()) * GAP]; self.hold(o, g, !line) };
                // more of it where someone could be standing underneath, to begin from
                let start = (0..2).find_map(|q| any(&mut g, q)).is_some_and(|q| { let (x, z) = (q.p[0] + q.n[0] * 0.6, q.p[2] + q.n[1] * 0.6); let sp = self.spot(x, z); let foot = |y: f32| self.bare(&sp, x, y, z) < 0. || y < self.ground(x, z); foot(q.p[1] - 2.3) && !foot(q.p[1] - 1.1) });
                for part in 0..if start { 3 } else { 2 } { if g.f() > if start { 0.95 } else { some } { continue; }
                    for _ in 0..if line || start { 6 } else { 1 } { let Some(q) = any(&mut g, part) else { continue }; let feel = |x: f32, y: f32, z: f32| { let d = self.bare(&self.spot(x, z), x, y, z); d.min(q.shape(d, x, y, z)) }; if !line || lip(&feel, [q.p[0], q.p[1] - 0.01, q.p[2]], q.n).is_some() { v.push(q); break; } } }
            }
        } }
        let mut near = vec![vec![]; self.bins().pow(2)]; for (k, q) in v.iter().enumerate() { self.file(&mut near, k, q.p, q.w + 0.25); } let mut about = vec![vec![]; self.bins().pow(2)]; for (k, q) in rubble.iter().enumerate() { self.file(&mut about, k, q.p, q.r * 1.5 + 0.1); }
        Holds { all: v, near, rubble, about }
    }
    /// Notes against every metre square of the map something is near.
    fn file(&self, bins: &mut [Vec<u16>], k: usize, p: V3, r: f32) { let n = self.bins(); for a in (p[0] - r).floor() as i32..=(p[0] + r).floor() as i32 { for b in (p[2] - r).floor() as i32..=(p[2] + r).floor() as i32 { if a >= -1 && b >= -1 && a < n as i32 - 1 && b < n as i32 - 1 { bins[((a + 1) as usize) * n + (b + 1) as usize].push(k as u16); } } } }
    /// What has come down and lodged on a ledge: grit mostly, stones here and there, seldom a block, thickest in patches.
    fn litter(&self, (a, b, y): (f32, f32, f32), g: &mut Rng, out: &mut Vec<Stone>) {
        let much = smooth(-0.15, 0.45, noise(self.seed ^ 70, (self.x0 + a as f64) / 6., (self.z0 + b as f64) / 6.)); for _ in 0..4 { if g.f() > 0.75 * much { continue; }
            let mut p = [a + g.r(-0.4, 0.4), y + g.r(-0.4, 0.4), b + g.r(-0.4, 0.4)]; let s = self.spot(p[0], p[2]); let mut d = self.bare(&s, p[0], p[1], p[2]); let mut rise = 0.; for _ in 0..5 { rise = (self.bare(&s, p[0], p[1] + 0.05, p[2]) - d) / 0.05; if rise < 0.15 { break; } p[1] -= (d / rise).clamp(-0.5, 0.5); d = self.bare(&s, p[0], p[1], p[2]); if d.abs() < 0.02 { break; } } if rise < 0.15 || d.abs() > 0.05 { continue; }
            let side = |x: f32, z: f32| (self.bare(&self.spot(p[0] + x, p[2] + z), p[0] + x, p[1], p[2] + z) - d) / 0.1; if side(0.1, 0.).hypot(side(0., 0.1)) > 0.6 * rise { continue; } // it would have rolled on
            let r = 0.06 + 0.13 * g.f() + 0.36 * g.f().powi(6); let squat = g.r(0.55, 0.9); p[1] += r * squat * 0.45; let mut at = 0f32; let planes = std::array::from_fn(|k| { let up = 1. - 2. * (k as f32 + 0.5) / 9.; at += 2.4 + g.r(-0.4, 0.4); let w = (1. - up * up).sqrt(); let n = [w * at.cos(), up / squat, w * at.sin()]; let l = crate::mesh::len(n); (mul(n, 1. / l), r * g.r(0.75, 1.1) / l) }); out.push(Stone { p, r, planes });
        }
    }
}

impl Rock {
    /// Something to hold on the face nearest a place, if there is one steep enough within half a metre.
    fn hold(&self, mut p: V3, g: &mut Rng, quick: bool) -> Option<Hold> {
        let (kind, sizes, skew) = (g.f(), [g.f(), g.f(), g.f()], g.r(-0.35, 0.35)); let e = 0.06; let near = |p: V3| self.bare(&self.spot(p[0], p[2]), p[0], p[1], p[2]); let feel = |p: V3| { let o = near(p); (o, [near([p[0] + e, p[1], p[2]]) - o, near([p[0], p[1] + e, p[2]]) - o, near([p[0], p[1], p[2] + e]) - o]) };
        let (o, gr) = feel(p); let l = crate::mesh::len(gr).max(1e-4); let go = (o * e / l).clamp(-0.7, 0.7); for q in 0..3 { p[q] -= gr[q] / l * go; } let (o, gr) = feel(p); if gr[1] > 0.88 * crate::mesh::len(gr) { return None; }
        let across = gr[0].abs() / (gr[0].abs() + gr[2].abs()).max(1e-6); let i = if across > mix(0.3, 0.7, g.f()) { 0 } else { 2 }; let sign = gr[i].signum(); let lean = (gr[2 - i] / gr[i]).abs(); let slope = gr[i].abs() / e; if slope < 0.2 { return None; }
        let mut d = o; for _ in 0..5 { p[i] -= (sign * d / slope).clamp(-0.5, 0.5); d = near(p); if d.abs() < 0.012 { break; } } if d.abs() > 0.02 { return None; }
        let (w, tall, out) = if kind < 0.45 { (mix(0.12, 0.3, sizes[0]), mix(0.35, 1.1, sizes[1]), mix(0.09, 0.17, sizes[2])) } else if kind < 0.8 { (mix(0.3, 0.8, sizes[0]), mix(0.12, 0.3, sizes[1]), mix(0.09, 0.15, sizes[2])) } else { (mix(0.12, 0.22, sizes[0]), mix(0.15, 0.3, sizes[1]), mix(0.1, 0.17, sizes[2])) };
        // room for the hand, in front of it and for fingers over the top, at a glance; `lip` looks harder
        let far = out / slope; let clear = |o: f32, up: f32| { let mut q = p; q[i] += sign * o; q[1] += up; near(q) }; if quick && (clear(far + 0.05, -0.04) < out * 0.9 || clear(far - 0.045, 0.045) < 0.005 || clear(far + 0.08, 0.03) < 0.) { return None; }
        let mut n = [0.; 2]; n[i / 2] = sign; Some(Hold { p, w: w.min(0.1 / (lean + 0.02) + 0.1), d: out, tall, n, skew })
    }
}

impl Stone { fn out(&self, x: f32, y: f32, z: f32) -> f32 { let q = [x - self.p[0], y - self.p[1], z - self.p[2]]; self.planes.iter().map(|(n, d)| n[0] * q[0] + n[1] * q[1] + n[2] * q[2] - d).fold(f32::MIN, f32::max) } }
impl Hold {
    /// How far out of this hold a point is, where the face behind it is `d` away.
    fn shape(&self, d: f32, x: f32, y: f32, z: f32) -> f32 {
        let (dx, dy, dz) = (x - self.p[0], self.p[1] - y, z - self.p[2]); let along = if self.n[0] != 0. { dz } else { dx } - self.skew * dy.max(0.); if dy > self.tall || along.abs() > self.w || dy < -0.3 { return 9.; }
        let (t, a) = (dy.max(0.) / self.tall, along.abs() / self.w); let out = self.d * (1. - t * t) * (1. - a.powi(4)); (d - out).max(-dy)
    }
}

/// A tile of the rock's surface: places, which way they face, sixteen bytes of colour for each as in `chunk`, and triangles.
#[derive(Default)]
pub struct Skin { pub pos: Vec<f32>, pub nor: Vec<f32>, pub mat: Vec<u8>, pub idx: Vec<u32>, /** x0 y0 z0 x1 y1 z1 and how solid, as `Ground.addBoxes` in the climber takes them */ pub boxes: Vec<f32> }

/// The points a tile is felt at, filled in only where the surface passes.
struct Grid<'a> { r: &'a Rock, holds: &'a Holds, low: f32, v: Vec<f32> }
impl Grid<'_> {
    fn key(a: usize, y: usize, b: usize) -> usize { (a * SIDE + b) * SIDE + y }
    fn place(&self, a: usize, y: usize, b: usize) -> V3 { let q = |a: usize| (a as f32 - 1.) * self.r.cell; [q(a), self.low + q(y), q(b)] }
    fn at(&mut self, a: usize, y: usize, b: usize) -> f32 { let k = Self::key(a, y, b); if self.v[k].is_nan() { let p = self.place(a, y, b); let s = &self.r.spots[a * SIDE + b]; self.v[k] = if p[1] > s.h + s.high() { 9. } else { self.r.solid(self.holds, s, p[0], p[1], p[2]) }; } self.v[k] }
    fn feel(&self, x: f32, y: f32, z: f32) -> f32 { self.r.solid(self.holds, &self.r.spot(x, z), x, y, z) }
}

impl Rock {
    /// Meshes the surface between `low` and as much higher as the tile is wide, with surface nets: one point in every cell it passes through, joined across every edge it crosses.
    /// It is followed from the top of each column, so nothing hangs in the air by itself.
    pub fn skin(&self, w: &mut World, low: f32) -> Skin {
        let mut out = Skin::default(); let size = self.size as f32; if self.span[0] >= self.span[1] || low > self.span[1] || low + size < self.span[0] { return out; }
        self.ready(low); let (cell, last) = (self.cell, SIDE - 1); let holds = if self.size <= NEAR { self.holds(low) } else { Holds::default() }; let mut g = Grid { r: self, holds: &holds, low, v: vec![f32::NAN; SIDE * SIDE * SIDE] };
        // how many corners up each column the rock goes: 0 if it is all air, SIDE if there is rock at the top
        let mut todo: Vec<(u8, u8, u8)> = vec![]; let mut tops = vec![0usize; SIDE * SIDE]; let mut from = last / 2;
        for a in 0..SIDE { for b in 0..SIDE { let s = &self.spots[a * SIDE + b]; if s.cover <= 0.02 { continue; } let y1 = low + size + cell; if y1 < s.h - 2. { tops[a * SIDE + b] = SIDE; continue; } if low - cell > s.h + s.high() { continue; }
            tops[a * SIDE + b] = if g.at(a, last, b) < 0. { if g.at(a, 0, b) >= 0. { let y = (0..last).rev().find(|y| g.at(a, *y, b) >= 0.).unwrap(); todo.push((a.min(last - 1) as u8, y as u8, b.min(last - 1) as u8)); } SIDE } else {
                let mut y = from.min(last - 1); if g.at(a, y, b) < 0. { while g.at(a, y + 1, b) < 0. { y += 1; } y + 1 } else { while y > 0 && g.at(a, y - 1, b) >= 0. { y -= 1; } y } };
            from = tops[a * SIDE + b].clamp(1, last); } }
        for a in 0..last { for b in 0..last { let q = [(a, b), (a, b + 1), (a + 1, b), (a + 1, b + 1)].map(|(a, b)| tops[a * SIDE + b]); let (lo, hi) = (*q.iter().min().unwrap(), *q.iter().max().unwrap()); if hi == 0 || lo == SIDE { continue; } for y in [lo.max(1) - 1, (hi - 1).min(last - 1)] { todo.push((a as u8, y as u8, b as u8)); } } }
        let mut id = vec![u32::MAX; SIDE * SIDE * SIDE]; let mut cells: Vec<(usize, usize, usize)> = vec![];
        const EDGES: [(usize, usize); 12] = [(0, 1), (2, 3), (4, 5), (6, 7), (0, 2), (1, 3), (4, 6), (5, 7), (0, 4), (1, 5), (2, 6), (3, 7)]; // corners are numbered a + 2y + 4b
        while let Some((a, y, b)) = todo.pop() {
            let at = [a as usize, y as usize, b as usize]; let [a, y, b] = at; let k = Grid::key(a, y, b); if id[k] != u32::MAX { continue; } let v: [f32; 8] = std::array::from_fn(|c| g.at(a + (c & 1), y + (c >> 1 & 1), b + (c >> 2))); let neg = v.iter().filter(|v| **v < 0.).count(); if neg == 0 || neg == 8 { continue; }
            let (mut p, mut m) = ([0f32; 3], 0.); for (i, j) in EDGES { if (v[i] < 0.) != (v[j] < 0.) { let t = v[i] / (v[i] - v[j]); for (q, axis) in p.iter_mut().enumerate() { let bit = |c: usize| (c >> q & 1) as f32; *axis += mix(bit(i), bit(j), t); } m += 1.; } }
            let o = g.place(a, y, b); id[k] = cells.len() as u32; cells.push((a, y, b)); out.pos.extend((0..3).map(|q| o[q] + p[q] / m * cell));
            for q in 0..3 { for far in 0..2 { let n = (0..8).filter(|c| c >> q & 1 == far && v[*c] < 0.).count(); if n == 0 || n == 4 || at[q] + 2 * far < 1 || at[q] + far + 1 > last { continue; } let mut to = at; to[q] = to[q] + 2 * far - 1; if to[q] < last { todo.push((to[0] as u8, to[1] as u8, to[2] as u8)); } } }
        }
        if cells.is_empty() { if self.size == NEAR { self.boxes(&g, &tops, &mut out.boxes); } return out; }
        // each point drawn onto the surface, and which way it faces there
        let mut shade = vec![1f32; cells.len()]; out.nor = vec![0.; cells.len() * 3];
        for (k, shade) in shade.iter_mut().enumerate() { let mut p = [out.pos[k * 3], out.pos[k * 3 + 1], out.pos[k * 3 + 2]]; let mut go = 0.;
            // which way it faces, from what the corners already say
            let (a, y, b) = cells[k]; let o = g.place(a, y, b); let t = [0, 1, 2].map(|q| ((p[q] - o[q]) / cell).clamp(0., 1.)); let v: [f32; 8] = std::array::from_fn(|c| g.v[Grid::key(a + (c & 1), y + (c >> 1 & 1), b + (c >> 2))]);
            let gr = [0, 1, 2].map(|q| { let w = |c: usize| (0..3).filter(|m| *m != q).map(|m| if c >> m & 1 == 1 { t[m] } else { 1. - t[m] }).product::<f32>(); (0..8).filter(|c| c >> q & 1 == 0).map(|c| w(c) * (v[c + (1 << q)] - v[c])).sum::<f32>() / cell }); if self.size <= NEAR { go = g.feel(p[0], p[1], p[2]); }
            let l = crate::mesh::len(gr).max(1e-3); let nr = mul(gr, 1. / l); let go = (go / l).clamp(-0.5 * cell, 0.5 * cell); for q in 0..3 { p[q] -= nr[q] * go; out.pos[k * 3 + q] = p[q]; out.nor[k * 3 + q] = nr[q]; }
            let far = 0.5f32.max(cell); *shade = smooth(-0.5, 0.95, g.feel(p[0] + nr[0] * far, p[1] + nr[1] * far + 0.1, p[2] + nr[2] * far) / (l.clamp(0.4, 1.5) * far)); }
        // what each is made of: as the ground there, but with the colour of its own bed
        let bytes: Vec<[u8; 16]> = { let mut v = vec![[0u8; 16]; self.m * self.m]; for (k, o) in v.iter_mut().enumerate() { let (x, z) = (self.x0 + ((k / self.m) as f64 - RIM as f64) * self.step as f64, self.z0 + ((k % self.m) as f64 - RIM as f64) * self.step as f64); *o = w.surface(x, z, &self.ps[k], 0.86).bytes(); } v };
        for (k, dark) in shade.iter().enumerate() { let (x, y, z) = (out.pos[k * 3], out.pos[k * 3 + 1], out.pos[k * 3 + 2]); let (i, j, u, v) = self.lattice(x, z); let q = i * self.m + j; let near = &self.ps[q]; let c = [bytes[q], bytes[q + 1], bytes[q + self.m], bytes[q + self.m + 1]]; let f = [(1. - u) * (1. - v), (1. - u) * v, u * (1. - v), u * v];
            let mut o: [f32; 16] = std::array::from_fn(|t| (0..4).map(|p| c[p][t] as f32 * f[p]).sum()); let (wx, wz) = (self.x0 + x as f64, self.z0 + z as f64); let (c, _) = w.stone(&near.g, wx, wz, y); let tone = 1. + 0.3 * noise(self.seed ^ 65, (wx + wz) / 9., y as f64 / 6.); for t in 0..3 { o[4 + t] = (c[t] * tone).clamp(0., 1.).sqrt() * 255.; }
            // Nothing grows on a hold or on loose stones. A lip that hands have been over is pale and catches the light, and is darker just beneath, so that it can be picked out from below.
            if !holds.all.is_empty() || !holds.rubble.is_empty() { let bin = self.bin(x, z); let sp = self.spot(x, z); let d = self.bare(&sp, x, y, z); if d > 0.02 { for t in 0..3 { o[t] = o[4 + t]; o[12 + t] = o[4 + t]; } o[8] = 0.; }
                let (mut pale, mut deep) = (0f32, 0f32); for k in &holds.near[bin] { let q = &holds.all[*k as usize]; let (dx, dz, dy) = (x - q.p[0], z - q.p[2], q.p[1] - y); let (along, away) = if q.n[0] != 0. { (dz.abs(), dx * q.n[0]) } else { (dx.abs(), dz * q.n[1]) }; let on = smooth(q.w * 1.35, q.w * 0.8, along) * smooth(0.45, 0.25, away.abs()); pale = pale.max(on * smooth(0.13, 0.04, dy) * smooth(-0.16, -0.05, dy)); deep = deep.max(on * smooth(0.12, 0.22, dy) * smooth(0.55, 0.28, dy)); }
                let near = if self.size < NEAR { 1. } else { 0.35 }; let most = 255. / o[4].max(o[5]).max(o[6]).max(1.); let k = (1. + (0.2 * pale).min((most - 1.).max(0.))) * (1. - 0.24 * deep * (1. - pale)); let k = mix(1., k, near); let grey = (o[4] + o[5] + o[6]) / 3.; for t in [0, 1, 2, 4, 5, 6, 12, 13, 14] { o[t] = mix(o[t], grey, 0.3 * pale * near) * k; } }
            if self.fine < 1. { let k = 1. - 0.3 * self.crack(&self.spot(x, z), x, y, z); for t in 4..7 { o[t] *= k; } }
            let ao = dark.sqrt(); for t in [0, 1, 2, 4, 5, 6, 12, 13, 14] { o[t] *= mix(0.62, 1.04, ao); } out.mat.extend(o.map(|v| v.min(255.) as u8)); }
        // a face across every edge the surface crosses
        let at = |g: &Grid, a: usize, y: usize, b: usize| g.v[Grid::key(a, y, b)]; let quads: Vec<[u32; 4]> = cells.iter().flat_map(|&(a, y, b)| { let v = at(&g, a, y, b); let id = &id; let q = |a: usize, y: usize, b: usize| id[Grid::key(a, y, b)]; let mut f = vec![];
            if y > 0 && b > 0 && (v < 0.) != (at(&g, a + 1, y, b) < 0.) { let c = [q(a, y - 1, b - 1), q(a, y, b - 1), q(a, y, b), q(a, y - 1, b)]; f.push(if v < 0. { c } else { [c[0], c[3], c[2], c[1]] }); }
            if a > 0 && b > 0 && (v < 0.) != (at(&g, a, y + 1, b) < 0.) { let c = [q(a - 1, y, b - 1), q(a - 1, y, b), q(a, y, b), q(a, y, b - 1)]; f.push(if v < 0. { c } else { [c[0], c[3], c[2], c[1]] }); }
            if a > 0 && y > 0 && (v < 0.) != (at(&g, a, y, b + 1) < 0.) { let c = [q(a - 1, y - 1, b), q(a, y - 1, b), q(a, y, b), q(a - 1, y, b)]; f.push(if v < 0. { c } else { [c[0], c[3], c[2], c[1]] }); } f }).filter(|f| f.iter().all(|v| *v != u32::MAX)).collect();
        for f in &quads { let p = |k: u32| { let k = k as usize * 3; [out.pos[k], out.pos[k + 1], out.pos[k + 2]] }; let far = |a: u32, b: u32| { let (a, b) = (p(a), p(b)); (0..3).map(|q| (a[q] - b[q]).powi(2)).sum::<f32>() }; if far(f[0], f[2]) <= far(f[1], f[3]) { out.idx.extend([f[0], f[1], f[2], f[0], f[2], f[3]]); } else { out.idx.extend([f[1], f[2], f[3], f[1], f[3], f[0]]); } }
        // where the tile ends the skin turns in, to close what a coarser or finer neighbour leaves open
        let end = SIDE - 2; let sides = |c: (usize, usize, usize)| [c.0 == 0, c.0 == end, c.1 == 0, c.1 == end, c.2 == 0, c.2 == end]; let mut turned = vec![u32::MAX; cells.len()];
        for f in &quads { for q in 0..4 { let (a, b) = (f[q], f[(q + 1) % 4]); let (ca, cb) = (sides(cells[a as usize]), sides(cells[b as usize])); if !(0..6).any(|k| ca[k] && cb[k]) { continue; }
            let mut under = |k: u32| { if turned[k as usize] == u32::MAX { turned[k as usize] = (out.pos.len() / 3) as u32; let k = k as usize; for q in 0..3 { let v = out.pos[k * 3 + q] - out.nor[k * 3 + q] * cell * 1.6; out.pos.push(v); } for q in 0..3 { let v = out.nor[k * 3 + q]; out.nor.push(v); } let c = out.mat[k * 16..k * 16 + 16].to_vec(); out.mat.extend(c); } turned[k as usize] }; let (c, d) = (under(a), under(b)); out.idx.extend([a, c, b, b, c, d]); } }
        if self.size == NEAR { self.boxes(&g, &tops, &mut out.boxes); } out
    }

    /// What a body meets and a hand takes, read off the same points.
    fn boxes(&self, g: &Grid, tops: &[usize], out: &mut Vec<f32>) {
        let (n, cell, size) = (SIDE, self.cell, self.size as f32); let (foot, head) = (g.low, g.low + size);
        // each column of points as stretches of rock, from the top down
        let runs: Vec<Vec<(f32, f32)>> = (0..n * n).map(|k| { let mut v = vec![]; if tops[k] == 0 { return v; } let c = &g.v[k * n..(k + 1) * n]; let mut top = if tops[k] == n { Some(head) } else { None }; for y in (1..n).rev() { let (a, b) = (c[y - 1], c[y]); if a.is_nan() || b.is_nan() || (a < 0.) == (b < 0.) { continue; } let h = g.low + (y as f32 - 2. + a / (a - b)) * cell; if a < 0. { top = Some(h.min(head)); } else if let Some(t) = top.take() { if t > h { v.push((h.max(foot), t)); } } } if let Some(t) = top { if t > foot { v.push((foot, t)); } } v }).collect();
        let ground = |a: usize, b: usize| self.ground((a as f32 - 1.) * cell, (b as f32 - 1.) * cell);
        let mut whole = [false; CELLS * CELLS / 4]; // what is rock from the top of the tile to the bottom, put in below as few boxes as will do
        for a in (1..=CELLS).step_by(2) { for b in (1..=CELLS).step_by(2) {
            let four = [(a, b), (a + 1, b), (a, b + 1), (a + 1, b + 1)]; let low = four.iter().map(|c| ground(c.0, c.1)).fold(f32::MAX, f32::min);
            if low >= head { continue; } if four.iter().all(|c| tops[c.0 * n + c.1] == n && runs[c.0 * n + c.1].first() == Some(&(foot, head))) { whole[(a / 2) * (CELLS / 2) + b / 2] = true; continue; }
            let mut all: Vec<(f32, f32)> = four.iter().flat_map(|c| runs[c.0 * n + c.1].iter().copied()).collect(); if all.is_empty() { continue; } let tops: Vec<f32> = four.iter().filter_map(|c| runs[c.0 * n + c.1].first().map(|r| r.1)).collect(); let (t0, t1) = tops.iter().fold((f32::MAX, f32::MIN), |a, t| (a.0.min(*t), a.1.max(*t)));
            let (x, z) = ((a as f32 - 1.5) * cell, (b as f32 - 1.5) * cell); let mut put = |x: f32, z: f32, w: f32, (y0, y1): (f32, f32)| if y1 > low { out.extend([x, y0.max(low - 0.5).min(y1 - 0.1), z, x + w, y1, z + w, 4.]) };
            if tops.len() < 4 || t1 - t0 > 0.7 || t1 - t0 > 0.12 && t1 - t0 < 0.3 { for c in four { for r in &runs[c.0 * n + c.1] { put((c.0 as f32 - 1.5) * cell, (c.1 as f32 - 1.5) * cell, cell, *r); } } continue; }
            // where it is steep and not yet a wall the four go together, so that a slab is not a flight of small stairs
            all.sort_by(|p, q| q.1.total_cmp(&p.1)); let mut cur = all[0]; for r in &all[1..] { if r.1 >= cur.0 - 0.3 { cur.0 = cur.0.min(r.0); } else { put(x, z, cell * 2., cur); cur = *r; } } cur.1 = cur.1.min((t0 + t1) / 2.).max(cur.0 + 0.1); put(x, z, cell * 2., cur);
        } }
        const HALF: usize = CELLS / 2; for a in 0..HALF { for b in 0..HALF { if !whole[a * HALF + b] { continue; } let mut w = 1; while b + w < HALF && whole[a * HALF + b + w] { w += 1; } let mut l = 1; while a + l < HALF && (b..b + w).all(|b| whole[(a + l) * HALF + b]) { l += 1; }
            for i in a..a + l { for j in b..b + w { whole[i * HALF + j] = false; } } let at = |k: usize| (k as f32 * 2. - 0.5) * cell; out.extend([at(a), foot, at(b), at(a + l), head, at(b + w), 4.]); } }
        // Edges with room for fingers: of the holds that were set, and wherever a ledge has a lip.
        let mine = |p: &V3| p[0] >= 0. && p[2] >= 0. && p[0] < size && p[2] < size && p[1] >= foot && p[1] < head; let mut edge = |p: V3, n: [f32; 2], w: f32| if let Some((e, y)) = lip(&|x, y, z| g.feel(x, y, z), p, n) { let i = (n[0] == 0.) as usize; let mut a = [0f32; 3]; let mut b = [0f32; 3]; let s = n[i]; let (f, back) = (e, e - s * 0.16); a[i * 2] = f.min(back); b[i * 2] = f.max(back); a[1] = y - 0.09; b[1] = y; let c = p[2 - i * 2]; a[2 - i * 2] = c - w; b[2 - i * 2] = c + w; if y > self.ground(p[0], p[2]) + 0.3 { out.extend(a); out.extend(b); out.push(2. + 8. * (1 << (i * 2 + (s < 0.) as usize)) as f32); } };
        for q in &g.holds.all { if mine(&q.p) { edge([q.p[0], q.p[1] - 0.01, q.p[2]], q.n, q.w * 0.72); } }
        for a in 1..=CELLS { for b in 1..=CELLS { for &(_, top) in &runs[a * n + b] { for (da, db) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            let next = &runs[(a as i32 + da) as usize * n + (b as i32 + db) as usize]; if top >= head || next.iter().any(|r| r.0 < top && r.1 > top - 0.3) { continue; } if runs[(a as i32 - da) as usize * n + (b as i32 - db) as usize].iter().any(|r| r.0 < top + 0.3 && r.1 > top + 0.35) { continue; } // too steep behind it
            let p = [(a as f32 - 1.) * cell, top, (b as f32 - 1.) * cell]; edge(p, [da as f32, db as f32], cell / 2.); } } } }
    }
}

/// Feels outward from a spot on top of an edge for where it ends, and how high it is there; nothing if fingers would not fit over it.
fn lip(feel: &dyn Fn(f32, f32, f32) -> f32, p: V3, n: [f32; 2]) -> Option<(f32, f32)> {
    let i = (n[0] == 0.) as usize * 2; let s = n[i / 2]; let at = |o: f32, y: f32| { let mut q = p; q[i] += s * o; feel(q[0], y, q[2]) }; let mut y = p[1];
    let mut far = 0.; for _ in 0..2 { // out to the front, then up or down to the top of it
        let deep = y - 0.035; let mut o = -0.12; if at(o, deep) >= 0. { return None; } while o < 0.36 && at(o + 0.06, deep) < 0. { o += 0.06; } if o >= 0.36 { return None; } let (mut a, mut b) = (o, o + 0.06); for _ in 0..4 { let m = (a + b) / 2.; if at(m, deep) < 0. { a = m } else { b = m } } far = (a + b) / 2.;
        let (mut a, mut b) = (y - 0.12, y + 0.16); let back = far - 0.045; if at(back, a) >= 0. || at(back, b) < 0. { return None; } for _ in 0..5 { let m = (a + b) / 2.; if at(back, m) < 0. { a = m } else { b = m } } y = (a + b) / 2.;
    }
    if at(far + 0.05, y - 0.04) < 0. || at(far + 0.08, y + 0.03) < 0. || at(far - 0.04, y + 0.045) < 0. { return None; } Some((p[i] + s * far, y))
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
        for (i, j) in done { let r = Rock::new(w, i as f64 * NEAR, j as f64 * NEAR, NEAR); for y in ((foot - 4.) as f64 / NEAR).floor() as i32..=((foot + tall + 6.) as f64 / NEAR).floor() as i32 { let k = r.skin(w, y as f32 * NEAR as f32); for b in k.boxes.chunks(7) { let o = [i as f64 * NEAR, 0., j as f64 * NEAR]; out.push(std::array::from_fn(|q| b[q] as f64 + if q < 6 { o[q % 3] } else { 0. })); } } } out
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
    /// Every steep face can be climbed from its foot to its top, by holds no further apart than an arm will go and ledges feet fit on, and none can be walked up.
    #[test] fn faces_can_be_climbed() {
        let runs: Vec<_> = [(7, [0.8, 0.9]), (3, [-1., 0.6]), (12, [-1., 0.9])].map(|(seed, set)| std::thread::spawn(move || { let mut w = World::rolled(seed, &[set[0], set[1], -1., -1., -1., -1., -1., -1.]); let mut o = vec![]; for (at, tall) in cliffs(&mut w, 6) { let tall = tall.min(40.); let foot = w.height(at[0], at[1]); let all = boxes(&mut w, at, 9., tall);
            let high = highest(&mut w, at, foot, &all); let bare: Vec<_> = all.iter().filter(|b| b[6] == 4.).copied().collect(); let afoot = highest(&mut w, at, foot, &bare); println!("seed {seed} form {} at {:.0},{:.0} ({:.2},{:.2}): {tall:.0} m tall, hands get to {high:.0}, feet alone to {afoot:.0}; {} holds, {} boxes", w.ground(at[0], at[1]).w[0].0.form, at[0], at[1], at[2], at[3], all.len() - bare.len(), bare.len()); o.push((high as f32 / tall, afoot as f32 / tall)); } o })).into_iter().flat_map(|t| t.join().unwrap()).collect();
        assert!(runs.len() > 12 && runs.iter().all(|r| r.0 > 0.9), "a face that cannot be climbed"); assert!(runs.iter().filter(|r| r.1 > 0.7).count() * 4 < runs.len(), "faces that can be walked up");
    }
    /// Standing in front of a wall, there is mostly something to take hold of.
    #[test] fn walls_offer_holds() {
        let (mut n, mut some, mut many) = (0, 0, 0); let mut w = World::rolled(7, &[-1., 0.9, -1., -1., -1., -1., -1., -1.]);
        for (at, tall) in cliffs(&mut w, 5) { let tall = tall.min(16.); let all = boxes(&mut w, at, 9., tall); let rock: Vec<_> = all.iter().filter(|b| b[6] == 4.).collect(); let hands: Vec<_> = all.iter().filter(|b| b[6] != 4.).collect(); let mut g = Rng::new(5); let mut here = (0, 0, 0f64, 0f64);
            for _ in 0..4000 { let (a, b) = (g.r(-4., 12.) as f64, g.r(-8., 8.) as f64); let (x, z) = (at[0] + at[2] * a - at[3] * b, at[1] + at[3] * a + at[2] * b); let gy = w.height(x, z) as f64; let slope = (w.height(x + 1., z) as f64 - gy).hypot(w.height(x, z + 1.) as f64 - gy); if slope > 0.8 { continue; }
                let near: Vec<_> = rock.iter().filter(|b| b[0] < x + 3. && b[3] > x - 3. && b[2] < z + 3. && b[5] > z - 3.).collect(); let hit = |x: f64, y: f64, z: f64, r: f64, up: f64| near.iter().any(|b| b[0] < x + r && b[3] > x - r && b[2] < z + r && b[5] > z - r && b[4] > y && b[1] < y + up); if hit(x, gy + 0.05, z, 0.28, 1.7) { continue; }
                let (dx, dz) = [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)][g.n(4)]; let Some(k) = (0..60).find(|k| hit(x + dx * *k as f64 * 0.05, gy + 1.5, z + dz * *k as f64 * 0.05, 0.01, 0.1)) else { continue }; let k = k as f64 * 0.05 - 0.55; if k < 0. || !hit(x + dx * (k + 1.5), gy + 2.6, z + dz * (k + 1.5), 0.9, 0.1) { continue; } let (x, z) = (x + dx * k, z + dz * k); let y = w.height(x, z) as f64; if (y - gy).abs() > 0.8 || hit(x, y + 0.05, z, 0.28, 1.7) { continue; }
                n += 1; here.0 += 1; let reach = |far: f64| hands.iter().any(|b| { let (hx, hz) = ((b[0] + b[3]) / 2., (b[2] + b[5]) / 2.); let up = b[4] - (y + 1.42); (hx - x).hypot(hz - z).hypot(up) < far && up > -0.1 && (hx - x) * dx + (hz - z) * dz > 0.1 }); if reach(0.98) { some += 1; here.1 += 1; } if reach(1.4) { many += 1; }
                let zone: Vec<_> = hands.iter().filter(|b| { let (hx, hz) = ((b[0] + b[3]) / 2., (b[2] + b[5]) / 2.); let up = b[4] - (y + 1.42); (0.1..2.2).contains(&((hx - x) * dx + (hz - z) * dz)) && ((hx - x) * dz).abs() + ((hz - z) * dx).abs() < 0.8 && (-0.1..0.8).contains(&up) }).collect(); here.2 += zone.len() as f64; here.3 += zone.iter().map(|b| ((b[0] + b[3]) / 2. - x) * dx + ((b[2] + b[5]) / 2. - z) * dz).sum::<f64>(); }
            println!("form {} : {} walls, {} with a hold; {:.1} each in the strip ahead, {:.2} m off", w.ground(at[0], at[1]).w[0].0.form, here.0, here.1, here.2 / here.0.max(1) as f64, here.3 / here.2.max(1.)); }
        println!("{some} of {n} walls, {many} with a longer arm"); assert!(n > 60 && some * 2 > n);
    }
    /// The same cube comes out the same whoever asks and whatever was asked before; cubes side by side meet; and no two stretches of rock are alike.
    #[test] fn rock_is_one_and_never_repeats() {
        let set = [0.8, 0.9, -1., -1., -1., -1., -1., -1.]; let (mut w, mut v) = (World::rolled(7, &set), World::rolled(7, &set)); let (i, j) = (70, -51); let low = |w: &mut World, i: i32| (w.height(i as f64 * NEAR + 8., j as f64 * NEAR + 8.) / 16.).floor() * 16.; let y = low(&mut w, i);
        let mut get = |w: &mut World, i: i32, y: f32| Rock::new(w, i as f64 * NEAR, j as f64 * NEAR, NEAR).skin(w, y); let _ = get(&mut v, i + 3, y); let (a, b, c) = (get(&mut w, i, y), get(&mut v, i, y), get(&mut w, i + 1, y)); assert!(a.pos.len() > 3000); assert!(a.pos == b.pos && a.idx == b.idx && a.mat == b.mat && a.boxes == b.boxes);
        let side = |k: &Skin, x: f32| -> Vec<[f32; 3]> { k.pos.chunks(3).map(|p| [p[0] - x, p[1], p[2]]).collect() }; let (p, q) = (side(&a, 16.), side(&c, 0.)); let edge: Vec<_> = p.iter().filter(|p| p[0].abs() < 0.12 && p[1] > y + 1. && p[1] < y + 15. && p[2] > 1. && p[2] < 15.).collect(); let met = edge.iter().filter(|p| q.iter().any(|q| (0..3).all(|k| (p[k] - q[k]).abs() < 0.03))).count(); println!("{met} of {} points on the seam meet", edge.len()); assert!(edge.len() > 20 && met * 4 >= edge.len() * 3);
        let r: Vec<Rock> = (0..14).map(|k| Rock::new(&mut w, (i + k % 7) as f64 * NEAR, (j - k / 7) as f64 * NEAR, NEAR)).filter(|r| r.spot(8., 8.).cover > 0.9).collect(); let felt: Vec<Vec<f32>> = r.iter().map(|r| { let s = r.spot(8., 8.); (0..40).map(|k| r.bare(&s, 8., s.h + k as f32 * 0.25, 8.) - k as f32 * 0.25 / (1. + s.steep * s.steep).sqrt()).collect() }).collect(); assert!(felt.len() > 5);
        for a in 0..felt.len() { for b in 0..a { let mean = |v: &Vec<f32>| v.iter().sum::<f32>() / 40.; let (p, q) = (mean(&felt[a]), mean(&felt[b])); let off: f32 = (0..40).map(|k| (felt[a][k] - p - felt[b][k] + q).abs()).sum::<f32>() / 40.; assert!(off > 0.05, "two stretches alike"); } }
    }
}
