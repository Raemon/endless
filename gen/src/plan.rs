//! The plan of a building: which pieces it is made of, which walls they share, and the doors and stairs that join its rooms.
use crate::grow::{Maker, Pen, Space};
use crate::roof::Shape;
use crate::room::{meets, Ground, Rect, Spot};

/// Part of a building under one roof. An open one is a porch or a gallery: a roof on posts.
pub struct Body { pub r: Rect, pub floors: usize, pub pen: Pen, pub open: bool, pub cells: Vec<Rect>, pub shape: Shape, /** whether the roof is somewhere to stand, with stairs to it */ pub lookout: bool, rank: (usize, usize) }
pub struct Yard { pub r: Rect, pub pen: Pen }
/// Somewhere a person can be. The first of a plan's places is out of doors.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Place { Outside, Yard(usize), Porch(usize), Room { body: usize, cell: usize, f: usize } }
/// A way through a wall that runs along side `q` of something: its middle and half its width, along x or z, and a spot to stand on each side.
#[derive(Clone, Copy)]
pub struct Door { pub a: usize, pub b: usize, pub body: Option<usize>, pub cell: Option<usize>, pub q: usize, pub line: f32, pub u: f32, pub half: f32, pub f: usize, pub pa: Spot, pub pb: Spot, /** shut until the building's first secret is done, or its second */ pub gate: Option<usize> }
pub struct Stair { pub from: usize, pub to: usize, pub f: usize, /** each tread: where, and how high */ pub treads: Vec<(Rect, f32)>, pub holes: Vec<Rect>, pub foot: Spot, pub exit: Spot, /** the way up, with how high each turn is */ pub turns: Vec<[f32; 3]>, pub clear: [Rect; 3] }
/// Part of a building that is shut off.
#[derive(Clone)]
pub struct Seal { pub door: usize, /** where one stands before the door */ pub from: usize, /** every place that can only be come to through it, the nearest first */ pub behind: Vec<usize>, /** the one furthest in */ pub far: usize, /** another door, that opens from inside */ pub back: Option<usize> }
/// What a plan must allow for: something shut off, and whether there is room out of doors to work at opening it.
#[derive(Clone, Copy)]
pub struct Hide { pub bench: bool, pub back: bool }
/// A stretch of one side of a body on one floor: from where to where, the body beyond it, and whether the wall there is this one's.
#[derive(Clone, Copy)]
pub struct Stretch { pub lo: f32, pub hi: f32, pub to: Option<usize>, pub mine: bool }

pub struct Plan { pub bodies: Vec<Body>, pub yards: Vec<Yard>, pub y: Vec<f32>, pub thick: f32, pub places: Vec<Place>, pub doors: Vec<Door>, pub stairs: Vec<Stair>, /** for each floor, what doors and stairs may not cover */ pub busy: Vec<Vec<Rect>>, reached: Vec<usize>, face: usize, closed: [bool; 4], /** no more doors than it takes */ tight: bool, pub seal: Option<Seal> }

pub const PARTITION: f32 = 0.2;
const DOOR: f32 = 0.52;

/// Where side q of a rectangle lies, and how far it runs.
pub fn line(r: &Rect, q: usize) -> f32 { [r[3], r[2], r[1], r[0]][q] }
pub fn run(r: &Rect, q: usize) -> (f32, f32) { if q % 2 == 0 { (r[0], r[2]) } else { (r[1], r[3]) } }
fn outward(q: usize) -> f32 { if q < 2 { 1. } else { -1. } }
/// A rectangle from u0 to u1 along side q, and from `a` to `b` outward from a line.
pub fn strip(q: usize, l: f32, u0: f32, u1: f32, a: f32, b: f32) -> Rect { let o = outward(q); let (v0, v1) = ((l + o * a).min(l + o * b), (l + o * a).max(l + o * b)); if q % 2 == 0 { [u0, v0, u1, v1] } else { [v0, u0, v1, u1] } }
fn spot(q: usize, l: f32, u: f32, out: f32) -> Spot { let v = l + outward(q) * out; if q % 2 == 0 { [u, v] } else { [v, u] } }
/// Which side of `a` touches `b`, and along what stretch.
pub fn border(a: &Rect, b: &Rect) -> Option<(usize, f32, f32)> {
    (0..4).find_map(|q| { let ((a0, a1), (b0, b1)) = (run(a, q), run(b, q)); let (lo, hi) = (a0.max(b0), a1.min(b1)); ((line(a, q) - line(b, (q + 2) % 4)).abs() < 0.02 && hi - lo > 0.05).then_some((q, lo, hi)) })
}

