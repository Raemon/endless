//! Builds each place: meshes in named parts, things you can stand on, things you can touch, and what they say.
use crate::mesh::*;
use crate::monument;
use crate::noise::*;
use crate::riddle;
use crate::words;
use crate::world::*;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

pub const GIFTS: usize = 8; // feather, boots, hare, cricket, seeds, hourglass, bell, paper bird

struct B { m: Mesh, parts: String, hots: String, solids: String, extra: String }
pub fn q(s: &str) -> String { format!("\"{}\"", s.replace('"', "'")) }
impl B {
    fn part(&mut self, name: &str, p: V3, ry: f32, f: impl FnOnce(&mut Mesh)) {
        let o = self.m.v.len() / 7;
        f(&mut self.m);
        let c = self.m.v.len() / 7 - o;
        let _ = write!(self.parts, "{{\"n\":{},\"o\":{o},\"c\":{c},\"p\":[{},{},{}],\"ry\":{ry}}},", q(name), p[0], p[1], p[2]);
    }
    fn hot(&mut self, act: &str, p: V3, r: f32, label: &str, data: &str) {
        let _ = write!(self.hots, "{{\"act\":{},\"p\":[{},{},{}],\"r\":{r},\"label\":{},\"d\":{}}},", q(act), p[0], p[1], p[2], q(label), if data.is_empty() { "null" } else { data });
    }
    /// Upright cylinder you can bump into and stand on.
    fn cyl(&mut self, x: f32, z: f32, r: f32, y0: f32, y1: f32) { let _ = write!(self.solids, "[0,{x},{z},{r},0,0,{y0},{y1}],"); }
    /// Upright box, half sizes a and b, turned by ry.
    fn obb(&mut self, x: f32, z: f32, a: f32, b: f32, ry: f32, y0: f32, y1: f32) { let _ = write!(self.solids, "[1,{x},{z},{a},{b},{ry},{y0},{y1}],"); }
    fn say(&mut self, k: &str, v: &str) { let _ = write!(self.extra, ",\"{k}\":{v}"); }

    /// A row of plinths. Taking one thing closes the others.
    fn offer(&mut self, at: V3, ry: f32, ids: &[usize], c: V3, acc: V3) {
        let n = ids.len() as f32;
        for (k, &id) in ids.iter().enumerate() {
            let o = (k as f32 - (n - 1.) / 2.) * 2.4;
            let p = [at[0] + o * ry.cos(), at[1], at[2] - o * ry.sin()];
            self.part("plinth", p, ry, |m| { m.col(c).lathe(&[(0.55, -0.4), (0.5, 0.12), (0.34, 0.2), (0.3, 0.9), (0.46, 1.02), (0.46, 1.12), (0., 1.12)], 8); });
            self.cyl(p[0], p[2], 0.42, p[1] - 0.5, p[1] + 1.1);
            self.part("gift", [p[0], p[1] + 1.5, p[2]], ry, |m| gift(m, id, acc));
            self.hot("take", [p[0], p[1] + 1.4, p[2]], 3.4, "", &id.to_string());
        }
    }
}

pub fn gift(m: &mut Mesh, id: usize, acc: V3) {
    let white = hex(0xfff7e8); let wood = hex(0x7a4f33); let gold = hex(0xf0b63a);
    match id {
        0 => { m.glow(white, 0.25).beam([0., -0.36, 0.], [0.1, 0.4, 0.], 0.015, 4); for i in 0..9 { let t = i as f32 / 9.; let y = -0.18 + 0.56 * t; let w = 0.17 * (1.1 - t); let x = 0.03 + 0.07 * t; m.leaf([x, y, 0.], [x + w, y + 0.14, 0.], 0.045, 0.); m.leaf([x, y, 0.], [x - w, y + 0.14, 0.], 0.045, 0.); } }
        1 => for s in [-0.16, 0.16] { m.at(Xf::ID.mv(s, -0.25, 0.), |m| { m.col(hex(0x5f8f6a)).bx(0.17, 0.1, 0.42); m.at(Xf::ID.mv(0., 0.08, -0.12), |m| { m.lathe(&[(0.1, 0.), (0.12, 0.36), (0.15, 0.4)], 8); }); m.col(gold).beam([-0.1, 0.4, -0.12], [0.1, 0.4, -0.12], 0.03, 4); }); },
        2 => { m.col(hex(0xc08a5a)).at(Xf::ID.mv(0., 0.02, 0.), |m| { m.blob(0.17, 0.15, 0.3, 8, 0.03, 1); m.at(Xf::ID.mv(0., 0.2, 0.24), |m| { m.blob(0.12, 0.12, 0.15, 8, 0., 1); for s in [-0.06, 0.06] { m.leaf([s, 0.08, 0.], [s * 2.2, 0.46, -0.1], 0.05, 0.); } }); }); m.col(white).at(Xf::ID.mv(0., 0.06, -0.3), |m| m.blob(0.07, 0.07, 0.07, 6, 0., 1)); }
        3 => { m.glow(hex(0x6fbf4a), 0.15); m.blob(0.13, 0.13, 0.32, 8, 0., 1); for s in [-1., 1.] { m.beam([s * 0.1, 0., 0.], [s * 0.24, 0.3, -0.12], 0.028, 4); m.beam([s * 0.24, 0.3, -0.12], [s * 0.28, -0.24, -0.34], 0.02, 4); m.beam([s * 0.04, 0.08, 0.28], [s * 0.16, 0.34, 0.5], 0.008, 3); } }
        4 => { m.col(hex(0xb98d5c)).blob(0.24, 0.26, 0.2, 9, 0.05, 2); m.at(Xf::ID.mv(0., 0.24, 0.), |m| { m.lathe(&[(0.06, 0.), (0.15, 0.16)], 8); }); m.glow(hex(0x8ed05a), 0.6); for i in 0..3 { m.at(Xf::ID.mv(-0.07 + 0.07 * i as f32, 0.38, 0.02), |m| m.blob(0.05, 0.07, 0.05, 6, 0., 1)); } }
        5 => { m.col(wood); for y in [-0.36, 0.3] { m.at(Xf::ID.mv(0., y, 0.), |m| m.cyl(0.2, 0.2, 0.06, 8)); } for i in 0..3 { let a = i as f32 / 3. * TAU; m.beam([a.cos() * 0.17, -0.32, a.sin() * 0.17], [a.cos() * 0.17, 0.32, a.sin() * 0.17], 0.015, 4); } m.glow(gold, 0.5).lathe(&[(0.13, -0.28), (0.1, -0.14), (0.02, 0.), (0.1, 0.14), (0.13, 0.28)], 8); }
        6 => { m.glow(gold, 0.15).lathe(&[(0.28, -0.28), (0.2, -0.12), (0.16, 0.12), (0.08, 0.22), (0., 0.24)], 10); m.col(wood).beam([0., 0.22, 0.], [0., 0.44, 0.], 0.035, 5); m.at(Xf::ID.mv(0., -0.28, 0.), |m| m.blob(0.06, 0.06, 0.06, 6, 0., 1)); }
        _ => { m.glow(white, 0.3); for s in [-1., 1.] { m.tri([0., 0., 0.4], [0., -0.05, -0.3], [s * 0.42, 0.2, -0.24]); } m.col(acc).tri([0., 0., 0.4], [0., -0.17, -0.12], [0., -0.03, -0.3]); }
    }
}

/// Steps winding up around the origin.
fn helix(b: &mut B, name: &str, inner: f32, w: f32, top: f32, rise: f32, turn: f32, a0: f32, c: V3, round: bool) {
    let n = (top / rise) as usize;
    let rad = inner + w * 0.5;
    b.part(name, [0.; 3], 0., |m| for i in 0..n {
        let a = a0 + i as f32 * turn; let y = (i + 1) as f32 * rise;
        m.at(Xf::ID.mv(a.cos() * rad, y, a.sin() * rad).ry(-a), |m| { if round { m.col(mul(c, 0.9 + 0.1 * (i % 3) as f32)).at(Xf::ID.mv(0., -0.3, 0.), |m| m.lathe(&[(w * 0.15, 0.), (w * 0.55, 0.22), (w * 0.5, 0.3), (0., 0.3)], 8)); } else { m.col(c).at(Xf::ID.mv(0., -0.3, 0.), |m| m.bx(w, 0.3, 1.7)); } });
    });
    for i in 0..n { let a = a0 + i as f32 * turn; let y = (i + 1) as f32 * rise; let (x, z) = (a.cos() * rad, a.sin() * rad);
        if round { b.cyl(x, z, w * 0.55, y - 0.3, y); } else { b.obb(x, z, w * 0.5, 0.85, -a, y - 0.3, y); } }
}

fn gifts(g: &mut Rng, n: usize) -> Vec<usize> { let mut a: Vec<usize> = (0..GIFTS).collect(); g.shuffle(&mut a); a.truncate(n); a }

pub fn figurine(m: &mut Mesh, k: usize, c: V3, acc: V3, eye: bool) {
    let dark = hex(0x2a2430);
    match k {
        0 => { m.col(c).lathe(&[(0.42, 0.), (0.36, 0.5), (0.2, 0.95), (0., 1.)], 8); m.at(Xf::ID.mv(0., 1.12, 0.), |m| m.blob(0.25, 0.25, 0.25, 8, 0., 1)); m.col(acc).at(Xf::ID.mv(0., 1.28, 0.), |m| m.lathe(&[(0.36, 0.), (0., 0.42)], 8)); }
        1 => { m.col(c).at(Xf::ID.mv(0., 0.5, 0.), |m| m.blob(0.42, 0.6, 0.36, 8, 0.05, 1)); m.at(Xf::ID.mv(0., 1.16, 0.05), |m| m.blob(0.3, 0.27, 0.28, 8, 0., 2)); m.col(acc); for s in [-0.2, 0.2] { m.leaf([s, 1.3, 0.], [s * 1.6, 1.8, 0.], 0.09, 0.); } }
        3.. => { // a kind of person this place invented
            let mut g = Rng::new(k as u32); let n = 5 + g.n(5); let (a, b2) = (g.r(0.3, 0.52), g.r(0.18, 0.46));
            m.col(c).lathe(&[(a, 0.), (g.r(0.25, 0.5), 0.35), (b2, 0.7), (0.14, 0.98)], n);
            m.at(Xf::ID.mv(0., 1.14, 0.), |m| m.blob(0.28, 0.27, 0.28, 8, 0., 1));
            m.col(acc); let hat = g.n(4); m.at(Xf::ID.mv(0., 1.3, 0.), |m| match hat { 0 => for i in 0..5 { let q = i as f32 * 1.256; m.leaf([0., 0., 0.], [q.cos() * 0.34, 0.34, q.sin() * 0.34], 0.07, 0.05); }, 1 => m.lathe(&[(0.4, 0.), (0.38, 0.05), (0.2, 0.07), (0.2, 0.34), (0., 0.34)], 9), 2 => m.at(Xf::ID.mv(0., 0.24, 0.), |m| m.torus(0.2, 0.05, 10, 5, 0., TAU)), _ => m.lathe(&[(0.24, 0.), (0.1, 0.3), (0.16, 0.42), (0., 0.6)], 7) });
            if g.yes(0.5) { m.at(Xf::ID.mv(0., 0.68, 0.), |m| m.lathe(&[(b2 + 0.03, -0.05), (b2 + 0.07, 0.), (b2 + 0.02, 0.05)], n)); }
        }
        _ => { m.col(c).at(Xf::ID.mv(0., 0.45, 0.), |m| m.blob(0.5, 0.45, 0.45, 9, 0.02, 1)); m.at(Xf::ID.mv(0., 1.12, 0.), |m| m.blob(0.34, 0.32, 0.32, 9, 0.02, 1)); m.col(acc).at(Xf::ID.mv(0., 1.4, 0.), |m| m.blob(0.1, 0.1, 0.1, 6, 0., 1)); }
    }
    for s in [-0.1f32, 0.1] { // eyes and a small nose show which way it faces
        if eye { m.glow(hex(0xfff3c0), 0.8).at(Xf::ID.mv(s, 1.18, 0.29), |m| m.blob(0.065, 0.065, 0.05, 6, 0., 1)); } else { m.col(dark).at(Xf::ID.mv(s, 1.17, 0.3), |m| m.bx(0.1, 0.02, 0.04)); }
    }
    m.col(acc).at(Xf::ID.mv(0., 1.08, 0.3), |m| m.lathe(&[(0.05, 0.), (0., 0.07)], 5));
}

