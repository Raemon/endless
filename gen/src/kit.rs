//! Blocks. A block is a stone, a plank, a tile, a whole plain wall: a size, a place, a turn and a material.
//! The same list is drawn, stood on and climbed.
use crate::mesh::{lerp, mul, V3};
use crate::noise::*;
use crate::people::*;

#[derive(Clone, Copy)]
pub struct Block { pub p: V3, pub h: V3, pub mat: usize, pub c: V3, pub glow: f32, pub axis: usize, pub ang: f32, pub solid: usize, /** which faces the sky cannot reach: 0 none, 1 all, 2 those toward +, 3 those toward - of its thin side; and 4 times the number of its name */ pub room: usize }
impl Block { /** the number of its name */ pub fn name(&self) -> usize { self.room / 4 }
    /// What it covers on the map; one that is turned is taken for a square, `loose` times as wide as its longer side.
    pub fn foot(&self, loose: f32) -> [f32; 4] { let h = if self.ang != 0. && self.axis == 0 { [self.h[0].max(self.h[2]) * loose; 2] } else { [self.h[0], self.h[2]] }; [self.p[0] - h[0], self.p[2] - h[1], self.p[0] + h[0], self.p[2] + h[1]] }
}
/// Solid all through; only to hands and feet, so it never catches a body; solid with nothing to hold; not solid.
pub const BODY: usize = 1; pub const HAND: usize = 2; pub const SMOOTH: usize = 3; pub const AIR: usize = 0;
/// A block that slopes so much (from and to, as the sine), and is no thicker than that (half of it), is a slat: a body meets it in steps no higher than the last of these.
pub const SLAT_SLOPES: [f32; 2] = [0.15, 0.95]; pub const SLAT_THIN: f32 = 0.25; pub const SLAT_STEP: f32 = 0.2;

/// A course of stones: how tall, how long. The shader draws plain walls to the same grid, so a stone that stands out sits in its own place.
pub fn course(mat: usize) -> (f32, f32) { match mat { BRICK => (0.15, 0.45), STONE | CARVED => (0.4, 0.9), RUBBLE => (0.3, 0.6), _ => (0.35, 0.8) } }

pub struct Kit { pub b: Vec<Block>, pub c: V3, pub mat: usize, pub glow: f32, pub solid: usize, pub room: usize, /** the number of the name new blocks get: see grow::Names */ pub name: usize, pub g: Rng }
/// Something cut through a wall, from u0 to u1 along it and y0 to y1 up.
#[derive(Clone, Copy)]
pub struct Hole { pub u0: f32, pub u1: f32, pub y0: f32, pub y1: f32, pub blocked: bool }
/// How far a wall still stands at a place, for ruins; f32::MAX where it is whole.
pub type Wear<'a> = &'a dyn Fn(f32, f32) -> f32;

