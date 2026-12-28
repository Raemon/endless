//! What walks in a haunted wood: one mesh, bone after bone, and a list of the bones, which site/writhe.js moves.
//! Its number alone says what it is: the last three figures how great it is, the rest everything else.
use crate::heads::{eye, head, Head, Kind};
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

pub struct Horror { pub mesh: Mesh, pub json: String }
pub struct Look { pub flesh: V3, pub dark: V3, pub bone: V3, pub raw: V3, pub eye: V3 }

/// What a bone does, as writhe.js names it. Limbs hang down from where they join.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Role { Trunk, Spine, Head, Jaw, Thigh, Shin, Arm, Fore, Frond }

/// `k`: which of its kind it is, or how far along a chain. `side`: left or right, or for fronds an angle.
struct Bone { parent: i32, at: V3, long: f32, role: Role, k: usize, side: f32, mesh: Mesh }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Plan { Gaunt, Crawler, Worm, Heap, Drifter, Hound }
use Plan::*;

const SIDES: [f32; 2] = [-1., 1.];
const TRUNK: usize = 0;

/* ---- What the plans have that differs. Lengths are shares of the height ---- */

struct Frame { tall: (f32, f32), hip: f32, step: V3, wide: f32, girths: [f32; 4], run: (f32, f32), name: &'static str }

impl Plan {
    fn frame(self) -> Frame {
        match self {
            Gaunt => Frame { tall: (1.5, 7.5), hip: 0.56, step: [0., 0.135, 0.012], wide: 0.066, girths: [0.95, 0.7, 1.05, 1.2], run: (5., 6.6), name: "upright" },
            Crawler => Frame { tall: (0.45, 3.4), hip: 0.62, step: [0., 0.08, -0.34], wide: 0.26, girths: [0.75, 1.25, 1., 0.7], run: (6.4, 5.4), name: "many-legged" },
            Worm => Frame { tall: (0.35, 1.7), hip: 0.4, step: [0., 0., -1.05], wide: 0.44, girths: [1.; 4], run: (4.4, 5.2), name: "limbless" },
            Heap => Frame { tall: (0.7, 3.6), hip: 0.36, step: [0., 0.3, 0.], wide: 0.5, girths: [1.15, 0.8, 0.8, 0.8], run: (3., 4.2), name: "shapeless" },
            Drifter => Frame { tall: (1.3, 5.5), hip: 0.85, step: [0., -0.13, -0.02], wide: 0.12, girths: [1., 0.75, 0.55, 0.3], run: (4.2, 5.4), name: "hanging" },
            Hound => Frame { tall: (0.7, 3.8), hip: 0.8, step: [0., 0.015, -0.3], wide: 0.17, girths: [1.08, 0.9, 0.62, 0.86], run: (6.6, 6.9), name: "stooped" },
        }
    }

    fn links(self, g: &mut Rng) -> usize { match self { Gaunt | Drifter | Hound => 3, Heap => 1, Crawler => 1 + g.n(3), Worm => 7 + g.n(5) } }
    fn is_upright(self) -> bool { matches!(self, Gaunt | Drifter) }

    fn heads(self) -> &'static [Kind] {
        use Kind::*;
        match self {
            Gaunt => &[Skull, Skull, Maw, ManyEyed, Split, Face, Face],
            Crawler => &[Maw, ManyEyed, Split, Face, Face],
            Worm => &[Maw, Maw, Split],
            Heap => &[Maw, ManyEyed, ManyEyed, Split],
            Drifter => &[Skull, Maw, ManyEyed, Face],
            Hound => &[Skull, Skull, Maw, Split],
        }
    }