/// Line drawings used by the broken-picture sites, in -1..1, and what each one is. Most are made up on the spot.
fn drawing(g: &mut Rng) -> (Vec<(f32, f32)>, String) {
    const N: [&str; 10] = ["", "", "two", "three", "four", "five", "six", "seven", "eight", "nine"];
    let mut p = vec![];
    let what: String = match g.n(10) {
        0 | 1 => { let k = 3 + g.n(4); let dip = g.r(0.25, 0.7); let n = k * 6; for i in 0..=n { let a = i as f32 / n as f32 * TAU; let r = 1. - dip * (0.5 + 0.5 * (a * k as f32).cos()); p.push((a.sin() * r, a.cos() * r)); } format!("a flower with {} petals", N[k]) }
        2 | 3 => { let k = 5 + g.n(5); let mut s = 2 + g.n((k - 1) / 2 - 1); while (2..k).any(|d| k % d == 0 && s % d == 0) { s = 2 + (s - 1) % ((k - 1) / 2); if k == 6 { s = 1; } } if s == 1 { for i in 0..=12 { let a = i as f32 / 12. * TAU; let r = if i % 2 == 0 { 1. } else { 0.55 }; p.push((a.sin() * r, a.cos() * r)); } } else { for i in 0..=k { let a = (i * s % k) as f32 / k as f32 * TAU; p.push((a.sin(), a.cos())); } } format!("a star with {} points", N[k]) }
        4 => { let (a, b) = *g.pick(&[(2., 3.), (3., 4.), (3., 2.), (1., 2.)]); let ph = g.r(0.3, 1.2); for i in 0..=36 { let t = i as f32 / 36. * TAU; p.push(((a * t + ph).sin(), (b * t).sin())); } "a knot with no end".into() }
        5 | 6 => { let k = 6; let mut half = vec![(0., 0.95)]; for i in 1..k { let t = i as f32 / k as f32; half.push((g.r(0.18, 1.), 0.95 - 1.9 * t + g.r(-0.12, 0.12))); } half.push((0., -0.95)); let wide = half[1..=2].iter().map(|q| q.0).fold(0., f32::max) > half[4..=5].iter().map(|q| q.0).fold(0., f32::max); p.extend(half.iter()); p.extend(half.iter().rev().skip(1).map(|q| (-q.0, q.1))); if wide { "a mask".into() } else { "someone in a very large coat".into() } }
        7 => { let turns = g.r(1.6, 3.2); for i in 0..=26 { let t = i as f32 / 26.; let a = t * turns * TAU; let r = 0.05 + 0.95 * t; p.push((a.cos() * r, a.sin() * r)); } "a spiral".into() }
        8 => { p.extend([(-1., 0.), (-0.3, 0.55), (0.45, 0.45), (0.75, 0.), (1., 0.45), (1., -0.45), (0.75, 0.), (0.45, -0.45), (-0.3, -0.55), (-1., 0.)]); "a fish".into() }
        _ => { p.extend([(-1., 0.15), (-0.55, 0.5), (0.1, 0.42), (0.35, 0.75), (0.7, 0.72), (1., 0.52), (0.68, 0.45), (0.55, 0.), (0.1, -0.42), (0.05, -0.9), (-0.1, -0.42), (-0.5, -0.2), (-1., 0.15)]); "a bird".into() }
    };
    (p, what)
}

