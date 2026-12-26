//! Leaves and flowers, drawn flat, by the same trick that grows the tree: a stem bears stems, and those bear blades. One rule taken once
//! gives a willow twig, twice an ash leaf, three times a fern. Each kind of plant has a sheet of its own pictures, made in a worker.
use crate::habit::{numbers, Habit};
use crate::noise::*;
use std::f32::consts::{PI, TAU};

numbers! { /// How a blade is cut, and how blades sit on a stem.
Foliage { long, wide, belly, sharp, lobes, deep, teeth, orders, nodes, pair, fan, spread, open, shut, start, swell, curl, limp, heavy, ragged,
    grain, thick } } // a loose cloud of twigs, for crowns: how long a leaf is (0 for one spray), and how much of the cloud leaves cover
numbers! { /// How petals make a flower, and flowers a head.
Bloom { petals, long, wide, sharp, rings, eye, heads, orders, spike, open } }

/// Where each picture lies on the sheet, u from 0 to 1 and v up: a spray, a smaller spray, a head of flowers.
pub const SPRAY: [f32; 4] = [0.0, 0.0, 0.625, 1.0];
pub const SPRIG: [f32; 4] = [0.625, 0.0, 1.0, 0.625];
pub const HEAD: [f32; 4] = [0.625, 0.625, 1.0, 1.0];

/// The part of a picture to put on a card: a little inside its edges, so that seen small it does not take in its neighbour.
pub fn card(r: [f32; 4]) -> [f32; 4] { const M: f32 = 0.014; [r[0] + M, r[1], r[2] - M, r[3] - M] }