    fn pairs_of_legs(self, g: &mut Rng) -> usize { match self { Gaunt => 1, Hound => 2 + g.yes(0.2) as usize, Crawler => 2 + g.n(4), _ => 0 } }
    fn pairs_of_arms(self, g: &mut Rng) -> usize {
        match self { Gaunt => 1 + g.yes(0.25) as usize, Heap => 1 + g.n(3), Drifter => g.n(3), Worm => 3 * g.yes(0.3) as usize, Crawler => g.yes(0.3) as usize, Hound => g.yes(0.15) as usize }
    }
    fn fronds(self, g: &mut Rng) -> usize {
        match self { Drifter => 5 + g.n(4), Heap => 2 + g.n(4), Worm => 4 * g.yes(0.5) as usize, Hound => g.yes(0.5) as usize * (1 + g.n(3)), _ => g.yes(0.25) as usize * (2 + g.n(3)) }
    }
}

/* ---- Making one ---- */

struct Body { g: Rng, look: Look, plan: Plan, frame: Frame, size: f32, tall: f32, wide: f32, stout: f32, stride: f32, reach: f32, top: f32, chain: Vec<usize>, bones: Vec<Bone> }

pub fn build(seed: u32) -> Horror {
    let mut b = Body::conceive(seed);
    b.string_spine();
    for i in 0..b.chain.len() { b.flesh_out(i); }
    b.grow_heads();
    b.grow_legs();
    b.grow_arms();
    b.grow_fronds();
    b.finish()
}

fn colours(g: &mut Rng) -> Look {
    let (flesh, dark) = *g.pick(&[(0xa79c92, 0x5c4c4c), (0x3a3340, 0x18141d), (0x5d2a26, 0x2a1012), (0x4a3b4a, 0x1c1420), (0x8c8a70, 0x3a3a2a), (0x3f372e, 0x1a1510), (0xc9bfb0, 0x7c5450)]);
    let k = g.r(0.75, 1.2);
    let eye = hex(*g.pick(&[0xffe2a0, 0xff5a2a, 0xd8f0ff, 0xf4f4e0, 0xb6ff8a, 0xff2a2a]));
    Look { flesh: mul(hex(flesh), k), dark: mul(hex(dark), k), bone: mul(hex(0xc8bb9c), g.r(0.6, 1.)), raw: mul(hex(0x4e1a17), g.r(0.5, 1.)), eye }
}

impl Body {
    fn conceive(seed: u32) -> Body {
        let size = (seed % 1000) as f32 / 999.;
        let mut g = Rng::new(hash(seed / 1000, 0, 0, 1201));
        let look = colours(&mut g);
        let plan = *g.pick(&[Gaunt, Gaunt, Crawler, Crawler, Worm, Heap, Drifter, Hound, Hound]);
        let frame = plan.frame();
        let tall = mix(frame.tall.0, frame.tall.1, if plan == Worm { size } else { size * size }) * g.r(0.9, 1.1);
        let wide = tall * frame.wide * if plan == Worm { 1. } else { g.r(0.75, 1.3) };
        let stout = tall * match plan { Gaunt => 0.03, Hound => 0.05, _ => 0.055 } * g.r(0.8, 1.25);
        Body { g, look, plan, frame, size, tall, wide, stout, stride: tall, reach: tall * 0.45, top: 0., chain: vec![], bones: vec![] }
    }

    fn add(&mut self, parent: usize, at: V3, long: f32, role: Role, k: usize, side: f32) -> usize {
        self.bones.push(Bone { parent: parent as i32, at, long, role, k, side, mesh: Mesh::new() });
        self.bones.len() - 1
    }

    fn is(&self, plan: Plan) -> bool { self.plan == plan }
    fn step(&self) -> V3 { mul(self.frame.step, self.tall) }
    fn hip(&self) -> f32 { self.tall * self.frame.hip }
    fn last(&self) -> usize { *self.chain.last().unwrap() }
    fn mesh(&mut self, bone: usize) -> &mut Mesh { &mut self.bones[bone].mesh }

    fn girth(&self, i: usize) -> f32 {
        if !self.is(Worm) { return self.wide * self.frame.girths[i.min(3)]; }
        let t = i as f32 / (self.chain.len() - 1) as f32;
        self.wide * mix(1., 0.24, t * t) * (1. + 0.08 * (i % 2) as f32)
    }