impl Kit {
    pub fn new(seed: u32) -> Self { Kit { b: vec![], c: [1.; 3], mat: STONE, glow: 0., solid: BODY, room: 0, name: 0, g: Rng::new(seed ^ 0xB10C) } }
    pub fn of(&mut self, mat: usize, c: V3) -> &mut Self { self.mat = mat; self.c = c; self.glow = 0.; self.solid = BODY; self }
    pub fn lit(&mut self, g: f32) -> &mut Self { self.glow = g; self } pub fn how(&mut self, s: usize) -> &mut Self { self.solid = s; self }
    /// A block from corner to corner.
    pub fn span(&mut self, a: V3, b: V3) -> &mut Self { let p = lerp(a, b, 0.5); self.b.push(Block { p, h: [(b[0] - a[0]).abs() / 2., (b[1] - a[1]).abs() / 2., (b[2] - a[2]).abs() / 2.], mat: self.mat, c: self.c, glow: self.glow, axis: 0, ang: 0., solid: self.solid, room: self.room + 4 * self.name }); self }
    /// A block about its middle: half sizes.
    pub fn round(&mut self, c: V3, h: V3) -> &mut Self { self.span([c[0] - h[0], c[1] - h[1], c[2] - h[2]], [c[0] + h[0], c[1] + h[1], c[2] + h[2]]) }
    /// A block standing at a point: half width, height, half depth.
    pub fn stand(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> &mut Self { self.span([x - w, y, z - d], [x + w, y + h, z + d]) }
    /// Turns the last block about an axis (0 up, 1 x, 2 z).
    pub fn turn(&mut self, axis: usize, ang: f32) -> &mut Self { let l = self.b.last_mut().unwrap(); l.axis = axis; l.ang = ang; self }
    /// A pole or beam between two points that differ along x or z and up; leaning ones are not solid.
    pub fn beam(&mut self, a: V3, b: V3, r: f32) -> &mut Self {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let flat = d[0].abs().max(d[2].abs()); let z = d[2].abs() > d[0].abs(); let len = (flat * flat + d[1] * d[1]).sqrt() / 2.; let p = lerp(a, b, 0.5);
        let lean = flat > 0.02 && d[1].abs() > 0.02; let ang = if !lean { 0. } else if z { -(d[1] * d[2].signum()).atan2(flat) } else { (d[1] * d[0].signum()).atan2(flat) };
        let h = if flat < 0.02 { [r, d[1].abs() / 2., r] } else if z { [r, r, len] } else { [len, r, r] };
        self.b.push(Block { p, h, mat: self.mat, c: self.c, glow: self.glow, axis: if z { 1 } else { 2 }, ang, solid: if lean { AIR } else { self.solid }, room: self.room + 4 * self.name }); self }

    /// A wall along x (or z) from u0 to u1 with its middle at v, whole or worn, with openings. Proud stones, string courses, sills and lintels are all something to hold.
    #[allow(clippy::too_many_arguments)]
    pub fn wall(&mut self, z: bool, v: f32, u0: f32, u1: f32, y0: f32, y1: f32, thick: f32, s: &Style, holes: &[Hole], out: f32, wear: Wear) {
        let at = |u: f32, y: f32, o: f32| if z { [v + o, y, u] } else { [u, y, v + o] }; let t = thick / 2.; let (ch, cw) = course(s.wall);
        self.of(s.wall, s.wallc); let was = self.room; self.room = if was == 1 { 1 } else if out > 0. { 3 } else { 2 };
        // up from the bottom in panels, which lap over one another so that no light shows between them: each stretch between openings, then what is under and over each opening
        let mut cuts = vec![u0, u1]; for h in holes { cuts.push(h.u0.max(u0)); cuts.push(h.u1.min(u1)); } cuts.sort_by(|a, b| a.total_cmp(b));
        for w in cuts.windows(2) { let (a, b) = (w[0], w[1]); if b - a < 0.02 { continue; } let m = (a + b) / 2.; let mut y = y0; let mut inside: Vec<&Hole> = holes.iter().filter(|h| m > h.u0 && m < h.u1).collect(); inside.sort_by(|p, q| p.y0.total_cmp(&q.y0));
            for h in inside.iter().copied().map(Some).chain([None]) { let top = h.map_or(y1, |h| h.y0); if top - y > 0.02 { self.panel(&at, if a > u0 + 0.01 { a - 0.025 } else { a }, if b < u1 - 0.01 { b + 0.025 } else { b }, y, top, t, cw, ch, wear); } if let Some(h) = h { if h.blocked { let (c, m) = (self.c, self.mat); self.of(RUBBLE, mul(c, 0.8)).span(at(a, h.y0, -t * 0.8), at(b, h.y1, t * 0.6)); self.of(m, c); } y = h.y1; } } }
        self.room = was;
        self.stones(z, v, u0, u1, y0, y1, thick, s, holes, out, wear);
    }
    /// What there is to hold on one face of a wall: stones that have worked out, or were left out for a scaffold, one to each square metre, so an arm's reach of it always has something.
    #[allow(clippy::too_many_arguments)]
    pub fn stones(&mut self, z: bool, v: f32, u0: f32, u1: f32, y0: f32, y1: f32, thick: f32, s: &Style, holes: &[Hole], out: f32, wear: Wear) {
        let at = |u: f32, y: f32, o: f32| if z { [v + o, y, u] } else { [u, y, v + o] }; let t = thick / 2.; let (ch, cw) = course(s.wall); self.of(s.wall, s.wallc);
        if s.proud <= 0. { return; } let patch = mix(1.12, 0.95, smooth(0.05, 0.3, s.proud)); let (lo, hi) = (y0 + 0.3, y1 - 0.1); let (nu, ny) = (((u1 - u0) / patch).ceil(), ((hi - lo) / patch).ceil().max(0.));
        for i in 0..(nu * ny) as usize { let (pu, py) = (i as f32 % nu, (i as f32 / nu).floor());
            // another place in the same patch, if an opening is in the way of the first
            let spot = (0..4).find_map(|_| { let row = (mix(lo, hi, (py + self.g.f()) / ny) / ch).floor(); let k = (mix(u0, u1, (pu + self.g.f()) / nu) / cw).floor(); let (a, b) = ((k + 0.5 * (row.rem_euclid(2.))) * cw, (k + 1. + 0.5 * (row.rem_euclid(2.))) * cw); let (a, b) = (a.max(u0), b.min(u1)); let y = row * ch;
                let bad = b - a < 0.12 || holes.iter().any(|h| b > h.u0 - 0.05 && a < h.u1 + 0.05 && y + ch > h.y0 - 0.1 && y < h.y1 + 0.35) || y + ch > wear(at((a + b) / 2., 0., 0.)[0], at((a + b) / 2., 0., 0.)[2]).min(y1); (!bad).then_some((a, b, y)) });
            let Some((a, b, y)) = spot else { continue }; let (a, b) = if self.mat == PLASTER { let w = (b - a).min(self.g.r(0.42, 0.64)); let a = a + self.g.f() * (b - a - w); (a, a + w) } else { (a, b) }; // what shows through plaster is the end of a stone or a beam
            let o = if self.g.yes(0.6) { self.g.r(0.095, 0.15) } else { self.g.r(0.045, 0.09) }; let c = self.c; self.c = mul(c, self.g.r(0.86, 1.12)); if self.mat == PLASTER { self.mat = if s.frame { WOOD } else { RUBBLE }; } self.how(HAND).span(at(a + 0.012, y + 0.01, out * (t - 0.05)), at(b - 0.012, y + ch - 0.01, out * (t + o))); self.of(s.wall, c); }
    }
    #[allow(clippy::too_many_arguments)]
    fn panel(&mut self, at: &dyn Fn(f32, f32, f32) -> V3, a: f32, b: f32, y0: f32, y1: f32, t: f32, cw: f32, ch: f32, wear: Wear) {
        let n = ((b - a) / cw).ceil().max(1.) as usize; let w = (b - a) / n as f32; let mut run: Option<(f32, f32)> = None;
        for i in 0..=n { let top = if i == n { f32::MIN } else { let q = at(a + (i as f32 + 0.5) * w, 0., 0.); let k = wear(q[0], q[2]); if k >= y1 { y1 } else { (k / ch).round() * ch } };
            if let Some((from, h)) = run { if (h - top).abs() < 0.01 { continue; } if h - y0 > 0.05 { self.span(at(from, y0, -t), at(a + i as f32 * w, h, t)); } } run = Some((a + i as f32 * w, top)); }
    }
    pub fn fallen(&mut self, x: f32, z: f32, r: f32, n: usize, mat: usize, c: V3) { for _ in 0..n { let (a, d) = (self.g.r(0., 6.283), r * self.g.f().sqrt()); let q = self.g.r(0.12, 0.34); let k = mul(c, self.g.r(0.78, 1.08)); let (ax, an) = (self.g.n(3), self.g.r(-0.6, 0.6)); self.of(mat, k).how(if q > 0.24 { SMOOTH } else { AIR }).stand(x + a.cos() * d, -0.06, z + a.sin() * d, q, q * 1.2, q * 0.75).turn(ax, an); } }
}
