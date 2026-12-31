//! An island that is one mountain, in worlds set to have one: a trail winds up it from the shore to the summit, through sections that each ask for
//! some way of moving, one at a time to begin with and three together at the end. What is not trail is too steep to walk and has nothing to hold.
use crate::mesh::{dot, norm, V3};
use crate::noise::*;
use std::f32::consts::TAU;

/// Metres from the middle: where the trail begins to wind, and where it ends.
const FOOT: f32 = 205.;
const HEAD: f32 = 84.;
/// Metres across, by half, of the top. Straight stretches cut across the round of the mountain, so the last of them come this near.
const TOP: f32 = 50.;
const SHORE: f32 = 430.;
const DEEP_SEA: f32 = 690.;
/// Past this the land is the world's own.
pub const REACH: f32 = 860.;

/// How high the meadow at its foot lies.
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
const LAST_RISE: f32 = 25.;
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

/// No more than one is new in any section, and none asks for the same as the last.
const SECTIONS: [&[Move]; 12] = [&[Climb], &[Jump], &[Crawl], &[Run], &[Tips], &[Climb, Leap], &[Jump, Climb], &[Run, Jump], &[Tips, Climb], &[Jump, Climb, Leap], &[Run, Jump, Climb], &[Climb, Tips, Run]];