    fn string_spine(&mut self) {
        let hip = self.hip();
        self.add(TRUNK, [0., hip, 0.], 0., Role::Trunk, 0, 0.);
        self.bones[TRUNK].parent = -1;
        self.chain.push(TRUNK);
        for i in 1..=self.plan.links(&mut self.g) {
            let link = self.add(self.last(), self.step(), len(self.step()), Role::Spine, i, 0.);
            self.chain.push(link);
        }
    }

    /* ---- The trunk ---- */

    /// Half its width, height and depth.
    fn bulk(&self, i: usize) -> V3 {
        let (r, along) = (self.girth(i), len(self.step()));
        if self.plan.is_upright() { [r, along * 0.98, r * 0.8] } else { [r, r, (along * 0.72).max(r * 0.9)] }
    }

    fn has_ribs(&self, i: usize) -> bool {
        let is_chest = if self.plan.is_upright() { i + 2 >= self.chain.len() } else { i < 2 };
        is_chest && matches!(self.plan, Gaunt | Hound | Drifter) && unit(self.trait_("ribs")) < 0.65
    }

    /// The same for all of one body, whatever has been rolled since.
    fn trait_(&self, name: &str) -> u32 { hash((self.wide * 1e5) as u32, 0, 0, named(name)) }

    fn flesh_out(&mut self, i: usize) {
        let (at, bulk) = (self.chain[i], self.bulk(i));
        if self.has_ribs(i) { self.ribs(at, bulk); } else { self.lump(at, bulk); }
        if self.plan.is_upright() && i + 1 < self.chain.len() { self.sinew(i); }
        if unit(self.trait_("spines")) < 0.45 { self.spines(at, bulk); }
        if unit(self.trait_("sores")) < 0.5 || self.is(Heap) { self.sores(at, bulk); }
        if self.is(Worm) { let (r, c) = (bulk[0], lerp(self.look.dark, self.look.raw, 0.4)); self.mesh(at).col(c).torus(r * 0.93, r * 0.1, 12, 4, 0., TAU); }
    }

    fn lump(&mut self, at: usize, [x, y, z]: V3) {
        let (colour, seed) = (lerp(self.look.flesh, self.look.dark, 0.5 * self.g.f()), self.g.u());
        let (n, rough) = if self.is(Heap) { (16, 0.2) } else { (12, 0.1) };
        self.mesh(at).col(colour).blob(x, y, z, n, rough, seed);
    }

    /// Without it an upright body is a string of beads.
    fn sinew(&mut self, i: usize) {
        let (step, r, next, c) = (self.step(), self.girth(i), self.girth(i + 1), lerp(self.look.flesh, self.look.dark, 0.4));
        self.mesh(self.chain[i]).col(c).tube(&[[0.; 3], mul(step, 0.5), step], &[r * 0.8, r * 0.72, next * 0.8], 10);
    }

    fn ribs(&mut self, at: usize, bulk: V3) {
        let ([x, y, z], dark, bone, r) = (bulk, self.look.dark, self.look.bone, bulk[0]);
        let is_upright = self.plan.is_upright();
        self.mesh(at).col(dark).blob(x * 0.72, y * 0.85, z * 0.8, 12, 0.1, 5);
        for k in 0..8 {
            let rib: Vec<V3> = (0..=5).map(|q| on_rib(is_upright, bulk, SIDES[k % 2], ((k / 2) as f32 - 1.5) / 4., q as f32 / 5. * 2.7)).collect();
            self.mesh(at).col(bone).tube(&rib, &[r * 0.085, r * 0.09, r * 0.085, r * 0.075, r * 0.06, r * 0.02], 5);
        }
    }