/// Light, how far it takes the leaf's colour rather than the flower's, and cover, for each texel. Lengths are in sheet widths.
#[derive(Default)]
struct Sheet { n: usize, px: Vec<[f32; 3]>, clip: [f32; 4], /** the order of the main stem, and how much its side shoots must shrink to fit */ top: (usize, f32), /** a few twigs, and a few flowers, drawn once; every other is one of these, turned, sized and shaded */ twigs: Cuttings, flowers: Cuttings, r: Rng }
/// Small sheets, each with the part of it that is drawn on, and how long what is on them is, in texels.
#[derive(Default)]
struct Cuttings { of: Vec<(Sheet, [f32; 4])>, long: f32 }
const BLANK: [f32; 3] = [0.6, 1., 0.];
/// How many twigs of each kind of plant are really drawn, and how many flowers.
const TWIGS: u32 = 5; const FLOWERS: u32 = 3;
impl Sheet {
    fn new(n: usize, seed: u32) -> Self { Sheet { n, px: vec![BLANK; n * n], clip: [0., 0., 1., 1.], top: (9, 1.), twigs: Cuttings::default(), flowers: Cuttings::default(), r: Rng::new(seed) } }
    /// Goes over a slab from `a` to `b`, reaching `w` to either side. `f` is told how far along (0 to 1) and how far across (in sheets), and gives half-width there and light.
    fn slab(&mut self, a: [f32; 2], b: [f32; 2], w: f32, tint: f32, f: impl Fn(f32, f32) -> (f32, f32)) {
        let n = self.n as f32; let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let len = (dx * dx + dy * dy).sqrt().max(1e-5); let (ux, uy) = (dx / len, dy / len); let px = 1. / n; let w = w + px;
        let (y0, y1) = self.rows(a[1].min(b[1]) - w * ux.abs(), a[1].max(b[1]) + w * ux.abs());
        for y in y0..y1 {
            let qy = (y as f32 + 0.5) * px - a[1]; let (mut lo, mut hi) = (self.clip[0] - a[0], self.clip[2] - a[0]); // only as much of the row as the slab crosses
            if uy.abs() > 1e-4 { let (p, q) = ((qy * ux - w) / uy, (qy * ux + w) / uy); lo = lo.max(p.min(q)); hi = hi.min(p.max(q)); }
            if ux.abs() > 1e-4 { let (p, q) = ((-0.02 * len - qy * uy) / ux, (1.02 * len - qy * uy) / ux); lo = lo.max(p.min(q)); hi = hi.min(p.max(q)); }
            if hi <= lo { continue; } let (x0, x1) = (((lo + a[0]) * n).floor().max(0.) as usize, (((hi + a[0]) * n).ceil().max(0.) as usize).min(self.n));
            for x in x0..x1 {
                let qx = (x as f32 + 0.5) * px - a[0]; let t = (qx * ux + qy * uy) / len; let s = qy * ux - qx * uy; let (half, light) = f(t.clamp(0., 1.), s); let thin = (half * 2. * n).min(1.); // finer than a texel: fainter, not narrower
                let cover = ((half.max(px * 0.5) - s.abs()) * n + 0.5).clamp(0., 1.) * thin; if cover <= 0. { continue; }
                let k = &mut self.px[y * self.n + x]; k[0] += (light - k[0]) * cover; k[1] += (tint - k[1]) * cover; k[2] += (1. - k[2]) * cover;
            }
        }
    }
    fn rows(&self, a: f32, b: f32) -> (usize, usize) { let n = self.n as f32; ((a.max(self.clip[1]) * n).floor().max(0.) as usize, ((b.min(self.clip[3]) * n).ceil().max(0.) as usize).min(self.n)) }
    /// Draws what the rest will be made of, for shoots as long as `long` at most. Each lies along its own little sheet, from a point near the left edge, with room to either side.
    fn cut(&mut self, count: u32, long: f32, draw: impl Fn(&mut Sheet, f32)) -> Cuttings {
        let long = long * self.n as f32; let m = ((long * 1.5).ceil() as usize).clamp(8, self.n); let seed = self.r.u();
        Cuttings { long, of: (0..count).map(|k| { let mut t = Sheet::new(m, seed ^ k.wrapping_mul(0x9e37_79b9)); draw(&mut t, long / m as f32); let mut b = [m, m, 0, 0]; for (i, q) in t.px.iter().enumerate() { if q[2] > 0. { let (x, y) = (i % m, i / m); b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]; } } let end = m as f32 - 2.; (t, [(b[0] as f32 - 1.).max(0.), (b[1] as f32 - 1.).max(0.), (b[2] as f32 + 1.).min(end), (b[3] as f32 + 1.).min(end)]) }).collect() }
    }
    fn cut_twigs(&mut self, f: &Foliage, long: f32) { self.twigs = Cuttings::default(); self.twigs = self.cut(TWIGS, long, |t, l| if f.orders < 0.5 { t.leaf([0.04, 0.5], 0., l, f, 0.8, 1.) } else { t.sprig([0.04, 0.5], 0., l, 1, f, 0.8) }); }
    fn cut_flowers(&mut self, b: &Bloom, r: f32) { self.flowers = Cuttings::default(); self.flowers = self.cut(FLOWERS, r * 2., |t, l| t.flower([0.04 + l / 2., 0.5], l / 2., b)); }
    /// One of some cuttings, laid down at `p`. What it covers it hides, and what is just below it it shades.
    fn stamp(&mut self, of: &Cuttings, p: [f32; 2], ang: f32, len: f32, light: f32) {
        let (t, b) = &of.of[self.r.n(of.of.len())]; let turned = if self.r.yes(0.5) { -1. } else { 1. }; let (n, m) = (self.n as f32, t.n as f32);
        let k = of.long / (len * n).max(1.); let (s, c) = ang.sin_cos(); let (cx, cy) = (p[0] * n, p[1] * n); let (u0, v0) = (m * 0.04 - 0.5, m * 0.5 - 0.5);
        let mut span = [f32::MAX, f32::MIN]; for u in [b[0], b[2]] { for v in [b[1], b[3]] { let y = cy + ((u - u0) * s + (v - v0) * turned * c) / k; span = [span[0].min(y), span[1].max(y)]; } } let (y0, y1) = self.rows((span[0] - 1.) / n, (span[1] + 1.) / n);
        let (du, dv) = (c * k, -s * k * turned); let drop = 0.0065 * n; let (su, sv) = (s * k * drop, c * k * turned * drop); let inside = |u: f32, v: f32| u >= b[0] && v >= b[1] && u < b[2] && v < b[3];
        for y in y0..y1 {
            let qy = y as f32 + 0.5 - cy; let (mut lo, mut hi) = (self.clip[0] * n - cx, self.clip[2] * n - cx);
            for (o, d, a, z) in [(qy * s * k + u0, du, b[0], b[2]), (qy * c * k * turned + v0, dv, b[1], b[3])] { if d.abs() > 1e-4 { let (p, q) = ((a - o) / d, (z - o) / d); lo = lo.max(p.min(q)); hi = hi.min(p.max(q)); } }
            if hi <= lo { continue; } let (x0, x1) = ((lo + cx).floor().max(0.) as usize, ((hi + cx).ceil().max(0.) as usize).min(self.n));
            let qx = x0 as f32 + 0.5 - cx; let (mut u, mut v) = ((qx * c + qy * s) * k + u0, (qy * c - qx * s) * k * turned + v0);
            for o in &mut self.px[y * self.n + x0..y * self.n + x1.max(x0)] {
                if inside(u, v) {
                    let q = t.at(u, v);
                    if q[2] < 0.98 && o[2] > 0. && inside(u + su, v + sv) { o[0] *= 1. - 0.42 * t.px[(v + sv) as usize * t.n + (u + su) as usize][2]; }
                    if q[2] > 0. { let e = q[2]; o[0] += (q[0] * light - o[0]) * e; o[1] += (q[1] - o[1]) * e; o[2] += (1. - o[2]) * e; }
                }
                u += du; v += dv;
            }
        }
    }
    #[inline] fn at(&self, u: f32, v: f32) -> [f32; 3] {
        let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let k = j * self.n + i; let p = [self.px[k], self.px[k + 1], self.px[k + self.n], self.px[k + self.n + 1]]; let c = [(1. - a) * (1. - b), a * (1. - b), (1. - a) * b, a * b];
        let w = [p[0][2] * c[0], p[1][2] * c[1], p[2][2] * c[2], p[3][2] * c[3]]; let cover = w[0] + w[1] + w[2] + w[3]; if cover < 0.004 { return [0.; 3]; }
        [(p[0][0] * w[0] + p[1][0] * w[1] + p[2][0] * w[2] + p[3][0] * w[3]) / cover, (p[0][1] * w[0] + p[1][1] * w[1] + p[2][1] * w[2] + p[3][1] * w[3]) / cover, cover]
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], w0: f32, w1: f32, light: f32, tint: f32) { self.slab(a, b, w0.max(w1), tint, |t, s| (mix(w0, w1, t), light * (1.12 - 0.35 * s / w0.max(1e-4)))); }
    /// One blade: widest at `belly`, cut into lobes and teeth, folded a little along its rib, one side brighter.
    fn blade(&mut self, p: [f32; 2], ang: f32, len: f32, f: &Foliage, light: f32, tint: f32) -> [f32; 2] {
        let b = [p[0] + ang.cos() * len, p[1] + ang.sin() * len]; let w = len * f.wide * 0.5; let (p0, q0) = (f.belly / (1. - f.belly).max(0.15), 1f32); let top = f.belly.powf(p0) * (1. - f.belly).powf(q0); let sharp = f.sharp;
        let (lobes, teeth) = (f.lobes.round(), f.teeth.round()); let ribs = (6. + lobes * 2.).max(teeth * 0.5); let fine = len * self.n as f32 > 40.;
        const M: usize = 32; let edge: [f32; M + 2] = std::array::from_fn(|k| { let t = (k as f32 / M as f32).min(1.); ((t + 1e-4).powf(p0) * (1. - t).max(0.).powf(q0) / top).min(1.).powf(sharp) });
        self.slab(p, b, w * 1.05, tint, |t, s| {
            let u = t * M as f32; let i = u as usize; let mut e = mix(edge[i], edge[i + 1], u - i as f32);
            if lobes > 0. { let q = 0.5 + 0.5 * ((t * lobes + 0.15) * TAU).cos(); e *= 1. - f.deep * q * smooth(0., 0.15, t) * smooth(1., 0.8, t); }
            if teeth > 0. { let q = (t * teeth).fract(); e *= 1. - 0.13 * q; }
            let across = s / w.max(1e-4); let mut k = if s > 0. { 1.14 } else { 0.86 } * mix(1.06, 0.9, across.abs());
            if fine { let vein = (((t - across.abs() * 0.22 * e) * ribs).fract() - 0.5).abs(); k *= mix(0.88, 1., smooth(0., 0.16, vein)); k *= mix(0.72, 1., smooth(0.02, 0.09, across.abs())); }
            (w * e, light * k)
        }); b
    }
    /// A leaf: one blade, or several from a point.
    fn leaf(&mut self, p: [f32; 2], ang: f32, len: f32, f: &Foliage, light: f32, tint: f32) {
        let k = f.fan.round().max(1.) as usize; if k == 1 { self.blade(p, ang, len, f, light, tint); return; }
        for i in 0..k { let e = (i as f32 + 0.5) / k as f32 * 2. - 1.; let a = ang + e * f.spread + self.r.r(-0.06, 0.06); let l = len * (1. - 0.45 * e * e) * self.r.r(0.88, 1.08); let q = light * self.r.r(0.82, 1.15); self.blade(p, a, l, f, q, tint); }
    }
    /// The rule. At order 0, a leaf; above that a stem that bears more of the same, one order down, along its sides and at its end.
    fn sprig(&mut self, p: [f32; 2], ang: f32, len: f32, order: usize, f: &Foliage, light: f32) {
        if order == 0 { self.leaf(p, ang, len, f, light, 1.); return; } if order == 1 && !self.twigs.of.is_empty() { let of = std::mem::take(&mut self.twigs); self.stamp(&of, p, ang, len, light / 0.8); self.twigs = of; return; }
        let bend = f.curl * self.r.r(-1., 1.) + f.limp * ang.cos().signum() * -0.5; let steps = 6; let mut line = vec![(p, ang)]; let (mut q, mut a) = (p, ang);
        for _ in 0..steps { let e = [q[0] + a.cos() * len / steps as f32, q[1] + a.sin() * len / steps as f32]; a += bend / steps as f32 + f.ragged * self.r.r(-0.16, 0.16); q = e; line.push((q, a)); }
        let at = |t: f32| { let k = ((t * steps as f32) as usize).min(steps - 1); let u = t * steps as f32 - k as f32; let (a, b) = (line[k], line[k + 1]); ([mix(a.0[0], b.0[0], u), mix(a.0[1], b.0[1], u)], a.1) };
        let thick = len * f.heavy * 0.012 * (0.7 + 0.3 * order as f32); for k in 0..steps { let (t0, t1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32); self.line(line[k].0, line[k + 1].0, thick * (1.1 - t0), thick * (1.1 - t1), 0.42, 0.75); }
        let n = (f.nodes * if order > 1 { mix(0.62, 0.8, f.ragged) } else { 1. }).round().max(2.) as usize; let pair = f.pair > 0.5; let main = order == self.top.0;
        let mut shoots = vec![];
        for i in 0..n { let t = f.start + (1. - f.start) * (i as f32 + 0.5) / n as f32; let open = mix(f.open, f.shut, t); let size = len * f.long * if main { self.top.1 } else { 1. } * ((t * PI * 0.93 + 0.2).sin().max(0.05)).powf(f.swell) * mix(1.2, 0.8, t);
            for s in if pair { [1., -1.].iter() } else if i % 2 == 0 { [1.].iter() } else { [-1f32].iter() } { let j = self.r.r(-0.14, 0.14) * (1. + 2. * f.ragged); let (l, z) = (light * self.r.r(0.72, 1.25), size * self.r.r(0.85 - 0.45 * f.ragged, 1.12)); if order > 1 && self.r.yes(f.ragged * 0.2) { continue; } shoots.push((t, s * open + j, z, l.min(0.95))); } }
        if order > 1 && f.ragged > 0. { self.r.shuffle(&mut shoots); let m = shoots.len().max(1) as f32; for (k, e) in shoots.iter_mut().enumerate() { e.3 *= mix(0.62, 1.22, k as f32 / m); } } // some behind, in shade, and some in front
        for (t, a, z, l) in shoots { let (p, along) = at(t); self.sprig(p, along + a, z, order - 1, f, l); }
        let (p, a) = at(1.); self.sprig(p, a, len * f.long * 0.62, order - 1, f, light * 1.1);
    }
    /// A flower: rings of petals, each ring smaller than the last, round an eye.
    fn flower(&mut self, p: [f32; 2], r: f32, b: &Bloom) {
        let rings = b.rings.round().max(1.) as usize; let n = b.petals.round().max(3.) as usize; let cut = Foliage { wide: b.wide, belly: 0.62, sharp: b.sharp, ..Default::default() };
        for k in 0..rings { let l = r * (1. - 0.6 * k as f32 / rings as f32); let a0 = self.r.r(0., TAU); for i in 0..n { let a = a0 + (i as f32 + 0.5 * (k % 2) as f32) / n as f32 * TAU; let q = self.r.r(0.68, 0.95) * (0.85 + 0.15 * k as f32); self.blade(p, a, l, &cut, q, 0.); } }
        let e = r * b.eye; if e > 0.001 { self.slab([p[0] - e, p[1]], [p[0] + e, p[1]], e, 0.45, |t, s| (e * (1. - (t * 2. - 1.).powi(2)).max(0.).sqrt(), 0.8 - 0.3 * (s / e).abs())); }
    }
    /// A head of flowers: a point from which stalks spread, or a spike up which they climb, and each may be such a head again.
    fn head(&mut self, p: [f32; 2], ang: f32, len: f32, order: usize, b: &Bloom) {
        if order == 0 { if self.flowers.of.is_empty() { self.flower(p, len, b); } else { let of = std::mem::take(&mut self.flowers); let a = self.r.r(0., TAU); let q = self.r.r(0.85, 1.12); self.stamp(&of, [p[0] - a.cos() * len, p[1] - a.sin() * len], a, len * 2., q); self.flowers = of; } return; } let n = b.heads.round().max(2.) as usize;
        if b.spike > 0.5 { let e = [p[0] + ang.cos() * len, p[1] + ang.sin() * len]; self.line(p, e, 0.004, 0.002, 0.45, 1.); let m = n * 2; for i in 0..m { let t = i as f32 / m as f32; let s = if i % 2 == 0 { 1. } else { -1. }; let q = [mix(p[0], e[0], t), mix(p[1], e[1], t)]; let a = ang + s * mix(1.3, 0.3, t); let r = len * 0.2 * (1.08 - t); let e = [q[0] + a.cos() * r * 0.8, q[1] + a.sin() * r * 0.8]; self.head(e, a, r, order - 1, b); } }
        else { for i in 0..n { let e = (i as f32 + 0.5) / n as f32 * 2. - 1.; let a = ang + e * b.open + self.r.r(-0.08, 0.08); let l = len * (1. - 0.25 * e * e) * self.r.r(0.9, 1.05); let q = [p[0] + a.cos() * l * 0.72, p[1] + a.sin() * l * 0.72]; self.line(p, q, 0.0035, 0.0025, 0.45, 1.); self.head(q, a, l * if order > 1 { 0.42 } else { 0.9 / (n as f32).sqrt() * 0.7 }, order - 1, b); } }
    }
    /// How big the flowers of a head as long as `len` are, at most.
    fn blossom(b: &Bloom, len: f32, order: usize) -> f32 { if order == 0 { return len; } let n = b.heads.round().max(2.); Self::blossom(b, len * if b.spike > 0.5 { 0.216 } else if order > 1 { 0.44 } else { 0.66 / n.sqrt() }, order - 1) }
    /// A cloud of small leaves, thinning towards its edge, with the light through it: many short twigs lying every way, the hindmost in shade.
    /// Nothing in it is as big as the picture, so nobody can tell where one picture ends and the next begins.
    fn cloud(&mut self, c: [f32; 2], half: [f32; 2], f: &Foliage, thick: f32) {
        let single = f.orders < 0.5; let leaf = f.grain * half[1] * 2.; let twig = if single { leaf } else { leaf / f.long }; self.cut_twigs(f, twig * 1.3);
        for k in 0..6 { let a = k as f32 * 1.05 + self.r.r(-0.4, 0.4); let d = self.r.r(0.4, 0.8); self.line(c, [c[0] + a.cos() * half[0] * d, c[1] + a.sin() * half[1] * d], 0.0026, 0.0012, 0.34, 0.75); }
        let each = if f.fan > 10. { 3. * leaf * leaf * 1.5 } else if single { leaf * leaf * f.wide.max(0.03) * 0.62 * f.fan.clamp(1., 4.).powf(0.7) } else { (f.nodes.round() + 1.) * if f.pair > 0.5 { 2. } else { 1. } * leaf * leaf * f.wide.max(0.03) * 0.62 * f.fan.clamp(1., 4.).powf(0.7) };
        let n = ((-(1. - thick).ln() * PI * half[0] * half[1] / each).round() as usize).clamp(16, 420); let turn = self.r.r(0., TAU); let mut order: Vec<usize> = (0..n).collect(); self.r.shuffle(&mut order);
        for (i, k) in order.into_iter().enumerate() { let a = turn + k as f32 * 2.399_96 + self.r.r(-0.25, 0.25); let d = ((k as f32 + 0.5) / n as f32).powf(0.66) * self.r.r(0.88, 1.06) * (0.86 + 0.14 * (a * 3. + turn).sin() * (a * 2. - turn).cos()); let q = [c[0] + a.cos() * d * (half[0] - twig * 0.5), c[1] + a.sin() * d * (half[1] - twig * 0.5)]; let along = a + self.r.r(-1.3, 1.3); let l = twig * self.r.r(0.75, 1.25); let light = mix(0.46, 0.84, (i as f32 / n as f32).powf(0.8)) * self.r.r(0.78, 1.22); self.sprig([q[0] - along.cos() * l * 0.5, q[1] - along.sin() * l * 0.5], along, l, 1, f, light); }
    }
    /// Long twigs side by side, hanging from the foot of the picture to its top: it is hung upside down.
    fn curtain(&mut self, r: [f32; 4], f: &Foliage) {
        let (w, h) = (r[2] - r[0], r[3] - r[1]); let n = 9; for i in 0..n { let x = r[0] + w * (i as f32 + self.r.r(0.25, 0.75)) / n as f32; let l = h * self.r.r(0.35, 0.96); let lean = self.r.r(-0.05, 0.05); let m = 21; let light = self.r.r(0.55, 0.85); self.line([x, r[1]], [x + lean * l, r[1] + l], 0.0022, 0.0012, 0.42, 0.75);
            for k in 0..m * 2 { let t = (k as f32 + self.r.f()) / (m * 2) as f32; let s = if k % 2 == 0 { 1. } else { -1. }; let q = light * self.r.r(0.75, 1.2); let (open, long) = (s * self.r.r(0.3, 0.75), h * 0.056 * self.r.r(0.8, 1.15)); self.blade([x + lean * l * t, r[1] + l * t], PI / 2. + open, long, f, q, 1.); } }
    }
    fn within(&mut self, r: [f32; 4]) -> ([f32; 2], f32, f32) { let m = 0.05; self.clip = [r[0] + m * 0.5, r[1], r[2] - m * 0.5, r[3] - m * 0.5]; ([(r[0] + r[2]) / 2., r[1] + 0.002], r[2] - r[0] - m, r[3] - r[1] - m) }
}