impl Plan {
    /// Asks the rules what stands where in a plot.
    pub fn new(m: &mut Maker, rule: &str, plot: Rect, face: usize, closed: [bool; 4], hide: Option<Hide>, pen: Pen) -> Plan {
        let calls = m.asks(rule, Space::over(plot, 0., 12., face), pen);
        let (mut bodies, mut yards) = (vec![], vec![]); let raise = m.number("raise", pen).max(0.12);
        let main = m.g.tag("main"); let mut calls = calls; calls.sort_by_key(|c| c.pen.tags & main == 0);
        for c in &calls {
            let r = c.at.rect(); let least = (r[2] - r[0]).min(r[3] - r[1]);
            match c.word {
                "body" if least > 2.6 => {
                    let pen = c.pen; let most = if least < 3.7 { 1 } else if least < 4. { 3 } else { 6 };
                    let floors = (m.number("floors", pen).round() as usize + (pen.tags & m.g.tag("raised") != 0 && pen.tags & m.g.tag("main") != 0) as usize).clamp(1, most);
                    let shape = Shape::read(&m.asks("roofing", Space { h: floors as f32, ..c.at }, pen));
                    let cells: Vec<Rect> = m.asks("inside", c.at, pen).iter().filter(|c| c.word == "room").map(|c| c.at.rect()).collect();
                    let lookout = shape.terrace && pen.tags & m.g.tag("lookout") != 0;
                    bodies.push(Body { r, floors, pen, lookout, open: false, cells: if cells.is_empty() { vec![r] } else { cells }, shape, rank: (usize::MAX - floors, bodies.len()) });
                }
                "open_body" if least > 0.9 => { let shape = Shape::read(&m.asks("roofing", c.at, c.pen)); bodies.push(Body { r, floors: 1, pen: c.pen, open: true, lookout: false, cells: vec![r], shape, rank: (usize::MAX, bodies.len()) }); }
                "yard" | "court" | "open_body" | "body" if least > 1.2 + raise => yards.push(Yard { r, pen: c.pen }),
                _ => {}
            }
        }
        let thick = m.number("thick", pen); let mut y = vec![raise]; let tall = bodies.iter().map(|b| b.floors).max().unwrap_or(1);
        for f in 0..tall { let p = m.tagged(pen, &[if f == 0 { "ground" } else { "upper" }]); y.push(y[f] + m.number("storey", p).max(2.45)); }
        
        let mut p = Plan { bodies, yards, y, thick, places: vec![Place::Outside], doors: vec![], stairs: vec![], busy: vec![], reached: vec![], face, closed, tight: hide.is_some(), seal: None };
        // now and then a stair or a door shuts a room in, and it is thought out again
        for _ in 0..7 { p.places.truncate(1); p.doors.clear(); p.stairs.clear(); p.busy = vec![vec![]; tall + 1]; if p.join(m) { break; } }
        p.settle(); if let Some(h) = hide { p.shut(m, h); } p.back_door(m, pen); p
    }