    fn spines(&mut self, at: usize, [r, y, z]: V3) {
        for k in 0..3 {
            let t = (k as f32 - 1.) / 3.;
            let high = r * self.g.r(0.5, 1.5) * if self.is(Worm) { 0.6 } else { 1. };
            let (root, way) = if self.plan.is_upright() { ([0., t * y * 2., -z * 0.8], [0., 0.35, -1.]) } else { ([0., y * 0.8, t * z * 2.], [0., 1., -0.45]) };
            let (mid, tip) = (add(root, mul(norm(way), high * 0.6)), add(root, mul(norm(add(way, [0., -0.3, -0.2])), high)));
            let bone = self.look.bone;
            self.mesh(at).col(bone).tube(&[root, mid, tip], &[r * 0.13, r * 0.08, r * 0.01], 5);
        }
    }

    fn sores(&mut self, at: usize, [x, y, z]: V3) {
        for _ in 0..if self.is(Heap) { 9 } else { 2 } {
            let (a, up) = (self.g.r(0., TAU), self.g.r(-0.9, 1.2));
            let on = [a.sin() * up.cos() * x, up.sin() * y, a.cos() * up.cos() * z];
            if self.is(Heap) && self.g.yes(0.4) { let r = x * self.g.r(0.05, 0.13); eye(&mut self.bones[at].mesh, mul(on, 0.96), r, &self.look); continue; }
            let (r, raw) = (x * self.g.r(0.12, 0.28), self.look.raw);
            self.mesh(at).col(raw).at(Xf::ID.mv(on[0] * 0.92, on[1] * 0.92, on[2] * 0.92), |m| m.blob(r, r, r, 7, 0.15, 2));
        }
    }

    /* ---- Heads ---- */

    fn head_size(&mut self) -> f32 {
        let (a, b) = match self.plan { Gaunt => (0.055, 0.085), Crawler => (0.2, 0.34), Worm => (0.44, 0.46), Heap => (0.2, 0.3), Drifter => (0.11, 0.2), Hound => (0.13, 0.2) };
        self.tall * self.g.r(a, b)
    }

    /// From which bone it grows, and where.
    fn neck(&mut self) -> (usize, V3) {
        let (tall, wide, g) = (self.tall, self.wide, &mut self.g);
        match self.plan {
            Gaunt => (self.chain[3], [0., tall * 0.183, wide * 0.75]),
            Heap => (self.chain[1], [0., tall * 0.12, wide * 0.8]),
            Drifter => (TRUNK, [0., tall * 0.13, wide * 0.4]),
            Hound => (TRUNK, [0., tall * g.r(0.02, 0.22), tall * g.r(0.38, 0.55)]),
            Crawler => (TRUNK, [0., tall * g.r(-0.05, 0.2), tall * 0.34]),
            Worm => (TRUNK, [0., 0., wide * 0.95]),
        }
    }

    fn grow_heads(&mut self) {
        let kind = *self.g.pick(self.plan.heads());
        let is_horned = kind == Kind::Skull && self.g.yes(0.65);
        let n = if !self.is(Worm) && self.g.yes(0.14) { 2 + self.g.n(2) } else { 1 };
        let r = self.head_size() * if n > 1 { 0.8 } else { 1. };
        let from = self.neck();
        for k in 0..n {
            let made = head(kind, r, is_horned, &self.look, &mut self.g);
            self.set_head(from, k as f32 - (n - 1) as f32 / 2., r, k, made);
        }
    }

    fn stretch_neck(&mut self, on: usize, at: V3, off: f32, r: f32) {
        let root = [off * self.wide * 0.4, if self.plan.is_upright() { len(self.step()) * 0.3 } else { 0. }, 0.];
        let mid = add(lerp(root, at, 0.5), [0., -r * 0.12, r * 0.1]);
        let (wide, flesh) = (self.wide, self.look.flesh);
        self.mesh(on).col(flesh).tube(&[root, mid, at], &[wide * 0.5, r * 0.42, r * 0.48], 9);
    }

    /// `off`: how far to one side of the neck it is, if there are several.
    fn set_head(&mut self, (on, base): (usize, V3), off: f32, r: f32, k: usize, made: Head) {
        let at = add(base, [off * r * 2.1, -off.abs() * r * 0.7, 0.]);
        if !self.is(Worm) { self.stretch_neck(on, at, off, r); }
        let skull = self.add(on, at, r, Role::Head, k, off);
        self.bones[skull].mesh = made.skull;
        self.top = self.top.max(at[1] + r);
        if made.jaw.v.is_empty() { return; }
        let jaw = self.add(skull, [0., -r * 0.5, r * 0.05], r, Role::Jaw, k, 0.);
        self.bones[jaw].mesh = made.jaw;
    }