/// Returns the site as JSON; vertices go in `out`.
pub fn build(w: &mut World, i: i32, j: i32, out: &mut Vec<f32>) -> String {
    let s = w.site(i, j);
    let mut g = Rng::new(s.seed ^ 77);
    let gr = w.ground(s.x, s.z);
    let (rock, acc, trunk, f1, f2, sand) = (World::blend(&gr, 3), gr.w[0].0.pal[8], gr.w[0].0.pal[7], gr.w[0].0.pal[5], gr.w[0].0.pal[6], World::blend(&gr, 4));
    let pale = lerp(rock, hex(0xf3ead8), 0.55);
    let dark = mul(rock, 0.45);
    let warm = hex(0xffc46b);
    let mut b = B { m: Mesh::new(), parts: String::new(), hots: String::new(), solids: String::new(), extra: String::new() };
    let face = g.r(0., TAU);
    match s.kind {
        Kind::Empty => {}
        Kind::Landmark => landmark(&mut b, s, &mut g, pale, rock, acc, trunk, f1, f2),
        Kind::Gifts => { let home = (i, j) == (0, 0);
            let ids = if home { vec![0, 4, 7] } else { let n = 2 + g.n(2); gifts(&mut g, n) };
            let ry = if home { 0. } else { face };
            b.offer([0.; 3], ry, &ids, pale, acc);
            b.part("stone", [0.; 3], ry, |m| { m.col(rock); for k in 0..7 { let a = PI + 0.5 + k as f32 * 0.36; let h = 1.3 + 1.9 * hash(s.seed, k, 0, 1) as f32 / u32::MAX as f32; m.at(Xf::ID.mv(a.cos() * 6., -0.5, a.sin() * 6.).ry(-a), |m| m.lathe(&[(0.6, 0.), (0.55, h), (0.2, h + 0.7), (0., h + 0.8)], 5)); } });
        }
        Kind::Doors => { let n = 2 + g.n(2); let mut ds = String::new();
            for k in 0..n { let o = (k as f32 - (n as f32 - 1.) / 2.) * 5.2; let ry = face - o * 0.05; let p = [o * face.cos(), 0., -o * face.sin()];
                let (mut x, mut z, mut r) = (0., 0., w.region(0, 0));
                for _ in 0..30 { let a = g.r(0., TAU) as f64; let d = g.r(2500., 9000.) as f64; x = s.x + a.cos() * d; z = s.z + a.sin() * d; r = w.ground(x, z).w[0].0.clone(); if w.height(x, z) > 2.5 && r.form != gr.w[0].0.form { break; } }
                let (pc, ty) = (lerp(pale, r.pal[8], 0.35), g.n(3));
                b.part("frame", p, ry, |m| { m.col(pc); for sx in [-1.25f32, 1.25] { m.at(Xf::ID.mv(sx, -0.3, 0.), |m| m.bx(0.42, 3.9, 0.6)); }
                    match ty { 0 => m.at(Xf::ID.mv(0., 3.6, 0.), |m| { m.bx(3.3, 0.45, 0.8); m.at(Xf::ID.mv(0., 0.45, 0.), |m| m.bx(2.4, 0.25, 0.6)); }), 1 => m.at(Xf::ID.mv(0., 3.5, 0.), |m| m.torus(1.25, 0.24, 8, 5, 0., PI)), _ => { m.beam([-1.5, 3.5, 0.], [0., 4.8, 0.], 0.24, 5); m.beam([1.5, 3.5, 0.], [0., 4.8, 0.], 0.24, 5); } }
                    m.col(rock).at(Xf::ID.mv(0., -0.3, 0.7), |m| m.bx(2.4, 0.42, 1.1)); });
                b.part("portal", [p[0], 0.1, p[2]], ry, |m| { m.col([1.; 3]).quad([-1.05, 0., 0.], [1.05, 0., 0.], [1.05, 3.5, 0.], [-1.05, 3.5, 0.]); if ty > 0 { m.tri([-1.05, 3.5, 0.], [1.05, 3.5, 0.], [0., 4.5, 0.]); } });
                for sx in [-1.25f32, 1.25] { b.cyl(p[0] + sx * ry.cos(), p[2] - sx * ry.sin(), 0.3, -1., 3.5); }
                let c = |v: V3| format!("[{},{},{}]", v[0], v[1], v[2]);
                let _ = write!(ds, "{{\"x\":{x},\"z\":{z},\"p\":[{},{}],\"ry\":{ry},\"name\":{},\"law\":{},\"form\":{},\"sky\":{},\"hor\":{},\"sun\":{},\"land\":{},\"far\":{}}},", p[0], p[2], q(&words::region(&r)), 0, r.form, c(r.pal[9]), c(r.pal[10]), c(r.pal[11]), c(r.pal[0]), c(r.pal[5]));
                b.hot("peer", [p[0], 1.9, p[2]], 9., &format!("Beyond it: {}", words::region(&r)), "");
            }
            b.say("doors", &format!("[{}]", ds.trim_end_matches(',')));
        }
        Kind::Figure => { let (mut pts, what) = drawing(&mut g);
            while pts.len() < 13 { let mut v = vec![]; for e in pts.windows(2) { v.push(e[0]); v.push(((e[0].0 + e[1].0) / 2., (e[0].1 + e[1].1) / 2.)); } v.push(*pts.last().unwrap()); pts = v; }
            let eye = [0f32, 1.7, 14.5]; // stand here, look along -z, a little up
            let (tilt, size) = (0.25f32, 0.3f32); let c = lerp(acc, [1.; 3], 0.1);
            b.part("lines", [0.; 3], face, |m| for e in pts.windows(2) { let d = 9. + 16. * g.f(); let f = |p: (f32, f32)| [eye[0] + p.0 * size * d, eye[1] + (tilt + p.1 * size) * d, eye[2] - d]; m.glow(c, 0.25).beam(f(e[0]), f(e[1]), 0.0095 * d, 4); });
            let r = |p: V3| [p[0] * face.cos() + p[2] * face.sin(), p[1], -p[0] * face.sin() + p[2] * face.cos()];
            let st = r([eye[0], 0., eye[2]]);
            b.part("stand", st, face, |m| { m.col(pale).at(Xf::ID.mv(0., -0.3, 0.), |m| m.cyl(0.75, 0.7, 0.36, 9)); m.col(dark); for sx in [-0.17, 0.17] { m.at(Xf::ID.mv(sx, 0.06, 0.), |m| m.bx(0.15, 0.012, 0.36)); } });
            let look = r([0., tilt, -1.]);
            b.say("figure", &format!("{{\"eye\":[{},{},{}],\"look\":[{},{},{}],\"what\":{}}}", st[0], eye[1], st[2], look[0], look[1], look[2], q(&what)));
        }
        Kind::Riddle => { let rd = riddle::make(&mut g);
            for k in 0..3 { let o = (k as f32 - 1.) * 6.4; let p = [o * face.cos(), 0., -o * face.sin()];
                b.part("arch", p, face, |m| { m.col(pale); for sx in [-1.7f32, 1.7] { m.at(Xf::ID.mv(sx, -0.4, 0.), |m| m.bx(0.8, 3.6, 0.9)); } m.at(Xf::ID.mv(0., 3., 0.), |m| m.torus(1.7, 0.42, 9, 5, 0., PI)); m.col(dark).at(Xf::ID.mv(2.75, -0.2, 0.75), |m| m.bx(0.14, 1.2, 0.14)); m.col(pale).at(Xf::ID.mv(2.75, 0.85, 0.8).rx(-0.5), |m| { m.bx(1., 0.7, 0.08); }); });
                b.part("veil", [p[0], 0., p[2]], face, |m| { m.glow(acc, 0.5).quad([-1.3, 0., 0.], [1.3, 0., 0.], [1.3, 3., 0.], [-1.3, 3., 0.]); });
                for sx in [-1.7f32, 1.7] { b.cyl(p[0] + sx * face.cos(), p[2] - sx * face.sin(), 0.5, -1., 4.); }
                let t = [p[0] + 2.75 * face.cos() + 0.8 * face.sin(), 1.3, p[2] - 2.75 * face.sin() + 0.8 * face.cos()];
                b.hot("read", t, 7., "", &q(&riddle::text(rd.says[k], k)));
            }
            let fr = [7.5 * face.sin(), 0., 7.5 * face.cos()];
            b.part("plaque", fr, face, |m| { m.col(rock).at(Xf::ID.mv(0., -0.4, 0.), |m| m.bx(1.6, 1.2, 0.5)); m.col(pale).at(Xf::ID.mv(0., 0.8, 0.05).rx(-0.6), |m| m.bx(1.4, 0.8, 0.1)); });
            b.cyl(fr[0], fr[2], 0.6, -1., 1.2);
            b.hot("read", [fr[0], 1.1, fr[2]], 6., "", &q(["", "Exactly one of the arches is telling the truth. Only one of them is the way.", "Exactly two of the arches are telling the truth. Only one of them is the way."][rd.truths]));
            b.say("riddle", &format!("{{\"way\":{},\"ry\":{face},\"p\":[{}]}}", rd.way, (0..3).map(|k| { let o = (k as f32 - 1.) * 6.4; format!("[{},{}]", o * face.cos(), -o * face.sin()) }).collect::<Vec<_>>().join(",")));
        }
        Kind::Chimes => { let n = 5; let mut hs: Vec<usize> = (0..n).collect(); g.shuffle(&mut hs); let mut seq: Vec<usize> = (0..n).collect(); g.shuffle(&mut seq); if g.yes(0.5) { seq.truncate(4); }
            let len = |k: usize| 1.1 + 0.55 * k as f32; // longer stone, lower note
            for k in 0..n { let a = face + (k as f32 - 2.) * 0.62; let p = [a.sin() * 7., 0., a.cos() * 7.]; let l = len(hs[k]);
                b.part("chime", p, a, |m| { m.col(lerp(pale, acc, 0.18)).lathe(&[(0.5, -0.4), (0.46, l * 0.7), (0.3, l), (0., l + 0.08)], 7); m.glow(acc, 0.4).at(Xf::ID.mv(0., l * 0.62, 0.), |m| m.lathe(&[(0.5, 0.), (0.5, 0.09)], 7)); });
                b.cyl(p[0], p[2], 0.5, -1., l); b.hot("chime", [p[0], l * 0.7, p[2]], 4.2, "Touch the stone", &hs[k].to_string()); }
            b.part("score", [0.; 3], face, |m| { m.col(rock).at(Xf::ID.mv(0., -0.3, 0.), |m| m.bx(3.2, 1.95, 0.35)); m.at(Xf::ID.mv(0., 0., 0.18), |m| for (k, v) in seq.iter().enumerate() { m.glow(acc, 0.35).at(Xf::ID.mv((k as f32 - (seq.len() as f32 - 1.) / 2.) * 0.58, 0.28, 0.), |m| m.bx(0.24, 0.24 + 0.24 * *v as f32, 0.08)); }); });
            b.obb(0., 0., 1.6, 0.2, face, -1., 1.65);
            b.say("tune", &format!("{seq:?}"));
        }
        Kind::Odd => { let n = 9 + g.n(6); let k = g.n(5); let t = g.n(8); let odd = g.n(n); // t: 0 awake, 1 facing away, 2 casts no shadow, 3 follows you, 4 short, 5 leaning, 6 another colour, 7 tall
            for a in 0..n { let (rad, an) = (3.2 + 2.3 * (a % 3) as f32 + g.r(-0.4, 0.4), a as f32 * 2.399 + g.r(-0.12, 0.12)); let p = [an.cos() * rad, 0., an.sin() * rad];
                let ry = if t == 1 && a == odd { an.cos().atan2(an.sin()) } else { (-an.cos()).atan2(-an.sin()) };
                b.part(if a == odd { "odd" } else { "fig" }, p, ry, |m| { let me = a == odd; let x = match (me, t) { (true, 4) => Xf::ID.sc(0.86, 0.78, 0.86), (true, 5) => Xf::ID.rz(0.13), (true, 7) => Xf::ID.sc(1., 1.2, 1.), _ => Xf::ID }; m.at(x, |m| figurine(m, if k > 2 { 3 + (s.seed % 9999) as usize } else { k }, pale, if me && t == 6 { f1 } else { acc }, t == 0 && me)); });
                b.cyl(p[0], p[2], 0.4, -1., 1.5); b.hot("odd", [p[0], 1.1, p[2]], 3.2, "Tap it on the shoulder", if a == odd { "1" } else { "0" }); }
            b.part("fire", [0.; 3], 0., |m| { m.col(rock).cyl(0.9, 0.7, 0.35, 8); m.glow(warm, 0.7).at(Xf::ID.mv(0., 0.6, 0.), |m| m.blob(0.28, 0.28, 0.28, 8, 0., 1)); });
            b.hot("read", [0., 0.6, 0.], 4., "", &q("One of us is not with the others. We are too polite to say who."));
            b.say("odd", &t.to_string());
        }
        Kind::Map => { let half = 80f64; let n = 22; let (mut tx, mut tz) = (30., 0.);
            for _ in 0..60 { let a = g.r(0., TAU) as f64; let d = g.r(34., 72.) as f64; tx = a.cos() * d; tz = a.sin() * d; let f = w.full(s.x + tx, s.z + tz); if f.0 > 1.2 && f.2 > 4. { break; } }
            let mut hs = vec![0f32; (n + 1) * (n + 1)]; let mut cs = vec![[0f32; 3]; hs.len()]; let mut lo = f32::MAX;
            for a in 0..=n { for c in 0..=n { let (x, z) = (s.x + (a as f64 / n as f64 * 2. - 1.) * half, s.z + (c as f64 / n as f64 * 2. - 1.) * half); let (h, gg, e) = w.full(x, z); let h2 = w.height(x + 1.5, z); let ny = 1. / (1. + ((h2 - h) / 1.5).powi(2)).sqrt(); let k = a * (n + 1) + c; hs[k] = h.max(0.); cs[k] = if h < 0. { World::blend(&gg, 12) } else { w.cover(x, z, h, ny, &gg, e).0 }; lo = lo.min(hs[k]); } }
            let sc = 1.15 / half as f32; let ty = w.height(s.x + tx, s.z + tz);
            let top = |h: f32| 0.72 + (h - lo) * sc * 1.25;
            b.part("table", [0.; 3], 0., |m| { m.col(rock).at(Xf::ID.mv(0., -0.4, 0.), |m| m.lathe(&[(1.15, 0.), (0.7, 0.3), (0.6, 0.7), (1.3, 1.02), (1.3, 1.06)], 8));
                let pt = |a: usize, c: usize| [(a as f32 / n as f32 * 2. - 1.) * 1.15, top(hs[a * (n + 1) + c]), (c as f32 / n as f32 * 2. - 1.) * 1.15];
                for a in 0..n { for c in 0..n { m.col(cs[a * (n + 1) + c]).quad(pt(a, c), pt(a, c + 1), pt(a + 1, c + 1), pt(a + 1, c)); } }
                m.col(dark); for (a, e) in [((0, 0), (n, 0)), ((n, 0), (n, n)), ((n, n), (0, n)), ((0, n), (0, 0))] { for t in 0..n { let f = |t: usize| { let u = t as f32 / n as f32; ((a.0 as f32 + (e.0 as f32 - a.0 as f32) * u).round() as usize, (a.1 as f32 + (e.1 as f32 - a.1 as f32) * u).round() as usize) }; let (p, r) = (f(t), f(t + 1)); let (p, r) = (pt(p.0, p.1), pt(r.0, r.1)); m.quad([p[0], 0.62, p[2]], p, r, [r[0], 0.62, r[2]]); } }
                m.col([1.; 3]).beam([0., top(s.base), 0.], [0., top(s.base) + 0.2, 0.], 0.012, 4);
                let (bx, bz) = (tx as f32 * sc, tz as f32 * sc); m.glow(acc, 1.).at(Xf::ID.mv(bx, top(ty) + 0.03, bz), |m| m.blob(0.045, 0.045, 0.045, 7, 0., 1)); });
            b.cyl(0., 0., 1.35, -1., 1.05);
            b.hot("read", [0., 1.1, 0.], 4.5, "", &q("Here is the land around you, exactly as it lies. The white pin is this table."));
            let y = ty - s.base; let tp = [tx as f32, y, tz as f32];
            b.part("mound", tp, 0., |m| { m.col(World::blend(&gr, 2)).at(Xf::ID.mv(0., -0.12, 0.), |m| m.blob(0.95, 0.4, 0.85, 9, 0.08, 1)); m.col(lerp(pale, [1.; 3], 0.4)); for k in 0..7 { let a = k as f32 / 7. * TAU; m.at(Xf::ID.mv(a.cos() * 1.5, 0., a.sin() * 1.5), |m| m.blob(0.17, 0.13, 0.17, 6, 0.1, k)); } });
            b.hot("dig", add(tp, [0., 0.3, 0.]), 3.6, "Dig", "");
            b.say("treasure", &format!("[{},{y},{}]", tp[0], tp[2]));
        }
        Kind::Sundial => { let a = g.r(0.9, 2.24); let k = 7; let mark = ((a - 0.7) / 1.74 * k as f32) as i32; let at = |n: i32| 0.7 + 1.74 * (n as f32 + 0.5) / k as f32; // sun angle each slab waits for
            b.part("needle", [0.; 3], 0.4, |m| { m.col(pale).lathe(&[(1.5, -0.5), (1.4, 0.3), (0.62, 0.35), (0.34, 11.2), (0., 12.)], 4); });
            b.cyl(0., 0., 1., -1., 12.);
            for n in 0..k { let t = at(n); let d = [-t.cos(), 0., -0.45]; let d = mul(norm(d), 6.8); let ry = d[0].atan2(d[2]); b.obb(d[0], d[2], 0.75, 1.15, ry, -1., 0.65);
                b.part(if n == mark { "slab" } else { "dull" }, d, ry, |m| { m.col(rock).at(Xf::ID.mv(0., -0.3, 0.), |m| m.bx(1.35, 0.42, 2.)); if n == mark { m.glow(acc, 0.5).at(Xf::ID.mv(0., 0.12, 0.), |m| { m.cyl(0.32, 0.32, 0.03, 12); for r in 0..8 { let a = r as f32 / 8. * TAU; m.at(Xf::ID.ry(a).mv(0.5, 0., 0.), |m| m.bx(0.2, 0.03, 0.06)); } }); } }); }
            b.hot("read", [0., 1.6, 0.], 5., "", &q(g.pick(&["Only my shadow can open it.", "I point at it once a day.", "Wait with me."])));
            b.say("hour", &at(mark).to_string());
        }
        Kind::Camp => { let p = [2.1 * face.sin(), 0., 2.1 * face.cos()];
            b.part("camp", [0.; 3], face, |m| { m.col(rock); for k in 0..9 { let a = k as f32 / 9. * TAU; m.at(Xf::ID.mv(a.cos() * 0.8, 0.05, a.sin() * 0.8), |m| m.blob(0.2, 0.16, 0.2, 6, 0.15, k)); } m.col(trunk); for k in 0..4 { let a = k as f32 * 1.57; m.beam([a.cos() * 0.55, 0.05, a.sin() * 0.55], [-a.cos() * 0.1, 0.42, -a.sin() * 0.1], 0.07, 5); }
                m.beam([-2.9, 0.28, -1.4], [-2.5, 0.28, 1.1], 0.27, 7); m.beam([2.9, 0.28, -1.4], [2.5, 0.28, 1.1], 0.27, 7);
                m.at(Xf::ID.mv(-0.6, 0., -4.4), |m| { m.col(acc).quad([-1.5, 0., -1.6], [-1.5, 0., 1.6], [0., 2.1, 1.6], [0., 2.1, -1.6]); m.quad([1.5, 0., -1.6], [1.5, 0., 1.6], [0., 2.1, 1.6], [0., 2.1, -1.6]); m.col(dark).tri([-1.5, 0., -1.55], [1.5, 0., -1.55], [0., 2.1, -1.55]); }); });
            b.part("flame", [0., 0.2, 0.], 0., |m| { m.glow(hex(0xff8a2a), 1.).lathe(&[(0.36, 0.), (0.42, 0.25), (0.16, 0.8), (0., 1.15)], 6); m.glow(hex(0xffe08a), 1.).lathe(&[(0.2, 0.), (0.24, 0.2), (0., 0.75)], 5); });
            let cloak = lerp(f1, dark, 0.35);
            b.part("traveller", p, face + PI, |m| { m.col(cloak).lathe(&[(0.66, 0.), (0.55, 0.45), (0.3, 0.95), (0.16, 1.05)], 8); m.col(hex(0xc98f6a)).at(Xf::ID.mv(0., 1.2, 0.03), |m| m.blob(0.2, 0.22, 0.2, 8, 0., 1)); m.col(trunk).at(Xf::ID.mv(0., 1.31, 0.).rx(0.12), |m| m.lathe(&[(0.5, 0.), (0.22, 0.05), (0.18, 0.28), (0., 0.3)], 9)); m.col(acc).beam([-0.55, 0., 0.3], [-0.42, 1.9, 0.12], 0.03, 5); });
            b.cyl(p[0], p[2], 0.6, -1., 1.3);
            let t = words::tale(w, i, j, s.x, s.z, &mut g); b.hot("talk", [p[0], 1.1, p[2]], 4.6, "Talk", &format!("[{}]", t.iter().map(|x| q(x)).collect::<Vec<_>>().join(",")));
            let pp = [2.7 * (face + 1.57).sin(), 0.5, 2.7 * (face + 1.57).cos()]; b.part("parcel", pp, face + 0.4, |m| { m.col(hex(0xc89a63)).bx(0.46, 0.34, 0.36); m.col(acc); m.at(Xf::ID.mv(0., -0.003, 0.), |m| { m.bx(0.07, 0.35, 0.37); m.bx(0.47, 0.35, 0.06); }); }); b.hot("errand", [pp[0], 0.75, pp[2]], 3., "Carry it for them", "");
        }
        Kind::Works => { // Water runs from a spring through gates. Each gate sends it left or right; one outfall turns a wheel, and the wheel lifts a lid.
            let deep = 2 + (g.yes(0.45)) as usize; let leaves = 1usize << deep; let goal = g.n(leaves); let mut order: Vec<usize> = (0..leaves).collect(); g.shuffle(&mut order); // the last runs cross over one another
            let wide = 30f32; let xy = |lv: usize, k: usize| -> V3 { let n = (1usize << lv) as f32; [((k as f32 + 0.5) / n - 0.5) * wide * [0.6, 0.72, 0.86, 1.][lv + 3 - deep], 2.5 - lv as f32 * 0.42, -13. + lv as f32 * 6.6] };
            let turn = |p: V3| [p[0] * face.cos() + p[2] * face.sin(), p[1], -p[0] * face.sin() + p[2] * face.cos()];
            let mut runs: Vec<(V3, V3)> = vec![([0., 2.75, -17.], xy(0, 0))]; // run 0 feeds gate 0; then two runs per gate
            for lv in 0..deep { for k in 0..1usize << lv { for side in 0..2 { let a = xy(lv, k); let last = lv + 1 == deep; let mut e = xy(lv + 1, if last { order[k * 2 + side] } else { k * 2 + side }); if last { e[1] += 0.42 * ((k * 2 + side) % 3) as f32 - 0.3; e[2] += 3.4; } runs.push((a, e)); } } }
            let stone = lerp(rock, pale, 0.5);
            for (n, (a, e)) in runs.iter().enumerate() { let d = sub(*e, *a); let ln = d[0].hypot(d[2]); let yaw = d[0].atan2(d[2]); let tilt = (-d[1]).atan2(ln); let full = len(d);
                b.part("run", turn(*a), face + yaw, |m| m.at(Xf::ID.rx(tilt), |m| { m.col(stone); m.at(Xf::ID.mv(0., -0.28, full / 2.), |m| m.bx(0.95, 0.16, full + 0.5)); for s in [-0.4f32, 0.4] { m.at(Xf::ID.mv(s, -0.12, full / 2.), |m| m.bx(0.15, 0.34, full + 0.5)); } }));
                b.part("legs", turn([0.; 3]), face, |m| { m.col(mul(stone, 0.85)); let k = (full / 4.) as usize + 1; for i in 0..k { let t = (i as f32 + 0.6) / k as f32; let p = lerp(*a, *e, t); m.at(Xf::ID.mv(p[0], -0.6, p[2]).ry(yaw), |m| m.bx(0.5, (p[1] + 0.35).max(0.3), 0.5)); } });
                b.part("stream", turn(*a), face + yaw, |m| m.at(Xf::ID.rx(tilt), |m| { m.glow(hex(0x5fa3b0), 0.12); let k = 10; for i in 0..k { let (u, v) = (i as f32 / k as f32 * full, (i + 1) as f32 / k as f32 * full); m.quad([-0.32, 0.05, u], [0.32, 0.05, u], [0.32, 0.05, v], [-0.32, 0.05, v]); } })); let _ = n; }
            b.part("spring", turn([0., 0., -18.2]), face, |m| { m.col(stone).lathe(&[(1.9, -0.6), (1.7, 2.7), (1.85, 2.95), (1.35, 2.95), (1.35, 2.6)], 14); m.glow(hex(0x5fa3b0), 0.12).at(Xf::ID.mv(0., 2.78, 0.), |m| m.lathe(&[(1.36, 0.), (0., 0.)], 14)); });
            let sp = turn([0., 0., -18.2]); b.cyl(sp[0], sp[2], 1.8, -1., 2.9);
            let mut id = 0; for lv in 0..deep { for k in 0..1usize << lv { let p = xy(lv, k); let q = turn(p);
                b.part("gate", [q[0], q[1] + 0.05, q[2]], face, |m| { m.col(trunk).at(Xf::ID.mv(0., -0.12, 0.3), |m| m.bx(0.08, 0.5, 0.95)); m.beam([0., 0.2, 0.], [0., 0.75, 0.], 0.05, 6); });
                b.part("lever", turn([p[0], 0., p[2] - 1.15]), face, |m| { m.col(hex(0x4a4652)).bx(0.3, 0.7, 0.3); m.at(Xf::ID.mv(0., 0.65, 0.), |m| { m.col(trunk).beam([0., 0., 0.], [0., 0.8, 0.], 0.045, 6); m.col(acc).at(Xf::ID.mv(0., 0.85, 0.), |m| m.blob(0.1, 0.1, 0.1, 9, 0., 1)); }); });
                let hp = turn([p[0], 1.1, p[2] - 1.15]); b.hot("gate", hp, 3.6, "Turn the gate", &id.to_string()); id += 1; } }
            let e = runs[runs.len() - leaves + goal].1; let wp = turn([e[0], 1.15, e[2] + 1.25]);
            b.part("wheel", wp, face, |m| { m.col(trunk); m.at(Xf::ID.ry(PI / 2.), |m| { m.torus(1.25, 0.07, 18, 5, 0., TAU); }); for i in 0..10 { let a = i as f32 / 10. * TAU; m.beam([0.; 3], [0., a.sin() * 1.2, a.cos() * 1.2], 0.045, 4); m.at(Xf::ID.mv(0., a.sin() * 1.22, a.cos() * 1.22).rx(-a), |m| m.bx(0.8, 0.05, 0.3)); } m.beam([-0.8, 0., 0.], [0.8, 0., 0.], 0.08, 6); });
            b.part("frame", [wp[0], 0., wp[2]], face, |m| { m.col(stone); for s in [-0.75f32, 0.75] { m.at(Xf::ID.mv(s, -0.4, 0.), |m| m.bx(0.3, 1.7, 0.6)); } });
            for (k, (_, q)) in runs[runs.len() - leaves..].iter().enumerate() { if k != goal { b.part("drain", turn([q[0], 0., q[2] + 0.9]), face, |m| { m.col(mul(stone, 0.8)).lathe(&[(1., -0.4), (0.95, 0.22), (0.75, 0.22), (0.7, -0.1), (0., -0.1)], 12); }); } }
            let v = turn([e[0], 0., e[2] + 4.2]); b.part("vault", v, face, |m| { m.col(stone); for (x, z, w, d) in [(0., -0.75, 1.9, 0.25), (0., 0.75, 1.9, 0.25), (-0.83, 0., 0.25, 1.5), (0.83, 0., 0.25, 1.5)] { m.at(Xf::ID.mv(x, -0.4, z), |m| m.bx(w, 1.2, d)); } });
            b.part("lid", [v[0], 0.8, v[2]], face, |m| { m.col(mul(stone, 1.08)).bx(2.05, 0.2, 1.9); m.col(acc).at(Xf::ID.mv(0., 0.2, 0.), |m| m.cyl(0.3, 0.3, 0.03, 14)); }); b.cyl(v[0], v[2], 1., -1., 0.9);
            let st: Vec<u32> = (0..id).map(|_| g.n(2) as u32).collect();
            b.say("works", &format!("{{\"deep\":{deep},\"goal\":{goal},\"set\":{st:?},\"vault\":[{},{}]}}", v[0], v[2]));
        }
        Kind::Ruin => { // rooms on a grid, built of the local rock, worn down from one side
            let (c, d) = (face.cos(), face.sin()); let (nx, nz) = (1 + g.n(3), 1 + g.n(2)); let u = g.r(3.6, 5.); let worn = g.r(0., TAU); let hi = g.r(2.6, 4.6); let stone = lerp(rock, pale, g.r(0.1, 0.4)); let ws = g.u();
            let at = |x: f32, z: f32| [x * c + z * d, 0., -x * d + z * c]; let (ox, oz) = (nx as f32 * u / 2., nz as f32 * u / 2.);
            let wall = |b: &mut B, a: (f32, f32), e: (f32, f32), hole: usize| { let ln = (e.0 - a.0).hypot(e.1 - a.1); let n = (ln / 0.8).round() as usize; let yaw = (e.0 - a.0).atan2(e.1 - a.1); let mut run = (0usize, 0f32);
                let hs: Vec<f32> = (0..n).map(|i| { let t = (i as f32 + 0.5) / n as f32; let (x, z) = (a.0 + (e.0 - a.0) * t, a.1 + (e.1 - a.1) * t); let k = 0.62 + 0.5 * (x * worn.cos() + z * worn.sin()) / (ox + oz) + 0.33 * noise(ws, x as f64 * 0.55 + 7., z as f64 * 0.55); (hi * k.clamp(0.06, 1.05) / 0.3).round() * 0.3 }).collect();
                let o = at(a.0, a.1); b.part("wall", o, face + yaw, |m| { m.col(stone); for (i, h) in hs.iter().enumerate() { let z = (i as f32 + 0.5) * ln / n as f32; let w = ln / n as f32 + 0.02; let door = hole == 1 && i == n / 2; let win = hole == 2 && i == n / 2 && *h > 2.2; if door { if *h > 2.6 { m.at(Xf::ID.mv(0., 2.2, z), |m| m.bx(0.55, *h - 2.2, w)); } } else if win { m.at(Xf::ID.mv(0., -1., z), |m| m.bx(0.55, 2., w)); m.at(Xf::ID.mv(0., 1.95, z), |m| m.bx(0.55, *h - 1.95, w)); } else { m.at(Xf::ID.mv(0., -1., z), |m| m.bx(0.55, *h + 1., w)); } } });
                for (i, h) in hs.iter().enumerate() { let door = hole == 1 && i == n / 2; if door { run = (i + 1, 0.); continue; } run.1 = *h; let t = (i as f32 + 0.5) / n as f32; let p = at(a.0 + (e.0 - a.0) * t, a.1 + (e.1 - a.1) * t); b.obb(p[0], p[2], 0.28, ln / n as f32 / 2., face + yaw, -1., run.1.max(0.2)); } };
            for i in 0..nx { for j in 0..=nz { if j > 0 && j < nz && g.yes(0.4) { continue; } let z = j as f32 * u - oz; let k = g.n(3); wall(&mut b, (i as f32 * u - ox, z), ((i + 1) as f32 * u - ox, z), k); } }
            for j in 0..nz { for i in 0..=nx { if i > 0 && i < nx && g.yes(0.35) { continue; } let x = i as f32 * u - ox; let k = if i == 0 && j == 0 { 1 } else { g.n(3) }; wall(&mut b, (x, j as f32 * u - oz), (x, (j + 1) as f32 * u - oz), k); } }
            if s.sub % 4 == 2 { let q = at(ox + 1.6, -oz); let r = g.r(1.9, 2.6); let th = hi * g.r(1.5, 2.6); b.part("wall", q, 0., |m| { m.col(stone); let n = 18; for i in 0..n { let a = (i as f32 + 0.5) / n as f32 * TAU; let h = ((th * (0.68 + 0.4 * (a - worn).cos() + 0.12 * noise(ws, i as f64 * 0.7, 3.))) / 0.3).round() * 0.3; if i == 4 { continue; } m.at(Xf::ID.mv(a.cos() * r, -1., a.sin() * r).ry(-a), |m| m.bx(0.5, h.max(0.3) + 1., r * TAU / n as f32 + 0.04)); } }); for i in 0..18 { if i == 4 { continue; } let a = (i as f32 + 0.5) / 18. * TAU; b.cyl(q[0] + a.cos() * r, q[2] + a.sin() * r, 0.38, -1., 1.6); } }
            b.part("rubble", [0.; 3], face, |m| { for k in 0..22 { let a = worn + PI + g.r(-1.1, 1.1); let q = g.r(0.4, 1.35) * (ox + oz) * 0.8; let z = g.r(0.12, 0.42); m.col(mul(stone, g.r(0.8, 1.1))).at(Xf::ID.mv(a.cos() * q, z * 0.2, a.sin() * q).ry(k as f32).rx(g.r(-0.4, 0.4)).rz(g.r(-0.4, 0.4)), |m| m.bx(z * 1.7, z, z * 1.2)); } });
            if g.yes(0.35) { b.offer([0.; 3], face, &gifts(&mut g, 1), stone, acc); } else if g.yes(0.6) { let q = at(ox * 0.4, oz * 0.3); b.part("chest", q, face + 0.5, |m| { m.col(trunk).bx(0.8, 0.42, 0.5); m.at(Xf::ID.mv(0., 0.42, 0.).ry(PI / 2.), |m| m.at(Xf::ID.mv(0.25, 0., 0.).rz(PI / 2.), |m| m.lathe(&[(0.25, 0.), (0.25, 0.01)], 8))); m.col(hex(0x4a4652)); for x in [-0.28, 0.28] { m.at(Xf::ID.mv(x, -0.01, 0.), |m| m.bx(0.07, 0.45, 0.52)); } }); b.hot("read", [q[0], 0.6, q[2]], 2.8, "Open the box", &crate::sites::q(&words::letter(&mut g))); }
        }
        Kind::Hum => { let a = g.r(0., TAU); let d = g.r(3., 9.); let p = [a.cos() * d, 0., a.sin() * d];
            b.part("hum", p, a, |m| { m.at(Xf::ID.mv(0., 0.02, 0.).rz(0.4), |m| { m.glow(hex(0xe8b84a), 0.2).blob(0.4, 0.5, 0.4, 10, 0., 1); m.col(dark).lathe(&[(0.42, -0.04), (0.42, 0.04)], 10); }); m.col(sand); for k in 0..5 { let a = k as f32 * 1.25; m.at(Xf::ID.mv(a.cos() * 0.6, 0., a.sin() * 0.6), |m| m.blob(0.16, 0.08, 0.16, 6, 0.1, k)); } });
            b.hot("hum", [p[0], 0.3, p[2]], 3.2, "Lift it out", "");
        }
        Kind::Geyser => { let n = 3 + g.n(3); let mut v = String::new(); for k in 0..n { let a = face + k as f32 / n as f32 * TAU; let d = if k == 0 { 0. } else { 5.5 }; let p = [a.cos() * d, 0., a.sin() * d]; let pw = g.r(17., 30.);
                b.part("vent", p, a, |m| { m.col(lerp(sand, [1.; 3], 0.3)).lathe(&[(1.9, -0.3), (1.5, 0.12), (1.0, 0.3), (0.75, 0.22), (0.7, -0.2)], 10); m.glow(World::blend(&gr, 12), 0.4).at(Xf::ID.mv(0., 0.1, 0.), |m| m.lathe(&[(0.75, 0.), (0., 0.)], 10)); });
                let _ = write!(v, "[{},{},{pw},{}],", p[0], p[2], g.r(7., 13.)); }
            b.say("vents", &format!("[{}]", v.trim_end_matches(','))); }
        Kind::Vignette => vignette(&mut b, s, &mut g, face, pale, rock, dark, acc, trunk, f1, f2, warm),
    }
    let (name, hint) = words::place(&s).unwrap_or_default();
    let t = |v: String| format!("[{}]", v.trim_end_matches(','));
    out.append(&mut b.m.v);
    format!("{{\"i\":{i},\"j\":{j},\"x\":{},\"z\":{},\"y\":{},\"r\":{},\"kind\":\"{:?}\",\"sub\":{},\"seed\":{},\"name\":{},\"hint\":{},\"parts\":{},\"hots\":{},\"solids\":{}{}}}",
        s.x, s.z, s.base, s.r, s.kind, s.sub, s.seed, q(&name), q(&hint), t(b.parts), t(b.hots), t(b.solids), b.extra)
}

