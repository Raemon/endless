//! The box of pieces. A block is a stone, a plank, a tile, a whole plain wall: a size, a place, a turn and a material.
//! The same list is drawn, stood on and climbed. Everything people build is these few pieces put together differently:
//! walls with openings, roofs, floors, stairs, posts, and the things they keep indoors.
use crate::mesh::{lerp, mul, V3};
use crate::noise::*;
use crate::people::*;

#[derive(Clone, Copy)]
pub struct Block { pub p: V3, pub h: V3, pub mat: usize, pub c: V3, pub glow: f32, pub axis: usize, pub ang: f32, pub solid: usize, /** which faces the sky cannot reach: 0 none, 1 all, 2 those toward +, 3 those toward - of its thin side */ pub room: usize }
/// Solid all through; only to hands and feet, so it never catches a body; solid with nothing to hold; not solid.
pub const BODY: usize = 1; pub const HAND: usize = 2; pub const SMOOTH: usize = 3; pub const AIR: usize = 0;

/// A course of stones: how tall, how long. The shader draws plain walls to the same grid, so a stone that stands out sits in its own place.
pub fn course(mat: usize) -> (f32, f32) { match mat { BRICK => (0.15, 0.45), STONE | CARVED => (0.4, 0.9), RUBBLE => (0.3, 0.6), _ => (0.35, 0.8) } }

pub struct Kit { pub b: Vec<Block>, pub c: V3, pub mat: usize, pub glow: f32, pub solid: usize, pub room: usize, pub g: Rng }
/// Something cut through a wall, from u0 to u1 along it and y0 to y1 up.
#[derive(Clone, Copy)]
pub struct Hole { pub u0: f32, pub u1: f32, pub y0: f32, pub y1: f32, pub door: bool, pub blocked: bool, /** a plain gap: no sill, bars or leaf */ pub bare: bool }
/// One wall of a box: which way it runs, from where to where, the line its middle stands on, and which way is out.
#[derive(Clone, Copy)]
pub struct Side { pub z: bool, pub u0: f32, pub u1: f32, pub v: f32, pub out: f32 }
impl Side {
    /// Walls of thickness `t` inside a rectangle; sides are +x, -x, +z, -z.
    pub fn of([x0, z0, x1, z1]: [f32; 4], t: f32, side: usize) -> Side { let h = t / 2.; match side { 0 => Side { z: true, u0: z0, u1: z1, v: x1 - h, out: 1. }, 1 => Side { z: true, u0: z0, u1: z1, v: x0 + h, out: -1. }, 2 => Side { z: false, u0: x0 + t, u1: x1 - t, v: z1 - h, out: 1. }, _ => Side { z: false, u0: x0 + t, u1: x1 - t, v: z0 + h, out: -1. } } }
    /// Along it, up it, and out from its middle.
    pub fn at(&self, u: f32, y: f32, o: f32) -> V3 { if self.z { [self.v + o, y, u] } else { [u, y, self.v + o] } }
}
/// How far a wall still stands at a place, for ruins; f32::MAX where it is whole.
pub type Wear<'a> = &'a dyn Fn(f32, f32) -> f32;

