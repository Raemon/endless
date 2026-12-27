//! Turns rules into pieces: a rule is given a space, cuts it up, and hands the parts to other rules, down to single blocks.
use crate::grammar::{Grammar, Custom, Num, Part, Tags, Term, Use, Vocabulary};
use crate::kit::*;
use crate::mesh::{mul, V3};
use crate::people::{Style, PAINTS};
use crate::room::Ground;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

pub const VOCABULARY: Vocabulary = Vocabulary {
    uses: &[
        // cutting a space up
        ("across", Use::Split), ("up", Use::Split), ("deep", Use::Split), ("bays", Use::Op(1)), ("rows", Use::Op(1)), ("ranks", Use::Op(1)), ("sides", Use::Op(0)), ("flanks", Use::Op(0)), ("ends", Use::Op(1)), ("corners", Use::Op(1)),
        // moving and shrinking it
        ("out", Use::Op(1)), ("in", Use::Op(1)), ("trim", Use::Op(1)), ("grow", Use::Op(1)), ("wide", Use::Op(1)), ("high", Use::Op(1)), ("top", Use::Op(1)), ("thin", Use::Op(1)), ("turned", Use::Op(0)), ("leftward", Use::Op(0)), ("rightward", Use::Op(0)), ("mirrored", Use::Op(0)), ("askew", Use::Op(1)), ("tone", Use::Op(1)), ("maybe", Use::Op(1)), ("clear", Use::Op(0)), ("soft", Use::Op(0)), ("grip", Use::Op(0)),
        // going round, and what is not there yet
        ("about", Use::Op(1)), ("fold", Use::Op(1)), ("swing", Use::Op(1)), ("after", Use::Op(0)), ("until", Use::Op(0)),
        // finding room: width, height, depth
        ("by_wall", Use::Op(3)), ("in_corner", Use::Op(3)), ("in_middle", Use::Op(3)), ("anywhere", Use::Op(3)),
        // drawing
        ("block", Use::Word(0)), ("drum", Use::Word(0)), ("brace", Use::Word(2)), ("arch", Use::Word(2)), ("ring", Use::Word(2)), ("flight", Use::Word(0)), ("roof", Use::Word(0)), ("holds", Use::Word(0)),
        // an opening in a wall, and what covers the wall but not its openings
        ("hole", Use::Word(0)), ("stain", Use::Word(0)),
        // the parts of a roof
        ("leg", Use::Word(2)), ("lift", Use::Word(1)), ("eave", Use::Word(1)), ("hip", Use::Word(1)), ("tiles", Use::Word(1)), ("steps", Use::Word(0)), ("shed", Use::Word(0)), ("dome", Use::Word(0)), ("terrace", Use::Word(0)), ("gable_steps", Use::Word(1)), ("dormers", Use::Word(1)), ("sheet", Use::Word(0)),
        // the parts of a building's plan
        ("body", Use::Word(0)), ("open_body", Use::Word(0)), ("court", Use::Word(0)), ("yard", Use::Word(0)), ("room", Use::Word(0)),
        // the parts of a town's plan
        ("street", Use::Word(0)), ("lane", Use::Word(0)), ("square", Use::Word(0)), ("plot", Use::Word(0)), ("green", Use::Word(0)), ("quay", Use::Word(0)),
        // things the page brings to life
        ("someone", Use::Word(0)), ("smoke", Use::Word(0)), ("bag", Use::Word(0)), ("prize", Use::Word(0)), ("parcel", Use::Word(0)), ("rest", Use::Word(0)), ("view", Use::Word(0)), ("flame", Use::Word(0)),
        // where something may be found, and where there is room out of doors for a puzzle
        ("find", Use::Word(0)), ("workings", Use::Word(0)),
    ],
    paints: &PAINTS,
    tags: &[
        "first", "last", "middle", "odd", // set by bays, rows and ranks
        "dry", "wooded", "cold", "wet", "stony", "rich", "poor", "old", "lived", "empty", // the place and its fate
        "harbour", "milling", "mining", "salt", "caravan", "timber", "wool", "grain", "glass", "hot", // the trade
        "boom", "fire", "flood", "siege", "plague", "rule", "quake", // what the town has been through
        "burnt", "robbed", "stained", "bricked", "raised", "heirs", // and what it did to this building
        "ground", "upper", "attic", "front", "back", "side", "party", // where on a building
        "main", "joined", "small", "indoors", "shore", "byre", "farm", "sealed", "gated", "made", "gate_side",
        "vault", "sky", "holy", "great", "dead", "ruin", "relic", "mill", "loose", "town", "marked", "hidden", "near", "far", "by_road", "apart", // what brought a place about
    ],
};