#[allow(clippy::too_many_arguments)]
fn landmark(b: &mut B, s: Site, g: &mut Rng, pale: V3, rock: V3, acc: V3, trunk: V3, f1: V3, f2: V3) {
    let two = gifts(g, 2);
    match s.sub {
        0 => { let top = (g.r(30., 46.) / 0.5).floor() * 0.5; // the stair
            b.part("tower", [0.; 3], 0., |m| { m.col(pale); let k = 9; for i in 0..k { let y = top * i as f32 / k as f32; m.col(if i % 2 == 0 { pale } else { lerp(pale, rock, 0.35) }).at(Xf::ID.mv(0., y - 0.01, 0.), |m| m.lathe(&[(2.6, if i == 0 { -2. } else { 0. }), (2.6, top / k as f32)], 12)); } m.col(pale).at(Xf::ID.mv(0., top - 0.5, 0.), |m| m.lathe(&[(2.6, 0.), (3., 0.25), (3., 0.5), (0., 0.5)], 12)); });
            b.cyl(0., 0., 2.7, -2., top); helix(b, "steps", 2.6, 2.6, top, 0.5, 0.26, 0., lerp(pale, acc, 0.2), false);
            b.offer([0., top, 0.], g.r(0., 3.), &two, pale, acc); }
        9.. => { let p = monument::plan(s.seed); let cols = [pale, rock, acc, lerp(f1, pale, 0.25)]; // nobody's design
            let mut info = String::new();
            for c in &p.secs { b.part("sec", [0., c.y - if c.y == 0. { 1. } else { 0. }, 0.], 0., |m| monument::section(m, c, &cols)); let _ = write!(info, "[{},{}],", c.spin, c.y + c.h);
                let wide = match c.shape { 2 | 4 | 5 | 7 => 0., 6 => 1.05, 8 => 1.2, 3 => 0.6, _ => 1. }; if wide > 0. { if c.shape == 8 { for i in 0..5 { let t = i as f32 / 5.; b.cyl(0., 0., c.r * (1.7 - t) * 0.92, c.y - 1., c.y + (t + 0.2) * c.h); } } else if c.shape == 1 { for i in 0..c.n { let a = i as f32 / c.n as f32 * TAU; b.cyl(a.cos() * c.r * 0.85, a.sin() * c.r * 0.85, c.r * 0.12, c.y - 1., c.y + c.h); } b.cyl(0., 0., c.r, c.y + c.h * 0.85, c.y + c.h); } else { b.cyl(0., 0., c.r * wide * if c.n == 3 { 0.7 } else { 1. }, c.y - 1., c.y + c.h); } } }
            for i in 0..p.copies { let a = (i as f32 + 0.5) / p.copies as f32 * TAU; let x = [a.cos() * p.ring, 0., a.sin() * p.ring]; b.part("copy", x, 0., |m| m.at(Xf::ID.sc(0.17, 0.17, 0.17), |m| for c in &p.secs { m.at(Xf::ID.mv(0., c.y - 1., 0.), |m| monument::section(m, c, &cols)); })); b.cyl(x[0], x[2], p.secs[0].r * 0.17, -1., p.tall * 0.17); }
            let low = p.secs[0].clone();
            if p.climb { let top = ((low.h - 1.) / 0.5).floor() * 0.5; let r = low.r * 1.06; helix(b, "steps", r, 2.4, top, 0.5, 1.5 / (r + 1.2), 0., lerp(pale, acc, 0.25), false);
                let st = 1.5 / (r + 1.2); let end = (top / 0.5) * st; let half = 1.75 / (r + 1.4); let to = end + TAU - 7. * st; // open above the last steps, for headroom
                b.part("ledge", [0., top, 0.], 0., |m| { m.col(pale); let k = 16; for i in 0..k { let q = |i: usize| end - st * 0.4 + (to - end) * i as f32 / k as f32; let (u, v) = (q(i), q(i + 1)); let e = |t: f32, r: f32, y: f32| [t.cos() * r, y, t.sin() * r]; let (r0, r1) = (r - 0.4, r + 2.9); m.quad(e(u, r0, 0.), e(v, r0, 0.), e(v, r1, 0.), e(u, r1, 0.)); m.quad(e(u, r1, 0.), e(v, r1, 0.), e(v, r1, -0.35), e(u, r1, -0.35)); m.quad(e(u, r1, -0.35), e(v, r1, -0.35), e(v, r0, -0.7), e(u, r0, -0.7)); if i == 0 { m.quad(e(u, r0, 0.), e(u, r1, 0.), e(u, r1, -0.35), e(u, r0, -0.7)); } if i == k - 1 { m.quad(e(v, r0, 0.), e(v, r1, 0.), e(v, r1, -0.35), e(v, r0, -0.7)); } } });
                for k in 0..18 { let a = mix(end + half, to - half, k as f32 / 17.); b.cyl(a.cos() * (r + 1.4), a.sin() * (r + 1.4), 1.75, top - 0.4, top); }
                let a = end + half + 2.6 / (r + 1.4); b.offer([a.cos() * (r + 1.5), top, a.sin() * (r + 1.5)], -a + PI / 2., &two, pale, acc); }
            let a = -0.5f32; let e = low.r * if low.shape == 8 { 1.75 } else { 1.15 } + if p.climb { 3.4 } else { 0.8 };
            b.part("gong", [a.cos() * e, 0., a.sin() * e], -a + PI / 2., |m| { m.col(trunk); for sx in [-0.7f32, 0.7] { m.beam([sx, -0.3, 0.], [sx, 2.1, 0.], 0.07, 5); } m.beam([-0.9, 2., 0.], [0.9, 2., 0.], 0.08, 5); m.glow(acc, 0.25).at(Xf::ID.mv(0., 1.25, 0.).rx(PI / 2.), |m| { m.lathe(&[(0., 0.05), (0.2, 0.05), (0.55, 0.), (0.58, -0.08)], 14); }); });
            b.hot("strike", [a.cos() * e, 1.3, a.sin() * e], 3.6, "Strike it", "");
            b.say("secs", &format!("[{}]", info.trim_end_matches(','))); b.say("tall", &p.tall.to_string()); }
        1 => { let r = g.r(17., 25.); let ry = g.r(0., PI); // the ring
            b.part("ring", [0., r * 0.86, 0.], ry, |m| { for k in 0..20 { let a = k as f32 / 20. * TAU; m.col(if k % 2 == 0 { pale } else { lerp(rock, acc, 0.45) }).torus(r, r * 0.085, 2, 7, a, a + TAU / 20.); } });
            b.say("ring", &format!("{{\"r\":{},\"ry\":{ry}}}", r)); }
        2 => { let top = (g.r(26., 38.) / 0.5).floor() * 0.5; // the old tree
            b.part("tree", [0.; 3], 0., |m| { m.col(trunk).lathe(&[(6., -1.5), (3.6, 1.2), (2.7, 5.), (2.4, top * 0.6), (2.6, top - 0.5), (3.4, top), (0., top)], 11); for k in 0..7 { let a = k as f32 * 0.9; m.tube(&[[a.cos() * 2., 2.4, a.sin() * 2.], [a.cos() * 5.6, 0.5, a.sin() * 5.6], [a.cos() * 9.5, -0.8, a.sin() * 9.5]], &[1.2, 0.8, 0.3], 6); }
                for k in 0..9 { let a = k as f32 * 2.4; let d = if k < 6 { 11. } else { 5. }; let y = top + if k < 6 { 5.5 } else { 11. } + g.r(-1.5, 1.5); m.col(trunk).tube(&[[a.cos() * 2.6, top - 1., a.sin() * 2.6], [a.cos() * d * 0.6, top + 2.6, a.sin() * d * 0.6], [a.cos() * d, y, a.sin() * d]], &[0.9, 0.6, 0.3], 5); let q = g.r(5., 7.5); m.col(lerp(f1, f2, g.f())).at(Xf::ID.mv(a.cos() * d, y + 2., a.sin() * d), |m| m.blob(q, q * 0.62, q, 10, 0.1, k)); m.glow(acc, 0.9); for e in 0..3 { let t = a + e as f32 * 2.; m.at(Xf::ID.mv(a.cos() * d + t.cos() * q * 0.6, y - q * 0.38, a.sin() * d + t.sin() * q * 0.6), |m| m.blob(0.45, 0.55, 0.45, 7, 0., 1)); } } });
            b.cyl(0., 0., 2.6, -2., top); b.cyl(0., 0., 3.4, top - 0.6, top); helix(b, "steps", 2.5, 2.5, top, 0.5, 0.27, 1., lerp(acc, pale, 0.35), true);
            b.offer([0., top, 0.], g.r(0., 3.), &two, pale, acc); }
        3 => { let top = (g.r(22., 32.) / 0.6).floor() * 0.6; // the held island
            b.part("island", [0., top, 0.], 0., |m| { m.col(rock).lathe(&[(0., -11.), (2.4, -7.), (5.2, -3.), (8., -0.8)], 10); m.col(f1).lathe(&[(8., -0.8), (7.7, 0.), (0., 0.)], 10); for k in 0..5 { let a = k as f32 * 1.3 + 0.5; m.at(Xf::ID.mv(a.cos() * 5.4, 0., a.sin() * 5.4), |m| { m.col(trunk).cyl(0.2, 0.14, 1.8, 5); m.col(f2).at(Xf::ID.mv(0., 2.4, 0.), |m| m.blob(1.1, 1.2, 1.1, 7, 0.1, k)); }); }
                m.col(mul(rock, 0.4)); for k in 0..3 { let a = k as f32 / 3. * TAU; for c in 0..9 { let t = c as f32 / 9.; m.at(Xf::ID.mv(a.cos() * mix(5., 17., t), mix(-3., -top + 0.6, t), a.sin() * mix(5., 17., t)).ry(-a).rz(1.0).ry(if c % 2 == 0 { 0. } else { 1.5 }), |m| m.torus(0.9, 0.17, 7, 4, 0., TAU)); } } });
            b.cyl(0., 0., 7.6, top - 1., top); helix(b, "steps", 8.6, 2.3, top, 0.6, 0.255, 0., pale, true);
            b.offer([0., top, 0.], g.r(0., 3.), &two, pale, acc); }
        4 => { let ry = g.r(0., TAU); // the sleeper
            b.part("head", [0., 3.5, 0.], ry, |m| { m.col(rock).blob(8., 11., 8.5, 14, 0.035, 9); m.at(Xf::ID.mv(0., 1., 8.2).rx(-0.12), |m| { m.lathe(&[(1.7, -2.4), (1.5, -1.2), (0.7, 2.6), (0., 3.)], 6); }); m.at(Xf::ID.mv(0., 4.4, 7.), |m| m.blob(6., 1.05, 1.9, 9, 0.06, 2)); m.at(Xf::ID.mv(0., -2.6, 7.6), |m| m.blob(2.6, 0.55, 1., 8, 0.03, 3)); m.at(Xf::ID.mv(0., -3.5, 7.4), |m| m.blob(2.2, 0.6, 1., 8, 0.03, 3)); for sx in [-1f32, 1.] { m.at(Xf::ID.mv(sx * 7.9, 0.5, 0.), |m| m.blob(1., 2.4, 1.6, 8, 0.05, 4)); }
                m.col(f1).at(Xf::ID.mv(0., 7., -1.), |m| m.blob(7., 4.8, 7.2, 12, 0.08, 5)); for k in 0..6 { let a = k as f32 * 1.1; m.at(Xf::ID.mv(a.cos() * 3.6, 10.3, a.sin() * 3.6 - 1.), |m| { m.col(trunk).cyl(0.16, 0.1, 1.6, 4); m.col(f2).at(Xf::ID.mv(0., 2., 0.), |m| m.blob(0.9, 1.1, 0.9, 7, 0.1, k)); }); } });
            for sx in [-3f32, 3.] { let e = [sx * ry.cos() + 7.3 * ry.sin(), 5.7, -sx * ry.sin() + 7.3 * ry.cos()]; b.part("eye", e, ry, |m| { m.glow(hex(0xfff6df), 0.4).blob(1.35, 1.05, 0.8, 10, 0., 1); m.col(hex(0x201a26)).at(Xf::ID.mv(0., 0., 0.62), |m| m.blob(0.5, 0.6, 0.3, 9, 0., 1)); }); b.part("lid", e, ry, |m| { m.col(mul(rock, 0.92)).blob(1.5, 1.2, 1.1, 10, 0., 1); }); }
            b.cyl(0., 0., 8.2, -3., 13.5); b.hot("sleeper", [9. * ry.sin(), 4., 9. * ry.cos()], 16., "", &q(words::sleeper(g))); b.say("face", &ry.to_string()); }
        5 => { let top = g.r(24., 36.); // the lighthouse
            b.part("light", [0.; 3], 0., |m| { let k = 7; for i in 0..k { let (a, c) = (i as f32 / k as f32, (i + 1) as f32 / k as f32); m.col(if i % 2 == 0 { hex(0xf6efe2) } else { acc }).lathe(&[(mix(4., 2.3, a), a * top - if i == 0 { 1.5 } else { 0. }), (mix(4., 2.3, c), c * top)], 14); } m.col(rock).at(Xf::ID.mv(0., top, 0.), |m| m.lathe(&[(2.3, -0.4), (3.3, 0.), (3.3, 0.3), (0., 0.3)], 14)); m.col(hex(0x3a3440)); for i in 0..8 { let a = i as f32 / 8. * TAU; m.beam([a.cos() * 1.6, top + 0.3, a.sin() * 1.6], [a.cos() * 1.6, top + 3.2, a.sin() * 1.6], 0.07, 4); } m.col(acc).at(Xf::ID.mv(0., top + 3.2, 0.), |m| m.lathe(&[(2.1, 0.), (0.5, 1.5), (0.15, 2.8), (0., 2.8)], 12)); m.col(trunk).at(Xf::ID.mv(0., -0.3, 3.7), |m| m.bx(1.6, 2.9, 0.7)); });
            b.part("lamp", [0., top + 1.7, 0.], 0., |m| { m.glow(hex(0xfff0b8), 1.).blob(0.8, 1., 0.8, 9, 0., 1); });
            b.cyl(0., 0., 3.9, -2., top); b.hot("lamp", [0., 1.4, 4.2], 4.5, "Knock", ""); }
        6 => { let sh = 16f32; // the chair
            b.part("chair", [0.; 3], 0., |m| { m.col(trunk); for (x, z) in [(-6., -6.), (6., -6.), (-6., 6.), (6., 6.)] { m.at(Xf::ID.mv(x, -1., z), |m| m.bx(1.4, sh + 0.2, 1.4)); } m.at(Xf::ID.mv(0., sh - 1.2, 0.), |m| m.bx(14.5, 1.2, 14.5)); m.col(acc).at(Xf::ID.mv(0., sh - 0.05, 0.), |m| m.bx(12.5, 0.05, 12.5)); m.col(trunk); for x in [-6., 6.] { m.at(Xf::ID.mv(x, sh, -6.5), |m| m.bx(1.3, 17., 1.3)); } for y in [5., 10., 15.] { m.at(Xf::ID.mv(0., sh + y, -6.5), |m| m.bx(11., 1.9, 0.8)); } });
            for (x, z) in [(-6., -6.), (6., -6.), (-6., 6.), (6., 6.)] { b.obb(x, z, 0.7, 0.7, 0., -2., sh); } b.obb(0., 0., 7.25, 7.25, 0., sh - 1.2, sh); b.obb(0., -6.5, 6.6, 0.6, 0., sh + 5., sh + 17.);
            let n = 16; let cols = [acc, f1, f2, pale, rock]; let mut hs = vec![]; // books, stacked like stairs
            b.part("books", [0.; 3], 0., |m| for i in 0..n { let x = 21. - i as f32 * 0.9; let ry = g.r(-0.07, 0.07); let c = cols[i % 5]; hs.push((x, ry)); m.at(Xf::ID.mv(x * 0.5 + 4.2, i as f32, 0.).ry(ry), |m| { let w = x - 6.; m.col(c).bx(w, 0.14, 4.6); m.at(Xf::ID.mv(0., 0.86, 0.), |m| m.bx(w, 0.14, 4.6)); m.at(Xf::ID.mv(0., 0., -2.25), |m| m.bx(w, 1., 0.16)); m.col(hex(0xf5ecd6)).at(Xf::ID.mv(0., 0.1, 0.05), |m| m.bx(w - 0.3, 0.8, 4.2)); }); });
            for (i, (x, ry)) in hs.iter().enumerate() { b.obb(x * 0.5 + 4.2, 0., (x - 6.) * 0.5, 2.3, *ry, i as f32 - if i == 0 { 1. } else { 0. }, i as f32 + 1.); }
            b.offer([0., sh, 0.], 1.57, &two, pale, acc); }
        7 => { let ry = g.r(0., PI); // the bell
            b.part("frame", [0.; 3], ry, |m| { m.col(trunk); for sx in [-1f32, 1.] { m.beam([sx * 8.5, -1., 3.2], [sx * 6.6, 19., 0.], 0.75, 6); m.beam([sx * 8.5, -1., -3.2], [sx * 6.6, 19., 0.], 0.75, 6); m.beam([sx * 8.1, 6., 2.2], [sx * 8.1, 6., -2.2], 0.4, 5); } m.beam([-9.5, 18.6, 0.], [9.5, 18.6, 0.], 0.9, 7); m.col(acc).at(Xf::ID.mv(0., 19.3, 0.), |m| m.lathe(&[(1.4, 0.), (0., 1.8)], 6)); });
            b.part("bell", [0., 18., 0.], ry, |m| { m.col(lerp(hex(0xb98a3c), acc, 0.2)).lathe(&[(5., -11.5), (4.7, -10.8), (3.7, -8.), (3.1, -4.), (2.3, -1.6), (0.7, -0.6), (0., -0.6)], 14); m.col(mul(rock, 0.5)).lathe(&[(5.05, -11.1), (5.05, -10.7)], 14); m.beam([0., -1., 0.], [0., -12.2, 0.], 0.18, 5); m.at(Xf::ID.mv(0., -12.4, 0.), |m| m.blob(0.9, 0.9, 0.9, 8, 0., 1)); m.col(hex(0xd8c49a)).beam([0., -13., 0.], [0., -16.6, 0.], 0.07, 4); });
            for sx in [-1f32, 1.] { for z in [-3f32, 3.] { b.cyl(sx * 8.4 * ry.cos() + z * ry.sin(), -sx * 8.4 * ry.sin() + z * ry.cos(), 0.8, -1., 6.); } }
            b.hot("toll", [0., 1.8, 0.], 4.5, "Pull the rope", ""); }
        _ => { let n = 11; let mut v = String::new(); // the ribs
            b.part("spine", [0.; 3], 0., |m| { let bone = lerp(hex(0xf2ead8), pale, 0.3); m.col(bone); for i in 0..n { let t = i as f32 / (n - 1) as f32; let z = (t - 0.5) * 38.; let h = 5. + 7.5 * (PI * (0.15 + 0.75 * t)).sin(); let w = h * 0.72; m.at(Xf::ID.mv(0., h, z), |m| m.blob(0.75, 0.7, 1.2, 7, 0.08, i as u32)); for sx in [-1f32, 1.] { m.tube(&[[0., h, z], [sx * w * 0.7, h * 0.95, z], [sx * w, h * 0.55, z + 0.5], [sx * w * 0.86, h * 0.15, z + 1.], [sx * w * 0.6, -1., z + 1.2]], &[0.5, 0.5, 0.42, 0.32, 0.2], 6); } }
                m.at(Xf::ID.mv(0., 3.2, 25.), |m| { m.blob(3.4, 2.7, 5., 10, 0.05, 2); m.at(Xf::ID.mv(0., -0.9, 5.), |m| m.blob(2., 1.4, 4., 9, 0.05, 3)); m.col(mul(rock, 0.25)); for sx in [-1f32, 1.] { m.at(Xf::ID.mv(sx * 2.5, 0.6, 2.), |m| m.blob(1., 0.9, 1.1, 8, 0., 1)); } }); });
            for i in 0..n { let z = (i as f32 / (n - 1) as f32 - 0.5) * 38.; let _ = write!(v, "{z},"); }
            b.cyl(0., 25., 3.2, -1., 5.6); b.say("ribs", &format!("[{}]", v.trim_end_matches(','))); }
    }
}