    fn rect(&self, p: Place) -> Rect { match p { Place::Outside => [0.; 4], Place::Yard(i) => self.yards[i].r, Place::Porch(i) => self.bodies[i].r, Place::Room { body, cell, .. } => self.bodies[body].cells[cell] } }
    /// How one side of a body is shared out on a floor.
    pub fn side(&self, b: usize, f: usize, q: usize) -> Vec<Stretch> {
        let me = &self.bodies[b]; let (from, to) = run(&me.r, q); let mut v: Vec<Stretch> = vec![];
        for (c, other) in self.bodies.iter().enumerate() { if c == b || other.open || other.floors <= f { continue; } if let Some((k, lo, hi)) = border(&me.r, &other.r) { if k == q { v.push(Stretch { lo, hi, to: Some(c), mine: me.rank < other.rank }); } } }
        v.sort_by(|a, b| a.lo.total_cmp(&b.lo)); let mut all = vec![]; let mut at = from;
        for s in v { if s.lo - at > 0.02 { all.push(Stretch { lo: at, hi: s.lo, to: None, mine: true }); } at = s.hi; all.push(s); }
        if to - at > 0.02 { all.push(Stretch { lo: at, hi: to, to: None, mine: true }); }
        all
    }
    /// Whether a body has a wall of its own at one end of a side: the low end, or the high.
    pub fn walled(&self, b: usize, f: usize, q: usize, high: bool) -> bool { let s = self.side(b, f, q); (if high { s.last() } else { s.first() }).map_or(true, |s| s.mine) }
    /// The floor of a room, between its walls.
    pub fn inner(&self, body: usize, cell: usize, f: usize) -> Rect {
        let b = &self.bodies[body]; let c = b.cells[cell]; if b.open { return c; } let mut r = c;
        for q in 0..4 {
            let edge = (line(&c, q) - line(&b.r, q)).abs() < 0.02;
            let t = if edge { let (lo, hi) = run(&c, q); if self.side(body, f, q).iter().any(|s| s.mine && s.hi > lo + 0.02 && s.lo < hi - 0.02) { self.thick } else { 0. } }
                else if b.cells.iter().enumerate().any(|(i, o)| i > cell && border(&c, o).map_or(false, |k| k.0 == q)) { PARTITION } else { 0. };
            match q { 0 => r[3] -= t, 1 => r[2] -= t, 2 => r[1] += t, _ => r[0] += t }
        }
        r
    }
    fn is_free(&self, f: usize, r: &Rect) -> bool { !self.busy[f].iter().any(|b| meets(r, b, 0.)) }

    // ---- doors

