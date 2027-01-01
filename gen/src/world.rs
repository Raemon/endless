//! The land: provinces with their own geology, rock worn into gullies, rivers that find their way downhill, and where things stand.
use crate::caves::{self, Cave};
use crate::haunt::{bears_trees, Haunt};
use crate::laws::Laws;
use crate::mountain::{self, Mountain};
use crate::mesh::{hex, lerp, mul, V3};
use crate::noise::*;
use crate::relief::{weathered, Build, Thick};
use crate::people::{self, Domain};
use std::rc::Rc;

pub const REGION: f64 = 1150.0; // metres between province centres
pub const CELL: f64 = 210.0; // metres between sites
const NODE: f64 = 330.0; // metres between the points rivers run through
pub const FORMS: usize = 12;

/// What a kind of country is like: temperature and moisture ranges, how hard water has cut it, over what distance, how wide its valleys are,
/// rock colours, soil, sand, and what the trees are doing.
struct Country { t: (f32, f32), m: (f32, f32), wear: f32, span: f32, valley: f32, rock: [u32; 3], soil: u32, sand: u32, trees: (f32, f32) }
const LAND: [Country; FORMS] = [
    Country { t: (0.45, 0.65), m: (0.5, 0.8), wear: 0.35, span: 190., valley: 170., rock: [0x9a978c, 0x8b8a80, 0xb5ad98], soil: 0x7a6247, sand: 0xc9b78f, trees: (0.25, 0.7) }, // downs
    Country { t: (0.4, 0.5), m: (0.5, 0.8), wear: 1.0, span: 330., valley: 120., rock: [0x7f7f80, 0x73777c, 0x8a8178], soil: 0x6a5a48, sand: 0xa39c8e, trees: (0.5, 0.9) }, // mountains
    Country { t: (0.75, 0.95), m: (0.08, 0.25), wear: 0.6, span: 95., valley: 110., rock: [0xb5633a, 0xc07a4c, 0xa95a42], soil: 0xb0714a, sand: 0xd6a577, trees: (0.05, 0.2) }, // mesas
    Country { t: (0.85, 1.0), m: (0.0, 0.1), wear: 0.0, span: 100., valley: 120., rock: [0xb98d5e, 0xa67a55, 0xc7a077], soil: 0xcfa56c, sand: 0xe0bd84, trees: (0.0, 0.04) }, // dunes
    Country { t: (0.45, 0.75), m: (0.5, 0.85), wear: 0.45, span: 120., valley: 90., rock: [0xd4cdbd, 0x8d8b86, 0x9c8f7e], soil: 0x86704f, sand: 0xe2d2a8, trees: (0.15, 0.55) }, // coast
    Country { t: (0.7, 0.9), m: (0.12, 0.3), wear: 0.4, span: 110., valley: 34., rock: [0xb8704a, 0xc98f63, 0xa8583c], soil: 0xa87550, sand: 0xcfa47c, trees: (0.05, 0.22) }, // canyon
    Country { t: (0.7, 0.9), m: (0.75, 1.0), wear: 0.3, span: 60., valley: 70., rock: [0x9b9d94, 0x878c85, 0xaaa79a], soil: 0x6b5a3c, sand: 0xb8a582, trees: (0.6, 1.0) }, // karst
    Country { t: (0.4, 0.75), m: (0.85, 1.0), wear: 0.0, span: 100., valley: 60., rock: [0x77756b, 0x84806f, 0x6d6e68], soil: 0x4e4231, sand: 0x8f8263, trees: (0.1, 0.4) }, // wetland
    Country { t: (0.45, 0.8), m: (0.3, 0.7), wear: 0.8, span: 150., valley: 90., rock: [0x3f3d40, 0x4a4442, 0x54413c], soil: 0x3d3532, sand: 0x35343a, trees: (0.05, 0.35) }, // volcano
    Country { t: (0.33, 0.45), m: (0.6, 0.9), wear: 0.3, span: 210., valley: 150., rock: [0x86857f, 0x969288, 0x7a7c7d], soil: 0x4a3c2e, sand: 0x9d9381, trees: (0.0, 0.12) }, // moor
    Country { t: (0.65, 0.9), m: (0.1, 0.28), wear: 1.25, span: 120., valley: 70., rock: [0xc2a88a, 0xb39a86, 0xa98e7c], soil: 0xb59b7d, sand: 0xcdb898, trees: (0.0, 0.1) }, // badlands
    Country { t: (0.38, 0.5), m: (0.6, 0.9), wear: 0.8, span: 230., valley: 170., rock: [0x74777a, 0x82827d, 0x696f76], soil: 0x5d4f3f, sand: 0x99958a, trees: (0.45, 0.9) }, // trough
];

pub struct Region {
    pub cell: (i32, i32), pub x: f64, pub z: f64, pub seed: u32, /** the world's */ pub world: u32, pub form: usize, pub amp: f32,
    pub t: f32, pub m: f32, /** 0 spring, 1 summer, 2 autumn */ pub season: usize, pub pal: [V3; 13], pub trees: f32, pub grass: f32, pub feature: usize, /** how unearthly its plants are, 0 to 1 */ pub strange: f32, axis: f64,
}

/// What a place is for. Landmark and Town, 1 and 2, are drawn from miles off.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Kind { Empty, Landmark, Town, Farm, Mill, Quarry, Beacon, Shrine, Graves, Sky, Vault, Ruin, Relic, Camp, Table, Geyser, /** nothing much: somewhere to stop, or something left standing */ Way }
use Kind::*;
impl Kind {
    /// The kind with a number, and its name.
    pub fn numbered(n: u8) -> Option<(String, u8)> { [Empty, Landmark, Town, Farm, Mill, Quarry, Beacon, Shrine, Graves, Sky, Vault, Ruin, Relic, Camp, Table, Geyser, Way].get(n as usize).map(|k| (format!("{k:?}"), *k as u8)) }
}

#[derive(Clone, Copy)]
pub struct Site { pub x: f64, pub z: f64, pub base: f32, pub r: f32, pub kind: Kind, pub seed: u32 }
pub struct Ground { pub w: Vec<(Rc<Region>, f32)> }
impl Ground { fn sum(&self, f: impl Fn(&Region) -> f32) -> f32 { self.w.iter().map(|(r, w)| f(r) * w).sum() } fn land(&self, f: impl Fn(&Country) -> f32) -> f32 { self.sum(|r| f(&LAND[r.form])) } }

#[derive(Clone, Copy)]
struct Node { x: f64, z: f64, level: f32, next: (i32, i32), acc: u32, wet: bool }

/// Everything known about one spot. `level` is where the water surface is here, `rim` the surface of the nearest river or lake; `bank` is metres from its edge.
pub struct Point { pub h: f32, pub g: Ground, pub edge: f32, pub level: f32, pub rim: f32, pub bank: f32, pub flow: [f32; 2], pub pan: f32, pub temp: f32 }
/// What the ground is made of there.
pub struct Cover { pub grass: V3, pub rock: V3, pub loose: V3, pub bare: f32, pub sand: f32, pub snow: f32, pub floor: f32, pub wet: f32, pub turf: f32, pub strata: f32, /** how wooded, 0 to 1 */ pub woods: f32 }