#[allow(clippy::too_many_arguments)]
fn vignette(b: &mut B, s: Site, g: &mut Rng, face: f32, pale: V3, rock: V3, dark: V3, acc: V3, trunk: V3, f1: V3, f2: V3, warm: V3) {
    let iron = hex(0x35323c);
    match s.sub % 9 {
        0 => { b.part("bench", [0.; 3], face, |m| { m.col(trunk); for z in [-0.18, 0.02, 0.22] { m.at(Xf::ID.mv(0., 0.5, z), |m| m.bx(1.9, 0.06, 0.16)); } for y in [0.72, 0.92] { m.at(Xf::ID.mv(0., y, -0.32), |m| m.bx(1.9, 0.14, 0.05)); } m.col(iron); for x in [-0.8, 0.8] { m.at(Xf::ID.mv(x, -0.2, 0.02), |m| m.bx(0.07, 0.7, 0.5)); m.at(Xf::ID.mv(x, 0.4, -0.36), |m| m.bx(0.06, 0.65, 0.05)); }
                m.at(Xf::ID.mv(1.7, 0., -0.2), |m| { m.lathe(&[(0.16, -0.3), (0.13, 0.4), (0.05, 0.6), (0.045, 3.3), (0.2, 3.35)], 7); m.glow(warm, 1.).at(Xf::ID.mv(0., 3.6, 0.), |m| m.blob(0.2, 0.26, 0.2, 7, 0., 1)); m.col(iron).at(Xf::ID.mv(0., 3.85, 0.), |m| m.lathe(&[(0.3, 0.), (0., 0.2)], 7)); }); }); b.obb(0., 0., 0.95, 0.3, face, -1., 0.56); b.hot("read", [0., 0.9, 0.], 4., "", &q(words::bench(g))); }
        1 => { b.part("village", [0.; 3], face, |m| for k in 0..19 { let a = k as f32 * 2.4; let d = 0.75 + 0.8 * (k as f32).sqrt(); let (x, z) = (a.cos() * d, a.sin() * d); let (w, h) = (g.r(0.22, 0.38), g.r(0.2, 0.42)); m.at(Xf::ID.mv(x, 0., z).ry(g.r(0., 3.)), |m| { m.col(lerp(pale, [1.; 3], 0.3)).at(Xf::ID.mv(0., -0.1, 0.), |m| m.bx(w, h + 0.1, w * 1.3)); m.col(if k % 3 == 0 { acc } else { f1 }); let e = w * 0.62; let l = w * 0.75; m.quad([-e, h, -l], [-e, h, l], [0., h + w * 0.6, l], [0., h + w * 0.6, -l]); m.quad([e, h, -l], [e, h, l], [0., h + w * 0.6, l], [0., h + w * 0.6, -l]); m.glow(warm, 1.); for sx in [-1f32, 1.] { m.at(Xf::ID.mv(sx * w * 0.25, h * 0.4, w * 0.655), |m| m.bx(0.05, 0.07, 0.01)); } if k == 0 { m.col(pale).at(Xf::ID.mv(0., h, 0.), |m| { m.bx(0.13, 0.55, 0.13); m.col(acc).at(Xf::ID.mv(0., 0.55, 0.), |m| m.lathe(&[(0.12, 0.), (0., 0.3)], 4)); }); } }); }); b.hot("village", [0., 0.3, 0.], 4., "Crouch and listen", ""); }
        2 => { b.part("piano", [0.; 3], face, |m| { m.col(iron).at(Xf::ID.mv(0., -0.1, -0.35), |m| m.bx(1.6, 1.4, 0.5)); m.at(Xf::ID.mv(0., 0.68, 0.08), |m| m.bx(1.6, 0.1, 0.45)); for x in [-0.72, 0.72] { m.at(Xf::ID.mv(x, -0.1, 0.22), |m| m.bx(0.1, 0.8, 0.1)); } m.col(hex(0xfaf6ea)); for k in 0..12 { m.at(Xf::ID.mv(-0.66 + 0.12 * k as f32, 0.78, 0.14), |m| m.bx(0.108, 0.025, 0.3)); } m.col(dark); for k in [0, 1, 3, 4, 5, 7, 8, 10] { m.at(Xf::ID.mv(-0.6 + 0.12 * k as f32, 0.8, 0.07), |m| m.bx(0.06, 0.035, 0.17)); } m.col(trunk).at(Xf::ID.mv(0., -0.1, 1.), |m| m.bx(0.8, 0.6, 0.38)); m.col(f2); for k in 0..5 { m.at(Xf::ID.mv(-0.6 + 0.3 * k as f32, 1.32, -0.35), |m| m.blob(0.14, 0.1, 0.14, 6, 0.1, k)); } }); b.obb(-0.35 * face.sin(), -0.35 * face.cos(), 0.8, 0.27, face, -1., 1.3); b.hot("piano", [0.1 * face.sin(), 0.85, 0.1 * face.cos()], 3., "Play", ""); }
        3 => { let n = 2 + g.n(4); b.part("post", [0.; 3], face, |m| for k in 0..n { let x = (k as f32 - (n as f32 - 1.) / 2.) * 0.75; let c = [acc, f1, pale, f2, rock][k % 5]; let t = 0.05 * (k as f32 * 2.).sin(); m.at(Xf::ID.mv(x, 0., 0.).rz(t), |m| { m.col(trunk).at(Xf::ID.mv(0., -0.3, 0.), |m| m.bx(0.09, 1.3, 0.09)); m.col(c).at(Xf::ID.mv(0., 1., 0.), |m| { m.bx(0.32, 0.22, 0.5); m.at(Xf::ID.mv(0., 0.22, 0.).ry(PI / 2.), |m| m.at(Xf::ID.mv(-0.25, 0., 0.).rz(-PI / 2.), |m| m.lathe(&[(0.16, 0.), (0.16, 0.5)], 8))); }); m.col(acc).at(Xf::ID.mv(0.19, 1.2, 0.05), |m| m.bx(0.02, 0.24, 0.06)); }); }); for k in 0..n { let x = (k as f32 - (n as f32 - 1.) / 2.) * 0.75; b.hot("read", [x * face.cos(), 1.2, -x * face.sin()], 2.8, "Open the box", &q(&words::letter(g))); } }
        4 => { b.part("tea", [0.; 3], face, |m| { m.col(hex(0xfaf4e6)).at(Xf::ID.mv(0., 0.74, 0.), |m| m.lathe(&[(0.85, -0.22), (0.8, 0.), (0., 0.)], 12)); m.col(trunk).at(Xf::ID.mv(0., -0.2, 0.), |m| m.lathe(&[(0.4, 0.), (0.08, 0.25), (0.08, 0.95)], 7)); m.col(acc).at(Xf::ID.mv(0., 0.88, 0.), |m| { m.blob(0.16, 0.14, 0.16, 9, 0., 1); m.beam([0.13, -0.02, 0.], [0.27, 0.1, 0.], 0.025, 5); }); for k in 0..4 { let a = k as f32 * 1.57; m.col(f2).at(Xf::ID.mv(a.cos() * 0.55, 0.75, a.sin() * 0.55), |m| m.lathe(&[(0.09, 0.), (0.05, 0.01), (0.07, 0.08)], 8)); m.at(Xf::ID.mv(a.cos() * 1.4, 0., a.sin() * 1.4).ry(-a - PI / 2.), |m| { m.col(trunk); m.at(Xf::ID.mv(0., 0.42, 0.), |m| m.bx(0.45, 0.05, 0.45)); for (x, z) in [(-0.19, -0.19), (0.19, -0.19), (-0.19, 0.19), (0.19, 0.19)] { m.at(Xf::ID.mv(x, -0.2, z), |m| m.bx(0.05, 0.64, 0.05)); } m.at(Xf::ID.mv(0., 0.45, 0.21), |m| m.bx(0.45, 0.55, 0.05)); }); } }); b.cyl(0., 0., 0.8, -1., 0.75); b.hot("tea", [0., 0.9, 0.], 3.2, "Have some tea", ""); }
        5 => { b.part("rock", [0.; 3], face, |m| { m.col(rock).at(Xf::ID.mv(0., 0.9, -1.2), |m| m.blob(2.2, 2., 1.8, 10, 0.08, 4)); m.col(acc).at(Xf::ID.mv(0.1, 0., 0.42), |m| { m.bx(0.5, 0.75, 0.12); m.at(Xf::ID.mv(0., 0.75, 0.), |m| m.torus(0.22, 0.05, 6, 4, 0., PI)); m.glow(warm, 1.).at(Xf::ID.mv(0.16, 0.36, 0.08), |m| m.blob(0.035, 0.035, 0.035, 6, 0., 1)); }); m.col(pale).at(Xf::ID.mv(0.1, -0.05, 0.75), |m| m.bx(0.6, 0.08, 0.35)); m.glow(warm, 1.).at(Xf::ID.mv(0.75, 0.8, 0.4), |m| m.bx(0.2, 0.2, 0.05)); }); b.cyl(-1.2 * face.sin(), -1.2 * face.cos(), 1.7, -1., 2.7); b.hot("knock", [0.45 * face.sin(), 0.5, 0.45 * face.cos()], 3.2, "Knock on the small door", ""); }
        6 => { b.part("bath", [0.; 3], face, |m| { m.col(hex(0xfbf8f0)); m.at(Xf::ID.sc(1.5, 1., 0.8), |m| m.lathe(&[(0.4, 0.12), (0.52, 0.3), (0.6, 0.72), (0.64, 0.74), (0.54, 0.72), (0.5, 0.4)], 12)); m.glow(hex(0x8fd8e8), 0.3).at(Xf::ID.mv(0., 0.56, 0.).sc(1.5, 1., 0.8), |m| m.lathe(&[(0.54, 0.), (0., 0.)], 12)); m.col(hex(0xd8a840)); for (x, z) in [(-0.6, -0.3), (0.6, -0.3), (-0.6, 0.3), (0.6, 0.3)] { m.at(Xf::ID.mv(x, 0.08, z), |m| m.blob(0.09, 0.12, 0.09, 6, 0., 1)); } m.beam([0.85, 0.5, 0.], [0.85, 1., 0.], 0.03, 5); m.beam([0.85, 1., 0.], [0.6, 0.98, 0.], 0.03, 5); m.col(hex(0xffd23f)).at(Xf::ID.mv(-0.2, 0.62, 0.05), |m| { m.blob(0.12, 0.08, 0.09, 7, 0., 1); m.at(Xf::ID.mv(0.08, 0.12, 0.), |m| m.blob(0.06, 0.06, 0.06, 7, 0., 1)); }); }); b.obb(0., 0., 0.95, 0.5, face, -1., 0.7); b.hot("duck", [0., 0.7, 0.], 3., "Squeeze the duck", ""); }
        7 => { b.part("arcs", [0.; 3], face, |m| for k in 0..9 { let a = k as f32 * 2.4; let d = 1.2 + 1.7 * (k as f32).sqrt(); let h = g.r(1.9, 3.6); m.at(Xf::ID.mv(a.cos() * d, 0., a.sin() * d).rz(g.r(-0.15, 0.15)), |m| { m.col(iron).cyl(0.03, 0.03, h, 4); m.beam([0., 0.05, 0.], [0.1, 0., 0.], 0.03, 4); let c = [acc, f1, f2, pale][k % 4]; for q in 0..8 { let (u, v) = (q as f32 / 8. * TAU, (q + 1) as f32 / 8. * TAU); m.col(if q % 2 == 0 { c } else { lerp(c, [1.; 3], 0.5) }).tri([0., h + 0.1, 0.], [u.cos() * 1.05, h - 0.35, u.sin() * 1.05], [v.cos() * 1.05, h - 0.35, v.sin() * 1.05]); } }); }); b.hot("rainy", [0., 1.6, 0.], 4.5, "Borrow the weather these were for", ""); }
        _ => { b.part("frame", [0.; 3], face, |m| { m.col(hex(0xd8a840)); for (x, y, w, h) in [(0., 0.9, 3.6, 0.28), (0., 3.3, 3.6, 0.28)] { m.at(Xf::ID.mv(x, y, 0.), |m| m.bx(w, h, 0.18)); } for x in [-1.66, 1.66] { m.at(Xf::ID.mv(x, 0.9, 0.), |m| m.bx(0.28, 2.6, 0.18)); } m.col(trunk).beam([-1.2, -0.3, -0.1], [-0.4, 3.5, -0.05], 0.07, 5); m.beam([1.2, -0.3, -0.1], [0.4, 3.5, -0.05], 0.07, 5); m.beam([0., -0.3, -1.6], [0., 3.4, -0.1], 0.07, 5); }); b.hot("read", [0., 2.2, 0.], 6., "", &q(&format!("“{}”. Artist unknown. Still wet.", g.pick(&["Landscape with nobody in it yet", "What was here before you looked", "The view, life size", "Portrait of the wind, sitting still", "Hill, thinking"])))); }
    }
}
