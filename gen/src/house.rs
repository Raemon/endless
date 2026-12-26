//! Puts up a building from its plan: footings, walls and what is on them, floors, stairs, hearth, roofs, and then what is kept in its rooms.
use crate::grow::{Call, Decay, Maker, Pen, Space};
use crate::kit::*;
use crate::mesh::{lerp, mul, V3};
use crate::noise::Rng;
use crate::people::*;
use crate::plan::*;
use crate::roof::{self, Edge};
use crate::room::{cut, meets, Ground, Rect, Spot};
use crate::tricks::Made;
use std::f32::consts::TAU;

/// What the years have done to a building.
#[derive(Clone, Copy, Default)]
pub struct State { pub ruin: f32, pub bricked: bool, pub stained: bool, pub burnt: bool, pub robbed: bool, pub raised: bool, pub lived: bool }
pub struct Job<'a> { pub plot: Rect, /** the side its way in is on: 0 +z, 1 +x, 2 -z, 3 -x */ pub face: usize, pub rule: &'a str, pub tags: &'a [&'a str], pub low: &'a Folk, pub high: &'a Folk, pub state: State, /** sides built up against a neighbour */ pub party: [bool; 4], /** sides with no room to come out on */ pub closed: [bool; 4], pub seed: u32, /** something in it is shut off, and there is this to be found there */ pub hide: Option<Want> }
/// What is wanted of a building with a secret: how hard, and a space out of doors to work in, if there is one.
#[derive(Clone, Copy, Default)]
pub struct Want { pub level: usize, pub bench: Option<Space> }
/// A door that is shut, how it is opened, and what for.
pub struct Secret { pub how: Made, pub outcome: &'static str, /** the space the door fills */ pub gate: Space, /** where the thing that opens it stands, with its back to something */ pub at: Option<Space>, pub clues: Vec<Space>, /** what is behind can be got at some other way */ pub loose: bool, pub pen: Pen }
/// What a building leaves for others to use. A way is a walk from one room into the next, as places to stand.
#[derive(Default)]
pub struct Built { /** where one stands to come in, at each door */ pub doors: Vec<Spot>, pub ways: Vec<Vec<V3>>, /** how many of the ways are only another door out */ pub more: usize, pub rooms: usize, pub smokes: Vec<V3>, pub top: f32, /** how high the roof of the main part is */ pub deck: f32, pub calls: Vec<Call>, pub bodies: Vec<Rect>, /** the top of what is heaped over it */ pub peak: Option<V3>, pub secrets: Vec<Secret> }

struct Hearth { body: usize, cell: usize, q: usize, u: f32, line: f32 }

pub fn build(m: &mut Maker, job: &Job) -> Built {
    let was = (m.habit.clone(), m.look.clone());
    let (low, high) = looks(job); let habits = [job.low.habit.bent(job.seed), job.high.habit.bent(job.seed)];
    m.k.g = Rng::new(job.seed); m.habit = habits[0].clone(); m.look = low.clone();
    let s = &job.state; let mut tags = job.tags.to_vec();
    for (on, t) in [(s.burnt, "burnt"), (s.robbed, "robbed"), (s.stained, "stained"), (s.bricked, "bricked"), (s.raised, "raised")] { if on { tags.push(t); } }
    let mut pen = m.pen(); pen.tags &= !m.g.tag("lived"); if s.lived { tags.push("lived"); } pen = m.tagged(pen, &tags); m.habit.tags = pen.tags;
    let rule = m.g.name(m.g.rule(job.rule)); let pen = m.named(pen, rule);
    let mut outcome = ""; let hide = job.hide.map(|h| { outcome = m.word("outcome", pen); Hide { bench: h.bench.is_some(), back: outcome == "way_out" || m.number("second_ways", pen) > 0.5 } });
    let plan = Plan::new(m, job.rule, job.plot, job.face, job.closed, hide, pen);
    let top = *plan.y.last().unwrap(); let [x0, z0, x1, z1] = job.plot;
    m.decay = Decay { ruin: s.ruin, seed: m.k.g.u(), mid: [(x0 + x1) / 2., (z0 + z1) / 2.], half: [(x1 - x0) / 2., (z1 - z0) / 2.], turn: m.k.g.r(0., TAU), tall: top };
    let mut h = House { plan, job, pen, out: Built { top, ..Default::default() }, looks: [low, high], habits, hearth: None, windows: vec![], kept: vec![], outcome };
    h.hearth = h.find_hearth(m); if let Some(want) = &job.hide { h.hide(m, want); } m.keep.clear(); let calls = m.calls.len();
    h.roofs(m); for f in 0..h.plan.y.len() - 1 { h.storey(m, f); } for d in h.plan.doors.clone() { h.steps(m, &d); } h.dress(m); h.heap(m); h.floors(m); h.climbs(m); h.stack(m); h.yards(m); h.furnish(m);
    if s.ruin > 0.05 { let d = m.decay; let (mat, c) = (m.look.wall, m.look.wallc); m.k.name = pen.path as usize; m.k.fallen(d.mid[0] - d.turn.cos() * d.half[0], d.mid[1] - d.turn.sin() * d.half[1], d.half[0].max(d.half[1]) * 0.8, (s.ruin * 22.) as usize, if mat == PLASTER { RUBBLE } else { mat }, c); }
    h.out.calls = m.take(calls); h.out.bodies = h.plan.bodies.iter().map(|b| b.r).collect(); m.keep.clear(); m.decay = Decay::NONE; (m.habit, m.look) = was;
    h.out
}

/// The walls as first built, and as built again above. Fire and siege have changed what they are made of.
fn looks(job: &Job) -> (Style, Style) {
    let mut g = Rng::new(job.seed ^ 0x51); let (mut low, mut high) = (job.low.look.clone(), job.high.look.clone()); let s = &job.state;
    if s.burnt { if low.wall == WOOD { low.wall = RUBBLE; } low.wallc = mul(low.wallc, 0.75); low.frame = false; if matches!(high.wall, WOOD | PLASTER) { high.wall = BRICK; high.wallc = lerp([0.27, 0.1, 0.055], high.trim, 0.2); high.frame = false; } }
    if s.robbed { low.wall = STONE; low.wallc = lerp(job.low.look.trim, low.wallc, 0.3); low.proud += 0.12; low.frame = false; }
    let k = g.r(0.93, 1.07); let (paint, tint) = (if g.yes(0.3) { low.second } else { low.paint }, g.r(0.85, 1.15)); for l in [&mut low, &mut high] { l.wallc = mul(l.wallc, k); l.paint = mul(paint, tint); }
    (low, high)
}

struct House<'a> { plan: Plan, job: &'a Job<'a>, pen: Pen, out: Built, looks: [Style; 2], habits: [crate::grammar::Habit; 2], hearth: Option<Hearth>, /** on which floor, where, and how high above it the sill is */ windows: Vec<(usize, Rect, f32)>, /** ground taken before anything else: in which place, by what, and what is kept free before it */ kept: Vec<(usize, Rect, Rect)>, outcome: &'static str }

