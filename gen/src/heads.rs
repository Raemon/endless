//! Heads for horrors, each about its own middle and looking along z.
use crate::horrors::Look;
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Skull, Maw, ManyEyed, Split, Face }
use Kind::*;

const PITCH_BLACK: V3 = [0.004; 3];
const GULLET: V3 = [0.004, 0.001, 0.001];
const SIDES: [f32; 2] = [-1., 1.];

/// The skull with whatever is fast to it, and the lower jaw, if that moves by itself.
pub struct Head { pub skull: Mesh, pub jaw: Mesh, r: f32 }

pub fn head(kind: Kind, r: f32, is_horned: bool, look: &Look, g: &mut Rng) -> Head {
    let mut h = Head { skull: Mesh::new(), jaw: Mesh::new(), r };
    match kind {
        Skull => h.beast_skull(look, g),
        Maw => h.maw(look, g),
        ManyEyed => h.many_eyed(look, g),
        Split => h.split(look, g),
        Face => h.face(look, g),
    }
    if is_horned { h.antlers(look, g); }
    h
}

fn at(x: f32, y: f32, z: f32) -> Xf { Xf::ID.mv(x, y, z) }

/// A white with a slit in it.
pub fn eye(m: &mut Mesh, p: V3, r: f32, look: &Look) {
    m.at(at(p[0], p[1], p[2]), |m| {
        m.col(look.dark).blob(r * 1.5, r * 1.35, r * 1.2, 7, 0.1, 3);
        m.glow(look.eye, 1.).at(at(0., 0., r * 0.75), |m| m.blob(r, r, r * 0.8, 9, 0., 1));
        m.col([0.; 3]).at(at(0., 0., r * 1.5), |m| m.blob(r * 0.24, r * 0.5, r * 0.14, 5, 0., 1));
    });
}

struct Row { r: f32, long: f32, n: usize, from: f32, to: f32, inward: f32 }

/// Teeth round part of a ring that lies across z.
fn teeth(m: &mut Mesh, row: Row, bone: V3, g: &mut Rng) {
    m.col(bone);
    for i in 0..row.n {
        let (s, k) = mix(row.from, row.to, (i as f32 + 0.5) / row.n as f32).sin_cos();
        let long = row.long * g.r(0.6, 1.3);
        let (root, tip) = ([k * row.r, s * row.r, 0.], [k * (row.r - long * row.inward), s * (row.r - long * row.inward), long * (1. - row.inward * 0.6)]);
        let half = mul([-s, k, 0.], row.r * 0.9 / row.n as f32);
        m.tri(sub(root, half), add(root, half), tip);
        m.tri(add(root, half), sub(add(root, half), [0., 0., 0.01]), tip);
    }
}

impl Head {
    fn beast_skull(&mut self, look: &Look, g: &mut Rng) {
        let (r, long) = (self.r, g.r(1.3, 2.2) * self.r);
        let muzzle = [[0., -r * 0.05, r * 0.4], [0., -r * 0.2, long * 0.7], [0., -r * 0.34, long]];
        self.skull.col(look.bone).blob(r * 0.8, r * 0.78, r * 0.95, 11, 0.07, g.u());
        self.skull.tube(&muzzle, &[r * 0.62, r * 0.38, r * 0.26], 9);
        self.skull.at(at(0., -r * 0.34, long), |m| m.blob(r * 0.26, r * 0.24, r * 0.12, 7, 0.1, 1));
        for s in SIDES { self.sockets(s, long, look); self.jawbone(s, long, look, g); }
    }

    fn sockets(&mut self, s: f32, long: f32, look: &Look) {
        let r = self.r;
        self.skull.col(PITCH_BLACK).at(at(s * r * 0.5, r * 0.08, r * 0.62), |m| m.blob(r * 0.27, r * 0.25, r * 0.24, 8, 0.1, 5));
        self.skull.at(at(s * r * 0.1, -r * 0.2, long * 0.99), |m| m.blob(r * 0.07, r * 0.1, r * 0.13, 5, 0., 1));
        self.skull.glow(look.eye, 1.).at(at(s * r * 0.57, r * 0.08, r * 0.85), |m| m.blob(r * 0.055, r * 0.055, r * 0.05, 6, 0., 1));
    }