impl Cover {
    /// Packed for the page: grass colour and bare, rock colour and sand, snow, leaf litter, wet, strata, then the colour of loose ground, and one to spare. Colours are square-rooted.
    pub fn bytes(&self) -> [u8; 16] { let (q, l) = (|v: f32| (v.clamp(0., 1.).sqrt() * 255.) as u8, |v: f32| (v.clamp(0., 1.) * 255.) as u8); let (g, r, s) = (self.grass, self.rock, self.loose); [q(g[0]), q(g[1]), q(g[2]), l(self.bare), q(r[0]), q(r[1]), q(r[2]), l(self.sand), l(self.snow), l(self.floor), l(self.wet), l(self.strata), q(s[0]), q(s[1]), q(s[2]), 255] }
}
pub struct World { pub seed: u32, pub laws: Laws, domains: Map<(i32, i32), Rc<Domain>>, regions: Map<(i32, i32), Rc<Region>>, sites: Map<(i32, i32), Site>, nodes: Map<(i32, i32), Node>, floors: Map<(i32, i32), (f64, f64, f32, bool)>, grades: Map<(i32, i32, i32, i32), Rc<Vec<f32>>>, /** the haunted wood, if there is one */ pub haunt: Option<Haunt>, /** the mountain in the middle of it, if it is a world to climb */ pub mountain: Option<Rc<Mountain>>, caves: Map<(i32, i32), Vec<Rc<Cave>>>,
    /** what is about the spot asked for last, and likely about the next: see `nine`, `about` and `brooks` */ nine: Option<((i32, i32), Rc<[Rc<Region>; 9]>)>, arounds: Map<(i32, i32), Rc<Around>>, around: Option<((i32, i32), Rc<Around>)>, waters: Map<(i32, i32), Rc<Vec<Brook>>>, brooks: Option<((i32, i32), Rc<Vec<Brook>>)> }

/// What is built about a cell, and the roads there, each from where it starts, how far it goes along x and z, and which it is.
struct Around { sites: Vec<Site>, roads: Vec<Road> }
struct Road { from: [f64; 2], to: [f64; 2], id: (i32, i32, i32, i32) }
impl Road {
    /// Of a spot no further off than 60 metres: how far it is, and how far along the road.
    fn near(&self, qx: f64, qz: f64) -> Option<(f32, f64)> {
        let ([x, z], [ux, uz]) = (self.from, self.to); let t = (((qx - x) * ux + (qz - z) * uz) / (ux * ux + uz * uz)).clamp(0., 1.);
        let (a, b) = (x + ux * t - qx, z + uz * t - qz); let far = a * a + b * b; if far > 3601. { return None; }
        let d = far.sqrt() as f32; (d < 60.).then_some((d, t))
    }
}
/// Water that may be near a spot: a stretch of river, as wide at each end as that, or standing water, so wide all about.
enum Brook { River { x: f64, z: f64, ux: f64, uz: f64, wide: [f32; 2], level: [f32; 2], /** where along it it has come down to the lake it ends in */ down: Option<f32>, dir: [f32; 2], dry: bool }, Pool { x: f64, z: f64, r: f32, level: f32, dry: bool } }
/// The provinces that shape a spot, by their places among the nine about it, the heaviest first.
struct Shares { nine: Rc<[Rc<Region>; 9]>, n: usize, w: [(u8, f32); 9] }
impl Shares {
    fn each(&self) -> impl Iterator<Item = (&Rc<Region>, f32)> { self.w[..self.n].iter().map(|(k, w)| (&self.nine[*k as usize], *w)) }
    fn ground(&self) -> Ground { Ground { w: self.each().map(|(r, w)| (r.clone(), w)).collect() } }
}

/// The six neighbours in a staggered grid, so rivers have no square corners to turn.
fn sides(j: i32) -> [(i32, i32); 6] { let o = j.rem_euclid(2); [(1, 0), (-1, 0), (o - 1, 1), (o, 1), (o - 1, -1), (o, -1)] }

impl World {
    pub fn new(seed: u32) -> Self { World::rolled(seed, &[-1.; 8]) }
    pub fn rolled(seed: u32, set: &[f32; 8]) -> Self { World { seed, laws: Laws::new(seed, set), domains: Map::default(), regions: Map::default(), sites: Map::default(), nodes: Map::default(), floors: Map::default(), grades: Map::default(), haunt: None, mountain: None, caves: Map::default(), nine: None, arounds: Map::default(), around: None, waters: Map::default(), brooks: None } }
    /// Makes it a world to climb. Before anything is asked about the land.
    pub fn raise_mountain(&mut self) { self.raise_this(Mountain::new(self.seed)); }
    pub fn raise_this(&mut self, m: Mountain) { self.mountain = Some(Rc::new(m)); self.forget(); }
    /// Lets go of all that was worked out about the land, which is no longer what it was.
    pub fn forget(&mut self) { *self = World { laws: self.laws, haunt: self.haunt, mountain: self.mountain.take(), ..World::rolled(self.seed, &[-1.; 8]) }; }
    /// Whether a cell is on the mountain or in the sea about it, where nobody has built, or gone, or left anything.
    pub fn is_wild(&self, i: i32, j: i32) -> bool { self.mountain.is_some() && apart(i as f64, j as f64) * CELL < mountain::REACH as f64 + CELL }

