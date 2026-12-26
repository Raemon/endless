//! A small mesh builder. Vertices are 7 floats: position, linear colour, glow. Faces are flat shaded by the renderer.
use crate::noise::{hash, Rng};
use std::f32::consts::{PI, TAU};

pub type V3 = [f32; 3];
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V3, k: f32) -> V3 { [a[0] * k, a[1] * k, a[2] * k] }
pub fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn len(a: V3) -> f32 { (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt() }
pub fn norm(a: V3) -> V3 { mul(a, 1.0 / len(a).max(1e-6)) }
pub fn lerp(a: V3, b: V3, t: f32) -> V3 { add(a, mul(sub(b, a), t)) }

/// sRGB hex to linear colour.
pub fn hex(h: u32) -> V3 {
    let c = |s: u32| { let v = ((h >> s) & 255) as f32 / 255.0; if v < 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    [c(16), c(8), c(0)]
}

#[derive(Clone, Copy)]
pub struct Xf { r: [V3; 3], t: V3 } // r holds columns
impl Xf {
    pub const ID: Xf = Xf { r: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]], t: [0.; 3] };
    pub fn dir(&self, p: V3) -> V3 { add(add(mul(self.r[0], p[0]), mul(self.r[1], p[1])), mul(self.r[2], p[2])) }
    pub fn p(&self, p: V3) -> V3 { add(self.dir(p), self.t) }
    fn then(&self, o: Xf) -> Xf { Xf { r: [self.dir(o.r[0]), self.dir(o.r[1]), self.dir(o.r[2])], t: self.p(o.t) } }
    pub fn mv(&self, x: f32, y: f32, z: f32) -> Xf { self.then(Xf { t: [x, y, z], ..Xf::ID }) }
    pub fn ry(&self, a: f32) -> Xf { let (s, c) = a.sin_cos(); self.then(Xf { r: [[c, 0., -s], [0., 1., 0.], [s, 0., c]], t: [0.; 3] }) }
    pub fn rx(&self, a: f32) -> Xf { let (s, c) = a.sin_cos(); self.then(Xf { r: [[1., 0., 0.], [0., c, s], [0., -s, c]], t: [0.; 3] }) }
    pub fn rz(&self, a: f32) -> Xf { let (s, c) = a.sin_cos(); self.then(Xf { r: [[c, s, 0.], [-s, c, 0.], [0., 0., 1.]], t: [0.; 3] }) }
    pub fn sc(&self, x: f32, y: f32, z: f32) -> Xf { self.then(Xf { r: [[x, 0., 0.], [0., y, 0.], [0., 0., z]], t: [0.; 3] }) }
}