/// A box to build in. It faces a quarter turn: 0 toward +z, 1 +x, 2 -z, 3 -x. `o` is its lower corner on the left of someone looking at its back wall.
#[derive(Clone, Copy, Debug)]
pub struct Space { pub o: V3, pub q: usize, pub w: f32, pub h: f32, pub d: f32 }
const RIGHT: [[f32; 2]; 4] = [[1., 0.], [0., -1.], [-1., 0.], [0., 1.]];
const OUT: [[f32; 2]; 4] = [[0., 1.], [1., 0.], [0., -1.], [-1., 0.]];
impl Space {
    /// Over a rectangle on the ground.
    pub fn over([x0, z0, x1, z1]: [f32; 4], y: f32, h: f32, q: usize) -> Space {
        let (w, d) = if q % 2 == 0 { (x1 - x0, z1 - z0) } else { (z1 - z0, x1 - x0) };
        let o = match q { 0 => [x0, y, z0], 1 => [x0, y, z1], 2 => [x1, y, z1], _ => [x1, y, z0] };
        Space { o, q, w, h, d }
    }
    /// Over a square about a spot, `r` to either side, from height `y`.
    pub fn on(x: f32, z: f32, r: f32, y: f32, h: f32, q: usize) -> Space { Space::over([x - r, z - r, x + r, z + r], y, h, q) }
    /// How far round it is turned.
    pub fn angle(&self) -> f32 { self.q as f32 * PI / 2. }
    pub fn right(&self) -> [f32; 2] { RIGHT[self.q] }
    pub fn facing(&self) -> [f32; 2] { OUT[self.q] }
    pub fn at(&self, x: f32, y: f32, z: f32) -> V3 { let (r, f) = (RIGHT[self.q], OUT[self.q]); [self.o[0] + r[0] * x + f[0] * z, self.o[1] + y, self.o[2] + r[1] * x + f[1] * z] }
    /// A part of it: from where, and how big.
    pub fn part(&self, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32) -> Space { Space { o: self.at(x, y, z), q: self.q, w, h, d } }
    /// Its plan: least x and z, most x and z.
    pub fn rect(&self) -> [f32; 4] { let (a, b) = (self.o, self.at(self.w, 0., self.d)); [a[0].min(b[0]), a[2].min(b[2]), a[0].max(b[0]), a[2].max(b[2])] }
    /// One of its four sides, as a flat space facing out: 0 the front, 1 the right, 2 the back, 3 the left.
    pub fn side(&self, k: usize) -> Space {
        let (o, w) = match k { 0 => (self.at(0., 0., self.d), self.w), 1 => (self.at(self.w, 0., self.d), self.d), 2 => (self.at(self.w, 0., 0.), self.w), _ => (self.at(0., 0., 0.), self.d) };
        Space { o, q: (self.q + k) % 4, w, h: self.h, d: 0. }
    }
    pub fn middle(&self) -> V3 { self.at(self.w / 2., 0., self.d / 2.) }
    fn size(&self) -> [f32; 3] { [self.w, self.h, self.d] }
}

/// How the next piece will be made.
#[derive(Clone, Copy)]
pub struct Pen { pub tags: Tags, pub paint: usize, pub solid: usize, pub tone: f32, pub path: u16, pub spin: (f32, V3) }
impl Pen { fn mark(&mut self, on: bool, tag: Tags) { if on { self.tags |= tag } else { self.tags &= !tag } } }

