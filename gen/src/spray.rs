//! Leaves and flowers, drawn flat, by the same trick that grows the tree: a stem bears stems, and those bear blades. One rule taken once
//! gives a willow twig, twice an ash leaf, three times a fern. Each kind of plant has a sheet of its own pictures, made in a worker.
use crate::habit::{numbers, Habit};
use crate::noise::*;
use std::f32::consts::{PI, TAU};

numbers! { /// How a blade is cut, and how blades sit on a stem.
Foliage { long, wide, belly, sharp, lobes, deep, teeth, orders, nodes, pair, fan, spread, open, shut, start, swell, curl, limp, heavy } }
numbers! { /// How petals make a flower, and flowers a head.
Bloom { petals, long, wide, sharp, rings, eye, heads, orders, spike, open } }

/// Where each picture lies on the sheet, u from 0 to 1 and v up: a spray, a smaller spray, a head of flowers.
pub const SPRAY: [f32; 4] = [0.0, 0.0, 0.625, 1.0];
pub const SPRIG: [f32; 4] = [0.625, 0.0, 1.0, 0.625];
pub const HEAD: [f32; 4] = [0.625, 0.625, 1.0, 1.0];

/// Light, how far it takes the leaf's colour rather than the flower's, and cover, for each texel. Lengths are in sheet widths.
struct Sheet { n: usize, l: Vec<f32>, g: Vec<f32>, a: Vec<f32>, clip: [f32; 4], /** the order of the main stem, and how much its side shoots must shrink to fit */ top: (usize, f32), r: Rng }
impl Sheet {
    fn new(n: usize, seed: u32) -> Self { Sheet { n, l: vec![0.6; n * n], g: vec![1.; n * n], a: vec![0.; n * n], clip: [0., 0., 1., 1.], top: (9, 1.), r: Rng::new(seed) } }
    /// Goes over a slab from `a` to `b`, reaching `w` to either side. `f` is told how far along (0 to 1) and how far across (in sheets), and gives half-width there and light.
    fn slab(&mut self, a: [f32; 2], b: [f32; 2], w: f32, tint: f32, f: impl Fn(f32, f32) -> (f32, f32)) {
        let n = self.n as f32; let (dx, dy) = (b[0] - a[0], b[1] - a[1]); let len = (dx * dx + dy * dy).sqrt().max(1e-5); let (ux, uy) = (dx / len, dy / len); let px = 1. / n;
        let lo = |k: usize| (((a[k].min(b[k]) - w - px).max(self.clip[k]) * n).floor().max(0.)) as usize; let hi = |k: usize| (((a[k].max(b[k]) + w + px).min(self.clip[k + 2]) * n).ceil().max(0.) as usize).min(self.n);
        let (x0, y0, x1, y1) = (lo(0), lo(1), hi(0), hi(1));
        for y in y0..y1 { for x in x0..x1 {
            let (qx, qy) = ((x as f32 + 0.5) * px - a[0], (y as f32 + 0.5) * px - a[1]); let t = (qx * ux + qy * uy) / len; if !(-0.02..=1.02).contains(&t) { continue; }
            let s = qy * ux - qx * uy; let (half, light) = f(t.clamp(0., 1.), s); let thin = (half * 2. * n).min(1.); // finer than a texel: fainter, not narrower
            let cover = ((half.max(px * 0.5) - s.abs()) * n + 0.5).clamp(0., 1.) * thin; if cover <= 0. { continue; }
            let k = y * self.n + x; self.l[k] += (light - self.l[k]) * cover; self.g[k] += (tint - self.g[k]) * cover; self.a[k] += (1. - self.a[k]) * cover;
        } }
    }
    fn line(&mut self, a: [f32; 2], b: [f32; 2], w0: f32, w1: f32, light: f32, tint: f32) { self.slab(a, b, w0.max(w1), tint, |t, s| (mix(w0, w1, t), light * (1.12 - 0.35 * s / w0.max(1e-4)))); }
    /// One blade: widest at `belly`, cut into lobes and teeth, folded a little along its rib, one side brighter.
    fn blade(&mut self, p: [f32; 2], ang: f32, len: f32, f: &Foliage, light: f32, tint: f32) -> [f32; 2] {
        let b = [p[0] + ang.cos() * len, p[1] + ang.sin() * len]; let w = len * f.wide * 0.5; let (p0, q0) = (1. / (1. - f.belly).max(0.15) * f.belly, 1.); let top = f.belly.powf(p0) * (1. - f.belly).powf(q0); let sharp = f.sharp;
        let (lobes, teeth) = (f.lobes.round(), f.teeth.round()); let ribs = (6. + lobes * 2.).max(teeth * 0.5); let fine = len * self.n as f32 > 40.;
        self.slab(p, b, w * 1.05, tint, |t, s| {
            let mut e = ((t + 1e-4).powf(p0) * (1. - t).max(0.).powf(q0) / top).min(1.).powf(sharp);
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
        if order == 0 { self.leaf(p, ang, len, f, light, 1.); return; }
        let bend = f.curl * self.r.r(-1., 1.) + f.limp * ang.cos().signum() * -0.5; let steps = 6; let mut line = vec![(p, ang)]; let (mut q, mut a) = (p, ang);
        for _ in 0..steps { let e = [q[0] + a.cos() * len / steps as f32, q[1] + a.sin() * len / steps as f32]; a += bend / steps as f32; q = e; line.push((q, a)); }
        let at = |t: f32| { let k = ((t * steps as f32) as usize).min(steps - 1); let u = t * steps as f32 - k as f32; let (a, b) = (line[k], line[k + 1]); ([mix(a.0[0], b.0[0], u), mix(a.0[1], b.0[1], u)], a.1) };
        let thick = len * f.heavy * 0.012 * (0.7 + 0.3 * order as f32); for k in 0..steps { let (t0, t1) = (k as f32 / steps as f32, (k + 1) as f32 / steps as f32); self.line(line[k].0, line[k + 1].0, thick * (1.1 - t0), thick * (1.1 - t1), 0.42, 0.75); }
        let n = (f.nodes * if order > 1 { 0.62 } else { 1. }).round().max(2.) as usize; let pair = f.pair > 0.5;
        for i in 0..n { let t = f.start + (1. - f.start) * (i as f32 + 0.5) / n as f32; let (p, a) = at(t); let open = mix(f.open, f.shut, t); let size = len * f.long * if order == self.top.0 { self.top.1 } else { 1. } * ((t * PI * 0.93 + 0.2).sin().max(0.05)).powf(f.swell) * mix(1.2, 0.8, t);
            for s in if pair { [1., -1.].iter() } else if i % 2 == 0 { [1.].iter() } else { [-1f32].iter() } { let j = self.r.r(-0.14, 0.14); let (l, z) = (light * self.r.r(0.72, 1.25), size * self.r.r(0.85, 1.12)); self.sprig(p, a + s * open + j, z, order - 1, f, l.min(0.95)); } }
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
        if order == 0 { self.flower(p, len, b); return; } let n = b.heads.round().max(2.) as usize;
        if b.spike > 0.5 { let e = [p[0] + ang.cos() * len, p[1] + ang.sin() * len]; self.line(p, e, 0.004, 0.002, 0.45, 1.); let m = n * 3; for i in 0..m { let t = i as f32 / m as f32; let s = if i % 2 == 0 { 1. } else { -1. }; let q = [mix(p[0], e[0], t), mix(p[1], e[1], t)]; let a = ang + s * mix(1.3, 0.3, t); let r = len * 0.2 * (1.08 - t); let e = [q[0] + a.cos() * r * 0.8, q[1] + a.sin() * r * 0.8]; self.head(e, a, r, order - 1, b); } }
        else { for i in 0..n { let e = (i as f32 + 0.5) / n as f32 * 2. - 1.; let a = ang + e * b.open + self.r.r(-0.08, 0.08); let l = len * (1. - 0.25 * e * e) * self.r.r(0.9, 1.05); let q = [p[0] + a.cos() * l * 0.72, p[1] + a.sin() * l * 0.72]; self.line(p, q, 0.0035, 0.0025, 0.45, 1.); self.head(q, a, l * if order > 1 { 0.42 } else { 0.9 / (n as f32).sqrt() * 0.7 }, order - 1, b); } }
    }
    fn within(&mut self, r: [f32; 4]) -> ([f32; 2], f32, f32) { let m = 0.012; self.clip = [r[0] + m * 0.5, r[1], r[2] - m * 0.5, r[3] - m * 0.5]; ([(r[0] + r[2]) / 2., r[1] + 0.002], r[2] - r[0] - m, r[3] - r[1] - m) }
}

/// What a kind of plant wants drawn.
#[derive(Clone, Copy, Debug)]
pub struct Drawing { pub leaf: Foliage, pub bloom: Bloom, /** the whole plant on one card: how many stems, 0 for a spray */ pub clump: f32, /** of those, how many flower */ pub flowers: f32, pub seed: u32 }

fn sheet(d: &Drawing, n: usize) -> Sheet {
    let mut s = Sheet::new(n, d.seed); let f = &d.leaf; let order = f.orders.round().max(0.) as usize;
    for (r, part) in [(SPRAY, 0), (SPRIG, 1)] {
        let (p, w, h) = s.within(r);
        if d.clump > 0. {
            let k = (d.clump * if part == 0 { 1. } else { 0.6 }).ceil() as usize; let few = if part == 0 { d.flowers.round() as usize } else { 0 };
            for i in 0..k { let e = s.r.r(-1., 1.); let l = h * s.r.r(0.45, 0.95) * (1. - 0.3 * e * e) * if few > 0 { 0.66 } else { 1. }; let a = PI / 2. - e * f.spread.min(1.1) * 0.62; let q = [p[0] + e * w * 0.16, p[1]]; let light = mix(0.45, 0.85, i as f32 / k as f32); s.sprig(q, a, l * 0.95, order, f, light); }
            for i in 0..few { let e = (i as f32 + s.r.r(0.2, 0.8)) / few as f32 * 2. - 1.; let top = h * s.r.r(0.68, 0.93) * (1. - 0.15 * e * e); let r = w * 0.17 * s.r.r(0.8, 1.15); let q = [p[0] + e * (w * 0.5 - r), p[1] + top - r]; let foot = [p[0] + e * w * 0.1, p[1]]; let mid = [mix(foot[0], q[0], 0.35), mix(foot[1], q[1], 0.6)]; s.line(foot, mid, 0.005, 0.004, 0.5, 1.); s.line(mid, q, 0.004, 0.003, 0.5, 1.); let o = d.bloom.orders.round() as usize; s.head([q[0], if o > 0 { q[1] - r } else { q[1] }], PI / 2., if o > 0 { r * 1.9 } else { r }, o, &d.bloom); }
        } else if order == 0 { let k = f.fan.max(1.); s.leaf(if k > 6. && f.spread > 2. { [p[0], p[1] + h * 0.5] } else { p }, PI / 2., if k > 6. && f.spread > 2. { w * 0.62 } else { h * 0.98 }, f, 0.68, 1.); }
        else { let l = h * (1. - 0.6 * f.long); let side = l * f.long * f.open.sin() * 1.05 * (1. + if order > 1 { 0.45 * f.long } else { 0. }); s.top = (order, (w * 0.5 / side).min(1.)); s.sprig(p, PI / 2., l, order, f, 0.62); s.top.0 = 9; }
    }
    let (p, w, _) = s.within(HEAD); let o = d.bloom.orders.round() as usize; if o == 0 { s.flower([p[0], p[1] + w * 0.5], w * 0.48, &d.bloom); } else { s.head(p, PI / 2., w * 0.86, o, &d.bloom); }
    s
}

/// The sheet and its smaller sizes from `first` down to one texel, each row from the bottom up, packed 5 bits of tint, 6 of light, 5 of cover.
/// Smaller sizes keep as much of the sheet covered as the first, or far leaves would thin away to nothing.
pub fn bake(d: &Drawing, size: usize, first: usize) -> Vec<u8> {
    let big = size >> first; let s = sheet(d, (big * 2).min(size)); let (mut n, mut l, mut g, mut a) = (s.n, s.l, s.g, s.a); let mut out = vec![];
    let line = 0.42; let want = a.iter().filter(|x| **x > line).count() as f32 / a.len() as f32;
    loop {
        if n <= big {
            let mut k = 1f32; if n < s.n && n > 4 { let (mut lo, mut hi) = (0.5f32, 4f32); for _ in 0..7 { k = (lo + hi) / 2.; let c = a.iter().filter(|x| **x * k > line).count() as f32 / a.len() as f32; if c < want { lo = k } else { hi = k } } }
            for i in 0..n * n { let q = |v: f32, m: f32| (v.clamp(0., 1.) * m + 0.5) as u16; let v = q(g[i], 31.) << 11 | q(l[i], 63.) << 5 | q(a[i] * k, 31.); out.extend_from_slice(&v.to_le_bytes()); }
        }
        if n == 1 { return out; }
        let m = n / 2; let (mut l2, mut g2, mut a2) = (vec![0.; m * m], vec![0.; m * m], vec![0.; m * m]);
        for y in 0..m { for x in 0..m { let (mut w, mut p, mut q, mut c) = (0., 0., 0., 0.); for i in [y * 2 * n + x * 2, y * 2 * n + x * 2 + 1, (y * 2 + 1) * n + x * 2, (y * 2 + 1) * n + x * 2 + 1] { let e = a[i] + 0.004; w += e; p += l[i] * e; q += g[i] * e; c += a[i]; } let i = y * m + x; l2[i] = p / w; g2[i] = q / w; a2[i] = c / 4.; } }
        n = m; l = l2; g = g2; a = a2;
    }
}

/// The families leaves come from. A species starts from one and is bent by its own habits.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cut { Simple, Lobed, Fanned, Feathered, Lace, Needles, Tufted, Scales, Frond, Strap, Grass, Strands, Bare }
pub fn foliage(cut: Cut, h: &Habit) -> Foliage {
    use Cut::*;
    let base = Foliage { long: 0.3, wide: h.r("blade", 0.35, 0.62), belly: h.r("belly", 0.32, 0.6), sharp: h.r("sharp", 0.6, 1.1), orders: 1., nodes: h.r("nodes", 7., 12.), pair: h.f("pair").round(), fan: 1., spread: 1., open: h.r("open", 0.7, 1.15), shut: 0.45, start: 0.08, swell: h.r("swell", 0.4, 0.9), curl: h.r("curl", 0.05, 0.5), heavy: 0.6, teeth: if h.yes("teeth", 0.4) { h.r("teeth n", 12., 26.) } else { 0. }, ..Default::default() };
    match cut {
        Simple => Foliage { orders: 3., nodes: h.r("nodes", 8., 11.), long: h.r("leaf", 0.36, 0.46), ..base },
        Lobed => Foliage { orders: 3., nodes: h.r("nodes", 6.5, 9.), long: h.r("leaf", 0.4, 0.5), lobes: h.r("lobes", 3., 5.4), deep: h.r("deep", 0.3, 0.62), belly: h.r("belly", 0.5, 0.65), wide: h.r("blade", 0.5, 0.75), teeth: 0., ..base },
        Fanned => Foliage { orders: 2., nodes: h.r("nodes", 8., 11.), long: h.r("leaf", 0.36, 0.46), fan: h.r("fan", 3., 7.4), spread: h.r("spread", 1., 1.9), wide: h.r("blade", 0.3, 0.55), start: 0.2, ..base },
        Feathered => Foliage { orders: 3., nodes: h.r("nodes", 9., 13.), long: h.r("leaf", 0.36, 0.46), pair: 1., wide: h.r("blade", 0.28, 0.5), teeth: 0., ..base },
        Lace => Foliage { orders: 3., nodes: h.r("nodes", 10., 13.), long: h.r("leaf", 0.34, 0.42), pair: 1., wide: h.r("blade", 0.35, 0.6), teeth: 0., curl: 0.1, ..base },
        Needles => Foliage { orders: 2., nodes: h.r("nodes", 22., 30.), long: h.r("leaf", 0.3, 0.42), pair: 1., wide: h.r("blade", 0.09, 0.15), belly: 0.5, sharp: 0.5, open: h.r("open", 0.7, 1.05), swell: 0.5, teeth: 0., curl: 0.15, heavy: 0.8, ..base },
        Tufted => Foliage { orders: 2., nodes: h.r("nodes", 6., 9.), long: h.r("leaf", 0.36, 0.5), fan: h.r("fan", 16., 26.), spread: h.r("spread", 1.1, 2.2), wide: h.r("blade", 0.03, 0.055), belly: 0.5, sharp: 0.4, start: 0.35, teeth: 0., heavy: 0.8, ..base },
        Scales => Foliage { orders: 3., nodes: h.r("nodes", 9., 13.), long: h.r("leaf", 0.36, 0.46), wide: h.r("blade", 0.3, 0.5), teeth: 0., open: h.r("open", 0.5, 0.8), ..base },
        Frond => Foliage { orders: 1., nodes: h.r("nodes", 34., 52.), long: h.r("leaf", 0.26, 0.36), pair: 1., wide: h.r("blade", 0.06, 0.13), belly: 0.35, open: h.r("open", 0.8, 1.2), shut: 0.3, swell: h.r("swell", 0.4, 1.), start: 0.12, teeth: 0., curl: 0.06, heavy: 0.8, ..base },
        Strap => Foliage { orders: 0., wide: h.r("blade", 0.16, 0.42), belly: h.r("belly", 0.25, 0.5), sharp: h.r("sharp", 0.5, 0.9), teeth: h.r("teeth n", 0., 24.), ..base },
        Grass => Foliage { orders: 0., wide: h.r("blade", 0.02, 0.045), belly: 0.35, sharp: 0.5, fan: 1., spread: h.r("spread", 0.5, 1.1), teeth: 0., ..base },
        Strands => Foliage { orders: 2., nodes: h.r("nodes", 17., 25.), long: h.r("leaf", 0.26, 0.36), wide: h.r("blade", 0.16, 0.3), open: h.r("open", 0.4, 0.75), swell: 0.25, teeth: 0., curl: 0.12, heavy: 0.35, ..base },
        Bare => Foliage { orders: 3., nodes: h.r("nodes", 4., 7.), long: h.r("leaf", 0.5, 0.62), wide: 0.03, belly: 0.3, pair: 0., swell: 0.4, heavy: 0.9, curl: 0.6, teeth: 0., ..base },
    }
}
pub fn bloom(h: &Habit) -> Bloom {
    let orders = h.pick("head", &[(1.2, 0.), (1.4, 1.), (0.7, 2.)]);
    Bloom { petals: h.r("petals", 4., 13.), long: 1., wide: h.r("petal", 0.25, 0.8), sharp: h.r("petal end", 0.35, 0.9), rings: h.r("rings", 1., 3.2), eye: h.r("eye", 0.08, 0.34), heads: h.r("heads", 4., 9.), orders, spike: h.f("spike").round(), open: h.r("head open", 0.6, 1.35) }
}