    /// Tries to put a door between two places on the same floor.
    fn door(&mut self, m: &mut Maker, a: usize, b: usize, f: usize) -> bool {
        let (pa, pb) = (self.places[a], self.places[b]);
        if pa == Place::Outside { return self.way_in(m, b, f, &(0..4).map(|k| (self.face + k) % 4).collect::<Vec<_>>()); }
        let (ra, rb) = (self.rect(pa), self.rect(pb)); let Some((q, lo, hi)) = border(&ra, &rb) else { return false };
        let room = |p: Place| matches!(p, Place::Room { .. });
        if !room(pa) && !room(pb) { return self.gap(m, a, b, q, lo, hi, f); }
        // the wall belongs to one of the two; look at it from there
        let mine = |p: Place, other: Place| match (p, other) { (Place::Room { body, cell, .. }, Place::Room { body: o, cell: c, .. }) => if body == o { cell < c } else { self.bodies[body].rank < self.bodies[o].rank }, (p, _) => room(p) };
        let (a, b, q) = if mine(pa, pb) { (a, b, q) } else { (b, a, (q + 2) % 4) }; let (pa, pb) = (self.places[a], self.places[b]);
        let Place::Room { body, cell, .. } = pa else { return false };
        let same = matches!(pb, Place::Room { body: o, .. } if o == body); let thick = if same { PARTITION } else { self.thick };
        let mut least = lo; let mut most = hi; for p in [pa, pb] { if let Place::Room { body, cell, f } = p { let (x, y) = run(&self.inner(body, cell, f), q); least = least.max(x); most = most.min(y); } }
        self.place_door(m, Door { a, b, body: Some(body), cell: same.then_some(cell), q, line: line(&self.rect(pa), q), u: 0., half: DOOR, f, pa: [0.; 2], pb: [0.; 2], gate: None }, least, most, thick)
    }
    /// Finds room for a door along a stretch of wall that nothing stands against.
    fn place_door(&mut self, m: &mut Maker, d: Door, lo: f32, hi: f32, thick: f32) -> bool {
        let half = d.half; if hi - lo < 2. * half + 0.1 { return false; }
        for i in 0..9 {
            let u = if i == 0 && d.a != 0 { (lo + hi) / 2. } else { m.k.g.r(lo + half + 0.04, hi - half - 0.04) };
            let clear = strip(d.q, d.line, u - half - 0.18, u + half + 0.18, -thick - 0.75, 0.75);
            if !self.is_free(d.f, &clear) || (d.f == 0 && !self.is_free(0, &strip(d.q, d.line, u - half, u + half, 0., self.y[0] * 1.5))) { continue; }
            self.doors.push(Door { u, pa: spot(d.q, d.line, u, -thick - 0.5), pb: spot(d.q, d.line, u, if self.high(d.b) < self.y[0] - 0.2 && d.f == 0 { 0.5 + self.y[0] } else { 0.5 }), ..d });
            if ![d.a, d.b].iter().all(|i| self.ground(*i).map_or(true, |g| g.is_open())) { self.doors.pop(); continue; }
            self.busy[d.f].push(clear); return true;
        }
        false
    }
    /// A door from out of doors, on the first of some sides that has a free stretch.
    fn way_in(&mut self, m: &mut Maker, b: usize, f: usize, sides: &[usize]) -> bool {
        for &q in sides {
            if self.closed[q] { continue; }
            let r = self.rect(self.places[b]); let l = line(&r, q); let (mut lo, mut hi) = run(&r, q); let body = match self.places[b] { Place::Room { body, cell, .. } => { let i = self.inner(body, cell, 0); (lo, hi) = run(&i, q); if (line(&self.bodies[body].r, q) - l).abs() > 0.02 { continue; } Some(body) } _ => { lo += 0.35; hi -= 0.35; None } };
            // nothing of the building's own may stand in front
            let front = strip(q, l, lo, hi, 0.05, 1.7 + self.y[0]); let mut free = vec![front]; for o in self.bodies.iter().map(|b| &b.r).chain(self.yards.iter().map(|y| &y.r)) { free = crate::room::cut(free, &strip(q, l, run(o, q).0, run(o, q).1, 0., if meets(&front, o, 0.) { 3. } else { -1. })); }
            free.sort_by(|a, b| (run(b, q).1 - run(b, q).0).total_cmp(&(run(a, q).1 - run(a, q).0)));
            let Some(best) = free.iter().find(|s| meets(s, &strip(q, l, lo, hi, 1.5, 1.6), 0.)) else { continue }; let (lo, hi) = run(best, q); let half = if body.is_none() { 0.8 } else { DOOR };
            if self.place_door(m, Door { a: b, b: 0, body, cell: None, q, line: l, u: 0., half, f, pa: [0.; 2], pb: [0.; 2], gate: None }, lo, hi, if body.is_some() { self.thick } else { 0.3 }) { let d = self.doors.last_mut().unwrap(); d.pb = spot(q, l, d.u, 1.1 + self.y[0]); return true; }
        }
        false
    }
    /// Between a yard and a porch there is no wall to go through.
    #[allow(clippy::too_many_arguments)]
    fn gap(&mut self, m: &mut Maker, a: usize, b: usize, q: usize, lo: f32, hi: f32, f: usize) -> bool { let l = line(&self.rect(self.places[a]), q); self.place_door(m, Door { a, b, body: None, cell: None, q, line: l, u: 0., half: 0.8, f, pa: [0.; 2], pb: [0.; 2], gate: None }, lo + 0.35, hi - 0.35, 0.) }

