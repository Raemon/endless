//! An island that is one mountain, in worlds set to have one: a trail winds up it from the shore to the summit, through sections that each ask for
//! some way of moving, one at a time to begin with and three together at the end. What is not trail is too steep to walk and has nothing to hold.
use crate::mesh::V3;
use crate::noise::*;
use std::f32::consts::TAU;

/// Metres from the middle: where the trail begins and ends to wind, and how far out the land is not the world's own.
const FOOT: f32 = 178.;
const HEAD: f32 = 54.;
const SHORE: f32 = 400.;
const DEEP_SEA: f32 = 660.;
pub const REACH: f32 = 860.;

const MEADOW: f32 = 8.;
/// Half the width of the trail's ledge.
const HALF: f32 = 4.6;
/// How steeply it climbs between sections, rise over run.
const RAMP: f32 = 0.42;
/// Level ground at either end of a stretch, and on either side of what is hard in it.
const REST: f32 = 9.;
/// How much of a stretch, besides its level ground, goes up like that.
const APPROACH: f32 = 42.;
/// The peak stands so much over the end of the trail: enough to be seen from the shore over its brow.
const LAST_RISE: f32 = 20.;
/// How far down it is between footings.
const CHASM: f32 = 16.;
/// The land is drawn in pieces two metres across, so a chasm in it is this much wider at each end than the footings leave it.
const UNDERCUT: f32 = 3.4;
const FOOTING: f32 = 6.6;

/// A way of moving that a section cannot be passed without.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move { /** hand over hand */ Climb, /** at a run */ Jump, /** under something low */ Crawl, /** along a wall, over nothing */ Run, /** along an edge too thin to rest on */ Tips, /** from one hold to another out of reach */ Leap }
use Move::*;
impl Move { pub fn name(self) -> &'static str { match self { Climb => "climb", Jump => "jump", Crawl => "crawl", Run => "run", Tips => "tips", Leap => "leap" } } }

/// Each is met on its own first. No more than one is new in any section after that.
const SECTIONS: [&[Move]; 12] = [&[Climb], &[Jump], &[Crawl], &[Run], &[Tips], &[Climb, Leap], &[Jump, Climb], &[Run, Jump], &[Tips, Climb], &[Jump, Climb, Leap], &[Run, Jump, Climb], &[Climb, Tips, Run]];

/// What a block of the trail is there for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role { /** to stand on, and to catch the edge of */ Footing, /** nothing to hold, and no way over */ Blank, /** bare, to run along */ Runway, Hold, /** a hold for fingertips only */ Tip }
/// Its middle is given from the foot of the mountain's middle; `half` is along the trail, up, and out from the mountain.
#[derive(Clone, Copy, Debug)]
pub struct Block { pub mid: V3, pub half: V3, pub along: [f32; 2], pub role: Role }

/// A straight stretch of the trail, from one corner to the next, with one section on it.
#[derive(Clone, Debug)]
pub struct Stretch { pub from: [f32; 2], pub to: [f32; 2], pub along: [f32; 2], pub out: [f32; 2], pub long: f32, turn: [f32; 2], pub low: f32, pub high: f32, pub moves: &'static [Move], /** where the hard part begins and ends */ pub hard: [f32; 2], climbs: f32, /** from where on the ground is how much higher than where the hard part begins */ steps: Vec<[f32; 2]>, chasms: Vec<[f32; 2]>, pub blocks: Vec<Block> }

#[derive(Clone, Debug)]
pub struct Mountain { seed: u32, /** 1 or -1: which way round the trail goes */ way: f32, start: f32, pub stretches: Vec<Stretch> }

/// The ground at a spot, and how much it is the mountain's.
pub struct Land { pub h: f32, pub own: f32 }

impl Mountain {
    pub fn new(seed: u32) -> Mountain {
        let mut g = Rng::new(hash(seed, 0, 0, 701));
        let mut m = Mountain { seed, way: if g.yes(0.5) { 1. } else { -1. }, start: g.r(0., TAU), stretches: vec![] };
        let (mut turn, mut high) = (0., MEADOW);
        for (k, moves) in SECTIONS.iter().enumerate() {
            let far = |k: usize| mix(FOOT, HEAD, k as f32 / SECTIONS.len() as f32);
            let mut course = Course::new(moves, Rng::new(hash(seed, k as i32, 0, 702)));
            course.lay();
            let long = 4. * REST + APPROACH + course.s;
            let next = turn + turned_by(long, far(k), far(k + 1));
            let s = m.stretch([turn, next], [far(k), far(k + 1)], high, course);
            (turn, high) = (next, s.high);
            m.stretches.push(s);
        }
        m
    }