    /* ---- Limbs ---- */

    fn grow_legs(&mut self) {
        let pairs = self.plan.pairs_of_legs(&mut self.g);
        let long = self.hip() * match self.plan { Gaunt => 0.54, Hound => 0.62, _ => self.g.r(0.95, 1.3) };
        let back = if self.is(Hound) { -0.75 } else { -0.3 * (self.chain.len() - 1) as f32 } * self.tall;
        if pairs > 0 { self.stride = long * 2.; }
        for p in 0..pairs {
            let z = if pairs == 1 { 0. } else { mix(self.tall * 0.28, back, p as f32 / (pairs - 1) as f32) };
            for side in SIDES { self.leg([side * self.wide * 0.61, 0., z], long, p, side); }
        }
    }

    /// The page puts both lengths of a leg where they are to be, so both hang from the trunk.
    fn leg(&mut self, hip: V3, long: f32, k: usize, side: f32) {
        let (r, flesh, dark) = (self.stout, self.look.flesh, self.look.dark);
        let thigh = self.add(TRUNK, hip, long, Role::Thigh, k, side);
        limb(&mut self.bones[thigh].mesh, long, (r * 1.25, r * 0.8), (lerp(flesh, dark, 0.15), dark), &mut self.g);
        let shin = self.add(TRUNK, hip, long, Role::Shin, k, side);
        limb(&mut self.bones[shin].mesh, long, (r * 0.8, r * 0.5), (lerp(flesh, dark, 0.5), dark), &mut self.g);
        if self.is(Crawler) { let bone = self.look.bone; self.mesh(shin).col(bone).lathe(&[(0., -long * 1.12), (r * 0.45, -long * 0.9)], 5); return; }
        self.mesh(shin).at(Xf::ID.mv(0., -long * 0.97, 0.).rx(-0.9), |m| claws(m, long * 0.3, r * 0.4, 3, dark));
    }

    fn arm_length(&mut self) -> f32 {
        match self.plan { Gaunt => self.tall * self.g.r(0.27, 0.4), Heap => self.tall * self.g.r(0.45, 0.8), Drifter => self.tall * self.g.r(0.25, 0.4), Worm => self.wide * 1.2, _ => self.tall * 0.4 }
    }

    /// From which bone a pair of arms grows, and where the one on the right does.
    fn shoulder(&self, pair: usize) -> (usize, V3) {
        let r = self.girth(1);
        match self.plan {
            Gaunt => (self.chain[3 - pair.min(1)], [self.girth(3) * 1.05, len(self.step()) * 0.42 - pair as f32 * 0.1, 0.]),
            Heap => (self.chain[pair % 2], [r * 0.8, r * 0.25, r * 0.3]),
            Worm => (self.chain[1 + pair], [r * 0.8, r * 0.1, r * 0.4]),
            _ => (TRUNK, [self.wide * 0.8, self.wide * 0.1, self.wide * 0.4]),
        }
    }

    fn grow_arms(&mut self) {
        let (pairs, long) = (self.plan.pairs_of_arms(&mut self.g), self.arm_length());
        if matches!(self.plan, Gaunt | Heap) { self.reach = long * 1.55; }
        for p in 0..pairs { for side in SIDES { self.arm(p, side, long); } }
    }