    /// Joins every place on a floor to those already reached, wherever there is a wall between them to open. Gives those left out.
    fn spread(&mut self, m: &mut Maker, f: usize, reached: &mut Vec<usize>) -> Vec<usize> {
        let here: Vec<usize> = (1..self.places.len()).filter(|i| match self.places[*i] { Place::Room { f: g, .. } => g == f, _ => f == 0 }).collect();
        let mut pairs: Vec<(usize, usize)> = here.iter().flat_map(|a| here.iter().filter(move |b| *b > a).map(move |b| (*a, *b))).filter(|(a, b)| border(&self.rect(self.places[*a]), &self.rect(self.places[*b])).is_some()).collect(); m.k.g.shuffle(&mut pairs);
        loop {
            let next = pairs.iter().position(|(a, b)| reached.contains(a) != reached.contains(b)); let Some(i) = next else { break };
            let (a, b) = pairs.swap_remove(i); if self.door(m, a, b, f) { reached.push(if reached.contains(&a) { b } else { a }); }
        }
        for (a, b) in pairs { if !self.tight && m.k.g.yes(0.22) && reached.contains(&a) { self.door(m, a, b, f); } }
        here.into_iter().filter(|i| !reached.contains(i)).collect()
    }

    /// Finds the way in, and doors and stairs to everywhere from it. False if something was left out.
    fn join(&mut self, m: &mut Maker) -> bool {
        for i in 0..self.yards.len() { self.places.push(Place::Yard(i)); }
        for (i, b) in self.bodies.iter().enumerate() { if b.open { self.places.push(Place::Porch(i)); } }
        for (body, b) in self.bodies.iter().enumerate() { if !b.open { for f in 0..b.floors + b.lookout as usize { for cell in 0..b.cells.len() { self.places.push(Place::Room { body, cell, f }); } } } }
        let ground: Vec<usize> = (1..self.places.len()).filter(|i| !matches!(self.places[*i], Place::Room { f, .. } if f > 0)).collect();
        // the way in: by the yard or the porch at the front if there is one, or else straight into a room
        let mut reached = vec![0]; for i in &ground { if self.way_in(m, *i, 0, &[self.face]) { reached.push(*i); break; } }
        if reached.len() == 1 { for i in &ground { if self.way_in(m, *i, 0, &[(self.face + 1) % 4, (self.face + 3) % 4, (self.face + 2) % 4]) { reached.push(*i); break; } } }
        for i in self.spread(m, 0, &mut reached) { if reached.contains(&i) { continue; } if self.door(m, 0, i, 0) { reached.push(i); self.spread(m, 0, &mut reached); } }
        for f in 0..self.y.len() - 1 { self.climb(m, f, &mut reached); }
        self.reached = reached; self.reached.len() == self.places.len()
    }
    /// What nobody can get to is not built.
    fn settle(&mut self) {
        for b in 0..self.bodies.len() {
            let whole = |f: usize| self.places.iter().enumerate().all(|(i, p)| !matches!(*p, Place::Room { body, f: g, .. } if body == b && g == f) || self.reached.contains(&i));
            let floors = self.bodies[b].floors; let most = (0..floors).take_while(|f| whole(*f)).count(); let lookout = most == floors && whole(floors);
            let body = &mut self.bodies[b]; if !body.open { body.floors = most.max(1); body.lookout &= lookout; }
        }
        let tall = self.bodies.iter().map(|b| b.floors).max().unwrap_or(1); self.y.truncate(tall + 1);
        let stands = |p: Place| match p { Place::Room { body, f, .. } => f < self.bodies[body].floors + self.bodies[body].lookout as usize, _ => true };
        let (doors, stairs) = (std::mem::take(&mut self.doors), std::mem::take(&mut self.stairs));
        self.doors = doors.into_iter().filter(|d| stands(self.places[d.a]) && stands(self.places[d.b])).collect(); self.stairs = stairs.into_iter().filter(|s| stands(self.places[s.to])).collect();
    }
    fn stands(&self, i: usize) -> bool { self.reached.contains(&i) && match self.places[i] { Place::Room { body, f, .. } => f < self.bodies[body].floors + self.bodies[body].lookout as usize, _ => true } }
    /// Everywhere that can be come to from a place without some door, the nearest first.
    fn from(&self, at: usize, without: usize) -> Vec<usize> {
        let mut v = vec![at]; let mut k = 0;
        while k < v.len() { let a = v[k]; k += 1; for (i, d) in self.doors.iter().enumerate() { if i == without { continue; } for (x, y) in [(d.a, d.b), (d.b, d.a)] { if x == a && !v.contains(&y) { v.push(y); } } } for s in &self.stairs { for (x, y) in [(s.from, s.to), (s.to, s.from)] { if x == a && !v.contains(&y) { v.push(y); } } } } v
    }
    /// Chooses a door to keep shut, and what is behind it.
    fn shut(&mut self, m: &mut Maker, h: Hide) {
        let mut all = vec![];
        for (i, d) in self.doors.iter().enumerate() {
            if d.f > 0 || d.body.is_none() { continue; } let near = self.from(0, i); let (from, to) = if near.contains(&d.a) { (d.a, d.b) } else { (d.b, d.a) }; if near.contains(&to) { continue; }
            let behind: Vec<usize> = { let v = self.from(to, i); v.into_iter().filter(|p| self.stands(*p)).collect() }; if !behind.iter().any(|p| matches!(self.places[*p], Place::Room { .. })) { continue; }
            // with nowhere to work out of doors, a door between two rooms is better than the way in
            let w = if h.bench == (from == 0) { 3. } else if from == 0 { 0.5 } else { 1. }; all.push((w * m.k.g.r(0.5, 1.), Seal { door: i, from, far: *behind.iter().filter(|p| matches!(self.places[**p], Place::Room { f: 0, .. })).last().unwrap_or(&to), behind, back: None }));
        }
        let Some((_, mut seal)) = all.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)) else { return };
        self.doors[seal.door].gate = Some(0);
        if h.back && matches!(self.places[seal.far], Place::Room { f: 0, .. }) { let turn = m.k.g.n(2) * 2; let f = self.face; if self.way_in(m, seal.far, 0, &[(f + 2) % 4, (f + 1 + turn) % 4, (f + 3 - turn) % 4]) { let i = self.doors.len() - 1; self.doors[i].gate = Some(1); seal.back = Some(i); } }
        self.seal = Some(seal);
    }
    /// A second way in, for a building with a room at the back that can take one.
    fn back_door(&mut self, m: &mut Maker, pen: Pen) {
        if m.number("back_doors", pen) < 0.5 { return; } let shut = self.seal.as_ref().map_or(vec![], |s| s.behind.clone()); let f = self.face;
        let mut rooms: Vec<usize> = (1..self.places.len()).filter(|i| matches!(self.places[*i], Place::Room { f: 0, .. }) && self.stands(*i) && !shut.contains(i)).collect(); m.k.g.shuffle(&mut rooms);
        for i in rooms { if self.way_in(m, i, 0, &[(f + 2) % 4, (f + 1) % 4, (f + 3) % 4]) { return; } }
    }
    /// Stairs from one floor to the next, as many as it takes.
    fn climb(&mut self, m: &mut Maker, f: usize, reached: &mut Vec<usize>) {
        let mut tried = vec![];
        loop {
            let up: Vec<usize> = (1..self.places.len()).filter(|i| matches!(self.places[*i], Place::Room { f: g, .. } if g == f + 1) && !reached.contains(i) && !tried.contains(i)).collect(); if up.is_empty() { return; }
            let below = |i: usize| match self.places[i] { Place::Room { body, cell, .. } => self.places.iter().position(|p| *p == Place::Room { body, cell, f }), _ => None };
            // the smallest room that will take them
            let size = |i: usize| { let r = self.rect(self.places[i]); (r[2] - r[0]) * (r[3] - r[1]) }; let Some(&to) = up.iter().min_by(|a, b| size(**a).total_cmp(&size(**b))) else { return }; tried.push(to);
            let Some(from) = below(to).filter(|b| reached.contains(b)) else { continue };
            if let Some(s) = self.stair(m, from, to, f) {
                self.busy[f].extend(s.treads.iter().map(|t| t.0)); self.busy[f].push(s.clear[0]); self.busy[f + 1].extend(&s.holes); self.busy[f + 1].extend(&s.clear[1..]);
                self.stairs.push(s); reached.push(to); self.spread(m, f + 1, reached); tried.retain(|t| *t == to);
            }
        }
    }
    /// Whether both rooms can still be crossed with these stairs in them.
    fn takes(&self, from: usize, to: usize, s: &Stair) -> bool {
        let (Some(mut a), Some(mut b)) = (self.ground(from), self.ground(to)) else { return false };
        for t in &s.treads { a.take(t.0); } a.ways.push(s.foot); for h in &s.holes { b.take(*h); } b.ways.push(s.exit); a.is_open() && b.is_open()
    }
    /// How high the floor of a place is.
    pub fn high(&self, i: usize) -> f32 { match self.places[i] { Place::Room { f, .. } => self.y[f], Place::Porch(_) => self.y[0], _ => 0. } }
    /// The floor of a place, with the stairs in it and what its doors keep open.
    pub fn ground(&self, i: usize) -> Option<Ground> {
        let r = match self.places[i] { Place::Outside => return None, Place::Room { body, cell, f } => self.inner(body, cell, f), p => { let mut r = self.rect(p); for q in 0..4 { let (l, (a, b)) = (line(&r, q), run(&r, q)); if self.bodies.iter().any(|o| !o.open && o.r != r && meets(&strip(q, l, a, b, 0., 0.1), &o.r, -0.02)) { continue; } match q { 0 => r[3] -= 0.3, 1 => r[2] -= 0.3, 2 => r[1] += 0.3, _ => r[0] += 0.3 } } r } }; let mut g = Ground::new(r, self.high(i), self.face, 0.2);
        for d in &self.doors { if d.a == i { g.ways.push(d.pa); } else if d.b == i { g.ways.push(d.pb); } else { continue; } g.open.push(strip(d.q, d.line, d.u - 0.6, d.u + 0.6, -1.15, 0.95 + if d.f == 0 { self.y[0] } else { 0. })); }
        // the posts of its gates
        for d in &self.doors { if d.a == i && d.body.is_none() { for u in [d.u - d.half + 0.09, d.u + d.half - 0.09] { let r = strip(d.q, d.line, u - 0.09, u + 0.09, -0.36, 0.); g.take(r); } } }
        for s in &self.stairs { if s.from == i { for t in &s.treads { g.take(t.0); } g.ways.push(s.foot); g.open.push(s.clear[0]); } if s.to == i { for h in &s.holes { g.take(*h); } g.ways.push(s.exit); g.open.extend(&s.clear[1..]); } }
        Some(g)
    }
    fn stair(&self, m: &mut Maker, from: usize, to: usize, f: usize) -> Option<Stair> {
        let Place::Room { body, cell, .. } = self.places[to] else { return None }; let (a, b) = (self.inner(body, cell, f), self.inner(body, cell, f + 1)); let room = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
        let rise = self.y[f + 1] - self.y[f]; let mut best: Option<(usize, Stair)> = None;
        for i in 0..24 {
            let start = 0.72 + if i < 8 { 0. } else { m.k.g.r(0., 1.8) }; let Some(s) = winding(room, rise, i % 4, i / 4 % 2 == 0, start) else { continue };
            let ok = s.treads.iter().all(|t| self.is_free(f, &t.0)) && s.holes.iter().all(|h| self.is_free(f + 1, h)) && self.is_free(f + 1, &s.clear[1]) && self.is_free(f + 1, &s.clear[2]) && !self.busy[f].iter().any(|b| meets(b, &s.clear[0], -0.3));
            if ok && best.as_ref().map_or(true, |b| s.turns.len() < b.0) && self.takes(from, to, &s) { best = Some((s.turns.len(), Stair { from, to, f, ..s })); }
        }
        best.map(|b| b.1)
    }
}