    pub fn region(&mut self, i: i32, j: i32) -> Rc<Region> {
        if let Some(r) = self.regions.get(&(i, j)) { return r.clone(); }
        let seed = hash(self.seed, i, j, 11);
        let mut g = Rng::new(seed);
        let home = i == 0 && j == 0; let climbed = self.mountain.is_some() && i.abs().max(j.abs()) <= mountain::REGIONS;
        let k = if home { 0. } else { 0.3 };
        let shift = hash(self.seed, i.div_euclid(5), j.div_euclid(5), 12) as i64 >> 3;
        let mut form = self.laws.forms[(i as i64 * 3 + j as i64 * 5 + shift).rem_euclid(FORMS as i64) as usize];
        if home && matches!(form, 1 | 3 | 7 | 8) { form = 0; } // begin somewhere you can stand and look about
        let grown = self.mountain.as_ref().and_then(|_| mountain::climate_of(i));
        if let Some(z) = &grown { form = z.form; } else if climbed { form = [1, 11, 9, 4, 1, 11][(shift + i as i64 * 2 + j as i64).rem_euclid(6) as usize]; }
        let c = &LAND[form];
        let (t, m) = ((g.r(c.t.0, c.t.1) + 0.34 * (self.laws.warmth - 0.5)).clamp(0.12, 1.), (g.r(c.m.0, c.m.1) + 0.4 * (self.laws.wet - 0.5)).clamp(0., 1.));
        let (t, m) = if let Some(z) = grown { (z.warm, z.wet) } else if climbed { (0.55 + 0.1 * (t - 0.4), m.max(0.55)) } else { (t, m) };
        let season = if t > 0.68 { 1 } else { *g.pick(&[0, 1, 1, 2]) };
        let v = |g: &mut Rng, h: u32, q: f32| { let c = hex(h); let k = g.r(1. - q, 1. + q); let w = g.r(-0.04, 0.04); [c[0] * k * (1. + w), c[1] * k, c[2] * k * (1. - w)] };
        let grass = |m: f32| { // straw, sage, meadow, moss, tundra
            let hot = lerp(hex(0xb8a067), hex(0x6b7a3c), smooth(0.2, 0.75, m)); let cool = lerp(hex(0x97916a), hex(0x6c7d45), smooth(0.25, 0.7, m)); let cold = lerp(hex(0x948a6c), hex(0x747650), smooth(0.4, 0.9, m));
            lerp(cold, lerp(cool, hot, smooth(0.55, 0.85, t)), smooth(0.3, 0.48, t)) };
        let mut a = grass(m); let mut b = grass((m - 0.22).max(0.));
        if form == 9 { b = lerp(hex(0x7b5a63), hex(0x8a6a4a), g.f()); } // heather, or last year's
        if season == 2 { a = lerp(a, hex(0x9c8444), 0.4); b = lerp(b, hex(0xa07c42), 0.5); } else if season == 0 { a = lerp(a, hex(0x7f9a4a), 0.3); }
        let leaf = if season == 2 { *g.pick(&[0xb8651f, 0xc4892a, 0xa8441e]) } else if season == 0 { 0x8a9e52 } else if m > 0.7 { 0x56713a } else { 0x6c7d42 };
        let leaf2 = if season == 2 { *g.pick(&[0xd0a63a, 0x93351c, 0x7f7a2c]) } else { 0x82904f };
        let flower = *g.pick(&[0xc9a02c, 0xe9e2d0, 0x8a70b0, 0xb8453c, 0xc9849f, 0x5f7bb8]);
        let ri = g.n(3);
        let haze = match (t > 0.68, m > 0.5) { (true, false) => 0xe3d3b8, (true, true) => 0xd3dfdc, (false, true) => 0xc4d3dc, _ => 0xcdd6da };
        let pal = [v(&mut g, 0xffffff, 0.05).iter().zip(a).map(|(x, y)| x * y).collect::<Vec<_>>().try_into().unwrap(), b, v(&mut g, c.soil, 0.08), v(&mut g, c.rock[ri], 0.08), v(&mut g, c.sand, 0.06),
            v(&mut g, leaf, 0.1), v(&mut g, leaf2, 0.1), hex(0x5e4a3a), hex(flower), hex(if t > 0.68 { 0x2f6fae } else { 0x3a74b4 }), hex(haze), hex(0xfff1dc), hex(if m < 0.3 { 0x3f6b62 } else { 0x1f4a50 })];
        let trees = g.r(c.trees.0, c.trees.1);
        let reg = Rc::new(Region { cell: (i, j), seed, world: self.seed, form, t, m, season, pal, x: (i as f64 + g.r(-k, k) as f64) * REGION, z: (j as f64 + g.r(-k, k) as f64) * REGION,
            amp: g.r(0.8, 1.2), trees: if home { 0.5 } else { trees }, grass: smooth(0.03, 0.4, m) * g.r(0.75, 1.), feature: if home { 0 } else if g.yes(0.25) { *g.pick(&[1, 4]) } else if g.f() * 1.1 < self.laws.strange - 0.35 { 2 } else { 0 }, axis: g.r(0., 3.14) as f64, strange: if home { self.laws.strange - 0.3 } else { self.laws.strange + 0.7 * (g.f() - 0.5) }.clamp(0., 1.) });
        if self.regions.len() > 3000 { self.regions.clear(); }
        self.regions.insert((i, j), reg.clone());
        reg
    }

    /// The provinces that shape a point, with weights that sum to 1. The heaviest comes first.
    pub fn ground(&mut self, x: f64, z: f64) -> Ground { self.shares(x, z).ground() }
    /// A province and its neighbours. Mostly it is the same one that was asked for last.
    fn nine(&mut self, i: i32, j: i32) -> Rc<[Rc<Region>; 9]> {
        if let Some((id, n)) = &self.nine { if *id == (i, j) { return n.clone(); } }
        let n: Rc<[Rc<Region>; 9]> = Rc::new(std::array::from_fn(|n| self.region(i.wrapping_add(n as i32 % 3 - 1), j.wrapping_add(n as i32 / 3 - 1))));
        self.nine = Some(((i, j), n.clone())); n
    }
    fn shares(&mut self, x: f64, z: f64) -> Shares {
        let s = self.seed;
        let px = x + 190. * noise(s ^ 91, x / 640., z / 640.) as f64 + 40. * noise(s ^ 93, x / 170., z / 170.) as f64;
        let pz = z + 190. * noise(s ^ 92, x / 640., z / 640.) as f64 + 40. * noise(s ^ 94, x / 170., z / 170.) as f64;
        let nine = self.nine((px / REGION).round() as i64 as i32, (pz / REGION).round() as i64 as i32);
        let d: [f32; 9] = std::array::from_fn(|k| apart(nine[k].x - px, nine[k].z - pz) as f32);
        let best = d.iter().copied().fold(f32::MAX, f32::min);
        let (mut n, mut w, mut sum) = (0, [(0u8, 0f32); 9], 0.);
        for (k, q) in d.iter().enumerate() { if q - best >= 360. { continue; } let t = smooth(360., 0., q - best); if t > 0. { w[n] = (k as u8, t); n += 1; sum += t; } }
        for e in &mut w[..n] { e.1 /= sum; }
        for a in 1..n { let mut b = a; while b > 0 && w[b - 1].1 < w[b].1 { w.swap(b - 1, b); b -= 1; } }
        Shares { nine, n, w }
    }

