//! Ways through a hill. A cave is made of hollows, and a hollow is a stone turned inside out: a solid with flat faces, cut along joints and beds as the stones are, but of nothing.
//! Whatever is inside one is not there, be it stone or ground, and its faces, seen from within, are rock like any other: `crags.rs` splits them, gives them holds and leaves some of them sheer.
//! A cave leads from the foot of a cliff to the open ground above, by crawls, chambers to be climbed out of, and galleries with a pit in the floor to be jumped or run past along a wall.
//! No pit is so deep that a fall into it kills, and every one can be climbed out of, on both sides.
use crate::crags::Stone;
use crate::mesh::{add, dot, mul, norm, sub, V3};
use crate::noise::*;
use crate::world::World;

/// How far apart caves are, more or less: there is one at most in each square of the map this wide.
pub const APART: f64 = 420.;
/// No cave goes further than this from where it is entered.
pub const FAR: f64 = 70.;
/// Nor is it entered further than this from its square.
pub const STRAYS: f64 = 105.;

const CRAWL: f32 = 1.4;
const HEADROOM: f32 = 2.2;
/// How much rock there must be over a roof, and between one room and another.
const ROOF: f32 = 1.4;
const PARTING: f32 = 0.9;
/// Rooms reach so far into each other where one leads to the next.
const INTO: f32 = 1.3;
/// How sheer a face is that is there to be climbed, and one to be run along.
const ROUGH: f32 = 0.12;
const SMOOTH: f32 = 1.;
/// Nothing stands out of it: for where there is no room to spare.
const BARE: f32 = 0.95;

/// A room among its cave's own directions, which are into the hill, up, and along it: from and to.
#[derive(Clone, Debug)]
struct Room { sides: [[f32; 2]; 3], /** how sheer it is at the low and the high end of each */ sheer: [[f32; 2]; 3], is_low: bool, /** with no roof of its own: open to the sky, or to the room it is the pit of */ is_open: bool }
/// Where one has got to: at the middle of a doorway, on its floor, and which of the four ways one faces.
#[derive(Clone, Copy)]
struct Door { at: V3, way: usize }
/// Along which direction each way goes, and whether forward or back.
fn ahead(way: usize) -> (usize, f32) { [(0, 1.), (2, 1.), (0, -1.), (2, -1.)][way % 4] }
impl Door {
    fn on(self, far: f32) -> Door { let (q, s) = ahead(self.way); let mut at = self.at; at[q] += s * far; Door { at, ..self } }
    /// A room before one: from so far to so far ahead, so wide, and from what height to what over the floor.
    fn room(self, [from, to]: [f32; 2], wide: f32, up: [f32; 2]) -> Room {
        let (q, s) = ahead(self.way); let mut sides = [[0f32; 2]; 3];
        let (a, b) = (self.at[q] + s * from, self.at[q] + s * to);
        sides[q] = [a.min(b), a.max(b)]; sides[2 - q] = [self.at[2 - q] - wide / 2., self.at[2 - q] + wide / 2.]; sides[1] = up.map(|v| self.at[1] + v);
        Room { sides, sheer: [[0.45; 2]; 3], is_low: up[1] - up[0] < HEADROOM - 0.3, is_open: false }
    }
}

pub struct Cave { /** where it is entered */ pub x: f64, pub z: f64, /** into the hill */ pub way: [f32; 2], rooms: Vec<Room>, /** its rooms in the world's directions, about the entrance; heights are the world's */ pub hollows: Vec<Stone>, /** and what stands there */ pub solids: Vec<Stone>, /** where daylight comes in */ pub mouths: Vec<V3>, /** the open ground it comes out on */ pub out: V3, pub deeds: Vec<&'static str>, /** cut by people, and square */ pub is_ruin: bool, /** the way through a cave, over its floors from one doorway to the next */ pub line: Vec<V3> }

/// The lie of the hill about an entrance.
struct Hill<'a> { w: &'a mut World, x: f64, z: f64, way: [f32; 2] }
impl Hill<'_> {
    fn spot(&self, u: f32, v: f32) -> (f64, f64) { let [c, s] = self.way; (self.x + (c * u - s * v) as f64, self.z + (s * u + c * v) as f64) }
    fn high(&mut self, u: f32, v: f32) -> f32 { let (x, z) = self.spot(u, v); self.w.point(x, z, 3.2).h }
}