/// What a kind of plant wants drawn.
#[derive(Clone, Copy, Debug)]
pub struct Drawing { pub leaf: Foliage, pub bloom: Bloom, /** the whole plant on one card: how many stems, 0 for a spray */ pub clump: f32, /** of those, how many flower */ pub flowers: f32, /** the smaller picture is of twigs that hang */ pub curtain: bool, pub seed: u32 }

fn sheet(d: &Drawing, n: usize) -> Sheet {
    let mut s = Sheet::new(n, d.seed); let f = &d.leaf; let order = f.orders.round().max(0.) as usize; let twig = |l: f32| l * f.long.powi(order as i32 - 1) * 1.15;
    for (r, part) in [(SPRAY, 0), (SPRIG, 1)] {
        let (p, w, h) = s.within(r);
        if d.curtain && part == 1 { let c = s.clip; s.curtain(c, f); continue; }
        if f.grain > 0. { let c = [(r[0] + r[2]) / 2., (s.clip[1] + s.clip[3]) / 2.]; let half = [(s.clip[2] - s.clip[0]) / 2., (s.clip[3] - s.clip[1]) / 2.]; let f = &Foliage { grain: f.grain * if part == 1 { 1.45 } else { 1. }, ..*f }; s.cloud(c, half, f, f.thick * if part == 1 { 0.85 } else { 1. }); continue; }
        if d.clump > 0. {
            let k = (d.clump * if part == 0 { 1. } else { 0.6 }).ceil() as usize; let few = if part == 0 { d.flowers.round() as usize } else { 0 }; if order > 1 { s.cut_twigs(f, twig(h * 0.9 * if few > 0 { 0.66 } else { 1. })); }
            for i in 0..k { let e = s.r.r(-1., 1.); let l = h * s.r.r(0.45, 0.95) * (1. - 0.3 * e * e) * if few > 0 { 0.66 } else { 1. }; let a = PI / 2. - e * f.spread.min(1.1) * 0.62; let q = [p[0] + e * w * 0.16, p[1]]; let light = mix(0.45, 0.85, i as f32 / k as f32); s.sprig(q, a, l * 0.95, order, f, light); }
            if few > 0 { let o = d.bloom.orders.round() as usize; let r = w * 0.145 * 1.15; s.cut_flowers(&d.bloom, Sheet::blossom(&d.bloom, if o > 0 { r * 1.9 } else { r }, o)); }
            for i in 0..few { let e = (i as f32 + s.r.r(0.2, 0.8)) / few as f32 * 2. - 1.; let top = h * s.r.r(0.68, 0.93) * (1. - 0.15 * e * e); let r = w * 0.145 * s.r.r(0.8, 1.15); let q = [p[0] + e * (w * 0.5 - r), p[1] + top - r]; let foot = [p[0] + e * w * 0.1, p[1]]; let mid = [mix(foot[0], q[0], 0.35), mix(foot[1], q[1], 0.6)]; s.line(foot, mid, 0.005, 0.004, 0.5, 1.); s.line(mid, q, 0.004, 0.003, 0.5, 1.); let o = d.bloom.orders.round() as usize; s.head([q[0], if o > 0 { q[1] - r } else { q[1] }], PI / 2., if o > 0 { r * 1.9 } else { r }, o, &d.bloom); }
        } else if order == 0 { let k = f.fan.max(1.); s.leaf(if k > 6. && f.spread > 2. { [p[0], p[1] + h * 0.5] } else { p }, PI / 2., if k > 6. && f.spread > 2. { w * 0.62 } else { h * 0.98 }, f, 0.68, 1.); }
        else { let l = h * (1. - 0.6 * f.long); let side = l * f.long * f.open.sin() * 1.05 * (1. + if order > 1 { 0.45 * f.long } else { 0. }); s.top = (order, (w * 0.5 / side).min(1.)); if order > 1 { s.cut_twigs(f, twig(l) * if order == 2 { s.top.1 } else { 1. }); } s.sprig(p, PI / 2., l, order, f, 0.62); s.top.0 = 9; }
    }
    let (p, w, _) = s.within(HEAD); let o = d.bloom.orders.round() as usize; if o == 0 { s.flower([p[0], p[1] + w * 0.5], w * 0.48, &d.bloom); } else { let b = &d.bloom; let size = Sheet::blossom(b, 1., o); let l = w * (0.5 / if b.spike > 0.5 { 0.38 } else { b.open.sin() * 0.72 + size }).min(0.86); s.cut_flowers(b, l * size); s.head(p, PI / 2., l, o, b); }
    s
}