    /// Bare geology of one kind of country, before water has been at it.
    fn shape(&self, r: &Region, x: f64, z: f64) -> f32 { self.lawful(self.raise(r, x, z)) }
    /// The same land in a taller or flatter world, with the sea in or out.
    fn lawful(&self, h: f32) -> f32 { (if h > 20. { 20. + (h - 20.) * self.laws.tall() } else { h }) - self.laws.flood() }
    fn raise(&self, r: &Region, x: f64, z: f64) -> f32 {
        let s = self.seed; let a = r.amp;
        let n = |k: u32, d: f64| noise(s ^ (100 + k), x / d, z / d);
        let f = |k: u32, d: f64, o: u32| fbm(s ^ (200 + k), x / d, z / d, o);
        let ab = |v: f32, e: f32| (v * v + e * e).sqrt() - e * 0.6; // rounded, so ridgelines have a top
        match r.form {
            0 => 48. + 105. * a * f(0, 880., 3),
            1 => { let (p, q) = (1. - ab(n(1, 1700.), 0.07), 1. - ab(n(2, 840.), 0.11)); 75. + 430. * a * (p * p * (0.5 + 0.5 * q * q)).powf(1.15) }
            2 => { let v = f(3, 760., 3) + 0.02 * n(3, 60.); 34. + 14. * n(4, 300.) + 20. * smooth(-0.07, 0.03, v) + a * (52. * smooth(0.03, 0.055, v) + 48. * smooth(0.13, 0.152, v) + 45. * smooth(0.235, 0.255, v)) }
            3 => { let (c, t) = (r.axis.cos(), r.axis.sin()); let u = (x * c + z * t) / 105. + 1.5 * n(5, 420.) as f64 + 0.4 * n(6, 140.) as f64; let q = (u - u.floor()) as f32; let p = if q < 0.74 { smooth(0., 0.74, q) } else { 1. - smooth(0.74, 1., q) }; 26. + 46. * f(7, 900., 2) + 25. * a * p * (0.62 + 0.6 * n(8, 330.)).max(0.12) }
            4 => { let v = 105. * a * f(9, 640., 4) - 6.; v + 20. * smooth(0., 2.5, v) * smooth(-0.15, 0.2, n(10, 430.)) }
            5 => 128. + 34. * f(11, 700., 3) + 16. * smooth(0.18, 0.21, f(12, 420., 2)),
            6 => { let c = n(13, 150.) + 0.3 * n(14, 62.); 9. + 12. * n(15, 420.) + a * (smooth(0.3, 0.46, c) * (52. + 34. * n(16, 330.)) + (c - 0.36).max(0.).powf(0.8) * 190.) }
            7 => 4.5 + 9. * f(17, 520., 3) + 1.3 * n(18, 46.),
            8 => { let d = (((r.x - x).powi(2) + (r.z - z).powi(2)).sqrt() / 560.) as f32 * (1. + 0.1 * n(19, 300.)); let c = (1. - d).max(0.); 26. + 340. * a * c.powf(1.75) - 150. * a * smooth(0.13, 0.03, d) + 13. * (1. - ab(n(20, 85.), 0.12)) * smooth(0.25, 0.8, d) }
            9 => 165. + 95. * a * f(21, 1100., 3) + 15. * smooth(0.46, 0.6, n(22, 125.)),
            10 => { let q = 1. - ab(n(23, 210.), 0.1); 48. + 70. * f(24, 700., 2) + 62. * a * q * q }
            _ => { let (c, t) = (r.axis.cos(), r.axis.sin()); let d = ((x - r.x) * c + (z - r.z) * t) as f32 + 150. * n(25, 800.); let u = ((d.abs() - 95.) / 430.).clamp(0., 1.3); 22. + 10. * n(26, 380.) + 350. * a * u.powf(1.35) * (0.78 + 0.3 * n(27, 520.)) }
        }
    }
    /// The height rivers think they are flowing over. Only canyon country hides a much lower floor.
    fn floor(&self, r: &Region, x: f64, z: f64) -> f32 { if r.form == 5 { self.lawful(34. + 24. * fbm(self.seed ^ 211, x / 700., z / 700., 2)) } else if r.form == 6 { self.lawful(9. + 12. * noise(self.seed ^ 115, x / 420., z / 420.)) } else { self.shape(r, x, z) } }

    fn spot(&mut self, i: i32, j: i32) -> (f64, f64, f32, bool) {
        if let Some(n) = self.floors.get(&(i, j)) { return *n; }
        let mut g = Rng::new(hash(self.seed, i, j, 61));
        let (x, z) = ((i as f64 + 0.5 * j.rem_euclid(2) as f64 + g.r(-0.32, 0.32) as f64) * NODE, (j as f64 + g.r(-0.32, 0.32) as f64) * NODE * 0.87);
        let gr = self.ground(x, z);
        let h: f32 = gr.w.iter().map(|(r, w)| w * self.floor(r, x, z)).sum();
        let v = (x, z, h, gr.sum(|r| r.m) > 0.3 || gr.w[0].0.form == 5);
        if self.floors.len() > 30000 { self.floors.clear(); }
        self.floors.insert((i, j), v);
        v
    }
    fn downhill(&mut self, i: i32, j: i32) -> (i32, i32) {
        let mut best = (self.spot(i, j).2, (i, j));
        for (a, b) in sides(j) { let q = (i.wrapping_add(a), j.wrapping_add(b)); let h = self.spot(q.0, q.1).2; if h < best.0 { best = (h, q); } }
        best.1
    }
    fn feeds(&mut self, i: i32, j: i32, depth: u32) -> u32 {
        let mut n = 1;
        if depth > 0 { for (a, b) in sides(j) { let q = (i.wrapping_add(a), j.wrapping_add(b)); if self.downhill(q.0, q.1) == (i, j) { n += self.feeds(q.0, q.1, depth - 1); } } }
        n
    }
    fn node(&mut self, i: i32, j: i32) -> Node {
        if let Some(n) = self.nodes.get(&(i, j)) { return *n; }
        let (x, z, h, wet) = self.spot(i, j);
        let n = Node { x, z, level: h - 4., next: self.downhill(i, j), acc: self.feeds(i, j, 5), wet };
        if self.nodes.len() > 30000 { self.nodes.clear(); }
        self.nodes.insert((i, j), n);
        n
    }

    /// The water about a node, near enough to matter.
    fn brooks(&mut self, ci: i32, cj: i32) -> Rc<Vec<Brook>> {
        if let Some((id, v)) = &self.brooks { if *id == (ci, cj) { return v.clone(); } }
        let v = match self.waters.get(&(ci, cj)) { Some(v) => v.clone(), None => { let v = Rc::new(self.gather(ci, cj)); if self.waters.len() > 4000 { self.waters.clear(); } self.waters.insert((ci, cj), v.clone()); v } };
        self.brooks = Some(((ci, cj), v.clone())); v
    }
    fn gather(&mut self, ci: i32, cj: i32) -> Vec<Brook> {
        let mut all = vec![];
        for a in -2..=2 { for b in -2..=2 {
            let id = (ci.wrapping_add(a), cj.wrapping_add(b));
            let n = self.node(id.0, id.1);
            if n.next == id { // nowhere lower to go: a lake, or a salt pan
                if n.level >= 0.2 && n.acc >= 2 { all.push(Brook::Pool { x: n.x, z: n.z, r: self.pool(id), level: n.level, dry: !n.wet }); }
                continue;
            }
            if n.acc < if n.wet { 2 } else { 4 } { continue; }
            let m = self.node(n.next.0, n.next.1);
            let (ux, uz) = (m.x - n.x, m.z - n.z); let len = apart(ux, uz) as f32;
            let down = (m.next == n.next && m.acc > 1).then(|| (1. - self.pool(n.next) / len).max(0.25)); // a stream has come down to the lake's level by the time it reaches the shore
            all.push(Brook::River { x: n.x, z: n.z, ux, uz, wide: [n.acc, m.acc].map(|a| 1.1 * (a as f32).sqrt()), level: [n.level, m.level], down, dir: [ux as f32 / len, uz as f32 / len], dry: !n.wet && !m.wet });
        } }
        all
    }