    fn jawbone(&mut self, s: f32, long: f32, look: &Look, g: &mut Rng) {
        let r = self.r;
        self.jaw.col(mul(look.bone, 0.8)).tube(&[[s * r * 0.5, 0., -r * 0.1], [s * r * 0.36, -r * 0.12, long * 0.45], [s * r * 0.12, -r * 0.1, long * 0.86]], &[r * 0.13, r * 0.1, r * 0.08], 6);
        self.jaw.col(look.bone);
        for i in 0..7 {
            let t = i as f32 / 7.;
            let (x, z) = (s * mix(r * 0.38, r * 0.12, t), mix(long * 0.35, long * 0.84, t));
            self.jaw.tri([x, -r * 0.05, z - r * 0.05], [x, -r * 0.05, z + r * 0.05], [x * 0.95, r * g.r(0.08, 0.2), z]);
        }
    }

    /// Nothing on it but a mouth.
    fn maw(&mut self, look: &Look, g: &mut Rng) {
        let r = self.r;
        self.skull.col(look.flesh).blob(r, r * 1.12, r * 0.9, 12, 0.09, g.u());
        self.skull.col(GULLET).at(at(0., -r * 0.12, r * 0.62), |m| m.blob(r * 0.56, r * 0.72, r * 0.4, 12, 0., 2));
        self.skull.col(look.raw).at(at(0., -r * 0.12, r * 0.62), |m| m.torus(r * 0.56, r * 0.12, 14, 5, 0., TAU));
        let row = Row { r: r * 0.58, long: r * 0.5, n: 9 + g.n(8), from: 0., to: TAU, inward: 0.62 };
        self.skull.at(at(0., -r * 0.12, r * 0.76), |m| teeth(m, row, look.bone, g));
    }

    fn many_eyed(&mut self, look: &Look, g: &mut Rng) {
        let r = self.r;
        self.skull.col(look.flesh).blob(r, r * 0.9, r, 12, 0.13, g.u());
        for _ in 0..5 + g.n(9) {
            let (a, up) = (g.r(-1.2, 1.2), g.r(-0.7, 0.9));
            eye(&mut self.skull, mul([a.sin() * up.cos(), up.sin() * 0.9, a.cos() * up.cos()], r * 0.9), r * g.r(0.07, 0.22), look);
        }
        self.jaw.col(look.raw).at(at(0., -r * 0.1, r * 0.3).sc(1., 0.35, 1.), |m| m.blob(r * 0.55, r * 0.55, r * 0.7, 9, 0.1, 4));
        let row = Row { r: r * 0.5, long: r * 0.3, n: 11, from: -PI, to: 0., inward: 0.1 };
        self.jaw.at(at(0., 0., r * 0.35).rx(-PI / 2.), |m| teeth(m, row, look.bone, g));
    }

    /// Opens in petals.
    fn split(&mut self, look: &Look, g: &mut Rng) {
        let (r, n) = (self.r, 3 + g.n(3));
        self.skull.col(look.flesh).blob(r * 0.62, r * 0.62, r * 0.6, 9, 0.1, 7);
        self.skull.col(GULLET).at(at(0., 0., r * 0.35), |m| m.blob(r * 0.42, r * 0.42, r * 0.35, 8, 0., 7));
        for i in 0..n { self.skull.at(Xf::ID.rz(i as f32 / n as f32 * TAU + 0.5), |m| petal(m, r, look)); }
    }