/// What a block of the trail is there for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role { /** to stand on, and to catch the edge of */ Footing, /** nothing to hold, and no way over */ Blank, /** bare, to run along */ Runway, /** in a wall across the trail */ Rung, /** in the face beside it */ Hold, /** the same, for fingertips only */ Tip }
/// Its middle is given from the foot of the mountain's middle; `half` is along the trail, up, and out from the mountain.
#[derive(Clone, Debug)]
pub struct Block { pub mid: V3, pub half: V3, /** the planes it has broken off along: which way each looks, and how far that way from the middle */ pub cracks: Vec<(V3, f32)>, pub along: [f32; 2], /** away from the mountain */ pub out: [f32; 2], pub role: Role }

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
        let turned = |[l, u, o]: V3| [along[0] * l + out[0] * o, u, along[1] * l + out[1] * o];
        let place = |b: Block| { let [s, y, d] = b.mid; Block { cracks: b.cracks.iter().map(|(n, far)| (turned(*n), *far)).collect(), mid: [from[0] + along[0] * (hard[0] + s) + out[0] * d, foot + y, from[1] + along[1] * (hard[0] + s) + out[1] * d], along, out, ..b } };
        Stretch { from, to, along, out, long, turn, low, high, moves: course.moves, hard, climbs: over, steps: course.steps.iter().map(|[s, y]| [s + hard[0], *y]).collect(), chasms: course.chasms.iter().map(|c| c.map(|s| s + hard[0])).collect(), blocks: course.blocks.into_iter().map(place).collect() }
    }

    /// How far round the trail goes in all.
    fn end(&self) -> f32 { self.stretches.last().unwrap().turn[1] }

    /// How high the trail ends. From there it is a walk to the peak.
    fn brow(&self) -> f32 { self.stretches.last().unwrap().high }

    pub fn summit(&self) -> f32 { self.peak(0.) }

    fn peak(&self, far: f32) -> f32 { self.brow() + LAST_RISE * ((TOP - HALF - far) / (TOP - HALF - 16.)).clamp(0., 1.) }

    /// How far from the middle the trail is, and how high, so far round. Before its beginning it is meadow, and past its end summit.
    fn trail(&self, turn: f32) -> (f32, f32) {
        if turn < 0. { return (FOOT - 6. * turn, MEADOW); }
        let Some(s) = self.stretches.iter().find(|s| turn < s.turn[1]) else { return (mix(HEAD, TOP, smooth(0., 1.2, turn - self.end())), self.brow()) };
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
        let windings = (self.end() / TAU) as i32 + 1;
        let mut lower = self.trail(turn - TAU);
        if far > lower.0 - HALF { return self.meadow(far - lower.0, far, x, z); }
        for k in 0..=windings {
            let upper = self.trail(turn + k as f32 * TAU);
            if far > upper.0 - HALF { return self.wall(lower, upper, turn, far, x, z); }
            lower = upper;
        }
        self.peak(far)
    }

    /// From one winding of the trail up to the next: sheer over the one and under the other, and steep and broken between.
    fn wall(&self, (outer, low): (f32, f32), (inner, high): (f32, f32), turn: f32, far: f32, x: f64, z: f64) -> f32 {
        let (a, b) = (outer - HALF, inner + HALF);
        if far <= b { return high; }
        let (up, wide) = (high - low, (a - b).max(1.));
        let t = (a - far) / wide;
        let t = (t + self.raggedness(x, z) * t * (1. - t)).clamp(0., 1.);

        // what of it is a wall over the one, and under the other. Where there is little to climb it is one wall, too much for a jump
        let (over, under) = if up < 45. && low > MEADOW { (0.85, 0.08) } else { let under = (11. / up.max(1.)).clamp(0.2, 0.9); (0.45 * (1. - under), under) };
        let (near, last) = ((5. / wide).min(0.3), 1. - (3.2 / wide).min(0.4));
        let aside = if turn.cos() > 0. { (far * turn.sin()).abs() } else { far }; // from the line along which the summit is seen from the shore
        let h = low + up * (over * smooth(0., near, t) + (1. - over - under) * t + under * smooth(last, 1., t)) + horn(self.seed, x, z, t) * smooth(25., 90., up) * smooth(22., 50., aside);
        if t < last { h.min(high - 10. * smooth(0.45, 0.75, t)) } else { h } // or one could step across to the trail from there
    }

    fn raggedness(&self, x: f64, z: f64) -> f32 { 0.5 * noise(self.seed ^ 703, x / 26., z / 26.) + 0.25 * noise(self.seed ^ 704, x / 11., z / 11.) }

    fn meadow(&self, past_foot: f32, far: f32, x: f64, z: f64) -> f32 {
        let shore = SHORE + 34. * noise(self.seed ^ 705, x / 120., z / 120.);
        let rolls = 3.2 * noise(self.seed ^ 706, x / 48., z / 48.) * smooth(8., 45., past_foot);
        let inland = shore - far;
        if inland > 0. { (MEADOW + rolls) * smooth(0., 75., inland) + 0.6 * smooth(0., 6., inland) } else { -11. * smooth(0., -70., inland) }
    }

    /// Metres to the middle of the trail, or to the way there from the shore.
    pub fn to_trail(&self, x: f64, z: f64) -> f32 {
        let (turn, far) = self.polar(x, z);
        let windings = (0..).map(|k| turn + k as f32 * TAU).take_while(|t| *t < self.end());
        windings.map(|t| (far - self.trail(t).0).abs()).fold(self.to_approach(x as f32, z as f32), f32::min)
    }

    fn to_approach(&self, x: f32, z: f32) -> f32 {
        let ([ax, az], [bx, bz]) = (self.at(0., FOOT), self.at(0., SHORE + 40.));
        let t = (((x - ax) * (bx - ax) + (z - az) * (bz - az)) / (FOOT - SHORE - 40.).powi(2)).clamp(0., 1.);
        (x - mix(ax, bx, t)).hypot(z - mix(az, bz, t))
    }

    /// How far trees may stand there, 0 to 1: not between the shore and the way up, from where the summit is to be seen.
    pub fn leaves_trees(&self, x: f64, z: f64) -> f32 {
        let from_foot = (x.hypot(z) as f32 - FOOT).max(0.);
        smooth(8., 22., self.to_approach(x as f32, z as f32) - 0.42 * from_foot)
    }

    /// How far rock may show, 0 to 1: not where the trail goes.
    pub fn leaves_rock(&self, x: f64, z: f64) -> f32 { smooth(HALF - 0.4, HALF + 1.6, self.to_trail(x, z)) }

    /// What of the trail is in a tile or close to it, in the tile's own places; nothing if the tile is off the mountain.
    pub fn blocks_about(&self, x0: f64, z0: f64, size: f32, past: f32) -> Option<Vec<Block>> {
        let mid = size as f64 / 2.;
        if (x0 + mid).hypot(z0 + mid) > (FOOT + 30. + size) as f64 { return None; }
        let own = |b: &Block| Block { mid: [(b.mid[0] as f64 - x0) as f32, b.mid[1], (b.mid[2] as f64 - z0) as f32], ..b.clone() };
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
            let rests = s.hard[0] - REST + 1.5;
            let ([x, z], names) = ([s.from[0] + s.along[0] * rests, s.from[1] + s.along[1] * rests], s.moves.iter().map(|m| format!("\"{}\"", m.name())).collect::<Vec<_>>());
            format!("{{\"x\":{x},\"z\":{z},\"y\":{},\"yaw\":{},\"long\":{},\"up\":{},\"moves\":[{}]}}", s.height(rests), (-s.along[0]).atan2(-s.along[1]), s.hard[1] - s.hard[0] + REST, s.climbs, names.join(","))
        }).collect();
        format!("{{\"x\":{x},\"z\":{z},\"yaw\":{},\"sections\":[{}]}}", x.atan2(z), spots.join(","))
    }
}