    fn pool(&self, id: (i32, i32)) -> f32 { 42. + 70. * (hash(self.seed, id.0, id.1, 62) & 255) as f32 / 255. }
    /// Nearest running or standing water: surface level, distance to its edge, direction of flow, how deep, how dry.
    fn water(&mut self, x: f64, z: f64) -> (f32, f32, [f32; 2], f32, f32) {
        let s = self.seed;
        let qx = x + 60. * noise(s ^ 75, x / 340., z / 340.) as f64 + 40. * noise(s ^ 71, x / 150., z / 150.) as f64 + 13. * noise(s ^ 73, x / 55., z / 55.) as f64;
        let qz = z + 60. * noise(s ^ 76, x / 340., z / 340.) as f64 + 40. * noise(s ^ 72, x / 150., z / 150.) as f64 + 13. * noise(s ^ 74, x / 55., z / 55.) as f64;
        let (ci, cj) = ((qx / NODE - 0.25).round() as i64 as i32, (qz / NODE / 0.87).round() as i64 as i32);
        let (mut lv, mut sw, mut near, mut flow, mut deep, mut pan) = (0f32, 0f32, 9e3f32, [0f32; 2], 1f32, 0f32);
        for brook in self.brooks(ci, cj).iter() {
            let (d, l, w, dep, dir, dry) = match *brook {
                Brook::Pool { x, z, r, level, dry } => { let e = apart(x - qx, z - qz) as f32; (e - r, level, 0f32, 1.2 + (r - e).max(0.) * 0.11, [0.; 2], dry) }
                Brook::River { x, z, ux, uz, wide, level, down, dir, dry } => {
                    let t = (((qx - x) * ux + (qz - z) * uz) / (ux * ux + uz * uz)).clamp(0., 1.);
                    let (a, b) = (x + ux * t - qx, z + uz * t - qz); let e = a * a + b * b; if e > 333. * 333. { continue; } // no river is so wide that it is felt from there
                    let wd = mix(wide[0], wide[1], t as f32).min(11.) + 0.6;
                    (e.sqrt() as f32 - wd, mix(level[0], level[1], down.map_or(t as f32, |k| (t as f32 / k).min(1.))).max(0.), wd, 0.5 + wd * 0.17, dir, dry)
                }
            };
            if d >= 320. { continue; }
            let k = smooth(320., 225., d) / (d + w + 6.).max(1.).powi(4); if k <= 0. { continue; }
            lv += l * k; sw += k;
            if d < near { near = d; flow = dir; deep = dep; pan = if dry { 1. } else { 0. }; }
        }
        if sw == 0. { (-99., 9e3, [0.; 2], 1., 0.) } else { (lv / sw, near, flow, deep, pan) }
    }

    /// Rain runs down the slope and cuts gullies; each finer set follows the slope the last one left. Evaluated per point, so it works anywhere.
    pub fn wear(&self, x: f64, z: f64, mut gx: f32, mut gz: f32, strength: f32, span: f32, finest: f32) -> f32 {
        let (mut dh, mut lam) = (0f32, 300f32); // one set of scales everywhere: a spacing that varied from place to place would shear the pattern
        for o in 0..5u32 {
            if lam < finest || lam < 18. { break; }
            let slope = (gx * gx + gz * gz).sqrt();
            if slope < 0.015 { break; }
            let (sx, sz) = (-gz / slope, gx / slope); // across the slope
            let (px, pz) = (x / lam as f64, z / lam as f64);
            let (fx, fz) = (px.floor(), pz.floor());
            let (ix, iz) = (fx as i64 as i32, fz as i64 as i32);
            let (u, v) = ((px - fx) as f32, (pz - fz) as f32);
            let (mut c, mut s, mut t) = (0f32, 0f32, 0f32);
            for a in -1..=1 { for b in -1..=1 {
                let q = hash(self.seed ^ 81, ix.wrapping_add(a), iz.wrapping_add(b), o);
                let (dx, dz) = (u - a as f32 - 0.15 - 0.7 * (q & 0xffff) as f32 / 65535., v - b as f32 - 0.15 - 0.7 * (q >> 16) as f32 / 65535.);
                let w = (1. - (dx * dx + dz * dz) / 1.6).max(0.); if w == 0. { continue; } let w = w * w * w;
                let ph = (dx * sx + dz * sz) * 6.2832 * 0.95; let (si, co) = sin_cos(ph);
                c += co * w; s += si * w; t += w;
            } }
            if t < 1e-4 { break; }
            let len = (c * c + s * s).sqrt().max(0.62 * t); let (c, s) = (c / len, s / len);
            let amp = [0.105, 0.13, 0.155, 0.16, 0.16][o as usize] * lam * slope.min(1.1) * strength * smooth(span * 1.7, span * 0.95, lam) * 0.86f32.powi(o as i32) * smooth(0.03, 0.34, slope);
            dh += amp * (c - 0.35);
            let k = -s * amp * 6.2832 * 0.95 / lam;
            gx += 0.55 * k * sx; gz += 0.55 * k * sz; // partial, so side gullies join at an angle instead of running along the contour
            lam *= 0.47;
        }
        dh
    }