    fn face(&mut self, look: &Look, g: &mut Rng) {
        let (r, low) = (self.r, g.r(0.4, 0.6));
        self.skull.col(look.flesh).blob(r * 0.74, r * 1.1, r * 0.82, 13, 0.05, g.u());
        for s in SIDES {
            let high = g.r(0.16, 0.34);
            self.skull.col(look.dark).at(at(s * r * 0.3, r * 0.15, r * 0.62), |m| m.blob(r * 0.2, r * high, r * 0.16, 8, 0.05, 1));
            self.skull.glow(look.eye, 1.).at(at(s * r * 0.3, r * 0.12, r * 0.76), |m| m.blob(r * 0.05, r * 0.05, r * 0.05, 6, 0., 1));
        }
        let gape = g.r(0.25, 0.5);
        self.skull.col(GULLET).at(at(0., -r * low, r * 0.56), |m| m.blob(r * 0.2, r * gape, r * 0.2, 8, 0.08, 1));
        if g.yes(0.6) { self.hair(look, g); }
    }

    fn hair(&mut self, look: &Look, g: &mut Rng) {
        let r = self.r;
        self.skull.col(look.dark);
        for i in 0..26 {
            let a = i as f32 * 2.4;
            let root = [a.sin() * r * 0.6, r * g.r(0.4, 1.), a.cos() * r * 0.6 - r * 0.25];
            let (x, z) = (root[0] * 1.4, root[2] * 1.25);
            self.skull.tube(&[root, [x, r * 0.2, z], [x, -r * g.r(0.6, 2.4), z]], &[r * 0.035, r * 0.04, r * 0.006], 3);
        }
    }

    fn antlers(&mut self, look: &Look, g: &mut Rng) {
        let r = self.r;
        let (forks, long) = (1 + g.n(3), r * g.r(1.1, 2.2));
        self.skull.col(mul(look.bone, 0.75));
        for s in SIDES { branch(&mut self.skull, [s * r * 0.35, r * 0.55, -r * 0.1], [s * 0.7, 1., -0.25], long, r * 0.15, forks, g); }
    }
}

fn petal(m: &mut Mesh, r: f32, look: &Look) {
    m.col(look.flesh).tube(&[[0., r * 0.35, r * 0.1], [0., r * 0.75, r * 0.7], [0., r * 0.8, r * 1.35], [0., r * 0.55, r * 1.8]], &[r * 0.34, r * 0.36, r * 0.22, r * 0.04], 7);
    m.col(look.raw).tube(&[[0., r * 0.25, r * 0.3], [0., r * 0.58, r * 0.75], [0., r * 0.66, r * 1.3]], &[r * 0.2, r * 0.3, r * 0.12], 6);
    m.col(look.bone);
    for i in 0..10 {
        let (s, t) = (SIDES[i % 2], (i / 2) as f32 / 4.);
        let root = [s * r * mix(0.26, 0.1, t), r * mix(0.5, 0.66, t), r * mix(0.6, 1.4, t)];
        m.tri(add(root, [0., 0., -r * 0.06]), add(root, [0., 0., r * 0.06]), add(root, [-s * r * 0.05, -r * 0.24, 0.]));
    }
}

fn branch(m: &mut Mesh, from: V3, way: V3, long: f32, r: f32, forks: usize, g: &mut Rng) {
    let bend = [g.r(-0.35, 0.35), g.r(0., 0.4), g.r(-0.35, 0.35)];
    let mid = add(from, mul(norm(way), long * 0.5));
    let end = add(mid, mul(norm(add(way, bend)), long * 0.5));
    m.tube(&[from, mid, end], &[r, r * 0.8, if forks == 0 { r * 0.05 } else { r * 0.62 }], 5);
    if forks == 0 { return; }
    for (s, on) in [(-1., mid), (1., end)] {
        let way = add(norm(way), [s * g.r(0.2, 0.9), g.r(0., 0.7), g.r(-0.6, 0.6)]);
        branch(m, on, way, long * g.r(0.55, 0.85), r * 0.6, forks - 1, g);
    }
}