/// The sheet and its smaller sizes from `first` down to one texel, each row from the bottom up, packed 5 bits of tint, 6 of light, 5 of cover.
/// Smaller sizes keep as much of the sheet covered as the first, or far leaves would thin away to nothing. And they keep it in specks: a texel is
/// mostly as covered as one of the four it stands for. Averaged, the gaps would close, and each picture would show as one solid shape.
pub fn bake(d: &Drawing, size: usize, first: usize) -> Vec<u8> {
    let big = size >> first; let s = sheet(d, (big * 2).min(size)); let (whole, mut n, mut px) = (s.n, s.n, s.px); let mut out = Vec::with_capacity(big * big * 3);
    const LINE: f32 = 0.42; let covered = |px: &[[f32; 3]], k: f32| px.iter().filter(|x| x[2] * k > LINE).count() as f32 / px.len() as f32; let want = covered(&px, 1.);
    loop {
        if n <= big {
            let mut k = 1.; if n < whole && n > 4 { let mut a: Vec<f32> = px.iter().map(|x| x[2]).collect(); let i = ((1. - want) * a.len() as f32) as usize; if i < a.len() { let (_, q, _) = a.select_nth_unstable_by(i, f32::total_cmp); k = (LINE / q.max(0.01)).clamp(0.5, 4.); } }
            for q in &px { let e = |v: f32, m: f32| (v.clamp(0., 1.) * m + 0.5) as u16; let v = e(q[1], 31.) << 11 | e(q[0], 63.) << 5 | e(q[2] * k, 31.); out.extend_from_slice(&v.to_le_bytes()); }
        }
        if n == 1 { return out; } let m = n / 2; let mut half = Vec::with_capacity(m * m);
        for y in 0..m { let (a, b) = (&px[y * 2 * n..][..n], &px[(y * 2 + 1) * n..][..n]); for x in 0..m { let (mut w, mut p, mut q) = (0., 0., 0.); for i in [a[x * 2], a[x * 2 + 1], b[x * 2], b[x * 2 + 1]] { let e = i[2] + 0.004; w += e; p += i[0] * e; q += i[1] * e; }
            let one = [a[x * 2], a[x * 2 + 1], b[x * 2], b[x * 2 + 1]][(hash(d.seed, x as i32, y as i32, m as u32) & 3) as usize][2]; let speck = if m > 12 { 0.78 } else { 0. }; half.push([p / w, q / w, mix((w - 0.016) / 4., one, speck)]); } }
        n = m; px = half;
    }
}