    /// Height without sites. `finest` skips detail smaller than the caller can show.
    pub(crate) fn raw(&mut self, x: f64, z: f64, finest: f32) -> Point {
        let Some(land) = self.mountain.as_ref().map(|m| m.land(x, z)).filter(|l| l.own > 0.) else { return self.country(x, z, finest) };
        if land.own >= 1. { let g = self.ground(x, z); let temp = 0.62 - land.h.max(0.) * 0.00074; return Point { h: land.h, g, edge: 999., level: 0., rim: -99., bank: 9e3, flow: [0.; 2], pan: 0., temp }; }
        let mut p = self.country(x, z, finest); p.h = mix(p.h, land.h, land.own); let far = smooth(0.3, 0., land.own); p.level *= far; p.rim *= far; p
    }
    /// For measuring.
    pub fn height_raw(&mut self, x: f64, z: f64) -> f32 { self.raw(x, z, 3.2).h }
    /// The same where there is no mountain.
    fn country(&mut self, x: f64, z: f64, finest: f32) -> Point {
        let at = |w: &World, g: &Shares, x: f64, z: f64| -> f32 { g.each().map(|(r, k)| k * w.shape(r, x, z)).sum() };
        let here = self.shares(x, z); let g = here.ground(); let mut h = at(self, &here, x, z);
        let (ga, gb) = (self.shares(x + 13., z), self.shares(x, z + 13.)); // slopes between provinces count too
        let (gx, gz) = ((at(self, &ga, x + 13., z) - h) / 13., (at(self, &gb, x, z + 13.) - h) / 13.);
        let strength = g.land(|c| c.wear); let slope = gx.hypot(gz);
        if strength > 0.05 && h > -8. { h += self.wear(x, z, gx, gz, strength, g.land(|c| c.span), finest) * smooth(-4., 6., h); }
        if finest < 40. { h += 0.7 * fbm(self.seed ^ 20, x / 23., z / 23., 2) + if slope > 0.5 { 3. * smooth(0.5, 1.2, slope) * (0.4 - noise(self.seed ^ 21, x / 31., z / 31.).abs()) } else { 0. }; }
        h = weathered(self.seed, x, z, h, [gx, gz], Build { cliff: Thick { at_sea: mix(22., 44., self.laws.cliffs), more: 0. }, rocky: mix(0.75, 1., smooth(0., 0.35, self.laws.cliffs)) * smooth(3., 14., h), great: 0 });
        let vw = g.land(|c| c.valley); let canyon: f32 = g.sum(|r| (r.form == 5) as u32 as f32);
        let (l, d, flow, deep, pan) = self.water(x, z);
        let (mut level, mut rim, mut bank) = (0f32, -99f32, 9e3f32);
        let land = smooth(0.5, 5., h).max(smooth(1.5, 4., l)).max(if flow == [0., 0.] && l > 0.3 { smooth(60., 20., d) } else { 0. }); // rivers stop where the sea starts; lakes well above it are lakes
        if d < 330. && land > 0. {
            let reach = vw.max((h - l).abs() * mix(1.15, 0.3, canyon)).min(290.);
            let mut t = ((d - 1.5) / reach).clamp(0., 1.);
            if canyon > 0.1 { let q = t * 5. + 0.4 * noise(self.seed ^ 22, x / 40., z / 40.); let k = q.floor(); t = mix(t, ((k + smooth(0.5, 0.85, q - k)) / 5.).clamp(0., 1.), canyon * smooth(1., 0.9, t)); }
            let t = t * t * (3. - 2. * t);
            let side = l + 0.55 + (d.max(0.) * 0.045).min(5.);
            let bed = l - (deep * smooth(1.5, -4., d)).max(0.) + 0.55 * smooth(-0.8, 1.5, d);
            let h0 = h; if d < 1.5 { h = if pan > 0.5 { l + 0.4 } else { bed }; } else { h = mix(side, h, t); }
            h = mix(h0, h, land);
            if pan < 0.5 { bank = d; rim = l.max(0.) * land; if d < 2.2 { level = rim; } }
        }
        let temp = g.sum(|r| r.t) - h.max(0.) / 1000.;
        Point { h, g, edge: 999., level, rim, bank, flow, pan: if d < 30. { pan * smooth(26., 6., d) } else { 0. }, temp }
    }

    /// The people who hold the land round a cell, and what they have made of it.
    pub fn domain(&mut self, i: i32, j: i32) -> Rc<Domain> {
        let id = (i.div_euclid(people::SPAN), j.div_euclid(people::SPAN));
        if let Some(d) = self.domains.get(&id) { return d.clone(); }
        let d = Rc::new(people::settle(self, id));
        if self.domains.len() > 600 { self.domains.clear(); }
        self.domains.insert(id, d.clone());
        d
    }
    /// A look at a cell before anyone has built there: height, how rough, metres to water, moisture, form.
    pub fn survey(&mut self, i: i32, j: i32) -> people::Lie {
        let (x, z) = (i as f64 * CELL, j as f64 * CELL); let p = self.raw(x, z, 30.);
        let q = 42.; let rough: f32 = [(q, 0.), (-q, 0.), (0., q), (0., -q)].iter().map(|(a, b)| (self.raw(x + a, z + b, 30.).h - p.h).abs()).sum::<f32>() / 4.;
        people::Lie { h: p.h, rough, bank: p.bank, still: p.flow == [0.; 2], m: p.g.sum(|r| r.m), t: p.temp, trees: p.g.sum(|r| r.trees), form: p.g.w[0].0.form, dry: p.h > p.level + 0.5 && p.h > 0.5 }
    }

    /// What stands in a cell, without working out just where in it.
    pub fn kind(&mut self, i: i32, j: i32) -> Kind {
        if self.is_wild(i, j) { return if (i, j) == (0, 0) { Beacon } else { Empty }; } // the summit is seen by its fire
        let kind = self.domain(i, j).kind(i, j);
        if kind == Ruin && self.ground(i as f64 * CELL, j as f64 * CELL).w[0].0.form == 8 { Geyser } else { kind } // hot ground
    }
    pub fn site(&mut self, i: i32, j: i32) -> Site {
        if let Some(s) = self.sites.get(&(i, j)) { return *s; }
        let seed = hash(self.seed, i, j, 21);
        let mut g = Rng::new(seed);
        let kind = self.kind(i, j); g.u();
        if let (Some(m), (0, 0)) = (&self.mountain, (i, j)) { return Site { x: 0., z: 0., base: m.summit(), r: 12., kind, seed }; }
        let r = match kind { Town => 46., Landmark => 27., Relic => 20., Empty => 5., Farm => 21., Mill => 22., Quarry | Sky | Vault | Ruin => 17., Shrine => 15., Graves => 13., Beacon => 12., Camp => 9., Way => 8., _ => 11. };
        // Of a few places nearby, whoever built it chose the flattest dry one. A beacon wants height, a mill wants water.
        let mut best = (f32::MAX, 0., 0., 0.); let far = if kind == Town { 0.18 } else { 0.27 };
        for _ in 0..if kind == Empty { 1 } else if kind == Town { 12 } else { 8 } {
            let (x, z) = ((i as f64 + g.r(-far, far) as f64) * CELL, (j as f64 + g.r(-far, far) as f64) * CELL);
            let p = self.raw(x, z, 30.); let q = r as f64 * 0.8;
            let around: Vec<f32> = [(q, 0.), (-q, 0.), (0., q), (0., -q)].iter().map(|(a, b)| self.raw(x + a, z + b, 30.).h).collect(); let rough: f32 = around.iter().map(|h| (h - p.h).abs()).sum();
            let bad = rough + if p.h < p.level + 1.5 || p.h < 1.5 { 200. } else { 0. } + smooth(r + 6., 0., p.bank) * 60. - match kind { Beacon | Landmark => p.h * 0.6, Mill => smooth(120., 20., p.bank) * 25., _ => 0. };
            if bad < best.0 { let mean = (around.iter().sum::<f32>() + p.h) / 5.; best = (bad, x, z, mix(p.h, mean, 0.5).max(p.level + 1.2).max(1.6)); }
        }
        let s = Site { x: best.1, z: best.2, base: best.3, r, kind, seed };
        if self.sites.len() > 8000 { self.sites.clear(); }
        self.sites.insert((i, j), s);
        s
    }