impl Kit {
    pub fn new(seed: u32) -> Self { Kit { b: vec![], c: [1.; 3], mat: STONE, glow: 0., solid: BODY, room: 0, g: Rng::new(seed ^ 0xB10C) } }
    pub fn of(&mut self, mat: usize, c: V3) -> &mut Self { self.mat = mat; self.c = c; self.glow = 0.; self.solid = BODY; self }
    pub fn lit(&mut self, g: f32) -> &mut Self { self.glow = g; self } pub fn how(&mut self, s: usize) -> &mut Self { self.solid = s; self }
    /// A block from corner to corner.
    pub fn span(&mut self, a: V3, b: V3) -> &mut Self { let p = lerp(a, b, 0.5); self.b.push(Block { p, h: [(b[0] - a[0]).abs() / 2., (b[1] - a[1]).abs() / 2., (b[2] - a[2]).abs() / 2.], mat: self.mat, c: self.c, glow: self.glow, axis: 0, ang: 0., solid: self.solid, room: self.room }); self }
    /// A block standing at a point: half width, height, half depth.
    pub fn stand(&mut self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> &mut Self { self.span([x - w, y, z - d], [x + w, y + h, z + d]) }
    /// Turns the last block about an axis (0 up, 1 x, 2 z).
    pub fn turn(&mut self, axis: usize, ang: f32) -> &mut Self { let l = self.b.last_mut().unwrap(); l.axis = axis; l.ang = ang; self }
    /// A pole or beam between two points that differ along x or z and up; leaning ones are not solid.
    pub fn beam(&mut self, a: V3, b: V3, r: f32) -> &mut Self {
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]]; let flat = d[0].abs().max(d[2].abs()); let z = d[2].abs() > d[0].abs(); let len = (flat * flat + d[1] * d[1]).sqrt() / 2.; let p = lerp(a, b, 0.5);
        let lean = flat > 0.02 && d[1].abs() > 0.02; let ang = if !lean { 0. } else if z { -(d[1] * d[2].signum()).atan2(flat) } else { (d[1] * d[0].signum()).atan2(flat) };
        let h = if flat < 0.02 { [r, d[1].abs() / 2., r] } else if z { [r, r, len] } else { [len, r, r] };
        self.b.push(Block { p, h, mat: self.mat, c: self.c, glow: self.glow, axis: if z { 1 } else { 2 }, ang, solid: if lean { AIR } else { self.solid }, room: self.room }); self }

    /// A wall along x (or z) from u0 to u1 with its middle at v, whole or worn, with openings. Proud stones, string courses, sills and lintels are all something to hold.
    #[allow(clippy::too_many_arguments)]
    pub fn wall(&mut self, z: bool, v: f32, u0: f32, u1: f32, y0: f32, y1: f32, thick: f32, s: &Style, holes: &[Hole], out: f32, wear: Wear) {
        let at = |u: f32, y: f32, o: f32| if z { [v + o, y, u] } else { [u, y, v + o] }; let t = thick / 2.; let (ch, cw) = course(s.wall);
        self.of(s.wall, s.wallc); let was = self.room; self.room = if out > 0. { 3 } else { 2 };
        // up from the bottom in panels: each stretch between openings, then what is under and over each opening
        let mut cuts = vec![u0, u1]; for h in holes { cuts.push(h.u0.max(u0)); cuts.push(h.u1.min(u1)); } cuts.sort_by(|a, b| a.total_cmp(b));
        for w in cuts.windows(2) { let (a, b) = (w[0], w[1]); if b - a < 0.02 { continue; } let m = (a + b) / 2.; let mut y = y0; let mut inside: Vec<&Hole> = holes.iter().filter(|h| m > h.u0 && m < h.u1).collect(); inside.sort_by(|p, q| p.y0.total_cmp(&q.y0));
            for h in inside.iter().copied().map(Some).chain([None]) { let top = h.map_or(y1, |h| h.y0); if top - y > 0.02 { self.panel(&at, a, b, y, top, t, cw, ch, wear); } if let Some(h) = h { if h.blocked { let (c, m) = (self.c, self.mat); self.of(RUBBLE, mul(c, 0.8)).span(at(a, h.y0, -t * 0.8), at(b, h.y1, t * 0.6)); self.of(m, c); } y = h.y1; } } }
        self.room = was;
        // stones that have worked out, or were left out for a scaffold: one to each patch of wall, so an arm's reach of it always has something to hold
        let patch = (ch * cw / (s.proud * if ch < 0.2 { 0.35 } else { 1. })).min(1.).sqrt(); let (lo, hi) = (y0 + 0.3, y1 - 0.1); let (nu, ny) = (((u1 - u0) / patch).ceil(), ((hi - lo) / patch).ceil().max(0.));
        for i in 0..(nu * ny) as usize { let (pu, py) = (i as f32 % nu, (i as f32 / nu).floor()); let row = (mix(lo, hi, (py + self.g.f()) / ny) / ch).floor(); let k = (mix(u0, u1, (pu + self.g.f()) / nu) / cw).floor(); let (a, b) = ((k + 0.5 * (row.rem_euclid(2.))) * cw, (k + 1. + 0.5 * (row.rem_euclid(2.))) * cw); let (a, b) = (a.max(u0), b.min(u1)); let y = row * ch; if b - a < 0.12 || holes.iter().any(|h| b > h.u0 - 0.05 && a < h.u1 + 0.05 && y + ch > h.y0 - 0.1 && y < h.y1 + 0.35) || y + ch > wear(at((a + b) / 2., 0., 0.)[0], at((a + b) / 2., 0., 0.)[2]).min(y1) { continue; }
            let o = if self.g.yes(0.6) { self.g.r(0.095, 0.15) } else { self.g.r(0.045, 0.09) }; let c = self.c; self.c = mul(c, self.g.r(0.86, 1.12)); if self.mat == PLASTER { self.mat = if s.frame { WOOD } else { RUBBLE }; } self.how(HAND).span(at(a + 0.012, y + 0.01, out * (t - 0.05)), at(b - 0.012, y + ch - 0.01, out * (t + o))); self.of(s.wall, c); }
        for h in holes { let whole = h.y1 + 0.3 < wear(at((h.u0 + h.u1) / 2., 0., 0.)[0], at((h.u0 + h.u1) / 2., 0., 0.)[2]); if whole { self.opening(&at, h, t, s, out); } }
    }
    #[allow(clippy::too_many_arguments)]
    fn panel(&mut self, at: &dyn Fn(f32, f32, f32) -> V3, a: f32, b: f32, y0: f32, y1: f32, t: f32, cw: f32, ch: f32, wear: Wear) {
        let n = ((b - a) / cw).ceil().max(1.) as usize; let w = (b - a) / n as f32; let mut run: Option<(f32, f32)> = None;
        for i in 0..=n { let top = if i == n { f32::MIN } else { let q = at(a + (i as f32 + 0.5) * w, 0., 0.); let k = wear(q[0], q[2]); if k >= y1 { y1 } else { (k / ch).round() * ch } };
            if let Some((from, h)) = run { if (h - top).abs() < 0.01 { continue; } if h - y0 > 0.05 { self.span(at(from, y0, -t), at(a + i as f32 * w, h, t)); } } run = Some((a + i as f32 * w, top)); }
    }
    /// What frames a hole: sill, and one of four ways to carry the wall over it.
    fn opening(&mut self, at: &dyn Fn(f32, f32, f32) -> V3, h: &Hole, t: f32, s: &Style, out: f32) {
        let (a, b, m) = (h.u0, h.u1, (h.u0 + h.u1) / 2.); let w = b - a; let trim = if s.frame { (WOOD, s.wood) } else { (CARVED, s.trim) }; self.of(trim.0, trim.1);
        match s.arch { 0 => { self.span(at(a - 0.18, h.y1, out * (t + 0.06)), at(b + 0.18, h.y1 + 0.24, -out * (t + 0.02))); }
            1 | 3 if w > 0.5 => { let k = 7; let r = w / 2. + 0.12; let rise = if s.arch == 3 { 0.95 } else { 0.5 }; for i in 0..k { let q = std::f32::consts::PI * (i as f32 + 0.5) / k as f32; let (u, y) = (m - q.cos() * r, h.y1 - 0.1 + q.sin() * r * rise); let c = mul(trim.1, self.g.r(0.9, 1.08)); let lean = if (i as f32 - 3.).abs() < 0.1 { 0. } else { (q - 1.5708) * if at(1., 0., 0.)[2] == 1. { 1. } else { -1. } }; self.of(trim.0, c).how(if i == 3 { BODY } else { AIR }).span(at(u - 0.09, y - 0.13, out * (t + 0.05)), at(u + 0.09, y + 0.13, out * t * 0.4)).turn(if at(1., 0., 0.)[2] == 1. { 1 } else { 2 }, lean); }
                 }
            _ => { for i in 0..2 { let e = i as f32; self.span(at(a - 0.12 + 0.1 * e, h.y1 - 0.24 * e, out * (t + 0.05)), at(a + 0.1 + 0.1 * (1. - e), h.y1 - 0.24 * e + 0.24, -out * t)); self.span(at(b + 0.12 - 0.1 * e, h.y1 - 0.24 * e, out * (t + 0.05)), at(b - 0.1 - 0.1 * (1. - e), h.y1 - 0.24 * e + 0.24, -out * t)); } self.span(at(a - 0.2, h.y1 + 0.2, out * (t + 0.08)), at(b + 0.2, h.y1 + 0.42, -out * t)); } }
        self.of(trim.0, trim.1); if !h.door && !h.bare { self.span(at(a - 0.1, h.y0 - 0.12, out * (t + 0.09)), at(b + 0.1, h.y0, -out * t)); }
        if h.blocked || h.bare { return; }
        if h.door { let f = if self.g.yes(0.5) { a + 0.05 } else { b - 0.05 }; self.of(WOOD, s.paint).how(AIR).span(at(f - 0.04, h.y0 + 0.02, -out * (t + 0.02)), at(f + 0.04, h.y1 - 0.05, -out * (t + w * 0.9))); return; }
        self.of(WOOD, s.wood).how(HAND).span(at(m - 0.025, h.y0, 0.03), at(m + 0.025, h.y1, -0.03)).span(at(a, (h.y0 + h.y1) / 2. - 0.025, 0.03), at(b, (h.y0 + h.y1) / 2. + 0.025, -0.03));
        if s.shutters && w < 1.4 { for e in [-1f32, 1.] { let u = if e < 0. { a } else { b }; self.of(WOOD, s.paint).how(AIR).span(at(u + e * 0.04, h.y0, out * (t + 0.02)), at(u + e * w * 0.5, h.y1, out * (t + 0.06))); } }
    }
    /// Dressed stones up all four corners, long and short by turns.
    pub fn quoins(&mut self, [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32, s: &Style, wear: Wear) { for (x, z, ex, ez) in [(x0, z0, -1., -1.), (x1, z0, 1., -1.), (x0, z1, -1., 1.), (x1, z1, 1., 1.)] { self.quoin(x, z, ex, ez, y0, y1, s, wear); } }
    fn quoin(&mut self, x: f32, z: f32, ex: f32, ez: f32, y0: f32, y1: f32, s: &Style, wear: Wear) { let y1 = y1.min(wear(x, z)); let n = ((y1 - y0) / 0.4) as i32; for i in 0..n { let (a, b) = if i % 2 == 0 { (0.52, 0.3) } else { (0.3, 0.52) }; let y = y0 + i as f32 * 0.4; let o = if i % 2 == 0 { self.g.r(0.1, 0.13) } else { self.g.r(0.02, 0.04) }; let c = mul(s.trim, self.g.r(0.88, 1.08)); self.of(CARVED, c).span([x + ex * o, y + 0.008, z + ez * o], [x - ex * a, y + 0.392, z - ez * b]); } }

    /// Roofs over a rectangle. Rows of tiles step up like stairs, drawn at the pitch; the ridge runs along the longer side.
    pub fn roof(&mut self, r: [f32; 4], y: f32, s: &Style, hole: Wear) {
        let [x0, z0, x1, z1] = r; let along_z = z1 - z0 > x1 - x0; let (u0, u1, v0, v1) = if along_z { (z0, z1, x0, x1) } else { (x0, x1, z0, z1) }; let half = (v1 - v0) / 2. + s.eave; let mid = (v0 + v1) / 2.;
        let p = |u: f32, y: f32, v: f32| if along_z { [v, y, u] } else { [u, y, v] };
        if s.roof == 1 { self.of(s.wall, s.roofc).span(p(u0 - 0.2, y, v0 - 0.2), p(u1 + 0.2, y + 0.22, v1 + 0.2)); let k = 0.55; self.of(s.wall, s.wallc); for (a, b, c, d) in [(u0 - 0.25, u1 + 0.25, v0 - 0.25, v0), (u0 - 0.25, u1 + 0.25, v1, v1 + 0.25), (u0 - 0.25, u0, v0, v1), (u1, u1 + 0.25, v0, v1)] { self.span(p(a, y + 0.2, c), p(b, y + 0.2 + k, d)); }
            self.of(WOOD, s.wood); let n = ((u1 - u0) / 1.1) as i32; for i in 0..n { let u = u0 + (i as f32 + 0.5) * (u1 - u0) / n as f32; self.how(BODY).span(p(u - 0.08, y - 0.2, v0 - 0.55), p(u + 0.08, y - 0.03, v1 + 0.55)); } return; }
        let pitch = if s.roof == 3 { 0.7 } else { s.pitch }; let thick = if s.roofm == THATCH { 0.17 } else { 0.05 }; let run = if s.roof == 3 { 0.6 } else { 0.42 }; let n = (half / run).ceil() as i32; let run = half / n as f32; let rise = run * pitch.tan();
        self.of(WOOD, s.wood); let under = thick + 0.13; if s.roof != 2 { let k = ((u1 - u0) / 1.6).ceil() as i32; for i in 0..=k { let u = u0 + (u1 - u0) * i as f32 / k as f32; for e in [-1f32, 1.] { self.beam(p(u, y - under, mid + e * half * 0.96), p(u, y + n as f32 * rise - under, mid), 0.055); } } self.beam(p(u0, y + n as f32 * rise - under, mid), p(u1, y + n as f32 * rise - under, mid), 0.07); } for v in [v0, v1] { self.beam(p(u0, y - 0.02, v), p(u1, y - 0.02, v), 0.09); }
        let o = s.eave * 0.7;
        for i in 0..n { let hip = if s.roof == 2 { i as f32 * run * 0.8 } else { 0. }; let (a, b) = (u0 - o + hip, u1 + o - hip); if b - a < 0.3 { break; } for e in [-1f32, 1.] { let v = mid + e * (half - (i as f32 + 0.5) * run); let yy = y + (i as f32 + 0.5) * rise;
                let cells = ((b - a) / 1.3).ceil() as i32; let w = (b - a) / cells as f32; let mut from: Option<f32> = None; for c in 0..=cells { let u = a + c as f32 * w; let open = c < cells && { let q = p(u + w / 2., 0., v); hole(q[0], q[2]) > yy }; if open && from.is_none() { from = Some(u); } if !open { if let Some(f) = from.take() { let t = mul(s.roofc, self.g.r(0.86, 1.1)); let len = if s.roof == 3 { run * 0.5 } else { (run / pitch.cos()) * 0.56 }; self.of(s.roofm, t).span(p(f, if s.roof == 3 { yy - rise * 0.75 } else { yy - thick }, v - len), p(u, yy + thick, v + len)); if s.roof != 3 { let g = if along_z { e * pitch } else { -e * pitch }; self.turn(if along_z { 2 } else { 1 }, -g); } } } } } }
        // the gable walls rise under the slope in courses
        if s.roof != 2 { let t = 0.15; for u in [u0 + 0.2, u1 - 0.2] { let m = ((n as f32 * rise) / 0.4) as i32; for i in 0..m { let yy = y + i as f32 * 0.4; let hw = half - s.eave - (i as f32 * 0.4 + 0.42) / pitch.tan() + s.eave; let hw = hw.min((v1 - v0) / 2.); if hw < 0.15 { break; } let q = p(u, 0., mid); if hole(q[0], q[2]) < yy + 0.4 { break; } self.of(if s.frame { WOOD } else { s.wall }, if s.frame { s.wood } else { s.wallc }).span(p(u - t, yy, mid - hw), p(u + t, yy + 0.4, mid + hw)); } } }
        if s.roof == 2 { for e in [-1f32, 1.] { for i in 0..n { let yy = y + (i as f32 + 0.5) * rise; let hw = half - (i as f32 + 0.5) * run; let u = if e < 0. { u0 - o + (i as f32 + 0.5) * run * 0.8 } else { u1 + o - (i as f32 + 0.5) * run * 0.8 }; let q = p(u, 0., mid); if hw < 0.15 || hole(q[0], q[2]) < yy { break; } let c = mul(s.roofc, self.g.r(0.86, 1.1)); let steep = (rise / (run * 0.8)).atan(); self.of(s.roofm, c).span(p(u - run * 0.6, yy - thick, mid - hw), p(u + run * 0.6, yy + thick, mid + hw)); self.turn(if along_z { 1 } else { 2 }, if along_z { e * steep } else { -e * steep }); } } }
        let c = mul(s.roofc, 0.85); let q = p((u0 + u1) / 2., 0., mid); if hole(q[0], q[2]) > y + n as f32 * rise { let e = if s.roof == 2 { (half - o * 0.5) * 0.8 } else { -o }; if u1 - u0 > 2. * e { self.of(s.roofm, c).span(p(u0 + e, y + n as f32 * rise - 0.05, mid - 0.14), p(u1 - e, y + n as f32 * rise + 0.11, mid + 0.14)); } }
    }
    pub fn stairs(&mut self, z: bool, dir: f32, x: f32, y: f32, zz: f32, w: f32, rise: f32) { let n = (rise / 0.21).ceil() as i32; for i in 0..n { let d = dir * i as f32 * 0.27; let h = (i + 1) as f32 * rise / n as f32; let lo = (h - 0.5).max(-0.4); if z { self.span([x - w, y + lo, zz + d], [x + w, y + h, zz + d + dir * 0.29]); } else { self.span([x + d, y + lo, zz - w], [x + d + dir * 0.29, y + h, zz + w]); } } }
    pub fn ladder(&mut self, x: f32, y: f32, z: f32, h: f32, along_x: bool, c: V3) { for e in [-0.24f32, 0.24] { let (a, b) = if along_x { (e, 0.) } else { (0., e) }; self.of(WOOD, c).how(HAND).stand(x + a, y, z + b, 0.03, h, 0.03); } let n = (h / 0.3) as i32; for i in 1..=n { let yy = y + i as f32 * 0.3; if along_x { self.span([x - 0.24, yy - 0.02, z - 0.025], [x + 0.24, yy + 0.02, z + 0.025]); } else { self.span([x - 0.025, yy - 0.02, z - 0.24], [x + 0.025, yy + 0.02, z + 0.24]); } } self.how(BODY); }
    /// Boards with an opening left for the stair.
    pub fn floor(&mut self, r: [f32; 4], y: f32, gap: Option<[f32; 4]>, c: V3, wear: Wear) { let was = self.room; self.room = 1; let [x0, z0, x1, z1] = r; let n = ((x1 - x0) / 0.8).ceil() as i32; let w = (x1 - x0) / n as f32; for i in 0..n { let (a, b) = (x0 + i as f32 * w, x0 + (i + 1) as f32 * w - 0.012); if wear((a + b) / 2., (z0 + z1) / 2.) < y + 0.4 { continue; } let k = mul(c, self.g.r(0.85, 1.12)); self.of(WOOD, k); match gap { Some(g) if b > g[0] && a < g[2] => { if g[1] - z0 > 0.1 { self.span([a, y - 0.07, z0], [b, y, g[1]]); } if z1 - g[3] > 0.1 { self.span([a, y - 0.07, g[3]], [b, y, z1]); } } _ => { self.span([a, y - 0.07, z0], [b, y, z1]); } } }
        self.of(WOOD, mul(c, 0.7)); let m = ((z1 - z0) / 1.3) as i32; for i in 1..m { let z = z0 + (z1 - z0) * i as f32 / m as f32; if gap.map_or(false, |g| z > g[1] - 0.1 && z < g[3] + 0.1) || wear((x0 + x1) / 2., z) < y + 0.4 { continue; } self.how(HAND).span([x0, y - 0.23, z - 0.07], [x1, y - 0.07, z + 0.07]); } self.room = was; }

    // ---- things
    pub fn table(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, c: V3) { self.of(WOOD, c).stand(x, y + 0.7, z, w, 0.06, d); for (a, b) in [(-1f32, -1f32), (1., -1.), (-1., 1.), (1., 1.)] { self.how(AIR).stand(x + a * (w - 0.08), y, z + b * (d - 0.08), 0.045, 0.7, 0.045); } }
    pub fn bench(&mut self, x: f32, y: f32, z: f32, w: f32, d: f32, c: V3) { self.of(WOOD, c).how(AIR).stand(x, y + 0.4, z, w, 0.06, d); for e in [-0.8f32, 0.8] { if w > d { self.stand(x + e * w, y, z, 0.05, 0.4, d * 0.8); } else { self.stand(x, y, z + e * d, w * 0.8, 0.4, 0.05); } } }
    pub fn crate_(&mut self, x: f32, y: f32, z: f32, r: f32, c: V3) { let a = self.g.r(-0.3, 0.3); self.of(WOOD, c).stand(x, y, z, r, r * 1.8, r).turn(0, a); self.how(AIR).of(WOOD, mul(c, 0.7)).how(AIR).stand(x, y + r * 0.2, z, r * 1.04, r * 0.2, r * 1.04).turn(0, a).stand(x, y + r * 1.4, z, r * 1.04, r * 0.2, r * 1.04).turn(0, a); }
    pub fn barrel(&mut self, x: f32, y: f32, z: f32, r: f32, c: V3) { self.of(WOOD, c); for i in 0..3 { self.how(if i == 0 { BODY } else { AIR }).stand(x, y, z, r * 0.86, r * 2.6, r * 0.86).turn(0, i as f32 * 0.5236); } self.of(METAL, [0.09, 0.085, 0.09]); for h in [0.5f32, 1.9] { for i in 0..3 { self.how(AIR).stand(x, y + r * h, z, r * 0.9, r * 0.14, r * 0.9).turn(0, i as f32 * 0.5236); } } }
    pub fn sack(&mut self, x: f32, y: f32, z: f32, c: V3) { let a = self.g.r(0., 3.); let h = self.g.r(0.4, 0.6); self.of(CLOTH, c).how(AIR).stand(x, y, z, 0.24, h, 0.19).turn(0, a).stand(x, y + h * 0.9, z, 0.1, 0.14, 0.09).turn(0, a + 0.4); }
    pub fn shelf(&mut self, x: f32, y: f32, z: f32, w: f32, along_x: bool, c: V3, books: bool) { let (a, b) = if along_x { (w, 0.16) } else { (0.16, w) }; for i in 0..4 { self.of(WOOD, c).how(HAND).stand(x, y + 0.35 + i as f32 * 0.45, z, a, 0.035, b); let mut u = -w + 0.05; while u < w - 0.1 && i < 3 { let t = if books { self.g.r(0.035, 0.07) } else { self.g.r(0.06, 0.11) }; let h = self.g.r(0.12, 0.32); let k = [[0.35, 0.08, 0.05], [0.07, 0.16, 0.2], [0.36, 0.26, 0.1], [0.5, 0.44, 0.32], [0.09, 0.17, 0.08]][self.g.n(5)]; if self.g.yes(0.75) { self.of(if books { CLOTH } else { PLASTER }, k).how(AIR); if along_x { self.stand(x + u + t, y + 0.385 + i as f32 * 0.45, z, t * 0.92, h, 0.11); } else { self.stand(x, y + 0.385 + i as f32 * 0.45, z + u + t, 0.11, h, t * 0.92); } } u += t * 2. + if books { 0. } else { self.g.r(0., 0.12) }; } } for e in [-w, w] { self.of(WOOD, c); if along_x { self.stand(x + e, y, z, 0.03, 1.8, 0.17); } else { self.stand(x, y, z + e, 0.17, 1.8, 0.03); } } }
    pub fn bed(&mut self, x: f32, y: f32, z: f32, along_x: bool, c: V3, cover: V3) { let (a, b) = if along_x { (1., 0.48) } else { (0.48, 1.) }; self.of(WOOD, c).stand(x, y + 0.12, z, a, 0.22, b); self.of(CLOTH, [0.68, 0.62, 0.52]).how(AIR).stand(x, y + 0.32, z, a * 0.95, 0.14, b * 0.95); self.of(CLOTH, cover).how(AIR); if along_x { self.stand(x + 0.25, y + 0.36, z, 0.74, 0.14, 0.5); self.of(CLOTH, [0.75, 0.7, 0.6]).how(AIR).stand(x - 0.75, y + 0.44, z, 0.18, 0.1, 0.36); } else { self.stand(x, y + 0.36, z + 0.25, 0.5, 0.14, 0.74); self.of(CLOTH, [0.75, 0.7, 0.6]).how(AIR).stand(x, y + 0.44, z - 0.75, 0.36, 0.1, 0.18); } }
    pub fn lamp(&mut self, x: f32, y: f32, z: f32, c: V3) { self.of(METAL, [0.05, 0.05, 0.055]).how(AIR).stand(x, y - 0.02, z, 0.09, 0.03, 0.09).stand(x, y + 0.24, z, 0.1, 0.04, 0.1); self.of(GLASS, c).lit(1.).how(AIR).stand(x, y, z, 0.06, 0.24, 0.06); }
    pub fn fallen(&mut self, x: f32, z: f32, r: f32, n: usize, mat: usize, c: V3) { for _ in 0..n { let (a, d) = (self.g.r(0., 6.283), r * self.g.f().sqrt()); let q = self.g.r(0.12, 0.34); let k = mul(c, self.g.r(0.78, 1.08)); let (ax, an) = (self.g.n(3), self.g.r(-0.6, 0.6)); self.of(mat, k).how(if q > 0.24 { SMOOTH } else { AIR }).stand(x + a.cos() * d, -0.06, z + a.sin() * d, q, q * 1.2, q * 0.75).turn(ax, an); } }
    pub fn cart(&mut self, x: f32, z: f32, c: V3, load: V3) { self.of(WOOD, c).stand(x, 0.62, z, 0.62, 0.08, 1.1).how(HAND).stand(x - 0.62, 0.7, z, 0.03, 0.34, 1.1).stand(x + 0.62, 0.7, z, 0.03, 0.34, 1.1); for e in [-0.72f32, 0.72] { for i in 0..4 { self.of(WOOD, mul(c, 0.7)).how(AIR).stand(x + e, 0.52 - 0.52, z, 0.04, 1.04, 0.09).turn(1, i as f32 * 0.7854); } for i in 0..8 { let a = i as f32 * 0.7854; self.how(AIR).span([x + e - 0.05, 0.52 + a.sin() * 0.5 - 0.05, z + a.cos() * 0.5 - 0.21], [x + e + 0.05, 0.52 + a.sin() * 0.5 + 0.05, z + a.cos() * 0.5 + 0.21]).turn(1, 1.5708 - a); } } self.how(AIR).beam([x - 0.4, 0.6, z + 1.1], [x - 0.4, 0.25, z + 2.4], 0.035).beam([x + 0.4, 0.6, z + 1.1], [x + 0.4, 0.25, z + 2.4], 0.035); for i in 0..5 { self.sack(x + if i % 2 == 0 { -0.25 } else { 0.25 }, 0.7, z - 0.7 + i as f32 * 0.35, load); } }
    pub fn well(&mut self, x: f32, z: f32, s: &Style) { for i in 0..8 { let a = i as f32 * 0.7854; self.of(CARVED, mul(s.trim, 0.86 + 0.04 * (i % 4) as f32)).stand(x + a.cos() * 0.95, -0.3, z + a.sin() * 0.95, 0.2, 1.1, 0.42).turn(0, -a); } self.of(GLASS, [0.02, 0.05, 0.06]).how(AIR).stand(x, 0.1, z, 0.75, 0.05, 0.75); for e in [-1.05f32, 1.05] { self.of(WOOD, s.wood).stand(x + e, 0., z, 0.08, 2.5, 0.08); } self.of(WOOD, s.wood).span([x - 1.15, 2.05, z - 0.07], [x + 1.15, 2.19, z + 0.07]); let r = Style { eave: 0.3, roof: 0, ..s.clone() }; self.roof([x - 1.1, z - 0.6, x + 1.1, z + 0.6], 2.45, &r, &|_, _| f32::MAX); }
    pub fn stall(&mut self, x: f32, z: f32, s: &Style, c: V3) { for (a, b) in [(-1.1f32, -0.8f32), (1.1, -0.8), (-1.1, 0.8), (1.1, 0.8)] { self.of(WOOD, s.wood).stand(x + a, 0., z + b, 0.05, if b < 0. { 2.5 } else { 2.1 }, 0.05); } for i in 0..6 { let k = if i % 2 == 0 { c } else { [0.7, 0.64, 0.5] }; self.of(CLOTH, k).how(AIR).stand(x - 1.04 + i as f32 * 0.416, 2.28, z, 0.208, 0.03, 1.05).turn(1, 0.24); } self.table(x, 0.1, z + 0.3, 1., 0.42, s.wood); for i in 0..9 { let k = [[0.5, 0.12, 0.05], [0.6, 0.4, 0.1], [0.2, 0.3, 0.08], [0.42, 0.3, 0.18]][self.g.n(4)]; let (a, r) = (self.g.r(0., 3.), self.g.r(0.06, 0.12)); self.of(CLOTH, k).how(AIR).stand(x - 0.8 + 0.2 * i as f32, 0.86, z + 0.3 + self_jit(i), r, r * 1.5, r).turn(0, a); } }
}
fn self_jit(i: usize) -> f32 { [0.12, -0.16, 0.04, 0.2, -0.08, 0.15, -0.2, 0., 0.1][i % 9] }