    /// Where a spot on the trail is, so far round and so far from the middle.
    fn at(&self, turn: f32, far: f32) -> [f32; 2] { let a = self.start + self.way * turn; [a.cos() * far, a.sin() * far] }

    fn stretch(&self, turn: [f32; 2], far: [f32; 2], low: f32, course: Course) -> Stretch {
        let (from, to) = (self.at(turn[0], far[0]), self.at(turn[1], far[1]));
        let long = (to[0] - from[0]).hypot(to[1] - from[1]);
        let along = [(to[0] - from[0]) / long, (to[1] - from[1]) / long];
        let mid = [(from[0] + to[0]) / 2., (from[1] + to[1]) / 2.];
        let out = if -along[1] * mid[0] + along[0] * mid[1] > 0. { [-along[1], along[0]] } else { [along[1], -along[0]] };

        let begins = (long - course.s) * 0.55;
        let hard = [begins, begins + course.s];
        let rises = |a: f32, b: f32| (b - a - 2. * REST).max(0.) * RAMP;
        let (foot, over) = (low + rises(0., hard[0]), course.y);
        let high = foot + over + rises(hard[1], long);
        let place = |b: Block| { let [s, y, d] = b.mid; Block { mid: [from[0] + along[0] * (hard[0] + s) + out[0] * d, foot + y, from[1] + along[1] * (hard[0] + s) + out[1] * d], along, ..b } };
        Stretch { from, to, along, out, long, turn, low, high, moves: course.moves, hard, climbs: over, steps: course.steps.iter().map(|[s, y]| [s + hard[0], *y]).collect(), chasms: course.chasms.iter().map(|c| c.map(|s| s + hard[0])).collect(), blocks: course.blocks.into_iter().map(place).collect() }
    }

    /// How high the trail ends. From there it is a walk to the peak.
    fn brow(&self) -> f32 { self.stretches.last().unwrap().high }

    pub fn summit(&self) -> f32 { self.peak(0.) }

    fn peak(&self, far: f32) -> f32 { self.brow() + LAST_RISE * smooth(HEAD - HALF, 12., far) }

    /// How far from the middle the trail is, and how high, so far round. Before its beginning it is meadow, and past its end summit.
    fn trail(&self, turn: f32) -> (f32, f32) {
        if turn < 0. { return (FOOT - 6. * turn, MEADOW); }
        let Some(s) = self.stretches.iter().find(|s| turn < s.turn[1]) else { return (HEAD, self.brow()) };
        let e = self.at(turn, 1.);
        let cross = |a: [f32; 2], b: [f32; 2]| a[0] * b[1] - a[1] * b[0];
        let t = (-cross(e, s.from) / cross(e, [s.to[0] - s.from[0], s.to[1] - s.from[1]])).clamp(0., 1.);
        let [x, z] = [mix(s.from[0], s.to[0], t), mix(s.from[1], s.to[1], t)];
        (x.hypot(z), s.height(t * s.long))
    }

    fn polar(&self, x: f64, z: f64) -> (f32, f32) {
        let far = x.hypot(z) as f32;
        ((((z.atan2(x) as f32) - self.start) * self.way).rem_euclid(TAU), far)
    }

    pub fn land(&self, x: f64, z: f64) -> Land {
        let (turn, far) = self.polar(x, z);
        if far >= REACH { return Land { h: 0., own: 0. }; }
        Land { h: self.height(turn, far, x, z), own: smooth(REACH, DEEP_SEA, far) }
    }

    fn height(&self, turn: f32, far: f32, x: f64, z: f64) -> f32 {
        let windings = (self.stretches.last().unwrap().turn[1] / TAU) as i32 + 1;
        let mut lower = self.trail(turn - TAU);
        if far > lower.0 - HALF { return self.meadow(far - lower.0, far, x, z); }
        for k in 0..=windings {
            let upper = self.trail(turn + k as f32 * TAU);
            if far > upper.0 - HALF { return self.wall(lower, upper, far, x, z); }
            lower = upper;
        }
        self.peak(far)
    }

