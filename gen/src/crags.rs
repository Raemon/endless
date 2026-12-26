//! Rock faces. Where a hillside is too steep to stand on, the rock under it shows: beds laid down in layers that tilt and fold, cut by joints into masses,
//! the masses into pieces, and on the pieces the flakes, seams and knobs a hand can use. Each kind of country has rock with habits of its own, and each world,
//! region, bed and piece bends them. All of it is upright boxes, which is what the climber knows; site/rock.js draws them as broken stone.
use crate::kit::{Block, BODY, HAND};
use crate::mesh::{mul, V3};
use crate::noise::*;
use crate::sites;
use crate::world::*;
use std::ops::Range;

/// How pieces are drawn; the page finds this in a block's `axis`. A hold is one that thins out below.
pub const BROKEN: usize = 0; pub const WORN: usize = 1; pub const COLUMN: usize = 2; pub const HOLD: usize = 3;
/// Metres along the side of the masses everything is split from.
const MASS: f64 = 8.;
/// Slope, rise over run, past which feet slide.
const LOOSE: f32 = 0.86;

/// The habits of a kind of rock.
#[derive(Clone, Copy)]
struct Habit { /** thickness of its great beds, and of the least ones */ bed: f32, thin: f32, /** how much the beds tilt */ fold: f32, /** size of a mass along the hill and into it */ long: f32, deep: f32, /** how many of the beds show in any one mass */ layered: f32, /** how readily it cracks upright */ joints: f32, /** how far beds stand out or weather back */ relief: f32, look: usize, /** flakes, seams, and the rest knobs */ holds: [f32; 2] }
const fn habit([bed, thin, fold, long, deep, layered, joints, relief]: [f32; 8], look: usize, holds: [f32; 2]) -> Habit { Habit { bed, thin, fold, long, deep, layered, joints, relief, look, holds } }
const LIMESTONE: Habit = habit([3.4, 0.55, 0.8, 2.8, 1.5, 0.85, 0.4, 0.12], BROKEN, [0.2, 0.55]);
const GRANITE: Habit = habit([10., 1.5, 1.5, 2.3, 1.7, 0.45, 0.65, 0.16], BROKEN, [0.6, 0.15]);
const SANDSTONE: Habit = habit([7., 0.8, 0.15, 3.2, 1.7, 0.9, 0.4, 0.2], WORN, [0.2, 0.6]);
const BASALT: Habit = habit([14., 2.6, 0.3, 1.0, 1.0, 0.35, 0., 0.05], COLUMN, [0.5, 0.1]);
const SLATE: Habit = habit([4.5, 0.5, 2.2, 1.8, 1.3, 0.6, 0.6, 0.1], BROKEN, [0.45, 0.45]);
const KARST: Habit = habit([9., 1.3, 0.3, 1.5, 1.3, 0.4, 0.75, 0.2], WORN, [0.35, 0.25]);
const GRIT: Habit = habit([3.4, 0.9, 0.35, 2.5, 1.9, 0.8, 0.35, 0.17], WORN, [0.1, 0.4]);
const SHALE: Habit = habit([2.6, 0.35, 0.3, 3., 1.5, 0.95, 0.25, 0.18], WORN, [0.1, 0.75]);

impl Habit {
    /// What a region's rock is like: by its country, bent a little by the world and again by the region.
    fn of(world: u32, r: &Region) -> Habit {
        let mut g = Rng::new(hash(r.seed, 0, 0, 90)); let mut w = Rng::new(hash(world, r.form as i32, 0, 91));
        let kinds: &[Habit] = match r.form { 0 => &[LIMESTONE, GRIT], 1 => &[GRANITE, GRANITE, SLATE], 2 | 3 => &[SANDSTONE], 4 => &[LIMESTONE, BASALT, SLATE], 5 => &[SANDSTONE, SHALE], 6 => &[KARST], 8 => &[BASALT], 9 => &[GRIT, GRANITE], 10 => &[SHALE], 11 => &[SLATE, GRANITE], _ => &[GRIT] };
        let mut h = *g.pick(kinds); for v in [&mut h.bed, &mut h.thin, &mut h.long, &mut h.deep, &mut h.relief, &mut h.fold] { *v *= w.r(0.85, 1.2) * g.r(0.8, 1.25); }
        h
    }
}