/// A word that asks for something other than blocks, kept for whoever began the rule.
pub struct Call { pub word: &'static str, pub args: [f32; 2], pub at: Space, pub pen: Pen }

/// How far up a building still stands, over its plan.
#[derive(Clone, Copy)]
pub struct Decay { pub ruin: f32, pub seed: u32, pub mid: [f32; 2], pub half: [f32; 2], pub turn: f32, pub tall: f32 }
impl Decay {
    pub const NONE: Decay = Decay { ruin: 0., seed: 0, mid: [0.; 2], half: [1.; 2], turn: 0., tall: 1. };
    pub fn stands(&self, x: f32, z: f32) -> f32 {
        if self.ruin <= 0. { return f32::MAX; }
        let side = ((x - self.mid[0]) / self.half[0] * self.turn.cos() + (z - self.mid[1]) / self.half[1] * self.turn.sin()) * 0.5;
        let k = 1.35 - self.ruin * 1.35 + 0.75 * side * self.ruin.sqrt() + 0.45 * crate::noise::noise(self.seed, x as f64 * 0.31 + 5., z as f64 * 0.31);
        if k > 1.02 { f32::MAX } else { (self.tall * k).max(0.35) }
    }
}

/// The names of pieces, as `house/wing/roof`. A block carries the number of its name.
#[derive(Default)]
pub struct Names { pub list: Vec<String>, next: HashMap<(u16, &'static str), u16> }
impl Names {
    fn step(&mut self, from: u16, name: &'static str) -> u16 {
        if let Some(&k) = self.next.get(&(from, name)) { return k; }
        if self.list.is_empty() { self.list.push(String::new()); }
        let was = &self.list[from as usize]; let plain = name.replace('_', " ");
        let k = if was.rsplit('/').next() == Some(&plain) { from } else {
            let full = if was.is_empty() { plain } else { format!("{was}/{plain}") };
            match self.list.iter().position(|q| *q == full) { Some(k) => k as u16, None if self.list.len() < 4095 => { self.list.push(full); (self.list.len() - 1) as u16 } None => from }
        };
        self.next.insert((from, name), k); k
    }
}

pub struct Maker { pub g: &'static Grammar, pub custom: Custom, pub look: Style, pub k: Kit, pub calls: Vec<Call>, /** spaces that must stay open: least and most corners */ pub keep: Vec<[V3; 2]>, pub ground: Option<Ground>, pub decay: Decay, pub names: Names, /** blocks that come (true) or go when a puzzle is done */ pub waits: Vec<(bool, Vec<Block>)>, /** the rules being followed */ stack: Vec<usize> }

const DEEPEST: usize = 48;

impl Maker {
    pub fn new(seed: u32, custom: Custom, look: Style) -> Maker { Maker { g: crate::grammar::world(), custom, look, k: Kit::new(seed), calls: vec![], keep: vec![], ground: None, decay: Decay::NONE, names: Names::default(), waits: vec![], stack: vec![] } }
    pub fn pen(&self) -> Pen { Pen { tags: self.custom.tags, paint: 0, solid: BODY, tone: 1., path: 0, spin: (0., [0.; 3]) } }
    pub fn named(&mut self, mut pen: Pen, name: &'static str) -> Pen { pen.path = self.names.step(pen.path, name); pen }
    pub fn tagged(&self, mut pen: Pen, tags: &[&str]) -> Pen { for t in tags { pen.tags |= self.g.tag(t); } pen }
    pub fn number(&mut self, rule: &str, pen: Pen) -> f32 { self.custom.number(rule, pen.tags, &mut self.k.g) }
    pub fn word(&mut self, rule: &str, pen: Pen) -> &'static str { self.custom.word(rule, pen.tags, &mut self.k.g) }
    /// Takes the calls made since `from`.
    pub fn take(&mut self, from: usize) -> Vec<Call> { self.calls.split_off(from) }

    /// Follows a rule in a space.
    pub fn grow(&mut self, rule: &str, at: Space, pen: Pen) { self.follow(self.g.rule(rule), at, pen); }
    /// Follows a rule for what it asks for, not what it draws.
    pub fn asks(&mut self, rule: &str, at: Space, pen: Pen) -> Vec<Call> { let n = self.calls.len(); self.grow(rule, at, pen); self.take(n) }

    fn follow(&mut self, rule: usize, at: Space, mut pen: Pen) {
        if self.stack.len() > DEEPEST { return; }
        pen.path = self.names.step(pen.path, self.g.name(rule));
        let nested = self.stack.iter().filter(|r| **r == rule).count() as u32;
        let terms = self.custom.terms(rule, pen.tags | self.custom.tags, at.size(), nested, &mut self.k.g);
        self.stack.push(rule); self.all(terms, at, pen); self.stack.pop();
    }
    fn all(&mut self, terms: &'static [Term], at: Space, mut pen: Pen) {
        for t in terms { match t { Term::Paint(p) => pen.paint = *p, Term::Tag(t) => { pen.tags |= t; } _ => self.one(t, at, pen) } }
    }
    fn num(&mut self, n: &Num, at: Space, pen: Pen, whole: f32) -> f32 { self.custom.amount(n, pen.tags | self.custom.tags, at.size(), whole, &mut self.k.g) }
    fn one(&mut self, t: &'static Term, at: Space, pen: Pen) {
        match t {
            Term::Rule(r) => self.follow(*r, at, pen),
            Term::Either(r) => { let terms = self.custom.terms(*r, pen.tags | self.custom.tags, at.size(), 0, &mut self.k.g); self.all(terms, at, pen) }
            Term::Nothing => {}
            Term::Paint(_) | Term::Tag(_) => self.all(std::slice::from_ref(t), at, pen),
            Term::Group(v) => self.all(v, at, pen),
            Term::Split(word, parts) => self.split(word, parts, at, pen),
            Term::Op(word, args, inner) => self.op(word, args, inner, at, pen),
            Term::Word(word, args) => { let mut a = [0.; 2]; for (i, n) in args.iter().enumerate() { a[i] = self.num(n, at, pen, 1.); } self.word_(word, a, at, pen); }
        }
    }
    fn split(&mut self, word: &str, parts: &'static [Part], at: Space, pen: Pen) {
        let whole = match word { "across" => at.w, "up" => at.h, _ => at.d };
        let mut sizes: Vec<f32> = vec![]; let (mut fixed, mut shares) = (0., 0.);
        for p in parts { let v = self.num(&p.size, at, pen, whole).max(0.); sizes.push(v); if p.share { shares += v } else { fixed += v } }
        let squeeze = if fixed > whole { whole / fixed } else { 1. }; let left = (whole - fixed).max(0.);
        let mut from = 0.;
        for (p, v) in parts.iter().zip(sizes) {
            let size = if p.share { if shares > 0. { left * v / shares } else { 0. } } else { v * squeeze };
            if size > 0.001 || whole == 0. { self.all(&p.body, slice(at, word, from, size), pen); }
            from += size;
        }
    }
    fn repeat(&mut self, word: &str, size: f32, inner: &'static Term, at: Space, pen: Pen) {
        let (way, whole) = match word { "bays" => ("across", at.w), "rows" => ("up", at.h), _ => ("deep", at.d) };
        let n = ((whole / size.max(0.02)).round() as usize).clamp(1, 80); let each = whole / n as f32;
        for i in 0..n {
            let mut p = pen; for (on, t) in [(i == 0, "first"), (i + 1 == n, "last"), (i == n / 2, "middle"), (i % 2 == 1, "odd")] { p.mark(on, self.g.tag(t)); }
            self.one(inner, slice(at, way, i as f32 * each, each), p);
        }
    }
    fn op(&mut self, word: &str, args: &'static [Num], inner: &'static Term, at: Space, mut pen: Pen) {
        let whole = match word { "high" | "top" | "rows" => at.h, "out" | "in" | "thin" | "ranks" => at.d, _ => at.w };
        let mut a = [0f32; 3]; for (i, n) in args.iter().enumerate() { a[i] = self.num(n, at, pen, if args.len() == 3 { [at.w, at.h, at.d][i] } else { whole }); }
        let x = a[0]; let Space { w, h, d, .. } = at;
        let to = match word {
            "bays" | "rows" | "ranks" => return self.repeat(word, x, inner, at, pen),
            "sides" => { for k in 0..4 { self.one(inner, at.side(k), pen); } return; }
            "flanks" => { for k in [3, 0, 1] { self.one(inner, at.side(k), pen); } return; }
            "ends" => { for s in [at.part(0., 0., 0., x, h, d), at.part(w - x, 0., 0., x, h, d)] { self.one(inner, s, pen); } return; }
            "corners" => { for (u, v) in [(0., 0.), (w - x, 0.), (0., d - x), (w - x, d - x)] { self.one(inner, at.part(u, 0., v, x, h, x), pen); } return; }
            "maybe" => { if self.k.g.yes(x) { self.one(inner, at, pen); } return; }
            "clear" => { if self.is_clear(at) { self.keep_clear(at); self.one(inner, at, pen); } return; }
            // round the middle: `about` in pieces each about so long, `fold` in so many. The front of each piece is on the rim
            "about" | "fold" => {
                let r = w.min(d) / 2.; let n = if word == "fold" { x.floor() } else { (r * TAU / x.max(0.1)).round() }.clamp(1., 400.) as usize; let each = 2. * r * (PI / n.max(3) as f32).tan(); let front = self.g.tag("gate_side"); let c = at.middle();
                for i in 0..n { let a = i as f32 / n as f32 * TAU; let mut p = pen; p.mark((a.sin() * r).abs() < 2.1 && a.cos() > 0., front); for (on, t) in [(i == 0, "first"), (i + 1 == n, "last"), (i % 2 == 1, "odd")] { p.mark(on, self.g.tag(t)); } p.spin = (a, c); self.one(inner, at.part(w / 2. - each / 2., 0., d / 2., each, h, r), p); }
                return;
            }
            "swing" => { pen.spin.0 += x; at }
            "after" | "until" => { let n = self.k.b.len(); self.one(inner, at, pen); let b = self.k.b.split_off(n); if !b.is_empty() { self.waits.push((word == "after", b)); } return; }
            "soft" => { pen.solid = AIR; at }
            "grip" => { pen.solid = HAND; at }
            "tone" => { pen.tone *= x; at }
            "askew" => { pen.spin = (x, at.middle()); at }
            "turned" => Space { o: at.at(w, 0., d), q: (at.q + 2) % 4, ..at },
            "leftward" => Space::over(at.rect(), at.o[1], h, (at.q + 3) % 4),
            "rightward" => Space::over(at.rect(), at.o[1], h, (at.q + 1) % 4),
            "mirrored" => { self.one(inner, at, pen); self.one(inner, Space { o: at.at(w, 0., d), q: (at.q + 2) % 4, ..at }, pen); return; }
            "out" => at.part(0., 0., d, w, h, x),
            "in" => at.part(0., 0., d - x, w, h, x),
            "thin" => at.part(0., 0., (d - x) / 2., w, h, x),
            "trim" => at.part(x, x, 0., (w - 2. * x).max(0.), (h - 2. * x).max(0.), d),
            "grow" => at.part(-x, 0., -x, w + 2. * x, h, d + 2. * x),
            "wide" => at.part((w - x) / 2., 0., 0., x, h, d),
            "high" => at.part(0., 0., 0., w, x, d),
            "top" => at.part(0., h - x, 0., w, x, d),
            _ => { let Some(g) = &mut self.ground else { return }; match g.find(word, a, &mut self.k.g) { Some(s) => s, None => return } }
        };
        self.one(inner, to, pen);
    }

    fn is_clear(&self, at: Space) -> bool { let b = bounds(at); !self.keep.iter().any(|k| (0..3).all(|i| b[0][i] < k[1][i] - 0.01 && b[1][i] > k[0][i] + 0.01)) }
    pub fn keep_clear(&mut self, at: Space) { self.keep.push(bounds(at)); }

    fn word_(&mut self, word: &'static str, args: [f32; 2], at: Space, pen: Pen) {
        let r = at.w.min(at.d) / 2.; let m = at.middle();
        match word {
            "block" => self.block(at, pen),
            "drum" => for i in 0..3 { let p = Pen { solid: if i == 0 { pen.solid } else { AIR }, ..pen }; let k = self.k.g.r(0.96, 1.04); if self.brush(at, p) { let c = self.k.c; self.k.c = mul(c, k); let (a, c) = pen.spin; let (x, z) = (m[0] - c[0], m[2] - c[2]); let q = if a == 0. { [m[0], m[2]] } else { [c[0] + x * a.cos() + z * a.sin(), c[2] - x * a.sin() + z * a.cos()] }; self.k.stand(q[0], at.o[1], q[1], r * 0.866, at.h, r * 0.866).turn(0, a + i as f32 * PI / 6.); } },
            "brace" => { let r = args[1]; let (a, b) = (at.at(r, r, at.d / 2.), at.at(at.w - r, at.h - r, at.d / 2.)); let (a, b) = if args[0] < 0. { ([b[0], a[1], b[2]], [a[0], b[1], a[2]]) } else { (a, b) }; if self.brush(at, pen) { self.k.beam(a, b, r); } }
            "arch" => self.spandrels(args, at, pen),
            "ring" => self.voussoirs(args, at, pen),
            "flight" => { let n = (at.h / 0.3).ceil().max(1.) as usize; for i in 0..n { let t = i as f32 / n as f32; self.block(at.part(0., 0., 0., at.w, at.h * (t + 1. / n as f32), at.d * (1. - t)), pen); } }
            "roof" => crate::roof::small(self, at, pen),
            "holds" => { // on the front of a space: what a hand can find on any wall
                let (r, q) = (at.rect(), at.q); let z = q % 2 == 1; let (u0, u1) = if z { (r[1], r[3]) } else { (r[0], r[2]) }; let v = [r[3], r[2], r[1], r[0]][q] + if q < 2 { -0.1 } else { 0.1 }; let look = Style { proud: self.look.proud.max(0.12), ..self.look.clone() }; let decay = self.decay;
                self.k.name = pen.path as usize; self.k.stones(z, v, u0, u1, at.o[1], at.o[1] + at.h, 0.2, &look, &[], if q < 2 { 1. } else { -1. }, &|x, z| decay.stands(x, z));
            }
            _ => self.calls.push(Call { word, args, at, pen }),
        }
    }
    /// Gets the kit ready to draw something in a space. False if time has taken it.
    pub fn brush(&mut self, at: Space, pen: Pen) -> bool {
        let m = at.middle(); if self.decay.ruin > 0. && at.o[1] + at.h * 0.6 > self.decay.stands(m[0], m[2]) { return false; }
        let (mat, c, glow, how) = self.look.paint(pen.paint, pen.tags & self.g.tag("lived") != 0);
        let shade = pen.tone * self.k.g.r(0.94, 1.06);
        self.k.of(mat, mul(c, shade)).lit(glow).how(if how == BODY || pen.solid == AIR { pen.solid } else { how }); self.k.name = pen.path as usize; true
    }
    pub fn block(&mut self, at: Space, pen: Pen) {
        if at.w < 0.004 || at.h < 0.004 || at.d.abs() < 0.004 || !self.brush(at, pen) { return; }
        let (a, b) = (at.o, at.at(at.w, at.h, at.d));
        self.k.span(a, b);
        if at.w.min(at.h).min(at.d) < 0.03 || at.w.max(at.h).max(at.d) < 0.12 { let l = self.k.b.last_mut().unwrap(); if l.solid == BODY { l.solid = if l.h.iter().all(|h| *h < 0.06) { AIR } else { HAND }; } }
        if pen.spin.0 != 0. { let (a, c) = pen.spin; let l = self.k.b.last_mut().unwrap(); let (x, z) = (l.p[0] - c[0], l.p[2] - c[2]); l.p[0] = c[0] + x * a.cos() + z * a.sin(); l.p[2] = c[2] - x * a.sin() + z * a.cos(); l.ang = a; }
    }
    /// Fills what an arch leaves of the space it stands in. The curve is a half width for each height: (1 - t^p)^(1/q).
    fn spandrels(&mut self, [p, q]: [f32; 2], at: Space, pen: Pen) {
        let n = if at.w > 1.4 { 5 } else { 3 }; let h = at.h / n as f32;
        for i in 0..n { let open = curve((i as f32 + 0.5) / n as f32, p, q) * at.w / 2.; let w = at.w / 2. - open; for x in [0., at.w - w] { self.block(at.part(x, i as f32 * h, 0., w, h, at.d), pen); } }
    }
    /// The stones set round an arch.
    fn voussoirs(&mut self, [p, q]: [f32; 2], at: Space, pen: Pen) {
        let n = 5; let turn = if at.q % 2 == 0 { 2 } else { 1 }; let way = if at.q < 2 { 1. } else { -1. };
        let spot = |k: f32| { let a = PI * k; let t = a.sin().max(0.); (at.w / 2. - a.cos().signum() * curve(t, p, q) * (at.w / 2. + 0.05), t * at.h) };
        for i in 0..n {
            let ((x0, y0), (x1, y1)) = (spot(i as f32 / n as f32), spot((i + 1) as f32 / n as f32)); let len = (x1 - x0).hypot(y1 - y0); let ang = (y1 - y0).atan2(x1 - x0);
            if len < 0.03 || !self.brush(at, pen) { continue; }
            let c = at.at((x0 + x1) / 2., (y0 + y1) / 2., at.d / 2.); let thick = if i == n / 2 { 0.14 } else { 0.1 };
            let h = if turn == 2 { [len / 2. + 0.02, thick, at.d / 2.] } else { [at.d / 2., thick, len / 2. + 0.02] };
            self.k.how(if i == n / 2 { HAND } else { AIR }).round(c, h).turn(turn, ang * way);
        }
    }
}
/// Half as wide as an arch is at a height, both from 0 to 1.
fn curve(t: f32, p: f32, q: f32) -> f32 { (1. - t.powf(p)).max(0.).powf(1. / q) }
fn slice(at: Space, way: &str, from: f32, size: f32) -> Space { match way { "across" => at.part(from, 0., 0., size, at.h, at.d), "up" => at.part(0., from, 0., at.w, size, at.d), _ => at.part(0., 0., from, at.w, at.h, size) } }
fn bounds(at: Space) -> [V3; 2] { let (a, b) = (at.o, at.at(at.w, at.h, at.d)); [[a[0].min(b[0]), a[1], a[2].min(b[2])], [a[0].max(b[0]), b[1], a[2].max(b[2])]] }