    pub fn point(&mut self, x: f64, z: f64, finest: f32) -> Point {
        let mut p = self.raw(x, z, finest); if p.bank > 0. { p.h = self.graded(x, z, p.h, p.bank); } let h0 = p.h; let (mut left, mut sum, mut sw) = (1f32, 0f32, 0f32); // where platforms meet, the nearer one wins gradually
        let (i, j) = ((x / CELL).round() as i64 as i32, (z / CELL).round() as i64 as i32);
        for s in &self.about(i, j).sites {
            let d = apart(s.x - x, s.z - z) as f32;
            let out = s.r * 2.1 + ((h0 - s.base).abs() * 0.8).min(34.);
            if d < out { let k = 1. - smooth(s.r, out, d); left *= 1. - k; let q = k / (1.0001 - k); sum += q * s.base; sw += q; }
            p.edge = p.edge.min(d - s.r);
        }
        if sw > 0. { p.h = mix(sum / sw, h0, left); }
        p
    }
    /// The caves that may come under a square of the map, `size` metres wide.
    /// None in a haunted world: what walks there goes over the ground, whatever is under it.
    pub fn caves_near(&mut self, x0: f64, z0: f64, size: f64) -> Vec<Rc<Cave>> {
        if self.haunt.is_some() { return vec![]; }
        let q = |v: f64| (v / caves::APART).floor() as i64 as i32; let mut near = vec![];
        for i in q(x0 - caves::FAR - caves::STRAYS)..=q(x0 + size + caves::FAR + caves::STRAYS) { for j in q(z0 - caves::FAR - caves::STRAYS)..=q(z0 + size + caves::FAR + caves::STRAYS) {
            if !self.caves.contains_key(&(i, j)) { if self.caves.len() > 60 { self.caves.clear(); } let c = caves::dig(self, i, j).into_iter().map(Rc::new).collect(); self.caves.insert((i, j), c); }
            for c in &self.caves[&(i, j)] { if [(c.x, x0), (c.z, z0)].iter().all(|(v, o)| v + caves::FAR > *o && v - caves::FAR < o + size) { near.push(c.clone()); } }
        } }
        near
    }
    pub fn height(&mut self, x: f64, z: f64) -> f32 { self.point(x, z, 0.).h }

    /// What is built in a cell and those next to it, and the roads that leave them.
    fn about(&mut self, i: i32, j: i32) -> Rc<Around> {
        if let Some((id, a)) = &self.around { if *id == (i, j) { return a.clone(); } }
        let a = match self.arounds.get(&(i, j)) { Some(a) => a.clone(), None => {
            let (mut sites, mut roads) = (vec![], vec![]);
            for a in -1..=1 { for b in -1..=1 {
                let (i, j) = (i.wrapping_add(a), j.wrapping_add(b)); let p = self.site(i, j); if p.kind != Empty { sites.push(p); }
                for (di, dj) in people::roads(self, i, j) { let q = self.site(i.wrapping_add(di), j.wrapping_add(dj)); roads.push(Road { from: [p.x, p.z], to: [q.x - p.x, q.z - p.z], id: (i, j, di, dj) }); }
            } }
            let a = Rc::new(Around { sites, roads }); if self.arounds.len() > 2000 { self.arounds.clear(); } self.arounds.insert((i, j), a.clone()); a
        } };
        self.around = Some(((i, j), a.clone())); a
    }
    /// The same for a spot; and where the spot would be if roads ran straight.
    fn roads_about(&mut self, x: f64, z: f64) -> (Rc<Around>, f64, f64) {
        let a = self.about((x / CELL).round() as i64 as i32, (z / CELL).round() as i64 as i32);
        if a.roads.is_empty() { return (a, x, z); } let (qx, qz) = self.wander(x, z, 1.); (a, qx, qz)
    }
    /// How a road leaves a cell for the next: a spot on it, `t` of the way along, and which way it runs there.
    pub fn along(&mut self, i: i32, j: i32, (di, dj): (i32, i32), t: f64) -> ([f64; 2], [f64; 2]) { let (p, q) = (self.site(i, j), self.site(i.wrapping_add(di), j.wrapping_add(dj))); let at = |t: f64| { let (x, z) = self.wander(p.x + (q.x - p.x) * t, p.z + (q.z - p.z) * t, -1.); [x, z] }; let (a, b) = (at(t), at(t + 0.02)); let l = apart(b[0] - a[0], b[1] - a[1]); (a, [(b[0] - a[0]) / l, (b[1] - a[1]) / l]) }
    /// Roads wander a little from the straight line between places.
    fn wander(&self, x: f64, z: f64, way: f64) -> (f64, f64) { (x + way * 14. * noise(self.seed ^ 31, x / 105., z / 105.) as f64, z + way * 14. * noise(self.seed ^ 32, x / 105., z / 105.) as f64) }
    /// Metres to the nearest road.
    pub fn path(&mut self, x: f64, z: f64) -> f32 { let (a, qx, qz) = self.roads_about(x, z); a.roads.iter().filter_map(|r| r.near(qx, qz)).map(|r| r.0).fold(999., f32::min) }

    /// Heights along a road, cut and banked so that it is never steeper than it must be to get from one end to the other.
    fn grade(&mut self, id: (i32, i32, i32, i32)) -> Rc<Vec<f32>> {
        if let Some(g) = self.grades.get(&id) { return g.clone(); }
        const N: usize = 24; let (p, q) = (self.site(id.0, id.1), self.site(id.0.wrapping_add(id.2), id.1.wrapping_add(id.3))); let len = apart(q.x - p.x, q.z - p.z) as f32; let step = len / N as f32;
        let mut h: Vec<f32> = (0..=N).map(|k| { let t = k as f64 / N as f64; let (x, z) = self.wander(p.x + (q.x - p.x) * t, p.z + (q.z - p.z) * t, -1.); let r = self.raw(x, z, 30.); r.h.max(r.level) }).collect(); h[0] = p.base; h[N] = q.base;
        let most = ((q.base - p.base).abs() / len * 1.1).max(0.32) * step; let reach = |up: f32, k: usize| (0..=N).map(|j| up * h[j] - most * j.abs_diff(k) as f32).fold(f32::MIN, f32::max) * up;
        let g: Rc<Vec<f32>> = Rc::new((0..=N).map(|k| { let (a, b) = (most * k as f32, most * (N - k) as f32); ((reach(1., k) + reach(-1., k)) / 2.).clamp((p.base - a).max(q.base - b), (p.base + a).min(q.base + b)) }).collect()); // and meets both ends
        if self.grades.len() > 4000 { self.grades.clear(); } self.grades.insert(id, g.clone()); g
    }
    /// The ground with its roads cut into it. At water a road gives way to a ford.
    fn graded(&mut self, x: f64, z: f64, h: f32, bank: f32) -> f32 {
        let (mut left, mut sum, mut sw) = (1f32, 0f32, 0f32);
        let (about, qx, qz) = self.roads_about(x, z);
        for (d, id, t) in about.roads.iter().filter_map(|r| r.near(qx, qz).map(|(d, t)| (d, r.id, t))) { let g = self.grade(id); let u = t as f32 * (g.len() - 1) as f32; let k = (u as usize).min(g.len() - 2); let to = mix(g[k], g[k + 1], u - k as f32);
            let out = 3.4 + (3. + (h - to).abs() * 1.3).min(50.); if d < out { let k = (1. - smooth(3.4, out, d)) * smooth(0., 7., bank); left *= 1. - k; let q = k / (1.0001 - k); sum += q * to; sw += q; } }
        if sw > 0. { mix(sum / sw, h, left) } else { h }
    }