fn hole(u0: f32, u1: f32, y0: f32, y1: f32, blocked: bool) -> Hole { Hole { u0, u1, y0, y1, blocked } }

impl House<'_> {
    /// The people who built a floor: those who raised or mended a building are not always those who began it.
    fn hands(&self, m: &mut Maker, f: usize) { let i = (f > 0) as usize; let tags = m.habit.tags; m.look = self.looks[i].clone(); m.habit = self.habits[i].clone(); m.habit.tags = tags; }
    fn body_pen(&self, b: usize) -> Pen { self.plan.bodies[b].pen }
    /// A stretch of the outside of one side of a body, from one height to another.
    fn face(&self, b: usize, q: usize, lo: f32, hi: f32, y0: f32, y1: f32) -> Space { face(&self.plan.bodies[b].r, q, lo, hi, y0, y1) }

    /// Whether a side stands against a neighbour's.
    fn is_party(&self, b: usize, q: usize) -> bool { self.job.party[q] && (line(&self.plan.bodies[b].r, q) - line(&self.job.plot, q)).abs() < 0.02 }

    // ---- secrets

    /// Finds how the shut door is to be opened, and room for whatever does it.
    fn hide(&mut self, m: &mut Maker, want: &Want) {
        let Some(seal) = self.plan.seal.clone() else { return }; let pen = self.pen; let mut hides = vec![];
        if self.outcome == "way_out" && seal.back.is_none() { for _ in 0..9 { self.outcome = m.word("outcome", pen); if self.outcome != "way_out" { break; } } if self.outcome == "way_out" { self.outcome = "history"; } }
        let outside = seal.from == 0; let bench = want.bench.filter(|_| outside); let mut found = None;
        if let Some(b) = bench { for _ in 0..12 { let how = Made::new(m.word("bench_trick", pen), want.level, b, &mut m.k.g); if how.fits(&b) { let clues = how.beside(&b); found = Some((how, Some(b), clues)); break; } } }
        else if !outside { for _ in 0..8 {
            let how = Made::new(m.word("trick", pen), want.level, Space::over(self.job.plot, 0., 3., 0), &mut m.k.g); let kept = self.kept.len(); let mut clues = vec![];
            let ok = how.size().map_or(true, |(w, size)| match self.reserve(m, seal.from, w, size) { Some(s) => { clues.push(s); true } None => false }) && how.clue_sizes().iter().all(|c| {
                // clues stand anywhere one can go before the door is open
                let mut places: Vec<usize> = (1..self.plan.places.len()).filter(|i| !seal.behind.contains(i) && !matches!(self.plan.places[*i], Place::Room { f, .. } if f > 0) && (self.plan.doors.iter().any(|d| d.a == *i || d.b == *i) || *i == seal.from)).collect(); m.k.g.shuffle(&mut places); places.push(seal.from); places.into_iter().any(|p| match self.reserve(m, p, "by_wall", *c) { Some(s) => { clues.push(s); true } None => false }) });
            if ok { let at = how.size().is_some().then(|| clues.remove(0)); found = Some((how, at, clues)); break; } self.kept.truncate(kept);
        } }
        let (how, at, clues) = found.unwrap_or((Made::Push, None, vec![])); let hidden = matches!(how, Made::Push);
        let loose = self.job.state.ruin > 0.05 || seal.behind.iter().any(|i| matches!(self.plan.places[*i], Place::Room { body, f, .. } if f >= self.plan.bodies[body].floors));
        hides.push((seal.door, how, self.outcome, at, clues)); if let Some(b) = seal.back { hides.push((b, Made::Latch, "way_out", None, vec![])); }
        for (d, how, outcome, at, clues) in hides { let d = &self.plan.doors[d]; let t = if d.cell.is_some() { PARTITION } else { self.plan.thick }; let q = d.q; let r = strip(q, d.line, d.u - d.half, d.u + d.half, -t, 0.); let y = self.plan.y[0];
            // seen from where one works it: before the door, or behind it for one that opens from inside
            let front = if how.is_latch() { d.a == 0 } else { d.b == seal.from }; let s = Space::over(r, y, 2.15, if front { q } else { (q + 2) % 4 });
            self.out.secrets.push(Secret { how, outcome, gate: s, at, clues, loose, pen: m.tagged(self.body_pen(d.body.unwrap_or(0)), if hidden { &["hidden"] } else { &[] }) }); }
    }
    /// Room for something on the floor of a place, with somewhere to stand before it.
    fn reserve(&mut self, m: &mut Maker, i: usize, how: &str, size: [f32; 3]) -> Option<Space> {
        for _ in 0..7 { let mut g = self.floor_of(i)?; let was = g.taken.len(); let Some(s) = g.find(how, size, &mut m.k.g) else { continue }; let front = s.part(0.1, 0., s.d, s.w - 0.2, s.h, 0.8).rect(); if g.taken[..was].iter().any(|t| meets(t, &front, -0.02)) || !g.holds(&front) { continue; } self.kept.push((i, s.rect(), front)); return Some(s); }
        None
    }
    fn is_behind(&self, i: usize) -> bool { self.plan.seal.as_ref().map_or(false, |s| s.behind.contains(&i)) }

    // ---- walls

    fn storey(&mut self, m: &mut Maker, f: usize) {
        self.hands(m, f);
        for b in 0..self.plan.bodies.len() {
            if self.plan.bodies[b].open { if f == 0 { self.porch(m, b); } continue; }
            if self.plan.bodies[b].floors <= f { continue; }
            for q in 0..4 { for s in self.plan.side(b, f, q) { if s.mine { self.wall(m, b, f, q, s); } } }
            self.partitions(m, b, f);
        }
    }
    fn wall(&mut self, m: &mut Maker, b: usize, f: usize, q: usize, s: Stretch) {
        let (y0, y1, t) = (self.plan.y[f], self.plan.y[f + 1], self.plan.thick); let (from, to) = run(&self.plan.bodies[b].r, q); let bricked = self.job.state.bricked; let pen = self.body_pen(b);
        let mut holes: Vec<Hole> = vec![]; let kept = m.keep.len();
        for d in self.plan.doors.clone() { if d.body == Some(b) && d.cell.is_none() && d.q == q && d.f == f && d.u > s.lo && d.u < s.hi {
            let out = s.to.is_none(); let way = self.face(b, q, d.u - d.half, d.u + d.half, y0, (y1 - 0.25).min(y0 + 3.)); let mut p = m.tagged(pen, &[if out { "front" } else { "indoors" }]); if let Some(g) = d.gate { p = m.tagged(p, &["gated"]); p.tags |= self.out.secrets.get(g).map_or(0, |s| s.pen.tags); } p.solid = HAND; m.keep_clear(Space { d: 0.4, ..way.part(-0.25, 0., -0.2, way.w + 0.5, 2.4, 0.) });
            let n = m.calls.len(); m.grow(if out { "doorway" } else { "inner_doorway" }, Space { d: t, ..way.part(0., 0., -t, way.w, way.h, 0.) }, p); let tall = m.take(n).iter().filter(|c| c.word == "hole").map(|c| c.at.o[1] + c.at.h - y0).fold(2.1, f32::max).min(y1 - y0 - 0.2); if let Some(s) = d.gate.and_then(|g| self.out.secrets.get_mut(g)) { s.gate.h = tall; }
            holes.push(hole(d.u - d.half, d.u + d.half, y0, y0 + tall, bricked && out)); } }
        let (z, v, out) = (q % 2 == 1, line(&self.plan.bodies[b].r, q) + if q < 2 { -t / 2. } else { t / 2. }, if q < 2 { 1. } else { -1. });
        // the walls along x stop against those along z
        let lo = if !z && s.lo < from + 0.01 && self.plan.walled(b, f, 3, q == 0) { s.lo + t } else { s.lo }; let hi = if !z && s.hi > to - 0.01 && self.plan.walled(b, f, 1, q == 0) { s.hi - t } else { s.hi };
        if s.to.is_none() {
            for c in &self.plan.bodies[b].cells { let (_, e) = run(c, q); if e < to - 0.1 && (line(c, q) - line(&self.plan.bodies[b].r, q)).abs() < 0.02 { m.keep_clear(Space { d: 0.4, ..self.face(b, q, e - 0.24, e + 0.08, y0, y1).part(0., 0., -0.2, 0.32, y1 - y0, 0.) }); } }
            if f == 0 { for (i, r, _) in &self.kept { if matches!(self.plan.places[*i], Place::Room { body, .. } if body == b) { let g = 0.7; m.keep_clear(Space::over([r[0] - g, r[1] - g, r[2] + g, r[3] + g], y0, y1 - y0, 0)); } } }
            let at = self.face(b, q, s.lo, s.hi, y0, y1); let side = (q + 4 - self.job.face) % 4; let place = [["front", "side", "back", "side"][side], if f == 0 { "ground" } else { "upper" }];
            let mut p = m.tagged(pen, &place); if f + 1 == self.plan.bodies[b].floors { p = m.tagged(p, &["attic"]); } if self.is_party(b, q) { p = m.tagged(p, &["party"]); }
            p.solid = HAND; let n = m.calls.len(); m.grow("storey_face", at, p); let r = at.right(); let k = if z { r[1] } else { r[0] };
            let mut stains = vec![]; for c in m.take(n) { if c.word == "stain" { stains.push(c); continue; } if c.word != "hole" { m.calls.push(c); continue; } let a = if z { c.at.o[2] } else { c.at.o[0] }; let e = a + k * c.at.w; let (a, e) = (a.min(e).max(lo + 0.08), a.max(e).min(hi - 0.08)); if e - a > 0.1 { self.windows.push((f, strip(q, line(&self.plan.bodies[b].r, q), a - 0.1, e + 0.1, -t - 0.2, 0.), c.at.o[1] - y0 - 0.05)); holes.push(hole(a, e, c.at.o[1].max(y0 + 0.02), (c.at.o[1] + c.at.h).min(y1 - 0.12), bricked && f == 0)); } }
            for c in stains { self.stain(m, &c, &holes, if z { 2 } else { 0 }); }
        }
        m.keep.truncate(kept); let decay = m.decay; let p = m.named(pen, "wall"); m.k.name = p.path as usize; m.k.room = if s.to.is_some() { 1 } else { 0 };
        let mut look = m.look.clone(); if s.to.is_some() { look.proud = 0.; } m.k.wall(z, v, lo, hi, y0, y1, t, &look, &holes, out, &|x, z| decay.stands(x, z)); m.k.room = 0;
    }
    /// Covers a space on a wall but for the openings in it. `axis` is the one the wall runs along.
    fn stain(&self, m: &mut Maker, c: &Call, holes: &[Hole], axis: usize) {
        let from = c.at.o[axis]; let way = c.at.right()[axis / 2]; let mut parts = vec![[0., 0., c.at.w, c.at.h]];
        for h in holes { let (a, b) = ((h.u0 - from) * way, (h.u1 - from) * way); parts = cut(parts, &[a.min(b), h.y0 - c.at.o[1], a.max(b), h.y1 - c.at.o[1]]); }
        for p in parts { m.block(c.at.part(p[0], p[1], 0., p[2] - p[0], p[3] - p[1], c.at.d), c.pen); }
    }
    fn partitions(&mut self, m: &mut Maker, b: usize, f: usize) {
        let cells = self.plan.bodies[b].cells.clone(); let (y0, y1) = (self.plan.y[f], self.plan.y[f + 1]); let pen = m.tagged(self.body_pen(b), &["indoors"]); let decay = m.decay; let mut look = m.look.clone(); if look.wall != WOOD { look.wall = PLASTER; } look.proud = 0.; look.wallc = lerp(look.wallc, [0.5, 0.45, 0.38], 0.4);
        for (i, a) in cells.iter().enumerate() { for c in &cells[i + 1..] { let Some((q, lo, hi)) = border(a, c) else { continue };
            let v = line(a, q) + if q < 2 { -PARTITION / 2. } else { PARTITION / 2. }; let mut holes = vec![];
            for d in &self.plan.doors { if d.body == Some(b) && d.cell == Some(i) && d.q == q && d.f == f && d.u > lo && d.u < hi { let way = face(a, q, d.u - d.half, d.u + d.half, y0, y0 + 2.15); m.grow("inner_doorway", Space { d: PARTITION, ..way.part(0., 0., -PARTITION, way.w, way.h, 0.) }, Pen { solid: HAND, ..pen }); holes.push(hole(d.u - d.half, d.u + d.half, y0, y0 + 2.15, false)); } }
            let e = 0.1; m.k.room = 1; let p = m.named(pen, "partition"); m.k.name = p.path as usize; m.k.wall(q % 2 == 1, v, lo + e, hi - e, y0, y1 - 0.06, PARTITION, &look, &holes, if q < 2 { 1. } else { -1. }, &|x, z| decay.stands(x, z)); m.k.room = 0; } }
    }
    /// Up to a door or a porch, if its floor is higher than a stride.
    fn steps(&self, m: &mut Maker, d: &Door) {
        let y = self.plan.y[0]; let (a, b) = (self.plan.high(d.a), self.plan.high(d.b)); if d.f > 0 || (a - b).abs() < 0.25 { return; }
        let d = &if a > b { *d } else { Door { q: (d.q + 2) % 4, ..*d } }; let n = (y / 0.2).ceil() as usize; let p = m.named(self.pen, "steps");
        for i in 1..n { let deep = (n - i) as f32 * 0.32; let r = strip(d.q, d.line, d.u - d.half - 0.3, d.u + d.half + 0.3, 0., deep); m.block(Space::over(r, -0.3, 0.3 + y * i as f32 / n as f32, d.q), Pen { paint: paint("stone"), ..p }); }
    }
    /// A roof on posts, with the way through left open.
    fn porch(&mut self, m: &mut Maker, b: usize) {
        let r = self.plan.bodies[b].r; let pen = self.body_pen(b); let kept = m.keep.len();
        for d in &self.plan.doors { let q = strip(d.q, d.line, d.u - 0.75, d.u + 0.75, -0.9, 1.2 + self.plan.y[0]); if meets(&q, &r, 0.) { m.keep_clear(Space::over(q, 0., 2.2, 0)); } }
        for q in 0..4 { for s in self.open_side(&r, b, q) { let y = self.plan.y[0]; let at = self.face(b, q, s.0, s.1, y, y + self.porch_high()); m.grow("colonnade", Space { d: 0.3, ..at.part(0., 0., -0.3, at.w, at.h, 0.) }, pen); } }
        m.keep.truncate(kept);
    }
    fn porch_high(&self) -> f32 { (self.plan.y[1] - self.plan.y[0]).min(2.9) - 0.1 }
    /// The stretches of a side that no body of the building stands against.
    fn open_side(&self, r: &Rect, me: usize, q: usize) -> Vec<(f32, f32)> {
        let l = line(r, q); let (a, b) = run(r, q); let mut v = vec![strip(q, l, a, b, 0., 0.1)];
        for (i, o) in self.plan.bodies.iter().enumerate() { if i != me { v = cut(v, &o.r); } }
        v.iter().map(|s| run(s, q)).filter(|s| s.1 - s.0 > 0.3).collect()
    }

    /// What runs the whole height of a front: plinth, pilasters, buttresses, cornice; and what stands at the corners.
    fn dress(&mut self, m: &mut Maker) {
        self.hands(m, 0);
        for b in 0..self.plan.bodies.len() {
            let body = &self.plan.bodies[b]; if body.open { continue; } let (floors, r, pen) = (body.floors, body.r, body.pen); let y = self.plan.y.clone();
            for q in 0..4 {
                if self.is_party(b, q) { continue; }
                // openings keep their places
                let kept = m.keep.len(); for d in &self.plan.doors { if d.body == Some(b) && d.q == q && d.cell.is_none() { m.keep_clear(Space { d: 1.6, ..face(&r, q, d.u - d.half - 0.12, d.u + d.half + 0.12, y[d.f], y[d.f] + 2.6).part(0., 0., -0.2, 2. * d.half + 0.24, 2.6, 0.) }); } }
                let outside = |f: usize| -> Vec<(f32, f32)> { if f >= floors { vec![] } else { self.plan.side(b, f, q).iter().filter(|s| s.to.is_none()).map(|s| (s.lo, s.hi)).collect() } };
                for f in 0..floors { for s in outside(f) { if f > 0 && outside(f - 1).contains(&s) { continue; } let mut g = f + 1; while outside(g).contains(&s) { g += 1; }
                    let mut p = m.tagged(pen, &[["front", "side", "back", "side"][(q + 4 - self.job.face) % 4]]); if f == 0 { p = m.tagged(p, &["ground"]); } if g == floors { p = m.tagged(p, &["attic"]); }
                    p.solid = HAND; let at = self.face(b, q, s.0, s.1, y[f], y[g] - 0.012); if f == 0 { m.grow("foot", face(&r, q, s.0, s.1, 0., y[0] + 0.02), p); } m.grow("dress", at, p); } }
                m.keep.truncate(kept);
                // the corner between this side and the next one round to its right
                let next = (q + 1) % 4; let end = |f: usize, k: usize| -> bool { let s = self.plan.side(b, f, k); let high = matches!((k, k == q), (0, true) | (3, true) | (1, false) | (2, false)); let s = if high { s.last() } else { s.first() }; s.map_or(false, |s| s.to.is_none()) };
                if self.is_party(b, next) { continue; }
                let from = (0..floors).find(|f| (*f..floors).all(|g| end(g, q) && end(g, next))); if let Some(f) = from { let s = Space::over(r, y[f], y[floors] - y[f] - 0.012, q); m.grow("corner", s.part(s.w - 0.5, 0., s.d - 0.5, 0.5, s.h, 0.5), Pen { solid: HAND, ..pen }); }
            }
        }
    }

    /// Earth, or stone in steps, piled against and over whatever is to be buried, with a cutting left to every door.
    fn heap(&mut self, m: &mut Maker) {
        let tag = m.g.tag("buried"); let bodies: Vec<usize> = (0..self.plan.bodies.len()).filter(|b| self.plan.bodies[*b].pen.tags & tag != 0).collect(); if bodies.is_empty() { return; }
        self.hands(m, 0); let pen = m.named(self.pen, "mound"); let y = self.plan.y.clone(); let n = |m: &mut Maker, k: &str| m.number(k, pen); let (reach, step, round, cap) = (n(m, "heap_reach"), n(m, "heap_step"), n(m, "heap_round"), n(m, "heap_cap")); let of = paint(m.word("heap_of", pen));
        let tall = bodies.iter().map(|b| y[self.plan.bodies[*b].floors]).fold(0., f32::max) + cap; let layers = (tall / step).ceil() as usize; let each = tall / layers as f32;
        { let r = self.plan.bodies[bodies[0]].r; if !self.plan.bodies[bodies[0]].lookout { self.out.peak = Some([(r[0] + r[2]) / 2., tall, (r[1] + r[3]) / 2.]); } }
        // open ground is kept clear, and so is every room
        let mut clear: Vec<Rect> = self.plan.doors.iter().filter(|d| d.b == 0).map(|d| strip(d.q, d.line, d.u - 1.15, d.u + 1.15, 0., 30.)).collect(); for b in &bodies { clear = cut(clear, &self.plan.bodies[*b].r); } clear.extend(self.plan.yards.iter().map(|y| y.r));
        // stones set round its foot, and a frame of big ones where each cutting opens
        let foot = |b: usize, o: f32| { let r = self.plan.bodies[b].r; [r[0] - o, r[1] - o, r[2] + o, r[3] + o] }; let out = reach + 0.1;
        for &b in &bodies { let r = foot(b, out); for q in 0..4 { let (a, z) = run(&r, q); let mut v = vec![strip(q, line(&r, q), a, z, 0., 0.45)]; for c in clear.iter().chain(self.plan.bodies.iter().filter(|o| o.pen.tags & tag == 0).map(|o| &o.r)) { v = cut(v, c); } for &o in &bodies { if o != b { v = cut(v, &foot(o, out)); } } for s in v { let (a, z) = run(&s, q); if z - a > 0.7 { m.grow("kerb", Space::over(s, 0., 1.1, q), pen); } } } }
        for d in self.plan.doors.iter().filter(|d| d.b == 0 && d.body.map_or(false, |b| bodies.contains(&b))) { let s = Space::over(strip(d.q, d.line, d.u - 1.85, d.u + 1.85, reach * 0.55, reach * 0.55 + 0.8), 0., 3.4, d.q); m.grow("portal", s, pen); }
        for k in 0..layers {
            let (lo, hi) = (k as f32 * each, (k + 1) as f32 * each); let t = (lo + each * 0.5) / tall; let mut done: Vec<Rect> = vec![];
            for &b in &bodies {
                let body = &self.plan.bodies[b]; let r = body.r; let half = ((r[2] - r[0]).min(r[3] - r[1]) / 2. - 0.3).min(2.6); let top = y[body.floors]; let e = -half + (reach + half) * (1. - t.powf(round)).max(0.) + m.k.g.r(-0.13, 0.13); let e = if lo < top + 0.3 { e.max(0.25) } else { e };
                let mut v = vec![[r[0] - e, r[1] - e, r[2] + e, r[3] + e]]; for c in &clear { v = cut(v, c); } for c in &done { v = cut(v, c); }
                // whatever is not itself under the heap at this height keeps its own shape; what is, is hollow
                for (c, o) in self.plan.bodies.iter().enumerate() { let own = bodies.contains(&c); if !own || o.lookout || lo < y[o.floors] - 0.05 { let g = if own { -0.03 } else { 0.02 }; v = cut(v, &[o.r[0] - g, o.r[1] - g, o.r[2] + g, o.r[3] + g]); } }
                done.push([r[0] - e, r[1] - e, r[2] + e, r[3] + e]); let from = if k == 0 { -2. } else { lo };
                for q in v { if q[2] - q[0] > 0.1 && q[3] - q[1] > 0.1 { m.block(Space::over(q, from, hi - from, 0), Pen { paint: of, tone: if k % 3 == 1 { 0.9 } else { 1.04 }, ..pen }); } }
            }
        }
    }

    // ---- floors

    fn floors(&mut self, m: &mut Maker) {
        let y = self.plan.y.clone(); let ruin = self.job.state.ruin;
        for b in 0..self.plan.bodies.len() {
            let body = &self.plan.bodies[b]; let (r, floors, open, terrace, lookout, pen) = (body.r, body.floors, body.open, body.shape.terrace, body.lookout, body.pen); let cells = body.cells.clone();
            let p = m.named(pen, "footing"); self.hands(m, 0); let e = 0.08 - 0.004 * b as f32; m.block(Space::over([r[0] - e, r[1] - e, r[2] + e, r[3] + e], -2.4, 2.38 + y[0] - 0.003 * b as f32, 0), Pen { paint: paint("rubble"), ..p });
            m.k.room = if open { 0 } else { 1 }; for (c, _) in cells.iter().enumerate() { let i = self.plan.inner(b, c, 0); m.grow("paving", Space::over([i[0] - 0.05, i[1] - 0.05, i[2] + 0.05, i[3] + 0.05], y[0] - 0.02, 0.02, self.job.face), m.tagged(pen, &["ground"])); }
            m.k.room = 0; if open { continue; }
            for f in 1..=floors {
                self.hands(m, f - 1); let mut slab = r; for q in 0..4 { let g = f - 1; let own = self.plan.side(b, g, q).iter().all(|s| s.mine); let e = if own { 0.05 } else { 0.012 }; match q { 0 => slab[3] -= e, 1 => slab[2] -= e, 2 => slab[1] += e, _ => slab[0] += e } }
                let mut parts = vec![slab]; if f < floors || lookout { for s in &self.plan.stairs { if s.f + 1 == f { for h in &s.holes { if meets(h, &r, 0.) { parts = cut(parts, &[h[0] - 0.02, h[1] - 0.02, h[2] + 0.02, h[3] + 0.02]); } } } } }
                let last = f == floors; let thick = if last && terrace { 0.28 } else { 0.1 }; let top = if last { y[f] - if terrace { -0.004 } else { 0.03 } } else { y[f] + 0.004 };
                m.k.room = if last && terrace { 0 } else { 1 }; let p = m.named(pen, if last { "ceiling" } else { "floor" });
                for a in parts { for a in if ruin > 0. { shards(a, 1.6) } else { vec![a] } { let c = [(a[0] + a[2]) / 2., (a[1] + a[3]) / 2.]; if ruin > 0. && m.decay.stands(c[0], c[1]) < y[f] + 0.4 { continue; } m.block(Space::over(a, top - thick, thick, 0), Pen { paint: paint(if last && terrace { "wall" } else { "wood" }), tone: 1.2, ..p }); } }
                m.k.room = 1; if ruin <= 0.3 { for c in 0..cells.len() { let i = self.plan.inner(b, c, f - 1); let s = Space::over(i, top - thick - 0.2, 0.2, if i[2] - i[0] > i[3] - i[1] { 0 } else { 1 }); let kept = m.keep.len(); if !last || lookout { for s in &self.plan.stairs { if s.f + 1 == f { for h in &s.holes { m.keep_clear(Space::over(*h, top - 1., 1., 0)); } } } } m.grow("ceiling", s, pen); m.keep.truncate(kept); } }
                m.k.room = 0;
            }
        }
    }
    fn climbs(&mut self, m: &mut Maker) {
        m.k.room = 1; self.hands(m, 0);
        for s in &self.plan.stairs {
            let (y, p) = (self.plan.y[s.f], m.named(self.pen, "stairs")); let rise = self.plan.y[s.f + 1] - y; let c = m.k.g.r(1.1, 1.35);
            for (r, top) in &s.treads { if *top > rise - 0.01 { continue; } let low = (top - 0.45).max(-0.02); m.block(Space::over(*r, y + low, top - low, 0), Pen { paint: paint("wood"), tone: c, ..p }); }
            // a rail along the open side of the well
            let room = match self.plan.places[s.to] { Place::Room { body, cell, f } => self.plan.inner(body, cell, f), _ => continue };
            for h in &s.holes { for q in 0..4 { let l = line(h, q); if (l - line(&room, q)).abs() < 0.12 { continue; } let edge = strip(q, l, run(h, q).0, run(h, q).1, 0., 0.06); let clear = &s.clear[1]; if s.holes.iter().any(|o| o != h && meets(o, &edge, 0.05)) || meets(clear, &edge, 0.02) || s.treads.last().map_or(false, |t| meets(&t.0, &edge, 0.02)) { continue; } m.grow("rail", Space::over(edge, y + rise, 0.9, q), p); } }
        }
        m.k.room = 0;
    }

    // ---- hearth

    /// A place against a wall of the main room with nothing in front of it on any floor.
    fn find_hearth(&mut self, m: &mut Maker) -> Option<Hearth> {
        let body = self.plan.bodies.iter().position(|b| !b.open)?; if m.number("hearths", self.body_pen(body)) < 0.5 { return None; }
        let floors = self.plan.bodies[body].floors;
        for i in 0..16 {
            let cell = 0; let inner = self.plan.inner(body, cell, 0); let q = if i < 6 { (self.job.face + 2) % 4 } else { m.k.g.n(4) }; let (a, b) = run(&inner, q); if b - a < 2. { continue; }
            let u = if i == 0 { (a + b) / 2. } else { m.k.g.r(a + 0.75, b - 0.75) }; let l = line(&inner, q); let r = strip(q, l, u - 0.7, u + 0.7, -0.75, 0.);
            if (line(&self.plan.bodies[body].cells[cell], q) - line(&self.plan.bodies[body].r, q)).abs() > 0.02 || (0..floors).any(|f| self.plan.busy[f].iter().any(|b| meets(b, &r, 0.))) { continue; }
            let blocks = |i: usize| self.plan.ground(i).map_or(false, |mut g| { g.take(strip(q, l, u - 0.7, u + 0.7, -0.5, 0.)); !g.is_open() });
            if (0..self.plan.places.len()).any(|i| matches!(self.plan.places[i], Place::Room { body: b, cell: c, f } if b == body && c == cell && f < floors) && blocks(i)) { continue; }
            return Some(Hearth { body, cell, q, u, line: l });
        }
        None
    }
    /// The hearth and its stack, which goes up through every floor and out of the roof.
    fn stack(&mut self, m: &mut Maker) {
        let Some(h) = &self.hearth else { return }; self.hands(m, 0); let y = &self.plan.y; let pen = m.named(self.body_pen(h.body), "hearth"); let deep = 0.5;
        m.k.room = 1; m.grow("hearth", Space::over(strip(h.q, h.line, h.u - 0.7, h.u + 0.7, -deep, 0.), y[0], (y[1] - y[0] - 0.1).max(1.), (h.q + 2) % 4), pen);
        let body = &self.plan.bodies[h.body]; let top = y[body.floors]; let flue = strip(h.q, h.line, h.u - 0.42, h.u + 0.42, -deep, 0.); if y[1] < top - 0.1 { m.block(Space::over(flue, y[1] - 0.1, top - y[1] + 0.1, h.q), pen); }
        m.k.room = 0; let up = self.out.top.max(top) + 0.5; if self.job.state.ruin < 0.5 { m.grow("chimney", Space::over(flue, top - 0.1, up - top + 0.1, h.q), pen); }
        if self.job.state.lived { self.out.smokes.push([(flue[0] + flue[2]) / 2., up + 0.5, (flue[1] + flue[3]) / 2.]); }
    }

    // ---- roofs

    fn roofs(&mut self, m: &mut Maker) {
        self.hands(m, 1); let y = self.plan.y.clone(); let mut highest = 0f32;
        for b in 0..self.plan.bodies.len() {
            let body = &self.plan.bodies[b]; let (r, floors, open, pen) = (body.r, body.floors, body.open, body.pen); let base = if open { y[0] + self.porch_high() } else { y[floors] };
            let mut edges = [Edge::Free; 4]; let mut most = 30f32; let mut against: Option<(f32, usize)> = None; let along_x = |r: &Rect| r[2] - r[0] > r[3] - r[1];
            for q in 0..4 { if self.is_party(b, q) { edges[q] = Edge::Flush; } }
            for (c, o) in self.plan.bodies.iter().enumerate() { if c == b || o.open { continue; } let Some((q, lo, hi)) = border(&r, &o.r) else { continue }; let (a, e) = run(&r, q); if hi - lo < (e - a) * 0.3 { continue; }
                let mine = if open { 0 } else { floors }; if o.floors > mine { edges[q] = Edge::Flush; let room = y[o.floors] - base + 0.3; most = most.min(room); if against.map_or(true, |a| hi - lo > a.0) { against = Some((hi - lo, q)); } } else if o.floors == mine { edges[q] = if along_x(&r) == (q % 2 == 1) && along_x(&o.r) != along_x(&r) && !o.shape.terrace { Edge::Into } else { Edge::Flush }; } }
            // a lean-to slopes away from what it leans on, and across, never along
            let away = against.map_or(self.job.face, |a| (a.1 + 2) % 4); let sides = if along_x(&r) { [0, 2] } else { [1, 3] }; let long = (r[2] - r[0]).max(r[3] - r[1]) > 1.4 * (r[2] - r[0]).min(r[3] - r[1]);
            let face = if sides.contains(&away) || !long { away } else if edges[sides[0]] == Edge::Free { sides[0] } else { sides[1] }; let gable_front = pen.tags & m.g.tag("gables") != 0;
            if self.job.state.ruin < 0.75 { let shape = self.plan.bodies[b].shape.clone(); let top = roof::cover(m, pen, &shape, roof::Site { r, y: base, most, q: face, edges, gable_front }); highest = highest.max(top); if b == 0 { self.out.deck = top; } if b == 0 || top > self.out.top { self.out.top = top; }
                // no window looks into a roof
                m.keep_clear(Space::over([r[0] - 0.3, r[1] - 0.3, r[2] + 0.3, r[3] + 0.3], base - 0.1, top - base + 0.2, 0)); }
        }
    }

    // ---- out of doors

    fn yards(&mut self, m: &mut Maker) {
        self.hands(m, 0);
        for i in 0..self.plan.yards.len() {
            let (r, pen) = (self.plan.yards[i].r, self.plan.yards[i].pen); m.grow("yard_floor", Space::over(r, 0., 0.05, self.job.face), pen);
            let sides = [0, 1, 2, 3].map(|q| { let (a, b) = run(&r, q); let mut v = vec![strip(q, line(&r, q), a, b, 0., 0.1)]; for o in self.plan.bodies.iter().map(|b| &b.r).chain(self.plan.yards.iter().map(|y| &y.r)) { v = cut(v, o); } v });
            for q in 0..4 { let l = line(&r, q); let mut v = sides[q].clone();
                // where two meet at a corner, one stops short
                if q % 2 == 1 { for (k, at) in [(2, r[1]), (0, r[3])] { let meet = if q == 1 { r[2] } else { r[0] }; if sides[k].iter().any(|s| (run(s, k).0 - meet).abs() < 0.05 || (run(s, k).1 - meet).abs() < 0.05) { v = cut(v, &strip(q, l, at - 0.3, at + 0.3, -0.1, 0.2)); } } }
                let gates: Vec<Door> = self.plan.doors.iter().filter(|d| d.body.is_none() && d.q == q && (d.line - l).abs() < 0.02 && self.plan.places[d.a] == Place::Yard(i) && !matches!(self.plan.places[d.b], Place::Porch(_))).copied().collect();
                for d in &gates { let at = face(&r, q, d.u - d.half, d.u + d.half, 0., 2.3); m.grow("gate", Space { d: 0.36, ..at.part(0., 0., -0.36, at.w, 2.3, 0.) }, pen); v = cut(v, &strip(q, l, d.u - d.half, d.u + d.half, -0.1, 0.2)); }
                for s in v { let (a, b) = run(&s, q); if b - a > 0.15 { let at = face(&r, q, a, b, 0., 2.6); m.grow("yard_wall", Space { d: 0.3, ..at.part(0., 0., -0.3, at.w, 2.6, 0.) }, pen); } } }
        }
    }

    // ---- rooms

    fn furnish(&mut self, m: &mut Maker) {
        let lived = self.job.state.lived && !self.job.state.bricked; let n = self.plan.places.len(); self.hands(m, 0);
        // how each place is come to: by a door or by a stair, from a place reached before
        let mut from: Vec<Option<(usize, Result<usize, usize>)>> = vec![None; n]; let mut order = vec![0]; let mut k = 0;
        while k < order.len() { let at = order[k]; k += 1; for (i, d) in self.plan.doors.iter().enumerate() { if d.gate == Some(1) { continue; } for (a, b) in [(d.a, d.b), (d.b, d.a)] { if a == at && b != 0 && from[b].is_none() { from[b] = Some((a, Ok(i))); order.push(b); } } } for (i, s) in self.plan.stairs.iter().enumerate() { if s.from == at && from[s.to].is_none() { from[s.to] = Some((at, Err(i))); order.push(s.to); } } }
        let mut grounds: Vec<Option<Ground>> = vec![];
        for i in 0..n { let g = if i == 0 { None } else { self.fit_out(m, i) }; grounds.push(g); }
        if self.job.state.ruin > 0. || self.job.state.bricked { return; } let _ = lived;
        // the walk into each, starting from where its neighbour was come into
        let arrive = |i: usize| -> Spot { match from[i] { Some((_, Ok(d))) => { let d = &self.plan.doors[d]; if d.a == i { d.pa } else { d.pb } } Some((_, Err(s))) => self.plan.stairs[s].exit, None => [0.; 2] } };
        for &i in &order[1..] {
            let (a, how) = from[i].unwrap(); let y = |i: usize| self.plan.high(i); let mut way: Vec<V3> = vec![];
            let mut walk = |to: Spot| { if a == 0 { return true; } match grounds[a].as_ref().and_then(|g| g.path(arrive(a), to)) { Some(p) => { way.extend(p.iter().map(|p| [p[0], y(a), p[1]])); true } None => false } };
            let ok = match how { Ok(d) => { let d = &self.plan.doors[d]; let (near, far) = if d.a == a { (d.pa, d.pb) } else { (d.pb, d.pa) }; let ok = walk(near); if ok { way.push([near[0], y(a), near[1]]); way.push([far[0], y(i), far[1]]); } if a == 0 { self.out.doors.push(near); } ok }
                Err(s) => { let s = &self.plan.stairs[s]; let ok = walk(s.foot); if ok { way.push([s.foot[0], y(a), s.foot[1]]); way.extend(s.turns.iter().map(|t| [t[0], t[1] + y(a), t[2]])); way.push([s.exit[0], y(i), s.exit[1]]); } ok } };
            if ok { self.out.ways.push(way); }
        }
        // doors that nobody had to come in by
        for (i, d) in self.plan.doors.iter().enumerate() { if d.b == 0 && !matches!(from[d.a], Some((_, Ok(k))) if k == i) { let y = self.plan.high(d.a); self.out.ways.push(vec![[d.pa[0], y, d.pa[1]], [d.pb[0], 0., d.pb[1]]]); self.out.doors.push(d.pb); self.out.more += 1; } }
        self.out.rooms = self.plan.places.iter().enumerate().filter(|(i, p)| match p { Place::Outside => false, Place::Yard(_) => from[*i].is_some(), Place::Room { body, f, .. } => *f < self.plan.bodies[*body].floors + self.plan.bodies[*body].lookout as usize, _ => true }).count();
    }
    fn fit_out(&mut self, m: &mut Maker, i: usize) -> Option<Ground> {
        let place = self.plan.places[i]; let face = self.job.face;
        let (r, f, pen, tags, rule): (Rect, usize, Pen, Vec<&str>, &str) = match place {
            Place::Room { body, cell, f } => { let b = &self.plan.bodies[body]; if f >= b.floors { return None; } let main = body == 0 && cell == 0 && f == 0; (self.plan.inner(body, cell, f), f, b.pen, vec!["indoors", if main { "main" } else if f > 0 { "upper" } else { "back" }], "furnish") }
            Place::Yard(k) => (self.plan.yards[k].r, 0, self.plan.yards[k].pen, vec![], "yard_things"), Place::Porch(k) => (self.plan.bodies[k].r, 0, self.plan.bodies[k].pen, vec![], "porch_things"), Place::Outside => return None };
        let g = self.floor_of(i)?; let behind = self.is_behind(i); let far = self.plan.seal.as_ref().map_or(false, |s| s.far == i);
        let indoors = matches!(place, Place::Room { .. }); let mut pen = m.tagged(pen, &tags); if behind { pen = m.tagged(pen, &["sealed"]); if self.outcome == "home" { pen = m.tagged(pen, &["lived"]); } }
        let high = self.plan.y.get(f + 1).map_or(2.6, |y| y - self.plan.y[f]) - 0.35; let at = Space::over(r, self.plan.high(i), high, face); m.k.room = indoors as usize; m.ground = Some(g);
        if far { let was = std::mem::replace(&mut m.decay, Decay::NONE); m.grow(outcome_rule(self.outcome), at, pen); m.decay = was; }
        // somebody keeps a light where there is something to be done, and under the ground
        if indoors && f == 0 && (self.kept.iter().any(|k| k.0 == i) || pen.tags & m.g.tag("buried") != 0) { m.grow("vigil", at, pen); }
        if self.job.state.ruin <= 0.6 { m.grow(rule, at, pen); } m.k.room = 0; m.ground.take()
    }
    /// The floor of a place with its hearth, its windows, and what has been given room before anything else.
    fn floor_of(&self, i: usize) -> Option<Ground> {
        let place = self.plan.places[i]; let mut g = self.plan.ground(i)?;
        if let (Some(h), Place::Room { body, cell, .. }) = (&self.hearth, place) { if h.body == body && h.cell == cell { g.take(strip(h.q, h.line, h.u - 0.7, h.u + 0.7, -0.5, 0.)); if matches!(place, Place::Room { f: 0, .. }) { g.open.push(strip(h.q, h.line, h.u - 0.5, h.u + 0.5, -0.9, 0.)); } } }
        if let Place::Room { f, .. } = place { g.sills = self.windows.iter().filter(|w| w.0 == f).map(|w| (w.1, w.2)).collect(); }
        for (k, r, front) in &self.kept { if *k == i { g.take(*r); g.open.push(*front); } }
        Some(g)
    }
}