/// Stairs round the walls of a room, starting so far along one wall and turning at the corners until they are up.
fn winding(r: Rect, rise: f32, corner: usize, right: bool, start: f32) -> Option<Stair> {
    const WIDE: f32 = 0.86; const TREAD: f32 = 0.27;
    let n = (rise / 0.205).ceil() as usize; let each = rise / n as f32; let (mut treads, mut turns, mut legs): (Vec<(Rect, f32)>, Vec<[f32; 3]>, Vec<usize>) = (vec![], vec![], vec![]);
    let side = |leg: usize| if right { (corner + leg) % 4 } else { (corner + 4 - leg % 4) % 4 }; // which wall
    let len = |leg: usize| { let (a, b) = run(&r, side(leg)); b - a };
    // along a wall, `t` from the corner the climber comes from, `v` out from the wall into the room
    let place = |leg: usize, t0: f32, t1: f32, v0: f32, v1: f32| -> Rect { let q = side(leg); let (a, b) = run(&r, q); let forward = (q == 0 || q == 3) == right; let (u0, u1) = if forward { (a + t0, a + t1) } else { (b - t1, b - t0) }; strip(q, line(&r, q), u0, u1, -v1, -v0) };
    let mid = |q: Rect| [(q[0] + q[2]) / 2., (q[1] + q[3]) / 2.];
    let (mut leg, mut t, mut k) = (0, start, 0); let foot = mid(place(0, start - 0.6, start, 0., WIDE)); let below = place(0, (start - 0.7).max(0.), start, 0., WIDE); if len(0) < start + 0.3 { return None; }
    while k < n {
        k += 1; let end = len(leg) - WIDE; let y = k as f32 * each;
        if t + TREAD > end + 0.001 && k < n { // a landing in the corner, reaching back to the last tread
            if leg == 3 { return None; }
            let l = place(leg, t.min(end), len(leg), 0., WIDE); treads.push((l, y)); legs.push(leg); let c = mid(place(leg, end, len(leg), 0., WIDE)); turns.push([c[0], y, c[1]]); leg += 1; t = WIDE; if len(leg) < WIDE * 2. + 0.2 { return None; }
        } else { if t + TREAD > len(leg) { return None; } treads.push((place(leg, t, t + TREAD, 0., WIDE), y)); legs.push(leg); t += TREAD; }
    }
    // off the top: straight on if there is floor there, or else sideways into the room
    let ahead = len(leg) - t; let deep = if side(leg) % 2 == 0 { r[3] - r[1] } else { r[2] - r[0] };
    let exit = if ahead > 0.85 { place(leg, t + 0.1, t + 0.8, 0., WIDE) } else if deep > WIDE + 0.8 { place(leg, t - 0.62, t + 0.06, WIDE, WIDE + 0.8) } else { return None };
    let last = mid(treads.last().unwrap().0); turns.push([last[0], rise, last[1]]);
    let mut holes: Vec<Rect> = vec![]; for l in 0..=leg { let under: Vec<&Rect> = treads.iter().zip(&legs).filter(|(t, g)| **g == l && t.1 > rise - 2.7 && t.1 < rise - 0.01).map(|(t, _)| &t.0).collect(); if under.is_empty() { continue; } let h = under.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]); holes.push(h); }
    let e = mid(exit); let beyond = place(leg, t, (t + 0.36).min(len(leg)), 0., WIDE); if holes.iter().any(|h| meets(h, &exit, -0.03)) || treads.iter().any(|t| meets(&t.0, &below, -0.03)) { return None; }
    Some(Stair { from: 0, to: 0, f: 0, treads, holes, foot, exit: e, turns, clear: [below, exit, beyond] })
}