    pub fn blend(g: &Ground, k: usize) -> V3 {
        let mut c = [0.; 3];
        for (r, w) in &g.w { for q in 0..3 { c[q] += r.pal[k][q] * w; } }
        c
    }
    /// How wooded a place is, 0 to 1. Trees like shelter, water and not being on cliffs.
    pub fn woods(&self, x: f64, z: f64, p: &Point, ny: f32) -> f32 {
        let own = match &self.mountain { Some(m) if p.edge > 900. && m.is_all(x, z) => m.woods(x, z, p.h) * smooth(0.7, 0.84, ny), _ => self.own_woods(x, z, p, ny) };
        match &self.haunt { None => own, Some(h) => mix(own, h.wood(x, z) * bears_trees(p, ny), smooth(-6., 4., h.depth(x, z))) } // its clearings are its own
    }
    /// The same, but for any haunted wood.
    pub fn own_woods(&self, x: f64, z: f64, p: &Point, ny: f32) -> f32 {
        let c = fbm(self.seed ^ 61, x / 260., z / 260., 3) + 0.35 * noise(self.seed ^ 62, x / 60., z / 60.);
        let t = p.g.sum(|r| r.trees); let river = smooth(60., 8., p.bank) * 0.45 * smooth(0.02, 0.2, p.g.sum(|r| r.m));
        ((t * smooth(0.36 - t * 0.75, 0.62 - t * 0.6, c + 0.12) + river).min(1.)) * smooth(0.13, 0.24, p.temp) * smooth(0.7, 0.84, ny) * smooth(p.level + 0.5, p.level + 1.4, p.h)
    }
    /// The colour of the rock at a height, and how plainly its beds show.
    pub fn stone(&self, g: &Ground, x: f64, z: f64, y: f32) -> (V3, f32) {
        let s = self.seed; let layers: f32 = g.sum(|r| [0.25, 0.2, 1., 0.3, 0.45, 1., 0.2, 0., 0.15, 0.15, 1., 0.2][r.form]); let rock = Self::blend(g, 3); if layers <= 0.12 { return (rock, layers); }
        let y = y as f64 + 4. * noise(s ^ 43, x / 220., z / 220.) as f64; let b = noise(s ^ 44, y / 7.5, 0.5) + 0.5 * noise(s ^ 45, y / 2.6, 0.5); // beds of different stone, seen edge on
        (lerp(rock, if b > 0. { mul(lerp(rock, hex(0xe8d3b4), 0.5), 1.05) } else { mul(rock, 0.62) }, (b.abs() * 1.3).min(0.85) * layers), layers)
    }
    pub fn surface(&mut self, x: f64, z: f64, p: &Point, ny: f32) -> Cover {
        let s = self.seed; let g = &p.g;
        let n = fbm(s ^ 41, x / 70., z / 70., 3); let n2 = noise(s ^ 42, x / 380., z / 380.);
        let m = g.sum(|r| r.m); let river = smooth(45., 2., p.bank);
        let mut grass = lerp(Self::blend(g, 0), Self::blend(g, 1), smooth(-0.4, 0.45, n + 0.5 * n2 - river * 0.6 + smooth(0.95, 0.8, ny) * 0.4));
        grass = lerp(grass, [0.17, 0.15, 0.085], 0.6 * smooth(0.3, 0.18, p.temp));
        let path = self.path(x, z); let worn = smooth(2.6, 0.9, path + 0.8 * n) * smooth(-2., 3., p.bank);
        let turf0 = g.sum(|r| r.grass);
        let stand = smooth(-1., -8., p.edge) * 0.4;
        let dune: f32 = g.sum(|r| (r.form == 3) as u32 as f32 + 0.75 * (r.form == 2 || r.form == 5) as u32 as f32 * smooth(0.0, 0.5, n));
        let shore = if p.bank < 14. { p.rim.max(0.) } else { 0. };
        let sand = smooth(shore + 1.5, shore + 0.3, p.h).max(dune).max(p.pan) * smooth(0.6, 0.8, ny);
        let mut bare = (worn * 0.95).max(stand).max(1. - smooth(-0.42, 0.18, n + turf0 * 1.35 - 0.62)).max(smooth(0.9, 0.78, ny) * 0.65);
        if g.w[0].0.form == 8 { bare = bare.max(smooth(-0.1, 0.35, n) * 0.9 * g.w[0].1); }
        let snow = smooth(0.155, 0.075, p.temp + 0.05 * n) * smooth(0.5, 0.72, ny);
        let woods = self.woods(x, z, p, ny); let floor = woods * if self.haunt.is_some_and(|h| h.depth(x, z) > 0.) { 1. } else { smooth(0.15, 0.4, m) };
        let (rock, layers) = self.stone(g, x, z, p.h);
        let turf = turf0 * (1. - worn) * (1. - snow) * (1. - sand) * (1. - 0.7 * stand / 0.4) * smooth(0.72, 0.86, ny) * (1. - 0.8 * bare) * (1. - 0.55 * floor) * self.haunt.map_or(1., |h| 1. - 0.85 * h.deep(x, z));
        let mut loose = lerp(Self::blend(g, 2), Self::blend(g, 4), smooth(0.2, 0.7, sand)); if p.pan > 0.3 { loose = lerp(loose, [0.72, 0.68, 0.62], p.pan); }
        Cover { grass, rock, loose, bare, sand, snow, floor, wet: smooth(7., 0., p.bank).max(smooth(p.level + 0.8, p.level + 0.1, p.h)), turf, strata: layers, woods }
    }
    /// One colour for a spot, for tables and thumbnails.
    pub fn cover(&mut self, x: f64, z: f64, h: f32, ny: f32) -> (V3, f32) {
        let mut p = self.point(x, z, 0.); p.h = h;
        let c = self.surface(x, z, &p, ny);
        let mut k = lerp(c.grass, Self::blend(&p.g, 2), c.bare); k = lerp(k, Self::blend(&p.g, 4), c.sand); k = lerp(k, mul(Self::blend(&p.g, 5), 0.5), c.floor * 0.8); k = lerp(k, c.rock, smooth(0.8, 0.66, ny)); k = lerp(k, [0.85, 0.88, 0.92], c.snow);
        (k, c.turf)
    }
}