/// The families leaves come from. A species starts from one and is bent by its own habits.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cut { Simple, Lobed, Fanned, Feathered, Lace, Needles, Tufted, Scales, Frond, Strap, Grass, Strands, Bare }
pub fn foliage(cut: Cut, h: &Habit) -> Foliage {
    use Cut::*;
    let base = Foliage { long: 0.3, wide: h.r("blade", 0.35, 0.62), belly: h.r("belly", 0.32, 0.6), sharp: h.r("sharp", 0.6, 1.1), orders: 1., nodes: h.r("nodes", 7., 12.), pair: h.f("pair").round(), fan: 1., spread: 1., open: h.r("open", 0.7, 1.15), shut: 0.45, start: 0.08, swell: h.r("swell", 0.4, 0.9), curl: h.r("curl", 0.05, 0.5), heavy: 0.6, ragged: h.r("ragged", 0.45, 0.9), teeth: if h.yes("teeth", 0.4) { h.r("teeth n", 12., 26.) } else { 0. }, ..Default::default() };
    match cut {
        Simple => Foliage { orders: 3., nodes: h.r("nodes", 8., 11.), long: h.r("leaf", 0.36, 0.46), ..base },
        Lobed => Foliage { orders: 3., nodes: h.r("nodes", 6.5, 9.), long: h.r("leaf", 0.4, 0.5), lobes: h.r("lobes", 3., 5.4), deep: h.r("deep", 0.3, 0.62), belly: h.r("belly", 0.5, 0.65), wide: h.r("blade", 0.5, 0.75), teeth: 0., ..base },
        Fanned => Foliage { orders: 2., nodes: h.r("nodes", 8., 11.), long: h.r("leaf", 0.36, 0.46), fan: h.r("fan", 3., 7.4), spread: h.r("spread", 1., 1.9), wide: h.r("blade", 0.3, 0.55), start: 0.2, ..base },
        Feathered => Foliage { orders: 3., nodes: h.r("nodes", 9., 13.), long: h.r("leaf", 0.36, 0.46), pair: 1., wide: h.r("blade", 0.28, 0.5), teeth: 0., ..base },
        Lace => Foliage { ragged: 0., orders: 3., nodes: h.r("nodes", 10., 13.), long: h.r("leaf", 0.34, 0.42), pair: 1., wide: h.r("blade", 0.35, 0.6), teeth: 0., curl: 0.1, ..base },
        Needles => Foliage { ragged: 0.4, orders: 3., nodes: h.r("nodes", 15., 20.), long: h.r("leaf", 0.27, 0.33), pair: 1., wide: h.r("blade", 0.1, 0.17), belly: 0.5, sharp: 0.5, open: h.r("open", 0.7, 1.05), swell: 0.5, teeth: 0., curl: 0.15, heavy: 0.8, ..base },
        Tufted => Foliage { orders: 2., nodes: h.r("nodes", 6., 9.), long: h.r("leaf", 0.36, 0.5), fan: h.r("fan", 16., 26.), spread: h.r("spread", 1.1, 2.2), wide: h.r("blade", 0.03, 0.055), belly: 0.5, sharp: 0.4, start: 0.35, teeth: 0., heavy: 0.8, ..base },
        Scales => Foliage { orders: 3., nodes: h.r("nodes", 9., 13.), long: h.r("leaf", 0.36, 0.46), wide: h.r("blade", 0.3, 0.5), teeth: 0., open: h.r("open", 0.5, 0.8), ..base },
        Frond => Foliage { ragged: 0., orders: 1., nodes: h.r("nodes", 34., 52.), long: h.r("leaf", 0.26, 0.36), pair: 1., wide: h.r("blade", 0.06, 0.13), belly: 0.35, open: h.r("open", 0.8, 1.2), shut: 0.3, swell: h.r("swell", 0.4, 1.), start: 0.12, teeth: 0., curl: 0.06, heavy: 0.8, ..base },
        Strap => Foliage { ragged: 0., orders: 0., wide: h.r("blade", 0.16, 0.42), belly: h.r("belly", 0.25, 0.5), sharp: h.r("sharp", 0.5, 0.9), teeth: h.r("teeth n", 0., 24.), ..base },
        Grass => Foliage { ragged: 0., orders: 0., wide: h.r("blade", 0.02, 0.045), belly: 0.35, sharp: 0.5, fan: 1., spread: h.r("spread", 0.5, 1.1), teeth: 0., ..base },
        Strands => Foliage { orders: 2., nodes: h.r("nodes", 17., 25.), long: h.r("leaf", 0.26, 0.36), wide: h.r("blade", 0.16, 0.3), open: h.r("open", 0.4, 0.75), swell: 0.25, teeth: 0., curl: 0.12, heavy: 0.35, ..base },
        Bare => Foliage { orders: 3., nodes: h.r("nodes", 4., 7.), long: h.r("leaf", 0.5, 0.62), wide: 0.03, belly: 0.3, pair: 0., swell: 0.4, heavy: 0.9, curl: 0.6, teeth: 0., ..base },
    }
}
/// The same leaves as a loose cloud of twigs, a few leaves to each, for the crowns of trees and bushes.
pub fn loose(cut: Cut, f: Foliage, h: &Habit) -> Foliage {
    use Cut::*; let f = Foliage { orders: 1., ragged: 0.3, start: 0.12, swell: 0.3, curl: 0.5, heavy: 0.5, limp: 0., teeth: 0., thick: h.r("thick", 0.27, 0.4), open: h.r("open", 0.75, 1.2), shut: 0.5, ..f };
    match cut {
        Bare => f, Needles => Foliage { grain: h.r("grain", 0.05, 0.075), long: 0.3, nodes: 9., pair: 1., wide: 0.1, ..f }, Tufted => Foliage { grain: h.r("grain", 0.1, 0.14), long: 0.55, nodes: 2., start: 0.4, pair: 0., wide: 0.028, fan: 15., spread: 2.6, thick: 0.34, ..f },
        Lace => Foliage { grain: h.r("grain", 0.026, 0.034), long: 0.24, nodes: 6., pair: 1., wide: h.r("blade", 0.34, 0.5), curl: 0.3, ..f }, Feathered => Foliage { grain: h.r("grain", 0.044, 0.058), long: 0.38, nodes: 3., pair: 1., wide: h.r("blade", 0.3, 0.42), ..f },
        Scales => Foliage { orders: 0., grain: h.r("grain", 0.034, 0.046), wide: h.r("blade", 0.34, 0.5), ..f }, Fanned => Foliage { orders: 0., grain: h.r("grain", 0.058, 0.078), fan: f.fan.min(6.), wide: h.r("blade", 0.24, 0.36), ..f },
        Lobed => Foliage { orders: 0., grain: h.r("grain", 0.056, 0.076), wide: h.r("blade", 0.5, 0.66), ..f }, Strands => Foliage { orders: 0., grain: h.r("grain", 0.08, 0.11), wide: h.r("blade", 0.13, 0.2), ..f }, _ => Foliage { orders: 0., grain: h.r("grain", 0.046, 0.072), wide: h.r("blade", 0.36, 0.56), ..f },
    }
}
pub fn bloom(h: &Habit) -> Bloom {
    let orders = h.pick("head", &[(1.2, 0.), (1.4, 1.), (0.7, 2.)]);
    Bloom { petals: h.r("petals", 4., 13.), long: 1., wide: h.r("petal", 0.25, 0.8), sharp: h.r("petal end", 0.35, 0.9), rings: h.r("rings", 1., 3.2), eye: h.r("eye", 0.08, 0.34), heads: h.r("heads", 4., 9.), orders, spike: h.f("spike").round(), open: h.r("head open", 0.6, 1.35) }
}