/// What is grown where something is to be found.
pub fn outcome_rule(outcome: &str) -> &'static str { crate::grammar::world().name(crate::grammar::world().rule(&format!("found_{outcome}"))) }
fn paint(name: &str) -> usize { PAINTS.iter().position(|p| *p == name).unwrap() }
/// A stretch of side q of a rectangle, as a flat space that faces out.
fn face(r: &Rect, q: usize, lo: f32, hi: f32, y0: f32, y1: f32) -> Space { let s = Space::over(*r, y0, y1 - y0, q).side(0); let (from, to) = run(r, q); s.part(if q == 0 || q == 3 { lo - from } else { to - hi }, 0., 0., hi - lo, y1 - y0, 0.) }
fn shards(r: Rect, size: f32) -> Vec<Rect> { let (a, b) = ((((r[2] - r[0]) / size).ceil() as usize).max(1), (((r[3] - r[1]) / size).ceil() as usize).max(1)); let (w, d) = ((r[2] - r[0]) / a as f32, (r[3] - r[1]) / b as f32); (0..a * b).map(|k| { let (i, j) = ((k % a) as f32, (k / a) as f32); [r[0] + i * w, r[1] + j * d, r[0] + (i + 1.) * w - 0.01, r[1] + (j + 1.) * d - 0.01] }).collect() }