/// What is dug or built on a square of the map: a cave, if it has a cliff that will do, and some clefts and ruins.
pub fn dig(w: &mut World, i: i32, j: i32) -> Vec<Cave> {
    let mut g = Rng::new(hash(w.seed, i, j, 740)); let mut all: Vec<Cave> = vec![];
    let spot = |g: &mut Rng| ((i as f64 + g.r(0.1, 0.9) as f64) * APART, (j as f64 + g.r(0.1, 0.9) as f64) * APART);
    'cave: for _ in 0..30 {
        let (x, z) = spot(&mut g);
        let Some((x, z, way)) = foot_of_cliff(w, x, z) else { continue };
        let mut hill = Hill { w, x, z, way };
        let is_ruin = g.yes(0.25);
        for _ in 0..60 { if let Some(c) = Dig::new(&mut hill, &mut g, is_ruin).through() { all.push(c); break 'cave; } }
    }
    for _ in 0..12 {
        let (x, z) = spot(&mut g);
        if all.len() > 4 || all.iter().any(|c| (c.x - x).hypot(c.z - z) < FAR + 50.) { continue; }
        all.extend(if g.yes(0.25) { ruin(w, &mut g, x, z) } else { cleave(w, &mut g, x, z) });
    }
    all
}
/// Whether a spot is somebody's, or too near water or a road to be dug up; or too low.
fn is_kept(w: &mut World, x: f64, z: f64) -> bool { let p = w.point(x, z, 3.2); p.edge < 60. || p.bank < 40. || p.h < p.level + 14. || w.path(x, z) < 45. }

/// Goes uphill from a spot until a cliff begins: where, and which way into it.
fn foot_of_cliff(w: &mut World, x: f64, z: f64) -> Option<(f64, f64, [f32; 2])> {
    let slope = |w: &mut World, x: f64, z: f64, e: f64| { let h = w.point(x, z, 3.2).h; [w.point(x + e, z, 3.2).h - h, w.point(x, z + e, 3.2).h - h].map(|v| v / e as f32) };
    let [a, b] = slope(w, x, z, 12.); let l = a.hypot(b); if l < 0.25 { return None; }
    let (a, b) = ((a / l) as f64, (b / l) as f64);
    let line: Vec<f32> = (0..70).map(|k| w.point(x + a * k as f64 * 1.5, z + b * k as f64 * 1.5, 3.2).h).collect();
    let k = (4..60).find(|k| line[*k] - line[k - 4] < 4.2 && line[k + 5] - line[*k] > 11.)?;
    let k = (k..k + 4).find(|k| line[k + 1] - line[*k] > 2.)?;
    let (x, z) = (x + a * k as f64 * 1.5, z + b * k as f64 * 1.5);
    if is_kept(w, x, z) { return None; }
    let [a, b] = slope(w, x, z, 3.); let l = a.hypot(b);
    Some((x, z, [a / l, b / l]))
}

struct Dig<'a, 'b> { hill: &'a mut Hill<'b>, g: &'a mut Rng, rooms: Vec<Room>, mouths: Vec<V3>, deeds: Vec<&'static str>, door: Door, is_ruin: bool, /** the way through it, from the floor of one doorway to the next */ line: Vec<V3> }
impl<'a, 'b> Dig<'a, 'b> {
    fn new(hill: &'a mut Hill<'b>, g: &'a mut Rng, is_ruin: bool) -> Dig<'a, 'b> { let y = hill.high(-1., 0.) + 0.1; Dig { hill, g, rooms: vec![], mouths: vec![], deeds: vec![], door: Door { at: [0., y, 0.], way: 0 }, is_ruin, line: vec![] } }

    fn through(mut self) -> Option<Cave> {
        self.enter()?;
        self.crawl()?;
        for k in 0..14 {
            let deeds = |d: &str| self.deeds.iter().filter(|q| **q == d).count();
            let (climbs, runs, crawls) = (deeds("climb"), deeds("run"), deeds("crawl"));
            if climbs > 1 && runs > 0 && crawls > 2 && self.chimney().is_some() { let seed = self.g.u(); let mut c = finished(self.hill, seed, self.is_ruin, self.rooms, self.mouths, self.deeds); let [a, b] = c.way; c.line = self.line.iter().map(|[u, y, v]| [a * u - b * v, *y, b * u + a * v]).collect(); return c.has_room_along().then_some(c); }
            let done = match (self.deeds.last(), k % 2) { (Some(&"crawl"), _) if runs == 0 && climbs > 0 => self.gallery(true), (Some(&"crawl"), _) if self.g.yes(0.3) => { let run = self.g.yes(0.6); self.gallery(run) } (Some(&"crawl"), _) => self.chamber(), _ => self.crawl() };
            done?;
        }
        None
    }

    /// Puts a room there, if there is rock enough about it.
    fn put(&mut self, r: Room, is_open: bool) -> Option<()> {
        let [u, y, v] = r.sides;
        if [u, v].iter().flatten().any(|q| q.abs() > FAR as f32 * 0.7 - 6.) { return None; }
        if !is_open {
            let n = |[a, b]: [f32; 2]| ((b - a) / 3.).ceil() as i32;
            for a in 0..=n(u) { for b in 0..=n(v) { let at = |[a, b]: [f32; 2], t: i32, n: i32| mix(a - 1., b + 1., t as f32 / n as f32); if self.hill.high(at(u, a, n(u)), at(v, b, n(v))) < y[1] + ROOF { return None; } } }
        }
        let joined = self.rooms.len().saturating_sub(2);
        if self.rooms[..joined].iter().any(|o| (0..3).all(|q| o.sides[q][0] < r.sides[q][1] + PARTING && o.sides[q][1] > r.sides[q][0] - PARTING)) { return None; }
        self.rooms.push(r); Some(())
    }

    /// From the foot of the cliff, upright, until one is well under it.
    fn enter(&mut self) -> Option<()> {
        let deep = (3..12).map(|k| k as f32).find(|u| self.hill.high(*u, 0.) > self.door.at[1] + HEADROOM + ROOF + 1.5)? + self.g.r(1., 3.);
        let wide = self.g.r(2.2, 3.);
        self.put(self.door.room([-6., deep], wide, [0., HEADROOM + 0.2]), true)?;
        self.mouths.push(self.door.on(1.).at);
        self.line.push(self.door.on(1.).at);
        self.door = self.door.on(deep); self.line.push(self.door.at);
        Some(())
    }

    /// On hands and knees, with a bend or two.
    fn crawl(&mut self) -> Option<()> {
        let wide = self.g.r(1.9, 2.4);
        for k in 0..1 + self.g.n(3) {
            let mut back = -INTO;
            if k > 0 { back = -wide * 0.7; self.door = self.door.on(-wide / 2.); self.line.push(self.door.at); self.door.way = (self.door.way + if self.g.yes(0.5) { 1 } else { 3 }) % 4; }
            let long = self.g.r(3.2, 6.5);
            let mut r = self.door.room([back, long + 0.4], wide, [0., CRAWL]); r.sheer = [[BARE; 2]; 3];
            self.put(r, false)?;
            self.door = self.door.on(long);
        }
        self.line.push(self.door.at);
        self.deeds.push("crawl");
        Some(())
    }

    /// A chamber whose way on is high up in one of its walls. It may have a window on the world.
    fn chamber(&mut self) -> Option<()> {
        let (tall, long, wide) = (self.g.r(3.2, 5.6), self.g.r(3.4, 5.), self.g.r(3.4, 5.));
        let mut r = self.door.room([-INTO, long], wide, [0., tall + self.g.r(2.5, 4.)]);
        let turn = *self.g.pick(&[0, 1, 3]); let way = (self.door.way + turn) % 4;
        let (q, s) = ahead(way); r.sheer[q][(s > 0.) as usize] = ROUGH;
        for q in [0, 2] { for e in 0..2 { if r.sheer[q][e] > ROUGH { r.sheer[q][e] = self.g.r(0.2, 0.95); } } }
        self.put(r, false)?;
        let mid = self.door.on(long / 2.);
        let window = Door { at: [mid.at[0], mid.at[1] + tall * 0.5, mid.at[2]], way: 2 };
        let half = if q == self.axis() { long / 2. } else { wide / 2. };
        let mut up = Door { at: mid.at, way }.on(half); self.line.extend([mid.at, up.on(-0.8).at]); up.at[1] += tall; self.line.push(up.on(-0.8).at);
        self.put(up.room([-INTO, 2.1], 2., [0., HEADROOM]), false)?;
        let look_out = if self.axis() == 0 { long / 2. } else { wide / 2. };
        if way != 2 && self.door.way != 0 && self.g.yes(0.7) { self.window(window.on(look_out)); }
        self.door = up.on(2.1); self.line.push(self.door.at);
        self.deeds.push("climb");
        Some(())
    }
    fn axis(&self) -> usize { ahead(self.door.way).0 }

    /// A crawl out to the face of the cliff, if that is near.
    fn window(&mut self, from: Door) {
        let Some(long) = (2..14).map(|k| k as f32).find(|far| { let d = from.on(*far); self.hill.high(d.at[0], d.at[2]) < d.at[1] - 0.5 }) else { return };
        let mut r = from.room([-INTO, long + 3.], 1.8, [0., CRAWL + 0.2]); r.is_low = true;
        let apart = self.rooms.len() - 2;
        if self.rooms[..apart].iter().any(|o| (0..3).all(|q| o.sides[q][0] < r.sides[q][1] + PARTING && o.sides[q][1] > r.sides[q][0] - PARTING)) { return; }
        self.rooms.insert(apart, r); self.mouths.push(from.on(long - 1.).at);
    }

    /// A long room with a pit across it: too wide to jump, but with a smooth wall beside it; or else to be jumped.
    fn gallery(&mut self, run: bool) -> Option<()> {
        let (before, gap, after) = (self.g.r(4.6, 5.6), if run { self.g.r(5., 6.2) } else { self.g.r(2.6, 3.1) }, self.g.r(2.6, 3.4));
        let wide = self.g.r(2.7, 3.4);
        let mut r = self.door.room([-INTO, before + gap + after], wide, [0., self.g.r(4.2, 5.4)]);
        let across = 2 - self.axis(); let side = self.g.n(2);
        r.sheer[across] = [0.5; 2]; if run { r.sheer[across][side] = SMOOTH; }
        self.put(r, false)?;
        let mut pit = self.door.room([before, before + gap], wide - 0.1, [-self.g.r(3.6, 5.), 0.4]);
        pit.sheer[self.axis()] = [ROUGH; 2]; pit.sheer[across] = [0.7; 2]; pit.is_open = true;
        self.put(pit, false)?;
        self.door = self.door.on(before + gap + after); self.line.push(self.door.at);
        self.deeds.push(if run { "run" } else { "jump" });
        Some(())
    }

    /// Up into daylight.
    fn chimney(&mut self) -> Option<()> {
        let d = self.door.on(1.1); let high = self.hill.high(d.at[0], d.at[2]); let up = high - d.at[1];
        if !(3.4..8.).contains(&up) { return None; }
        let around: Vec<f32> = [(2.5, 0.), (-2.5, 0.), (0., 2.5), (0., -2.5)].iter().map(|(a, b)| self.hill.high(d.at[0] + a, d.at[2] + b) - high).collect();
        if around.iter().any(|h| h.abs() > 1.6) { return None; }
        let mut r = self.door.room([-INTO, 2.3], 2.3, [0., up + 3.]); r.sheer = [[ROUGH; 2]; 3]; r.is_open = true;
        self.put(r, true)?;
        self.mouths.push([d.at[0], high, d.at[2]]); self.line.extend([d.at, [d.at[0], high, d.at[2]]]);
        self.deeds.push("climb");
        Some(())
    }
}

/// A flat face of a hollow: which way it looks out of it, a spot on it, and how sheer it is.
type Face = (V3, V3, f32);
fn solid(faces: &[Face], turned: &impl Fn(V3) -> V3, is_wrought: bool) -> Option<Stone> {
    let mid = mul(faces.iter().fold([0.; 3], |a, f| add(a, f.1)), 1. / faces.len() as f32);
    let planes: Vec<(V3, f32)> = faces.iter().map(|(n, p, _)| { let n = norm(*n); (turned(n), dot(n, *p)) }).collect();
    Stone::hollow(turned(mid), &planes, faces.iter().map(|f| f.2).collect(), is_wrought)
}

/// A room that people cut: square, but for what time has done to it.
fn wrought(r: &Room, turned: &impl Fn(V3) -> V3, g: &mut Rng) -> Vec<Stone> {
    let mid: V3 = r.sides.map(|s| (s[0] + s[1]) / 2.); let mut faces: Vec<Face> = vec![];
    for q in 0..3 { for (e, s) in [-1f32, 1.].into_iter().enumerate() {
        let mut n = [0f32; 3]; n[q] = s; if q != 1 { n[1] = g.r(0., 0.03); } let mut p = mid; p[q] = r.sides[q][e]; if q != 1 { p[1] = r.sides[1][0]; } faces.push((n, p, r.sheer[q][e]));
    } }
    solid(&faces, turned, true).into_iter().collect()
}

/// A room that water made: a string of hollows, one to every couple of metres, each with a floor to walk on, sides that bulge, and a roof broken off along whatever planes it broke along.
fn worn(r: &Room, turned: &impl Fn(V3) -> V3, g: &mut Rng) -> Vec<Stone> {
    let long = |q: usize| r.sides[q][1] - r.sides[q][0];
    let q = if long(0) > long(2) { 0 } else { 2 }; let c = 2 - q; // along it, and across
    let runs = r.sheer[c].iter().any(|s| *s == SMOOTH);
    let climbed = r.sheer[c].contains(&ROUGH); // up the middle of that side, which should be one hollow's
    let n = if r.is_open { 1 } else if climbed { 3 } else { (long(q) / if r.is_low { 1.7 } else { 2.3 }).round().max(1.) as usize };
    let (tall, floor, mid) = (long(1), r.sides[1][0], (r.sides[c][0] + r.sides[c][1]) / 2.);
    let mut out = vec![];
    for k in 0..n {
        let [a, b] = [k, k + 1].map(|k| mix(r.sides[q][0], r.sides[q][1], k as f32 / n as f32)); let (first, last) = (k == 0, k + 1 == n);
        let put = |along: f32, up: f32, across: f32| { let mut p = [0., up, 0.]; p[q] = along; p[c] = across; p };
        let mut faces: Vec<Face> = vec![(put(g.r(-0.03, 0.03), -1., g.r(-0.03, 0.03)), put((a + b) / 2., floor, mid), 0.5)];
        // its two ends: where it goes on, it goes a good way into the next
        for (s, end, is_end) in [(-1f32, a, first), (1., b, last)] {
            let sheer = r.sheer[q][(s > 0.) as usize]; let into = if is_end { 0. } else { 0.7 };
            if is_end && !r.is_low && !runs && !r.is_open && sheer != ROUGH { // an end wall comes to a blunt point
                let edge = mid + g.r(-0.3, 0.3) * long(c);
                for t in [-1f32, 1.] { faces.push((put(s, g.r(-0.1, 0.12), t * g.r(0.1, 0.32)), put(end, floor + 0.3 * tall, edge), sheer)); }
            } else { faces.push((put(s, g.r(-0.06, 0.1), g.r(-0.12, 0.12)), put(end + s * into, floor, mid), sheer)); }
        }
        let shift = if r.is_low { g.r(-0.12, 0.12) } else { 0. }; let high = floor + tall + if r.is_low { g.r(0., 0.45) } else { g.r(-0.3, 0.6) };
        for (e, s) in [-1f32, 1.].into_iter().enumerate() {
            let side = r.sides[c][e] + shift; let sheer = r.sheer[c][e];
            if sheer == SMOOTH { faces.push((put(0., 0., s), put((a + b) / 2., floor, side), SMOOTH)); continue; }
            let turn = |g: &mut Rng| g.r(-0.16, 0.16);
            if r.is_open { for t in [-1f32, 1.] { faces.push((put(t * g.r(0.02, 0.3), g.r(-0.12, 0.16), s), put((a + b) / 2. + t * g.r(0., 0.2) * (b - a), floor + tall * 0.5, side), sheer)); } continue; }
            if sheer == ROUGH { faces.push((put(turn(g), g.r(-0.12, 0.04), s), put((a + b) / 2., floor, side), ROUGH)); continue; } // to be climbed: it does not hang over
            let (bulge, waist) = (g.r(0.05, if r.is_low { 0.25 } else { 0.5 }), floor + tall * g.r(0.3, 0.55));
            faces.push((put(turn(g), -g.r(0.15, 0.4), s), put((a + b) / 2., waist, side + s * bulge), sheer));
            faces.push((put(turn(g), g.r(0.12, 0.4), s), put((a + b) / 2., waist, side + s * bulge), sheer));
            faces.push((put(g.r(-0.3, 0.3), 1., s * g.r(0.45, 1.1)), put((a + b) / 2., high - tall * g.r(0.05, if r.is_low { 0.12 } else { 0.25 }), mix(mid + shift, side, 0.75)), 0.5));
        }
        faces.push((put(g.r(-0.2, 0.2), 1., g.r(-0.15, 0.15)), put((a + b) / 2., high, mid + shift), 0.5));
        out.extend(solid(&faces, turned, false));
    }
    out
}

/// A cleft: the ground has parted along a joint that runs across a slope. It is a chain of hollows open to the sky, narrow at its ends, where it can be stepped over, and wide in its middle,
/// where it takes a jump or more. Its sides are rough, so whoever falls in can climb out on either.
fn cleave(w: &mut World, g: &mut Rng, x: f64, z: f64) -> Option<Cave> {
    let h = w.point(x, z, 3.2).h;
    let [a, b] = [w.point(x + 9., z, 3.2).h - h, w.point(x, z + 9., 3.2).h - h].map(|v| v / 9.); let steep = a.hypot(b);
    if !(0.16..0.75).contains(&steep) || is_kept(w, x, z) { return None; }
    let turn = b.atan2(a) + g.r(-0.35, 0.35);
    let mut hill = Hill { w, x, z, way: [turn.cos(), turn.sin()] };
    let (parts, widest, deep) = (7 + g.n(4), g.r(3.6, 7.), g.r(4., 5.6));
    let mut rooms: Vec<Room> = vec![]; let mut mouths = vec![];
    let (mut u, mut v) = (0f32, -6.5 * parts as f32 / 2.);
    for k in 0..parts {
        let long = g.r(5., 8.); let share = ((k as f32 + 0.5) / parts as f32 * std::f32::consts::PI).sin();
        let wide = 0.7 + (widest - 0.7) * share * g.r(0.75, 1.1);
        let ground: Vec<f32> = [(0., 0.), (0., long), (-wide / 2., long / 2.), (wide / 2., long / 2.)].iter().map(|(a, b)| hill.high(u + a, v + b)).collect();
        let (low, high) = ground.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h)));
        if high - low > 4.5 { return None; }
        let mut r = Room { sides: [[u - wide / 2., u + wide / 2.], [low - deep * share.max(0.3), high + 4.], [v - 0.5, v + long + 0.5]], sheer: [[ROUGH, ROUGH], [0.5, 0.5], [ROUGH, ROUGH]], is_low: false, is_open: true };
        if wide > 4.2 { r.sheer[2] = [0.3; 2]; }
        for q in [0., 0.5] { mouths.push([u, low, v + long * q]); }
        rooms.push(r); v += long; u += g.r(-1., 1.) * wide.min(2.) * 0.5;
    }
    Some(finished(&hill, g.u(), false, rooms, mouths, vec!["cleft"]))
}