/// The ground of one square, for asking about by place. Lengths are from the square's corner.
pub struct Lie<'a> { pub ps: &'a [Point], pub step: f32, pub n: usize }
impl Lie<'_> {
    fn near(&self, x: f32, z: f32) -> &Point { let i = |v: f32| ((v / self.step).round().max(-1.) as i32 + 1).min(self.n as i32 + 2) as usize; &self.ps[i(x) * (self.n + 3) + i(z)] }
    /// Height on the very triangles that are drawn.
    fn h(&self, x: f32, z: f32) -> f32 {
        let m = self.n + 3; let (u, v) = ((x / self.step + 1.).clamp(0., m as f32 - 1.001), (z / self.step + 1.).clamp(0., m as f32 - 1.001));
        let k = u as usize * m + v as usize; let (u, v) = (u.fract(), v.fract()); let h = |k: usize| self.ps[k].h; let (a, b) = (h(k + m), h(k + 1));
        if u + v < 1. { let o = h(k); o + u * (a - o) + v * (b - o) } else { let o = h(k + m + 1); o + (1. - u) * (b - o) + (1. - v) * (a - o) }
    }
    fn slope(&self, x: f32, z: f32, e: f32) -> [f32; 2] { [(self.h(x + e, z) - self.h(x - e, z)) / (2. * e), (self.h(x, z + e) - self.h(x, z - e)) / (2. * e)] }
}

/// A patch of ground, x0 z0 x1 z1.
type Rect = [f32; 4];
/// Everything that rises from one patch of ground: a mass between joints.
struct Mass { r: Rect, top: f32, low: f32, steep: f32, id: u32, habit: usize, /** the last of its beds is weathered out from under the rest */ turf: f32 }

/// How much of the rock is wanted: for squares further off, only the great pieces; for close ones all the pieces; and the holds on them, which are many, only once someone comes near.
#[derive(Clone, Copy, PartialEq)]
pub enum Part { Coarse, Pieces, Holds }

struct Crags<'a> { w: &'a mut World, lie: Lie<'a>, x0: f64, z0: f64, part: Part, habits: Vec<((i32, i32), Habit)>, all: Vec<Mass>, cells: Vec<Range<usize>>, side: usize, out: Vec<Block> }

/// A number from 0 to 1 that belongs to an id.
fn odds(id: u32, salt: u32) -> f32 { (hash(id, 0, 0, salt) >> 8) as f32 / 16_777_216. }
fn child(id: u32, k: i32) -> u32 { hash(id, k, 0, 92) }

/// Rock for a square of ground.
pub fn grow(w: &mut World, lie: Lie, x0: f64, z0: f64, part: Part, out: &mut Vec<f32>) {
    let side = (lie.step as f64 * lie.n as f64 / MASS).round() as usize; 
    let mut c = Crags { w, lie, x0, z0, part, habits: vec![], all: vec![], cells: vec![], side, out: vec![] };
    for a in 0..side { for b in 0..side { let from = c.all.len(); c.masses(a, b); c.cells.push(from..c.all.len()); } }
    for a in 0..side { for b in 0..side { for k in c.cells[a * side + b].clone() { c.build(k, (a, b)); } } }
    sites::pack(&mut c.out, out);
}