pub struct Mesh { pub v: Vec<f32>, pub x: Xf, pub c: V3, pub g: f32, tint: u32 }
impl Default for Mesh { fn default() -> Self { Self::new() } }
impl Mesh {
    pub fn new() -> Self { Mesh { v: vec![], x: Xf::ID, c: [1.; 3], g: 0., tint: 1 } }
    pub fn col(&mut self, c: V3) -> &mut Self { self.c = c; self.g = 0.; self }
    pub fn glow(&mut self, c: V3, g: f32) -> &mut Self { self.c = c; self.g = g; self }
    /// Run `f` under a transform relative to the current one.
    pub fn at(&mut self, t: Xf, f: impl FnOnce(&mut Mesh)) { let o = self.x; self.x = o.then(t); f(self); self.x = o; }
    pub fn tri(&mut self, a: V3, b: V3, c: V3) {
        self.tint = self.tint.wrapping_add(1);
        let k = 0.93 + 0.14 * (hash(5, self.tint as i32, 0, 0) & 255) as f32 / 255.0; // hand-cut look
        for p in [a, b, c] {
            let p = self.x.p(p);
            self.v.extend_from_slice(&[p[0], p[1], p[2], self.c[0] * k, self.c[1] * k, self.c[2] * k, self.g]);
        }
    }
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3) { self.tri(a, b, c); self.tint = self.tint.wrapping_sub(1); self.tri(a, c, d); }
    /// Box standing on y = 0.
    pub fn bx(&mut self, w: f32, h: f32, d: f32) {
        let (x, z) = (w / 2., d / 2.);
        let p = |a: f32, b: f32, c: f32| [a * x, b * h, c * z];
        self.quad(p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.));
        self.quad(p(-1., 0., -1.), p(1., 0., -1.), p(1., 0., 1.), p(-1., 0., 1.));
        self.quad(p(-1., 0., 1.), p(1., 0., 1.), p(1., 1., 1.), p(-1., 1., 1.));
        self.quad(p(1., 0., -1.), p(-1., 0., -1.), p(-1., 1., -1.), p(1., 1., -1.));
        self.quad(p(1., 0., 1.), p(1., 0., -1.), p(1., 1., -1.), p(1., 1., 1.));
        self.quad(p(-1., 0., -1.), p(-1., 0., 1.), p(-1., 1., 1.), p(-1., 1., -1.));
    }
    /// Surface of revolution from (radius, height) pairs.
    pub fn lathe(&mut self, prof: &[(f32, f32)], n: usize) {
        for w in prof.windows(2) {
            for i in 0..n {
                let (a, b) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
                let q = |r: f32, y: f32, t: f32| [r * t.cos(), y, r * t.sin()];
                let (p0, p1) = (w[0], w[1]);
                if p0.0 > 1e-3 { self.tri(q(p0.0, p0.1, a), q(p1.0, p1.1, a), q(p0.0, p0.1, b)); }
                if p1.0 > 1e-3 { self.tri(q(p0.0, p0.1, b), q(p1.0, p1.1, a), q(p1.0, p1.1, b)); }
            }
        }
    }
    pub fn cyl(&mut self, r0: f32, r1: f32, h: f32, n: usize) { self.lathe(&[(r0, 0.), (r1, h), (0., h)], n); }
    pub fn tube(&mut self, pts: &[V3], rad: &[f32], n: usize) {
        let mut prev: Option<Vec<V3>> = None;
        for i in 0..pts.len() {
            let d = norm(sub(pts[(i + 1).min(pts.len() - 1)], pts[i.saturating_sub(1)]));
            let u = norm(cross(d, if d[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 0., 1.] }));
            let w = cross(d, u);
            let ring: Vec<V3> = (0..n).map(|k| { let (s, c) = (k as f32 / n as f32 * TAU).sin_cos(); add(pts[i], add(mul(u, c * rad[i]), mul(w, s * rad[i]))) }).collect();
            if let Some(p) = &prev { for k in 0..n { let k2 = (k + 1) % n; self.quad(p[k], p[k2], ring[k2], ring[k]); } }
            prev = Some(ring);
        }
    }
    pub fn beam(&mut self, a: V3, b: V3, r: f32, n: usize) { self.tube(&[a, b], &[r, r], n); }
    /// Lumpy ellipsoid; `k` is lumpiness. Slightly darker underneath.
    pub fn blob(&mut self, rx: f32, ry: f32, rz: f32, n: usize, k: f32, seed: u32) {
        let m = (n / 2).max(2);
        let c0 = self.c;
        let pt = |i: usize, j: usize| -> V3 {
            let (a, b) = (i as f32 / m as f32 * PI, (j % n) as f32 / n as f32 * TAU + (i % 2) as f32 * PI / n as f32);
            let jj = if i == 0 || i == m { 0 } else { (j % n) as i32 };
            let q = 1.0 + k * ((hash(seed, i as i32, jj, 3) & 1023) as f32 / 511.5 - 1.0);
            [a.sin() * b.cos() * rx * q, a.cos() * ry * q, a.sin() * b.sin() * rz * q]
        };
        for i in 0..m {
            self.c = mul(c0, 1.06 - 0.38 * (i as f32 + 0.5) / m as f32);
            for j in 0..n {
                let (a, b, c, d) = (pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j));
                if i > 0 { self.tri(a, b, c); }
                if i < m - 1 { self.tri(a, c, d); }
            }
        }
        self.c = c0;
    }
    /// Torus standing in the xy plane, centred on the origin, over part of a turn.
    pub fn torus(&mut self, big: f32, small: f32, n: usize, m: usize, a0: f32, a1: f32) {
        let k = n + 1;
        let pts: Vec<V3> = (0..k).map(|i| { let a = a0 + (a1 - a0) * i as f32 / n as f32; [a.cos() * big, a.sin() * big, 0.] }).collect();
        self.tube(&pts, &vec![small; k], m);
    }
    pub fn leaf(&mut self, a: V3, b: V3, w: f32, droop: f32) {
        let mid = add(lerp(a, b, 0.5), [0., droop, 0.]);
        let s = mul(norm(cross(sub(b, a), [0., 1., 0.01])), w);
        self.tri(a, add(mid, s), mid); self.tri(a, mid, sub(mid, s));
        self.tri(mid, add(mid, s), b); self.tri(sub(mid, s), mid, b);
    }
    pub fn rock(&mut self, r: f32, rng: &mut Rng) { let s = rng.u(); let (a, b, c) = (rng.r(0.8, 1.2), rng.r(0.6, 1.1), rng.r(0.8, 1.2)); self.blob(r * a, r * b, r * c, 7, 0.17, s); }
}