/// What is left of a temple on a slope: a wall long and smooth enough to run along, a row of pillars that rises beside it, near enough to each other to be jumped up, some still with a lintel across,
/// one of those come down so low that one has to crawl, and drums of columns lying about. Walls and pillars go some way into the ground, which has shifted since.
fn ruin(w: &mut World, g: &mut Rng, x: f64, z: f64) -> Option<Cave> {
    let h = w.point(x, z, 3.2).h;
    let [a, b] = [w.point(x + 12., z, 3.2).h - h, w.point(x, z + 12., 3.2).h - h].map(|v| v / 12.);
    if a.hypot(b) > 0.42 || is_kept(w, x, z) { return None; }
    let turn = b.atan2(a); let mut hill = Hill { w, x, z, way: [turn.cos(), turn.sin()] };
    let [c, s] = hill.way; let turned = |[u, y, v]: V3| [c * u - s * v, y, s * u + c * v];
    let mut solids = vec![];
    let mut block = |hill: &mut Hill, g: &mut Rng, [u, v]: [f32; 2], [wide, long]: [f32; 2], [from, to]: [f32; 2], askew: f32, smooth: bool| {
        let y = hill.high(u, v); let mid = [u, y + (from + to) / 2., v]; let half = [wide / 2., (to - from) / 2., long / 2.];
        let mut faces: Vec<(V3, f32)> = vec![];
        for q in 0..3 { for e in [-1f32, 1.] { let mut n = [0f32; 3]; n[q] = e; for (k, n) in n.iter_mut().enumerate() { if k != q { *n = g.r(-askew, askew); } } let n = norm(n); let mut at = mid; at[q] += e * half[q]; faces.push((turned(n), dot(n, at))); } }
        for _ in 0..2 { if g.yes(0.6) { // a corner gone from the top
            let e = [if g.yes(0.5) { 1. } else { -1. }, 1., if g.yes(0.5) { 1. } else { -1. }]; let n = norm([e[0] * g.r(0.2, 1.), g.r(0.5, 1.), e[2] * g.r(0.2, 1.)]);
            let at: V3 = std::array::from_fn(|q| mid[q] + e[q] * half[q] - n[q] * g.r(0.15, 0.7)); faces.push((turned(n), dot(n, at)));
        } }
        solids.extend(Stone::built(turned(mid), &faces, smooth));
    };
    let (long, tall) = (g.r(9., 13.), g.r(3.8, 5.6));
    block(&mut hill, g, [0., 0.], [1.2, long], [-3., tall], 0.02, true);
    if g.yes(0.6) { let (more, low) = (g.r(5., 8.), tall * g.r(0.4, 0.8)); block(&mut hill, g, [0., long / 2. + 2.4 + more / 2.], [1.2, more], [-3., low], 0.03, true); }
    let (n, aside) = (4 + g.n(3), -g.r(3.6, 4.6)); let mut v = -long / 2. - g.r(0., 2.);
    let mut before: Option<f32> = None;
    for k in 0..n {
        let wide = g.r(1.2, 1.7); let up = mix(1.2, tall, k as f32 / (n - 1) as f32) + g.r(-0.15, 0.15);
        block(&mut hill, g, [aside, v], [wide, wide], [-3., up], 0.03, false);
        if let Some(from) = before.filter(|_| k > 2 && g.yes(0.5)) { block(&mut hill, g, [aside, (from + v) / 2.], [1.1, v - from + 1.], [up - 0.05, up + 0.6], 0.03, false); }
        before = Some(v); v += wide + g.r(1.9, 2.6);
    }
    // the gate, whose lintel has slipped
    let gate = v + 2.; for u in [-1.6f32, 1.6] { block(&mut hill, g, [aside + 2. + u, gate], [1., 3.2], [-3., 1.45], 0.02, false); }
    block(&mut hill, g, [aside + 2., gate], [4.6, 3.4], [1.4, 2.5], 0.03, false);
    for _ in 0..4 + g.n(4) { let at = [g.r(-9., 5.), g.r(-long, long)]; let size = g.r(0.8, 1.5); let across = size * g.r(1., 1.8); block(&mut hill, g, at, [size, across], [-0.4, size * 0.7], 0.3, false); }
    let mut all = finished(&hill, 0, true, vec![], vec![[0., h, 0.]], vec!["ruin"]); all.solids = solids; Some(all)
}