    /// From one winding of the trail up to the next: sheer over the one and under the other, and steep and broken between.
    fn wall(&self, (outer, low): (f32, f32), (inner, high): (f32, f32), far: f32, x: f64, z: f64) -> f32 {
        let (a, b) = (outer - HALF, inner + HALF);
        if far <= b { return high; }
        let (up, wide) = (high - low, (a - b).max(1.));
        let t = (a - far) / wide;
        let ragged = 0.5 * noise(self.seed ^ 703, x / 26., z / 26.) + 0.25 * noise(self.seed ^ 704, x / 11., z / 11.);
        let t = (t + ragged * t * (1. - t)).clamp(0., 1.);
        let under = (11. / up.max(1.)).clamp(0.2, 0.9); // the last of it is a wall that is too much for a jump, however little there is to climb
        let over = (1. - under) * 0.45;
        let (near, last) = ((5. / wide).min(0.3), (3.2 / wide).min(0.4));
        low + up * (over * smooth(0., near, t) + (1. - over - under) * t + under * smooth(1. - last, 1., t))
    }

    fn meadow(&self, past_foot: f32, far: f32, x: f64, z: f64) -> f32 {
        let shore = SHORE + 34. * noise(self.seed ^ 705, x / 120., z / 120.);
        let rolls = 3.2 * noise(self.seed ^ 706, x / 48., z / 48.) * smooth(8., 45., past_foot);
        let inland = shore - far;
        if inland > 0. { (MEADOW + rolls) * smooth(0., 75., inland) + 0.6 * smooth(0., 6., inland) } else { -11. * smooth(0., -70., inland) }
    }

    /// Metres to the middle of the trail, or to the way there from the shore.
    pub fn to_trail(&self, x: f64, z: f64) -> f32 {
        let (turn, far) = self.polar(x, z);
        let windings = (0..3).map(|k| turn + k as f32 * TAU).filter(|t| *t < self.stretches.last().unwrap().turn[1]);
        windings.map(|t| (far - self.trail(t).0).abs()).fold(self.to_approach(x as f32, z as f32), f32::min)
    }

    fn to_approach(&self, x: f32, z: f32) -> f32 {
        let ([ax, az], [bx, bz]) = (self.at(0., FOOT), self.at(0., SHORE));
        let t = (((x - ax) * (bx - ax) + (z - az) * (bz - az)) / (FOOT - SHORE).powi(2)).clamp(0., 1.);
        (x - mix(ax, bx, t)).hypot(z - mix(az, bz, t))
    }

    /// How far rock may show, 0 to 1: not where the trail goes.
    pub fn leaves_rock(&self, x: f64, z: f64) -> f32 { smooth(HALF - 0.4, HALF + 1.6, self.to_trail(x, z)) }

    /// What of the trail is in a tile or close to it, in the tile's own places; nothing if the tile is off the mountain.
    pub fn blocks_about(&self, x0: f64, z0: f64, size: f32, past: f32) -> Option<Vec<Block>> {
        let mid = size as f64 / 2.;
        if (x0 + mid).hypot(z0 + mid) > (FOOT + 30. + size) as f64 { return None; }
        let own = |b: &Block| Block { mid: [(b.mid[0] as f64 - x0) as f32, b.mid[1], (b.mid[2] as f64 - z0) as f32], ..*b };
        let is_near = |b: &Block| { let r = b.half[0].hypot(b.half[2]) + past; [b.mid[0], b.mid[2]].iter().all(|v| *v > -r && *v < size + r) };
        Some(self.stretches.iter().flat_map(|s| &s.blocks).map(own).filter(is_near).collect())
    }

    /// Where one starts: on the shore, at the foot of the way up.
    fn beach(&self) -> [f32; 2] {
        let far = (0..90).map(|k| SHORE + 45. - k as f32).find(|far| { let [x, z] = self.at(0., *far).map(|v| v as f64); self.land(x, z).h > 1.4 });
        self.at(0., far.unwrap_or(SHORE - 30.))
    }

