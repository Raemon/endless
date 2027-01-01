//! An island that is one mountain, in worlds set to have one. Nothing on it is laid out: it is worn to its shape, broken into cliffs and scrambles by the lie of its beds,
//! cut by clefts, and strewn with what has come down. The way up is whatever one can find.
use crate::mesh::V3;
use crate::noise::*;
use crate::relief::{weathered, Build, Relief, Thick};
use std::f32::consts::TAU;

/// Metres from the middle to the shore, more or less.
const SHORE: f32 = 1750.;
/// Past this the land is the world's own, and from here on it is only sea.
pub const REACH: f32 = 2700.;
/// The provinces it takes up, counted from the middle: all of them mountain country, and none hot.
pub const REGIONS: i32 = 2;
const DEEP_SEA: f32 = 2300.;
/// Its beach and the meadows behind it are left alone up to here.
const FOOT: f32 = 14.;

/// Something hard that has come down, or been left standing: its middle, and the planes it has broken off along, each with which way it looks and how far that way.
#[derive(Clone, Debug)]
pub struct Block { pub mid: V3, pub faces: Vec<(V3, f32)>, /** how far from the middle its corners may be */ pub size: f32 }

pub struct Mountain { seed: u32, pub relief: Relief, /** where one starts */ beach: [f32; 2] }

/// What grows on it, from the shore up: broad-leaved woods, then firs and pines, then what crouches among the rocks, then flowers and moss. Each has provinces of its own, off the map, to give it its kinds of plant.
const ZONES: [Zone; 4] = [Zone { from: -99., warm: 0.58, wet: 0.72, form: 1 }, Zone { from: 170., warm: 0.36, wet: 0.68, form: 1 }, Zone { from: 350., warm: 0.27, wet: 0.5, form: 9 }, Zone { from: 500., warm: 0.2, wet: 0.62, form: 11 }];
pub struct Zone { from: f32, pub warm: f32, pub wet: f32, /** what kind of country, which plants mind too */ pub form: usize }
const OFF_THE_MAP: i32 = 1 << 20;
/// Where trees give out: from where they begin to be stunted, up to the last.
const TREELINE: [f32; 2] = [270., 430.];
/// What a province is like that is there only for its plants; nothing if it is an ordinary one.
pub fn climate_of(i: i32) -> Option<&'static Zone> { ZONES.get(i.wrapping_sub(OFF_THE_MAP) as usize) }

/// The ground at a spot, and how much it is the mountain's.
pub struct Land { pub h: f32, pub own: f32 }

impl Mountain {
    pub fn new(seed: u32) -> Mountain {
        let mut g = Rng::new(hash(seed, 0, 0, 701));
        let tall = g.r(720., 880.);
        let lobes: Vec<(f32, f32, f32)> = (2..6).map(|k| (k as f32, g.r(0., TAU), g.r(0.05, 0.3) / k as f32)).collect();
        let inland = |x: f32, z: f32| {
            let turn = z.atan2(x);
            let lobe = 1. + lobes.iter().map(|(k, at, much)| much * (k * turn + at).cos()).sum::<f32>();
            let ragged = 0.07 * noise(seed ^ 702, x as f64 / 380., z as f64 / 380.) + 0.025 * noise(seed ^ 703, x as f64 / 110., z as f64 / 110.);
            1. - x.hypot(z) / (SHORE * lobe) + ragged
        };
        Mountain::of(seed, Relief::worn(seed, 2. * REACH + 200., tall, 90., inland))
    }
    /// The same from its relief, if somebody has worn that already.
    pub fn of(seed: u32, relief: Relief) -> Mountain { let mut m = Mountain { seed, relief, beach: [0.; 2] }; m.beach = m.landing(); m }

    pub fn summit(&self) -> f32 { self.land(0., 0.).h }

    pub fn land(&self, x: f64, z: f64) -> Land {
        let far = apart(x, z) as f32;
        if far >= REACH { return Land { h: 0., own: 0. }; }
        Land { h: self.height(x, z), own: smooth(REACH, DEEP_SEA, far) }
    }

    /// Whether the land there is the mountain's altogether.
    pub fn is_all(&self, x: f64, z: f64) -> bool { apart(x, z) as f32 <= DEEP_SEA }