fn finished(hill: &Hill, seed: u32, is_ruin: bool, rooms: Vec<Room>, mouths: Vec<V3>, deeds: Vec<&'static str>) -> Cave {
    let [c, s] = hill.way; let turned = |[u, y, v]: V3| [c * u - s * v, y, s * u + c * v];
    let hollows = rooms.iter().enumerate().flat_map(|(k, r)| { let g = &mut Rng::new(hash(seed, k as i32, 0, 741)); if is_ruin { wrought(r, &turned, g) } else { worn(r, &turned, g) } }).collect();
    let mouths: Vec<V3> = mouths.into_iter().map(turned).collect();
    Cave { x: hill.x, z: hill.z, way: hill.way, rooms, hollows, solids: vec![], out: *mouths.last().unwrap(), mouths, deeds, is_ruin, line: vec![] }
}

impl Cave {
    /// Whether somebody bent low fits all along the way through.
    fn has_room_along(&self) -> bool {
        const LOW: f32 = 0.3; const HIGH: f32 = 1.24; const WIDE: f32 = 0.42;
        self.line.windows(2).all(|p| { let far = sub(p[1], p[0]); let n = (dot(far, far).sqrt() / 0.25).ceil() as i32; (0..=n).all(|k| { let at = add(p[0], mul(far, k as f32 / n.max(1) as f32));
            [(0., 0.), (WIDE, 0.), (-WIDE, 0.), (0., WIDE), (0., -WIDE)].iter().all(|(a, b)| [LOW, HIGH].iter().all(|up| { let q = add(at, [*a, *up, *b]); self.hollows.iter().any(|h| h.out(q, 0.) < 0.) }))
        }) })
    }
    /// What light there is at a spot in it, from 0 to 1: `p` is from its entrance.
    pub fn light(&self, p: V3) -> f32 { self.mouths.iter().map(|m| { let d = (p[0] - m[0]).hypot(p[1] - m[1]).hypot(p[2] - m[2]); (-(d - 1.5).max(0.) / 3.6).exp() }).fold(0., f32::max) }
    /// Its rooms in order, for whoever wants to look at one or tell how it goes: the middle of the floor and how large.
    pub fn plan(&self) -> Vec<(V3, V3)> { let [c, s] = self.way; self.rooms.iter().map(|r| { let [u, y, v] = r.sides; let (a, b) = ((u[0] + u[1]) / 2., (v[0] + v[1]) / 2.); ([c * a - s * b, y[0], s * a + c * b], [u[1] - u[0], y[1] - y[0], v[1] - v[0]]) }).collect() }
}