    /// For the page: where one starts, and where each section does, with what it asks for.
    pub fn json(&self) -> String {
        let [x, z] = self.beach();
        let spots: Vec<String> = self.stretches.iter().map(|s| {
            let at = |d: f32| [s.from[0] + s.along[0] * d, s.from[1] + s.along[1] * d];
            let ([x, z], names) = (at(s.hard[0] - REST), s.moves.iter().map(|m| format!("\"{}\"", m.name())).collect::<Vec<_>>());
            format!("{{\"x\":{x},\"z\":{z},\"y\":{},\"yaw\":{},\"long\":{},\"up\":{},\"moves\":[{}]}}", s.height(s.hard[0] - REST), (-s.along[0]).atan2(-s.along[1]), s.hard[1] - s.hard[0] + REST, s.climbs, names.join(","))
        }).collect();
        format!("{{\"x\":{x},\"z\":{z},\"yaw\":{},\"summit\":{},\"half\":{HALF},\"sections\":[{}]}}", x.atan2(z), self.summit(), spots.join(","))
    }
}

/// How far round the middle a straight line so long goes, from one distance to another.
fn turned_by(long: f32, from: f32, to: f32) -> f32 { ((from * from + to * to - long * long) / (2. * from * to)).clamp(-1., 1.).acos() }

impl Stretch {
    /// How high the ground of the trail is so far along it. Under a chasm's footings it has fallen away already.
    fn height(&self, s: f32) -> f32 {
        let [a, b] = self.hard;
        let ramp = |s: f32, from: f32, to: f32| (s - from - REST).clamp(0., (to - from - 2. * REST).max(0.)) * RAMP;
        let foot = self.low + ramp(a, 0., a);
        let ground = foot + self.steps.iter().rev().find(|[from, _]| s > *from).map_or(0., |step| step[1]);
        if self.chasms.iter().any(|[c, d]| s > *c && s < *d) { return (ground - CHASM).max(MEADOW + 1.); }
        if s < a { self.low + ramp(s, 0., a) } else { ground + ramp(s, b, self.long) }
    }
}

/* ---- What a section is made of ---- */

/// Works its way along a section, from footing to footing. Places are so far along, up from where it began, and out from the middle of the trail.
struct Course { moves: &'static [Move], g: Rng, s: f32, y: f32, blocks: Vec<Block>, steps: Vec<[f32; 2]>, chasms: Vec<[f32; 2]> }

/// All of these are what the climber can do with something to spare, and cannot do without it: see tests/mountain.py.
const GAP: f32 = 3.2;
const GAP_TO_CATCH: f32 = 3.1;
const RUN_OVER: f32 = 7.6;
const TIPS_OVER: f32 = 5.7;
const WALL: f32 = 5.4;
const OUT_OF_REACH: f32 = 2.05;
const LOW: f32 = 1.32;

/// How far out from the middle of the trail the face beside it stands.
const FACE: f32 = -0.95;
const RUNG: f32 = 0.48;
const TALL: f32 = 5.;

impl Course {
    fn new(moves: &'static [Move], g: Rng) -> Course { Course { moves, g, s: 0., y: 0., blocks: vec![], steps: vec![], chasms: vec![] } }

    fn lay(&mut self) {
        let does = |m: Move| self.moves.contains(&m);
        match self.moves {
            [Climb] => self.climb(WALL, None),
            [Crawl] => self.crawl(),
            [Climb, Leap] => self.climb(3. + OUT_OF_REACH + 1.4, Some(2.6)),
            [Climb, Tips, Run] => { self.climb(WALL, None); self.s += 5.; self.over_nothing(|c| { c.tips(); c.ledge(4.); c.run(); }); }
            _ if does(Climb) => self.over_nothing_to_a_wall(does(Leap)),
            _ => self.over_nothing(|c| match c.moves { [Jump] => c.jumps(), [Run] => c.run(), [Tips] => c.tips(), _ => { c.run_and_jump_off(); c.s += GAP; } }),
        }
    }

    fn put(&mut self, role: Role, along: [f32; 2], up: [f32; 2], out: [f32; 2]) {
        let mid = |r: [f32; 2]| (r[0] + r[1]) / 2.;
        let half = |r: [f32; 2]| (r[1] - r[0]) / 2.;
        self.blocks.push(Block { mid: [mid(along), mid(up), mid(out)], half: [half(along), half(up), half(out)], along: [0.; 2], role });
    }

    /// Something to stand on that comes up from the bottom of the chasm, in courses, none of them standing further out than the top.
    fn pillar(&mut self, along: [f32; 2], out: [f32; 2]) {
        let (top, thick) = (self.y + 0.05, self.g.r(1.1, 1.9));
        self.put(Role::Footing, along, [top - thick, top], out);
        let mut high = top - thick;
        while high > self.y - CHASM {
            let (low, mut inset) = (high - self.g.r(2.2, 4.5), || self.g.r(0.05, 0.4));
            let (a, b) = ([along[0] + inset(), along[1] - inset()], [out[0] + inset(), out[1] - inset()]);
            self.put(Role::Blank, a, [low, high], b);
            high = low;
        }
    }

    /// A chasm all across the trail, from a footing to a footing, with something in between.
    fn over_nothing(&mut self, between: impl FnOnce(&mut Course)) {
        let from = self.s;
        self.pillar([from - FOOTING, from], [-HALF - 1.2, HALF + 1.4]);
        between(self);
        self.pillar([self.s, self.s + FOOTING], [-HALF - 1.2, HALF + 1.4]);
        self.chasms.push([from - UNDERCUT, self.s + UNDERCUT]);
    }

    /// The same, but the far side is a wall to be caught in the air, and climbed.
    fn over_nothing_to_a_wall(&mut self, leap: bool) {
        let from = self.s;
        self.pillar([from - FOOTING, from], [-HALF - 1.2, HALF + 1.4]);
        if self.moves.contains(&Run) { self.run_and_jump_off(); self.s += GAP_TO_CATCH; } else if self.moves.contains(&Tips) { self.tips(); } else { self.s += GAP_TO_CATCH; }
        self.chasms.push([from - UNDERCUT, self.s + UNDERCUT]);
        self.climb(if leap { 2.4 + OUT_OF_REACH + 1.4 } else { 4.4 }, leap.then_some(2.));
    }

    fn jumps(&mut self) {
        for _ in 0..2 {
            self.s += GAP;
            let aside = self.g.r(-1., 1.);
            self.pillar([self.s, self.s + 3.], [aside - 1.7, aside + 1.7]);
            self.s += 3.;
        }
        self.s += GAP;
    }

    fn ledge(&mut self, long: f32) { self.pillar([self.s, self.s + long], [-HALF, HALF * 0.4]); self.s += long; }

    /// The face of the mountain, stood out to beside the trail.
    fn face(&mut self, role: Role, along: [f32; 2]) { let tall = TALL + self.g.r(0., 1.5); self.put(role, along, [self.y - CHASM, self.y + tall], [-HALF - 2.5, FACE]); }

    fn run(&mut self) { self.face(Role::Runway, [self.s - 2.5, self.s + RUN_OVER + 1.5]); self.s += RUN_OVER; }

    /// The wall ends in the air. The next footing is further out, and is got to by pushing off.
    fn run_and_jump_off(&mut self) {
        self.face(Role::Runway, [self.s - 2.5, self.s + RUN_OVER]);
        self.s += RUN_OVER + 1.4;
        self.pillar([self.s, self.s + 3.6], [0.1, 3.9]);
        self.s += 3.6;
    }

    /// Good holds, further apart than an arm goes, with an edge for fingertips from each to the next.
    fn tips(&mut self) {
        let (from, high) = (self.s, self.y + 1.95);
        self.face(Role::Blank, [from - 1.5, from + TIPS_OVER + 1.5]);
        let mut hold = |role: Role, at: f32, half: f32, proud: f32| self.put(role, [from + at - half, from + at + half], [high - 0.16, high], [FACE - 0.1, FACE + proud]);
        for at in [0.3, 2.75, 5.2] { hold(Role::Hold, at, 0.24, 0.15); }
        for at in [0.85, 1.35, 1.85, 2.3, 3.3, 3.8, 4.3, 4.75] { hold(Role::Tip, at, 0.2, 0.028); }
        self.s += TIPS_OVER;
    }

    /// A wall across the trail, with rungs up it; or none for a way above `leap`, and then a good one.
    fn climb(&mut self, tall: f32, leap: Option<f32>) {
        let (s, y) = (self.s, self.y);
        let bottom = if self.chasms.is_empty() { y - 2. } else { y - CHASM };
        let top = y + tall + 0.05;
        let mut from = -HALF - 1.6;
        while from < HALF { // side by side, as beds break, and all with the same face
            let wide = self.g.r(2.6, 4.4);
            let to = if HALF + 1.6 - from - wide < 2. { HALF + 1.6 } else { from + wide };
            self.put(Role::Footing, [s, s + FOOTING], [bottom, top], [from, to]);
            from = to;
        }

        let mut high = if self.chasms.is_empty() { y + 1.55 } else { y - 0.5 };
        let mut aside = 0.;
        while high < y + tall - 0.4 {
            if leap.is_some_and(|l| high > y + l && high < y + l + OUT_OF_REACH) {
                high = y + leap.unwrap() + OUT_OF_REACH;
                self.rung(high, aside, 0.75);
                high += RUNG;
                continue;
            }
            let (left, right) = (aside - self.g.r(0.2, 0.34), aside + self.g.r(0.2, 0.34));
            self.rung(high, left, 0.2);
            self.rung(high + 0.12, right, 0.2);
            aside = (aside + self.g.r(-0.22, 0.22)).clamp(-1.4, 1.4);
            high += RUNG;
        }
        self.s += 1.;
        self.y += tall;
        self.steps.push([s + UNDERCUT, self.y]);
    }

    fn rung(&mut self, high: f32, aside: f32, half: f32) {
        let (half, proud, thick) = (half * self.g.r(0.9, 1.3), self.g.r(0.12, 0.17), self.g.r(0.14, 0.24));
        self.put(Role::Hold, [self.s - proud, self.s + 0.1], [high - thick, high], [aside - half, aside + half]);
    }

    /// What has come down across the trail, with room under it to go on hands and knees.
    fn crawl(&mut self) {
        let (y, long) = (self.y, 5.5);
        self.put(Role::Blank, [0.2, long - 0.3], [y + LOW, y + 6.2], [-HALF - 2., HALF + 1.6]);
        self.put(Role::Blank, [0., long], [y - 1.5, y + 5.4], [-HALF - 2., -1.5]);
        self.put(Role::Blank, [0.6, long], [y - 6., y + 4.8], [1.9, HALF + 2.4]);
        self.s += long;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;

    const WORLDS: u32 = 40;
    /// Its beacon is at least so tall.
    const TOWER: f32 = 7.;

    #[test] fn the_summit_can_be_seen_from_the_shore_and_the_trail_gets_there() {
        for seed in 0..WORLDS {
            let m = Mountain::new(seed);
            assert!((130. ..330.).contains(&m.summit()), "world {seed} is {} m high", m.summit());
            assert_eq!(m.stretches.len(), SECTIONS.len());
            for pair in m.stretches.windows(2) { assert!((pair[0].high - pair[1].low).abs() < 0.01); }
            for s in &m.stretches { assert!(s.hard[0] > 1.9 * REST && s.hard[1] < s.long - REST, "world {seed}: {:?} leaves no room to rest, {:?} of {}", s.moves, s.hard, s.long); }
            let [x, z] = m.beach();
            let mut w = World::new(seed);
            w.raise_mountain();
            assert!((1. ..6.).contains(&w.height(x as f64, z as f64)), "world {seed} starts at {} m", w.height(x as f64, z as f64));
            let eye = w.height(x as f64, z as f64) + 1.6;
            for k in 1..100 { let t = k as f64 / 100. * 0.8; let h = w.height(x as f64 * (1. - t), z as f64 * (1. - t)); let line = mix(eye, m.summit() + TOWER, t as f32); assert!(h < line, "world {seed}: the summit is hidden"); }
        }
    }

    /// Where the trail is ledge the ground is as high as the trail says, and beside it is a wall.
    #[test] fn beside_the_trail_it_is_too_steep_to_walk() {
        for seed in 0..WORLDS {
            let m = Mountain::new(seed);
            for (k, s) in m.stretches.iter().enumerate() { for q in 0..20 {
                let d = s.long * (q as f32 + 0.5) / 20.;
                if s.chasms.iter().any(|[a, b]| d > a - 3. && d < b + 3.) || s.steps.iter().any(|step| (d - step[0]).abs() < 4.) { continue; }
                let at = |out: f32| { let [x, z] = [0, 1].map(|i| (s.from[i] + s.along[i] * d + s.out[i] * out) as f64); m.land(x, z).h };
                let up = s.height(d);
                assert!((at(0.) - up).abs() < 0.6, "world {seed}, {k}: the ledge is at {} and not {up}", at(0.));
                assert!((1..=14).any(|i| at(-(i as f32)) > up + 4.) || k + 3 > SECTIONS.len(), "world {seed}, {k}: no wall over the trail");
                if up > MEADOW + 5. { assert!((1..=14).any(|i| at(i as f32) < up - 4.), "world {seed}, {k}: no drop under it"); }
            } }
        }
    }
}