    fn height(&self, x: f64, z: f64) -> f32 {
        let (mut h, [gx, gz]) = self.relief.at(x as f32, z as f32);
        if h <= 0. { return h; }
        let high = smooth(FOOT, 60., h);
        let rolls = |x: f64, z: f64| { let n = |salt: u32, far: f64| noise(self.seed ^ salt, x / far, z / far); 7. * n(704, 90.) + 2.6 * n(705, 37.) };
        let own = rolls(x, z); let slope = [gx + high * (rolls(x + 2., z) - own) / 2., gz + high * (rolls(x, z + 2.) - own) / 2.];
        h += high * own + 0.8 * noise(self.seed ^ 706, x / 21., z / 21.) * smooth(0., 8., h);
        let build = Build { cliff: Thick { at_sea: 30., more: 0.045 }, rocky: high, great: 2 };
        weathered(self.seed, x, z, h, slope, build)
    }

    /// The province whose plants grow at a spot so high. One zone goes over into the next plant by plant: `toss` is a plant's own, from 0 to 1.
    pub fn grows(&self, x: f64, z: f64, h: f32, toss: f32) -> (i32, i32) {
        let up = h + 45. * noise(self.seed ^ 735, x / 140., z / 140.) + 90. * (toss - 0.5);
        let zone = ZONES.iter().rposition(|z| up > z.from).unwrap_or(0) as i32;
        (OFF_THE_MAP + zone, (noise(self.seed ^ 736, x / 420., z / 420.) > 0.) as i32) // two woods of each sort, or it would be the same all round
    }
    /// How large a tree grows there, beside one at the foot.
    pub fn stunts(&self, h: f32) -> f32 { mix(1., 0.32, smooth(TREELINE[0], TREELINE[1], h)) }
    /// How much low scrub there is over what grows anywhere: most where trees give out.
    pub fn scrub(&self, h: f32) -> f32 { smooth(TREELINE[0], TREELINE[1], h) * smooth(560., 460., h) }
    /// How wooded it is: thick at its foot but for glades, thinner and in clumps higher up, and nothing past the treeline. Where one starts there is a view of the summit.
    pub fn woods(&self, x: f64, z: f64, h: f32) -> f32 {
        let clumps = noise(self.seed ^ 737, x / 130., z / 130.) + 0.5 * noise(self.seed ^ 738, x / 45., z / 45.);
        let thin = smooth(120., TREELINE[1], h + 40. * noise(self.seed ^ 739, x / 90., z / 90.));
        let [bx, bz] = self.beach; let far = bx.hypot(bz); let (dx, dz) = (x as f32 - bx, z as f32 - bz);
        let along = -(dx * bx + dz * bz) / far; let aside = (dx * bz - dz * bx).abs() / far;
        let view = if along < 420. { smooth(10., 32., aside - 0.22 * along.max(0.)) } else { 1. };
        smooth(thin * 1.5 - 0.75, thin * 1.5 - 0.1, clumps + 0.1) * smooth(1., 0.92, thin) * smooth(3., 9., h) * view
    }

    /// The shore from which most of the mountain is to be seen.
    fn landing(&self) -> [f32; 2] {
        let spots = (0..48).filter_map(|k| {
            let (s, c) = (k as f32 * TAU / 48.).sin_cos();
            let far = (0..300).map(|q| REACH - 200. - q as f32 * 6.).find(|far| self.relief.at(c * far, s * far).0 > 2.)?;
            let eye = self.relief.at(c * far, s * far).0 + 1.7;
            let slope = |r: f32| (self.relief.at(c * r, s * r).0 - eye) / (far - r);
            let hides = (1..40).map(|q| slope(far * (1. - q as f32 / 42.))).fold(f32::MIN, f32::max);
            Some((slope(0.) - hides - far * 1e-4, [c * far, s * far]))
        });
        spots.max_by(|a, b| a.0.total_cmp(&b.0)).map_or([SHORE, 0.], |s| s.1)
    }

    /// For the page: where one starts, and which way one looks.
    pub fn json(&self) -> String { let [x, z] = self.beach; format!("{{\"x\":{x},\"z\":{z},\"yaw\":{}}}", x.atan2(z)) }
}