impl Crags<'_> {
    fn habit_at(&mut self, x: f32, z: f32, id: u32) -> usize {
        let g = &self.lie.near(x, z).g; let mut t = odds(id, 1); let mut r = &g.w[0].0; for (q, k) in &g.w { r = q; t -= k; if t <= 0. { break; } } // where two countries meet, some of each
        if let Some(i) = self.habits.iter().position(|h| h.0 == r.cell) { return i; }
        let h = Habit::of(self.w.seed, r); self.habits.push((r.cell, h)); self.habits.len() - 1
    }
    /// One great square of the hill, split along its joints.
    fn masses(&mut self, a: usize, b: usize) {
        let m = MASS as f32; let (x, z) = (a as f32 * m, b as f32 * m); let mut top = 0f32;
        for i in 0..4 { for j in 0..4 { let [gx, gz] = self.lie.slope(x + 1. + 2. * i as f32, z + 1. + 2. * j as f32, 1.); top = top.max(gx.hypot(gz)); } }
        if top < 0.5 { return; }
        let id = hash(self.w.seed ^ 6, (self.x0 / MASS).round() as i64 as i32 + a as i32, (self.z0 / MASS).round() as i64 as i32 + b as i32, 81);
        let p = self.lie.near(x + 4., z + 4.); let watch = p.edge < 170. && { let (wx, wz) = (self.x0 + x as f64 + 4., self.z0 + z as f64 + 4.); self.w.path(wx, wz) < 13. };
        let habit = self.habit_at(x + 4., z + 4., id); self.split([x, z, x + m, z + m], id, habit, watch);
    }
    fn split(&mut self, r: Rect, id: u32, habit: usize, road: bool) {
        let h = self.habits[habit].1; let (x, z) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.); let [gx, gz] = self.lie.slope(x, z, 2.); let t = gx * gx / (gx * gx + gz * gz + 1e-6); let size = if self.part == Part::Coarse { 1.9 } else { 1. } * mix(1., 1.9, smooth(1.2, 3.5, gx.hypot(gz))); // tall faces come in great slabs
        let wide = [(r[2] - r[0]) / (mix(h.long, h.deep, t) * size), (r[3] - r[1]) / (mix(h.deep, h.long, t) * size)]; let i = (wide[1] > wide[0]) as usize;
        if wide[i] < 0.75 + 0.9 * odds(id, 2) { self.mass(r, id, habit, road); return; }
        let cut = mix(r[i], r[i + 2], 0.28 + 0.44 * odds(id, 3)); let (mut a, mut b) = (r, r); a[i + 2] = cut; b[i] = cut;
        self.split(a, child(id, 1), habit, road); self.split(b, child(id, 2), habit, road);
    }
    /// How far the layers are lifted at a place.
    fn fold(&self, x: f32, z: f32, k: f32) -> f32 { let (x, z, s) = (self.x0 + x as f64, self.z0 + z as f64, self.w.seed); k * (26. * noise(s ^ 46, x / 420., z / 420.) + 5. * noise(s ^ 47, x / 110., z / 110.)) }
    /// The planes between beds from `lo` to `hi`, from the bottom up, each with a number of its own that is the same all along the hill.
    fn beds(&self, lo: f32, hi: f32, h: &Habit) -> Vec<(f32, u32)> {
        fn cut(a: f32, b: f32, id: u32, thin: f32, out: &mut Vec<(f32, u32)>) { if b - a < thin * (1. + 2.2 * odds(id, 4)) { return; } let m = mix(a, b, 0.2 + 0.6 * odds(id, 5)); cut(a, m, child(id, 1), thin, out); out.push((m, id)); cut(m, b, child(id, 2), thin, out); }
        let mut v = vec![]; let thin = if self.part == Part::Coarse { h.thin.max(2.2) } else { h.thin };
        for k in (lo / h.bed).floor() as i32..=(hi / h.bed).floor() as i32 { let id = hash(self.w.seed, k, 0, 82); v.push((k as f32 * h.bed, id ^ 1)); cut(k as f32 * h.bed, (k + 1) as f32 * h.bed, id, thin, &mut v); }
        v
    }
    /// Decides whether rock shows on a patch of ground, and how high it stands.
    fn mass(&mut self, r: Rect, id: u32, habit: usize, road: bool) {
        let h = self.habits[habit].1; let mut r = r; let (x, z) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.); let half = ((r[2] - r[0]) / 2., (r[3] - r[1]) / 2.); let (wx, wz) = (self.x0 + x as f64, self.z0 + z as f64); let s = self.w.seed;
        let [gx, gz] = self.lie.slope(x, z, half.0.min(half.1).max(1.)); let steep = gx.hypot(gz); if steep < 0.45 { return; }
        // Steep ground is all rock. Less steep, rock shows on the ribs and in patches, with loose ground between.
        let rib = self.lie.h(x, z) - (self.lie.h(x + 3., z) + self.lie.h(x - 3., z) + self.lie.h(x, z + 3.) + self.lie.h(x, z - 3.)) / 4.;
        let shows = (steep - LOOSE) / 0.42 + noise(s ^ 48, wx / 33., wz / 33.) + 0.5 * noise(s ^ 49, wx / 12., wz / 12.) + (rib * 0.4).clamp(-0.3, 0.4) + (self.w.laws.cliffs - 0.5) * 0.5; if shows <= 0. { return; }
        let p = self.lie.near(x, z); if p.edge < 1. || p.h < p.level - 1.5 { return; } let (temp, turf) = (p.temp, p.g.w.iter().map(|(r, w)| r.grass * w).sum::<f32>()); if road && self.w.path(wx, wz) < 3.6 + half.0.hypot(half.1) { return; }
        // Joints wander, and here and there one has opened wide enough to climb inside.
        for i in 0..4 { let k = 0.05 + 0.33 * odds(id, 10 + i as u32) * (h.deep / 1.5).min(1.) - if h.look != COLUMN && steep > 1.2 && odds(id, 14) < 0.12 && (i % 2 == 0) == (gx.abs() < gz.abs()) && odds(id, 15) < 0.7 { 0.5 } else { 0. }; r[i] += if i < 2 { -k } else { k }; }
        let (mut lo, mut hi) = (f32::MAX, f32::MIN); for i in 0..=3 { for j in 0..=3 { let q = self.lie.h(mix(r[0], r[2], i as f32 / 3.), mix(r[1], r[3], j as f32 / 3.)); lo = lo.min(q); hi = hi.max(q); } }
        let mid = mix(lo, hi, 0.45); let least = mix(lo + 0.1, mix(mid, hi + 0.06, smooth(0.85, 1.5, steep)), smooth(0., 0.45, shows)); let most = least + mix(0.3, 1.3, smooth(0.9, 1.8, steep)) * smooth(0., 0.8, shows);
        let up = self.fold(x, z, h.fold); let top = if h.look == COLUMN { mix(least, most, odds(id, 6)) } else { self.beds(least + up, most + up, &h).iter().map(|b| b.0 - up).find(|y| *y > least && *y < most && *y > lo + 0.25).unwrap_or(mix(least, most, 0.35 * odds(id, 6))) };
        if top < lo + 0.2 { return; }
        let turf = if temp < 0.13 { 1. + smooth(0.155, 0.075, temp) } else { smooth(0.2, 0.7, turf) * smooth(-0.35, 0.3, noise(s ^ 50, wx / 9., wz / 9.) + odds(id, 7) - 0.4) };
        self.all.push(Mass { r, top, low: lo - 0.35, steep, id, habit, turf });
    }
    /// Whether a point is out in the air, as far as this square knows.
    fn open(&self, x: f32, y: f32, z: f32, me: usize, (a, b): (usize, usize)) -> bool {
        if y < self.lie.h(x, z) + 0.08 { return false; }
        for i in a.saturating_sub(1)..(a + 2).min(self.side) { for j in b.saturating_sub(1)..(b + 2).min(self.side) { for k in self.cells[i * self.side + j].clone() { let m = &self.all[k]; if k != me && y < m.top && x > m.r[0] && x < m.r[2] && z > m.r[1] && z < m.r[3] { return false; } } } }
        true
    }
    /// A mass as beds from the top down, and each bed as pieces between lesser joints.
    fn build(&mut self, k: usize, cell: (usize, usize)) {
        let Mass { r, top, low, steep, id, habit, turf } = self.all[k]; let h = self.habits[habit].1; let up = self.fold((r[0] + r[2]) / 2., (r[1] + r[3]) / 2., h.fold);
        let mut cuts: Vec<(f32, u32)> = self.beds(low + up, top + up, &h).into_iter().map(|b| (b.0 - up, b.1)).filter(|b| b.0 > low + 0.2 && b.0 < top - 0.25 && odds(id ^ b.1, 8) < h.layered).collect(); cuts.insert(0, (low, 0));
        let mut hi = top;
        for (n, &(lo, bed)) in cuts.iter().enumerate().rev() {
            // hard beds stand out all along the hill, soft ones weather back
            let mut o = h.relief * (odds(bed, 9) - 0.45) + 0.6 * h.relief * (odds(child(id, n as i32), 9) - 0.5); if steep > 1.4 && odds(bed ^ id >> 30, 16) < 0.07 { o += 0.35; }
            let i = (r[3] - r[1] > r[2] - r[0]) as usize; let wide = r[i + 2] - r[i]; let id = child(id, 40 + n as i32); let parts = if self.part == Part::Coarse || h.look == COLUMN || odds(id, 17) > h.joints + 0.12 * (wide - 2.) { 1 } else if wide > 3. && odds(id, 18) < 0.5 { 3 } else if wide > 1.1 { 2 } else { 1 };
            let mut from = r[i]; for part in 0..parts {
                let to = if part + 1 == parts { r[i + 2] } else { mix(from, r[i + 2], (0.3 + 0.4 * odds(id, 19 + part)) / (parts - part) as f32 * 2f32.min((parts - part) as f32)) };
                let o = o + if parts > 1 { h.relief * 0.8 * (odds(id, 22 + part) - 0.5) } else { 0. }; let mut q = r; q[i] = from; q[i + 2] = to; for s in 0..4 { let inner = (s == i && part > 0) || (s == i + 2 && part + 1 < parts); q[s] += if s < 2 { -1. } else { 1. } * if inner { 0.02 } else { o }; }
                self.piece(q, lo, hi, child(id, part as i32), k, cell, h, if hi == top { turf } else { 0. }, bed); from = to;
            }
            hi = lo;
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn piece(&mut self, r: Rect, lo: f32, hi: f32, id: u32, k: usize, cell: (usize, usize), h: Habit, turf: f32, bed: u32) {
        let (x, z) = ((r[0] + r[2]) / 2., (r[1] + r[3]) / 2.); let top = hi >= self.all[k].top;
        // which sides show
        let sides: Vec<usize> = (0..4).filter(|&s| [0.12, 0.5, 0.88].iter().any(|t| [0.15, 0.85].iter().any(|v| { let i = s % 2; let mut q = [mix(r[0], r[2], *t), mix(r[1], r[3], *t)]; q[i] = r[s] + if s < 2 { -0.06 } else { 0.06 }; self.open(q[0], mix(lo, hi, *v), q[1], k, cell) }))).collect(); if sides.is_empty() && !top { return; }
        if self.part == Part::Holds { for s in sides { self.holds(r, lo, hi, s, id, k, cell, h); } return; }
        let (wx, wz) = (self.x0 + x as f64, self.z0 + z as f64); let (c, _) = self.w.stone(&self.lie.near(x, z).g, wx, wz, (lo + hi) / 2.); let c = mul(c, (0.93 + 0.14 * odds(bed, 23)) * (0.95 + 0.1 * odds(id, 23)));
        self.out.push(block([r[0], lo, r[1]], [r[2], hi, r[3]], c, turf, h.look, BODY));
    }
    /// Something for a hand about every metre up and along a side that shows. Fewer on some stretches than on others, and on a few none.
    #[allow(clippy::too_many_arguments)]
    fn holds(&mut self, r: Rect, lo: f32, hi: f32, s: usize, id: u32, k: usize, cell: (usize, usize), h: Habit) {
        let (i, out) = (s % 2, if s < 2 { -1. } else { 1. }); let (a, b) = (r[1 - i], r[3 - i]); let mut g = Rng::new(child(id, 60 + s as i32)); let mut some = |v: f32| { let n = v.floor(); n as usize + g.yes(v - n) as usize }; let (rows, along) = (some((hi - lo) / 1.), some((b - a) / 1.3).max(1));
        let (c, _) = self.w.stone(&self.lie.near(r[0], r[1]).g, self.x0 + r[0] as f64, self.z0 + r[1] as f64, (lo + hi) / 2.);
        for row in 0..rows { for part in 0..along {
            let u = mix(a, b, (part as f32 + g.r(0.15, 0.85)) / along as f32); let y = mix(lo, hi, (row as f32 + g.r(0.2, 0.9)) / rows as f32).min(hi - 0.1); let mut p = [0.; 3]; p[i * 2] = r[s] + out * 0.1; p[2 - i * 2] = u;
            let (wx, wz) = (self.x0 + p[0] as f64, self.z0 + p[2] as f64); let bare = noise(self.w.seed ^ 51, (wx + wz) / 9., (y as f64 + wx - wz) / 7.); if g.f() < 0.12 + 0.9 * smooth(0.3, 0.6, bare) || !self.open(p[0], y, p[2], k, cell) { continue; }
            let kind = g.f(); let (w, tall, d) = if kind < h.holds[0] { (g.r(0.1, 0.32), g.r(0.12, 0.42), g.r(0.06, 0.13)) } else if kind < h.holds[0] + h.holds[1] { (g.r(0.25, 0.75), g.r(0.04, 0.1), g.r(0.05, 0.13)) } else { (g.r(0.08, 0.2), g.r(0.06, 0.13), g.r(0.055, 0.14)) };
            let mut e = [0.; 3]; e[2 - i * 2] = w.min((b - a) / 2.); e[i * 2] = d / 2. + 0.05; e[1] = tall; p[1] = y - tall; p[i * 2] = r[s] + out * (d / 2. - 0.05); p[2 - i * 2] = u.min(b - e[2 - i * 2]).max(a + e[2 - i * 2]);
            self.out.push(Block { p, h: e, mat: 0, c: mul(c, g.r(0.95, 1.06)), glow: 0., axis: HOLD, ang: 0., solid: HAND, room: h.look });
        } }
    }
}
fn block(a: V3, b: V3, c: V3, glow: f32, look: usize, solid: usize) -> Block { Block { p: [0, 1, 2].map(|k| (a[k] + b[k]) / 2.), h: [0, 1, 2].map(|k| (b[k] - a[k]) / 2.), mat: 0, c, glow, axis: look, ang: 0., solid, room: 0 } }