/// Pinnacles on the walls, or the mountain would look like a pile of drums.
fn horn(seed: u32, x: f64, z: f64, t: f32) -> f32 { 95. * (noise(seed ^ 707, x / 37., z / 37.) - 0.12).max(0.) * smooth(0.12, 0.4, t) * smooth(0.97, 0.75, t) }

/// How far round the middle a straight line so long goes, from one distance to another.
fn turned_by(long: f32, from: f32, to: f32) -> f32 { ((from * from + to * to - long * long) / (2. * from * to)).clamp(-1., 1.).acos() }

impl Stretch {
    /// How high it is where what is hard begins.
    #[cfg(test)]
    pub fn foot(&self) -> f32 { self.height(self.hard[0] - 0.1 - UNDERCUT) }

    /// How high the ground is once past what is hard.
    #[cfg(test)]
    pub fn far_side(&self) -> f32 { self.height(self.hard[1] + UNDERCUT + 0.5) }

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

/// From where to where along the trail, up, and out.
type Sides = [[f32; 2]; 3];
fn mid(r: [f32; 2]) -> f32 { (r[0] + r[1]) / 2. }
fn half(r: [f32; 2]) -> f32 { (r[1] - r[0]) / 2. }

/// Works its way along a section, from footing to footing. Places are so far along, up from where it began, and out from the middle of the trail;
/// `d` is how far out whoever has come so far will be.
struct Course { moves: &'static [Move], g: Rng, s: f32, y: f32, d: f32, blocks: Vec<Block>, steps: Vec<[f32; 2]>, chasms: Vec<[f32; 2]> }

/// All of these are what the climber can do with something to spare, and cannot do without it: see tests/mountain.py.
const GAP: f32 = 3.2;
const GAP_TO_CATCH: f32 = 3.1;
const RUN_OVER: f32 = 7.6;
const TIPS_OVER: f32 = 5.1;
const WALL: f32 = 5.4;
const OUT_OF_REACH: f32 = 2.3;
const LOW: f32 = 1.32;

/// How far out from the middle of the trail the face beside it stands.
const FACE: f32 = -0.95;
const RUNG: f32 = 0.48;
const TALL: f32 = 5.;

impl Course {
    fn new(moves: &'static [Move], g: Rng) -> Course { Course { moves, g, s: 0., y: 0., d: 0., blocks: vec![], steps: vec![], chasms: vec![] } }

    fn lay(&mut self) {
        self.cairn();
        self.lay_moves();
        self.flanks();
    }

    /// Sheer rock on both sides of all that is hard, or there would be ways round it.
    fn flanks(&mut self) {
        let (from, to) = (-FOOTING - 0.5, self.s + FOOTING);
        self.broken(Role::Blank, [from, to], [-CHASM - 3., self.y.max(0.) + 8.5], [-HALF - 5.5, -HALF - 0.3], 0.);
    }

    fn lay_moves(&mut self) {
        let does = |m: Move| self.moves.contains(&m);
        match self.moves {
            [Climb] => self.climb(WALL, None),
            [Crawl] => self.crawl(),
            [Climb, Leap] => self.climb(3. + OUT_OF_REACH + 0.95, Some(2.6)),
            [Climb, Tips, Run] => { self.climb(WALL, None); self.s += 5.8; self.over_nothing(|c| { c.tips(); c.ledge(4.); c.run(); }); }
            _ if does(Climb) => self.over_nothing_to_a_wall(does(Leap)),
            _ => self.over_nothing(|c| match c.moves { [Jump] => c.jumps(), [Run] => c.run(), [Tips] => c.tips(), _ => { c.run_and_jump_off(); c.s += GAP; } }),
        }
    }

    fn put(&mut self, role: Role, along: [f32; 2], up: [f32; 2], out: [f32; 2]) { self.put_broken(role, [along, up, out], &[]); }

    /// `cracks` are given from where the section begins.
    fn put_broken(&mut self, role: Role, sides: Sides, cracks: &[(V3, f32)]) {
        let middle = sides.map(mid);
        self.blocks.push(Block { cracks: cracks.iter().map(|(n, far)| (*n, far - dot(*n, middle))).collect(), mid: middle, half: sides.map(half), along: [0.; 2], out: [0.; 2], role });
    }

    /// The same, shattered: whole it is just what was asked for, but it has cracked along slanting planes, and at its front each piece has lost up to so much.
    fn broken(&mut self, role: Role, along: [f32; 2], up: [f32; 2], out: [f32; 2], lost: f32) { self.shatter(role, [along, up, out], vec![], lost); }

    /// Less what is past a plane, so that it has no square outline.
    fn sloped(&mut self, role: Role, sides: Sides, at: V3, n: V3, lost: f32) { self.shatter(role, sides, vec![(n, dot(n, at))], lost); }

    /// Something that has come down and lies there.
    fn boulder(&mut self, [s, y, d]: V3, size: f32) {
        let mut half = || size * self.g.r(0.75, 1.2);
        let sides = [[s - half(), s + half()], [y - 0.2, y + 1.3 * half()], [d - half(), d + half()]];
        let cracks: Vec<(V3, f32)> = (0..7).map(|_| {
            let n = norm([self.g.r(-1., 1.), self.g.r(-0.1, 1.), self.g.r(-1., 1.)]);
            (n, dot(n, [s, y + 0.4 * size, d]) + size * self.g.r(0.55, 0.85))
        }).collect();
        self.put_broken(Role::Blank, sides, &cracks);
    }

    fn shatter(&mut self, role: Role, sides: Sides, cracks: Vec<(V3, f32)>, lost: f32) {
        let long = |k: usize| sides[k][1] - sides[k][0];
        let k = (0..3).max_by(|a, b| long(*a).total_cmp(&long(*b))).unwrap();
        if long(k) < self.g.r(2., 4.4) { return self.shard(role, sides, cracks, lost); }

        let mut n = [0f32; 3].map(|_| self.g.r(-0.34, 0.34));
        n[k] = 1.;
        if k == 1 { n[0] *= 0.4; } // or it would be a stair
        let through: V3 = std::array::from_fn(|q| mix(sides[q][0], sides[q][1], if q == k { self.g.r(0.36, 0.64) } else { 0.5 }));
        let far = dot(n, through);
        for (sign, part) in [(1., [sides[k][0], through[k]]), (-1., [through[k], sides[k][1]])] {
            let mut piece = sides;
            let slack = 0.34 * (0..3).filter(|q| *q != k).map(long).sum::<f32>() / 2.; // the crack slants, so either piece may go this far past it
            piece[k] = [(part[0] - if sign < 0. { slack } else { 0. }).max(sides[k][0]), (part[1] + if sign > 0. { slack } else { 0. }).min(sides[k][1])];
            let own = [&cracks[..], &[(n.map(|v| v * sign), far * sign - 0.008)]].concat();
            if long(k) < 2.6 || self.g.yes(0.04) { self.shard(role, piece, own, lost); } else { self.shatter_part(role, piece, part[1] - part[0], own, lost); }
        }
    }

    /// Goes on with a piece, whose own size along its last crack is less than its bounds.
    fn shatter_part(&mut self, role: Role, sides: Sides, size: f32, cracks: Vec<(V3, f32)>, lost: f32) {
        if size < 1.1 || cracks.len() > 6 { self.shard(role, sides, cracks, lost); } else { self.shatter(role, sides, cracks, lost); }
    }

    fn shard(&mut self, role: Role, sides: Sides, mut cracks: Vec<(V3, f32)>, lost: f32) {
        if lost > 0. {
            let (up, out) = (self.g.r(-0.03, 0.03), self.g.r(-0.03, 0.03));
            let front = sides[0][0] + up.abs() * half(sides[1]) + out.abs() * half(sides[2]) + self.g.r(0., lost);
            let n = [-1., up, out];
            cracks.push((n, dot(n, [front, mid(sides[1]), mid(sides[2])])));
        }
        self.put_broken(role, sides, &cracks);
    }

    /// Something to stand on that comes up from the bottom of the chasm, and is widest at the top.
    fn pillar(&mut self, along: [f32; 2], out: [f32; 2]) {
        let (top, thick) = (self.y + 0.05, self.g.r(1.2, 2.));
        self.broken(Role::Footing, along, [top - thick, top], out, 0.);
        let in_by = [0; 4].map(|_| self.g.r(0.1, 0.5));
        self.broken(Role::Blank, [along[0] + in_by[0], along[1] - in_by[1]], [self.y - CHASM, top - thick], [out[0] + in_by[2], out[1] - in_by[3]], 0.2);
    }

    fn bank(&mut self, from: f32) { self.pillar([from, from + FOOTING], [-HALF - 1.2, HALF + 1.4]); }

    fn chasm_since(&mut self, from: f32) { self.chasms.push([from - UNDERCUT, self.s + UNDERCUT]); }

    /// A chasm all across the trail, from a footing to a footing, with something in between.
    fn over_nothing(&mut self, between: impl FnOnce(&mut Course)) {
        let from = self.s;
        self.bank(from - FOOTING);
        between(self);
        self.bank(self.s);
        self.chasm_since(from);
    }

    /// The same, but the far side is a wall to be caught in the air, and climbed.
    fn over_nothing_to_a_wall(&mut self, leap: bool) {
        let from = self.s;
        self.bank(from - FOOTING);
        if self.moves.contains(&Run) { self.run_and_jump_off(); }
        if self.moves.contains(&Tips) { self.tips(); } else { self.s += GAP_TO_CATCH; }
        self.chasm_since(from);
        self.climb(if leap { 2.4 + OUT_OF_REACH + 0.95 } else { 4.4 }, leap.then_some(2.));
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
    fn face(&mut self, role: Role, along: [f32; 2]) {
        let up = [self.y - CHASM, self.y + TALL + self.g.r(0., 1.5)];
        let out = [-HALF - 2.5, FACE];
        let falls = ([self.g.r(-0.3, 0.3), 1., -0.2], [mix(along[0], along[1], 0.5), up[1] - 0.8, FACE]); // its top, away and to one side
        if role == Role::Blank { return self.sloped(role, [along, up, out], falls.1, falls.0, 0.); }
        let top = (falls.0, dot(falls.0, falls.1));
        let (at, slant) = (mix(along[0], along[1], self.g.r(0.4, 0.6)), self.g.r(-0.12, 0.12)); // a run goes on over a crack that stands upright
        let through = dot([1., slant, 0.], [at, up[1] - 3., 0.]);
        self.put_broken(role, [along, up, out], &[([1., slant, 0.], through), top]);
        self.put_broken(role, [along, up, out], &[([-1., -slant, 0.], -through), top]);
    }

    fn run(&mut self) { self.face(Role::Runway, [self.s - 2.5, self.s + RUN_OVER + 1.5]); self.s += RUN_OVER; }

    /// The wall ends in the air. The next footing is further out, and is got to by pushing off.
    fn run_and_jump_off(&mut self) {
        self.face(Role::Runway, [self.s - 2.5, self.s + RUN_OVER]);
        self.s += RUN_OVER + 1.4;
        self.d = 1.9;
        self.pillar([self.s, self.s + 3.6], [0.1, 3.9]);
        self.s += 3.6;
    }

    /// Good holds, further apart than an arm goes, with an edge for fingertips from each to the next.
    fn tips(&mut self) {
        let (from, high) = (self.s, self.y + 1.8);
        self.face(Role::Blank, [from - 1.5, from + TIPS_OVER + 1.5]);
        let mut hold = |role: Role, at: f32, half: f32, proud: f32| self.put(role, [from + at - half, from + at + half], [high - 0.2, high], [FACE - 0.1, FACE + proud]);
        for (at, half) in [(0.1, 0.24), (2.6, 0.45), (5.2, 0.5)] { hold(Role::Hold, at, half, 0.15); }
        for at in [0.62, 1.12, 1.62, 1.95, 3.25, 3.75, 4.25, 4.46] { hold(Role::Tip, at, 0.2, 0.024); }
        self.s += TIPS_OVER;
        self.d = 0.2;
    }

    /// A wall across the trail, with rungs up it; or none for a way above `leap`, and then a good one.
    fn climb(&mut self, tall: f32, leap: Option<f32>) {
        let over_nothing = !self.chasms.is_empty();
        self.wall_across(tall, if over_nothing { CHASM } else { 2. });
        self.rungs(if over_nothing { -0.5 } else { 1.55 }, tall, leap);
        self.s += 1.;
        self.y += tall;
        self.steps.push([self.s - 1. + UNDERCUT, self.y]);
    }

    fn wall_across(&mut self, tall: f32, deep: f32) {
        let (s, y) = (self.s, self.y);
        let (bottom, top) = (y - deep, y + tall + 0.05);
        let edge = [s, y, HALF + 5.]; // it falls back toward the top, but so steeply that nobody hops up its edge
        let slope = [0., self.g.r(0.09, 0.16), 1.];
        let wide = [-HALF - 1.6, HALF + 7.];
        self.sloped(Role::Blank, [[s, s + FOOTING], [bottom, top - 1.1], wide], edge, slope, 0.07);
        self.sloped(Role::Footing, [[s, s + FOOTING], [top - 1.1, top], wide], edge, slope, 0.05);

        let shoulder = self.g.r(1.5, 3.5);
        self.broken(Role::Blank, [s - 0.4, s + FOOTING], [bottom, top + shoulder], [-HALF - 4., -HALF + 0.6], 0.3);
        for (d, size) in [(self.d + 2.7, 0.5), (self.d + 3.7, 0.85), (-HALF + 0.9, 1.1)] {
            let (along, size) = (self.g.r(0.6, 2.), size * self.g.r(0.8, 1.2));
            if d < HALF - 0.6 { self.boulder([s + along, top, d], size); }
        }
    }

    fn rungs(&mut self, from: f32, tall: f32, mut leap: Option<f32>) {
        let y = self.y;
        let mut high = y + from;
        let (mut aside, mut side_before, mut half_before) = (self.d, 1f32, 0.);
        while high < y + tall - 0.4 {
            if let Some(from) = leap.take_if(|l| high > y + *l - 0.12) { // from one good hold to another
                self.rung(y + from, aside, 0.4);
                self.rung(y + from + OUT_OF_REACH, aside, 0.75);
                high = y + from + OUT_OF_REACH + RUNG;
                half_before = 0.;
                continue;
            }
            let half = self.g.r(0.11, 0.24);
            let side = if (aside - self.d).abs() > 1.2 { (self.d - aside).signum() } else if self.g.yes(0.8) { -side_before } else { side_before };
            aside += side * (half + half_before + self.g.r(0.03, 0.12)); // clear of the last, or it would leave no room for a hand
            (side_before, half_before) = (side, half);
            let near = high + self.g.r(-0.03, 0.03);
            self.rung(near, aside, half);
            if high > y + 1.6 && self.g.yes(0.2) { // and some that one might go by instead, but not where the wall is caught
                let (to, half) = (aside + side * self.g.r(0.95, 1.4), self.g.r(0.1, 0.24));
                self.rung(near, to, half);
            }
            high += RUNG / 2.;
        }
    }

    fn rung(&mut self, high: f32, aside: f32, half: f32) {
        let (proud, thick) = (self.g.r(0.1, 0.2), self.g.r(0.17, 0.23)); // less thick than this would leave fingers nothing to feel
        let front = self.s - proud;
        let under = |lean: f32, side: f32| { let n = [-0.6, -0.75, lean]; (n, dot(n, [front + 0.03, high - thick, aside + side * half])) };
        self.put_broken(Role::Rung, [[front, self.s + 0.3], [high - thick, high], [aside - half, aside + half]], &[under(0., 0.), under(0.5, 0.6), under(-0.5, -0.6)]);
    }

    /// Three stones on one another, where a section begins.
    fn cairn(&mut self) {
        let mut high = -0.1;
        for half in [0.34, 0.26, 0.17] {
            let (thick, aside) = (half * self.g.r(0.9, 1.2), self.g.r(-0.05, 0.05));
            self.put(Role::Blank, [aside - REST - half, aside - REST + half], [high, high + thick], [HALF - 1.1 - half, HALF - 1.1 + half]);
            high += thick;
        }
    }

    /// What has come down across the trail, with room under it to go on hands and knees.
    fn crawl(&mut self) {
        let (y, long) = (self.y, 5.5);
        self.put(Role::Blank, [0.3, long - 0.4], [y + LOW, y + 3.4], [-HALF, HALF + 0.6]);
        let (lean, over) = (self.g.r(0.2, 0.5) * if self.g.yes(0.5) { 1. } else { -1. }, y + 5.4);
        self.sloped(Role::Blank, [[0., long], [y + 3., y + 8.5], [-HALF - 3., HALF + 1.2]], [0., over, 0.], [0., 1., lean], 0.3);
        self.boulder([1.6, y + 5., 2.6], 1.5);
        self.boulder([1.2, y - 0.1, HALF - 0.3], 1.1);
        self.broken(Role::Blank, [-0.3, long], [y - 1.5, y + 5.4], [-HALF - 3., -1.5], 0.3);
        self.broken(Role::Blank, [0.4, long + 0.4], [y - 6., y + 4.8], [1.9, HALF + 2.4], 0.3);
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

    /// Nothing is lying about there that would take one past a section: only the summit has anything, and no road leads into the sea.
    #[test] fn nobody_has_left_anything_on_it() {
        for seed in 0..6 {
            let mut w = World::new(seed);
            w.raise_mountain();
            let mut plain = World::new(seed);
            for (i, j) in (-7..=7).flat_map(|i| (-7..=7).map(move |j| (i, j))) {
                if w.kind(i, j) == crate::world::Kind::Empty || (i, j) == (0, 0) { continue; }
                let (mut mesh, mut blocks) = (vec![], vec![]);
                let told = crate::sites::build(&mut w, i, j, &mut mesh, &mut blocks);
                let s = w.site(i, j);
                for b in blocks.chunks(crate::shared::BLOCK.len()) { let far = (s.x + b[0] as f64).hypot(s.z + b[2] as f64); assert!(far > SHORE as f64 + 60., "world {seed}: something of {i},{j} is {far} m from the middle; {told:.80}"); }
            }
let mut cuts = 0;
            for k in 0..720 { let at = |r: f64| { let a = k as f64 / 720. * std::f64::consts::TAU; (a.cos() * r, a.sin() * r) }; for r in [900., 1070., 1090.] { let ((x, z), (u, v)) = (at(r), at(r + 0.5)); cuts += ((w.height(x, z) - w.height(u, v)).abs() > (plain.height(x, z) - plain.height(u, v)).abs().max(1.) + 2.) as i32; } }
            assert!(cuts < 12, "world {seed}: the land is cut off all along a circle, in {cuts} places");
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