    fn arm(&mut self, k: usize, side: f32, long: f32) {
        let ((on, [x, y, z]), flesh, dark) = (self.shoulder(k), self.look.flesh, self.look.dark);
        let r = self.stout.max(self.tall * 0.022) * if self.is(Heap) { 1.8 } else { 0.85 };
        let sinew = lerp(flesh, dark, 0.4);
        let (far, fingers) = (long * self.g.r(0.95, 1.25), 3 + self.g.n(3));

        let upper = self.add(on, [x * side, y, z], long, Role::Arm, k, side);
        limb(&mut self.bones[upper].mesh, long, (r * 1.1, r * 0.75), (flesh, sinew), &mut self.g);
        let fore = self.add(upper, [0., -long, 0.], far, Role::Fore, k, side);
        limb(&mut self.bones[fore].mesh, far, (r * 0.78, r * 0.55), (sinew, dark), &mut self.g);
        self.mesh(fore).at(Xf::ID.mv(0., -far, 0.), |m| claws(m, long * 0.42, r * 0.36, fingers, dark));
    }

    /* ---- What trails, or feels about ---- */

    fn grow_fronds(&mut self) {
        let n = self.plan.fronds(&mut self.g);
        for f in 0..n { self.frond((f as f32 + 0.5) / n as f32 * TAU); }
    }

    /// From which bone it grows, where, how long each of its links is, and how thick.
    fn frond_root(&mut self, a: f32) -> (usize, V3, f32, f32) {
        let (tall, wide, end, round) = (self.tall, self.wide, self.last(), [a.sin(), 0., a.cos()]);
        match self.plan {
            Drifter => (end, add(mul(round, wide * 0.4), [0., -tall * 0.02, 0.]), tall * self.g.r(0.1, 0.17), tall * 0.02),
            Heap => (TRUNK, add(mul(round, wide * 0.9), [0., -tall * 0.1, 0.]), tall * self.g.r(0.16, 0.26), tall * 0.05),
            Worm => (TRUNK, [a.sin() * wide * 0.8, a.cos() * wide * 0.8, wide * 0.7], tall * 0.3, tall * 0.05),
            Hound => (end, [0., wide * 0.2, -wide * 0.8], tall * 0.2, tall * 0.03),
            _ => (end, [a.sin() * wide * 0.7, wide * 0.3, -wide * 0.7], tall * 0.13, tall * 0.02),
        }
    }

    fn frond(&mut self, a: f32) {
        let (mut on, mut at, long, r) = self.frond_root(a);
        for k in 0..5 {
            on = self.add(on, at, long, Role::Frond, k, a);
            at = [0., -long, 0.];
            let (from, to) = (r * (1. - k as f32 * 0.17), r * (0.83 - k as f32 * 0.17));
            let colour = lerp(self.look.flesh, self.look.raw, k as f32 / 5.);
            self.mesh(on).col(colour).tube(&[[0., 0.02 * long, 0.], [0., -long * 0.5, 0.], at], &[from, (from + to) * 0.52, to], 6);
        }
        self.mesh(on).at(Xf::ID.mv(0., -long, 0.), |m| m.blob(r * 0.24, r * 0.3, r * 0.24, 6, 0.1, 1));
    }

    /* ---- Telling the page ---- */

    fn finish(mut self) -> Horror {
        let run = mix(self.frame.run.0, self.frame.run.1, self.size) * self.g.r(0.92, 1.06);
        let tall = (self.hip() + self.step()[1].max(0.) * (self.chain.len() - 1) as f32 + self.top).max(self.tall);
        let bones: Vec<String> = self.bones.iter().map(Bone::json).collect();
        let json = format!("{{\"plan\":\"{:?}\",\"name\":\"{}\",\"tall\":{tall},\"wide\":{},\"run\":{run},\"reach\":{},\"stride\":{},\"bones\":[{}]}}", self.plan, self.frame.name, self.wide, self.reach.clamp(0.7, 2.6), self.stride, bones.join(","));
        let mut mesh = Mesh::new();
        for b in self.bones { mesh.v.extend_from_slice(&b.mesh.v); }
        Horror { mesh, json }
    }
}

impl Bone {
    fn json(&self) -> String {
        let [x, y, z] = self.at;
        format!("{{\"p\":{},\"at\":[{x},{y},{z}],\"long\":{},\"role\":\"{:?}\",\"k\":{},\"s\":{},\"n\":{}}}", self.parent, self.long, self.role, self.k, self.side, self.mesh.v.len() / 7)
    }
}

/* ---- Pieces ---- */

/// A spot `a` of the way round a rib, `t` of the way along the chest.
fn on_rib(is_upright: bool, [x, y, z]: V3, side: f32, t: f32, a: f32) -> V3 {
    if is_upright { [side * a.sin() * x * 1.12, t * y * 2. - 0.12 * a * y, -a.cos() * z * 1.15] } else { [side * a.sin() * x * 1.1, a.cos() * y * 1.08, t * z * 1.9] }
}

/// A length of limb hanging from its joint, knotted at both ends and thin between.
fn limb(m: &mut Mesh, long: f32, (from, to): (f32, f32), (above, below): (V3, V3), g: &mut Rng) {
    let waist = g.r(0.45, 0.8);
    let mut last = (from * 1.05, 0.06 * long);
    for i in 1..=6 {
        let t = i as f32 / 6.;
        let next = (if i == 6 { to * 0.7 } else { mix(from, to, t) * mix(1., waist, (t * PI).sin()) * g.r(0.86, 1.14) }, -long * t);
        m.col(lerp(above, below, t * t)).lathe(&[next, last], 8);
        last = next;
    }
    m.at(Xf::ID.mv(0., -long, 0.), |m| m.blob(to * 1.02, to * 1.2, to * 1.02, 7, 0.14, 1));
    m.col(above).blob(from * 1.06, from * 1.3, from * 1.06, 8, 0.14, 2);
}

/// Spread from a wrist, pointing down and forward.
fn claws(m: &mut Mesh, long: f32, r: f32, n: usize, colour: V3) {
    m.col(colour);
    for i in 0..n {
        let a = (i as f32 / (n - 1) as f32 - 0.5) * 1.5;
        let knuckle = mul([a.sin() * 0.7, -0.75, a.cos() * 0.55], long * 0.55);
        let tip = add(knuckle, [a.sin() * long * 0.08, -long * 0.5, -long * 0.05]);
        m.tube(&[[0.; 3], knuckle, tip], &[r, r * 0.72, r * 0.08], 5);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};
    const MOST_TRIANGLES: usize = 9000;

    fn some() -> impl Iterator<Item = Horror> { (0..900u32).map(|s| build(s * 7919 * 1000 + s * 37 % 1000)) }
    fn number(json: &str, name: &str) -> f32 { json.split(&format!("\"{name}\":")).nth(1).unwrap().split([',', '}']).next().unwrap().parse().unwrap() }

    #[test] fn horrors_are_sound() {
        for h in some() {
            assert!(h.mesh.v.iter().all(|x| x.is_finite()) && !h.json.contains("NaN") && !h.json.contains("inf"), "{}", h.json);
            assert!(h.mesh.v.len() / 21 < MOST_TRIANGLES, "{} triangles", h.mesh.v.len() / 21);
            let corners: usize = h.json.split("\"n\":").skip(1).map(|t| t.split('}').next().unwrap().parse::<usize>().unwrap()).sum();
            assert_eq!(corners * 7, h.mesh.v.len());
        }
    }

    #[test] fn no_two_are_alike() {
        let mut seen = HashSet::new();
        for h in some() { assert!(seen.insert(h.mesh.v.iter().step_by(11).map(|x| (x * 1e3) as i32).collect::<Vec<_>>())); }
        assert_eq!(build(3500).mesh.v, build(3500).mesh.v);
    }

    #[test] fn they_come_in_every_shape_and_size() {
        let (mut plans, mut heights) = (HashMap::new(), vec![]);
        for h in some() { *plans.entry(h.json.split('"').nth(3).unwrap().to_string()).or_insert(0) += 1; heights.push(number(&h.json, "tall")); }
        heights.sort_by(f32::total_cmp);
        println!("{plans:?}; {} to {} m tall", heights[0], heights[899]);
        assert!(plans.len() == 6 && heights[0] < 0.8 && heights[899] > 6.);
    }
}
