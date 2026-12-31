//! An island that is one mountain, in worlds set to have one. Nothing on it is laid out: it is worn to its shape, broken into cliffs and scrambles by the lie of its beds,
//! cut by clefts, and strewn with what has come down. The way up is whatever one can find.
use crate::mesh::V3;
use crate::noise::*;
use crate::relief::{weathered, Build, Relief};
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

pub struct Mountain { seed: u32, relief: Relief, tall: f32, /** where one starts */ beach: [f32; 2] }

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
        let mut m = Mountain { seed, relief: Relief::worn(seed, 2. * REACH + 200., tall, 90., inland), tall, beach: [0.; 2] };
        m.beach = m.landing();
        m
    }

    pub fn summit(&self) -> f32 { self.land(0., 0.).h }

    pub fn land(&self, x: f64, z: f64) -> Land {
        let far = x.hypot(z) as f32;
        if far >= REACH { return Land { h: 0., own: 0. }; }
        Land { h: self.height(x, z), own: smooth(REACH, DEEP_SEA, far) }
    }

    fn height(&self, x: f64, z: f64) -> f32 {
        let (mut h, [gx, gz]) = self.relief.at(x as f32, z as f32);
        if h <= 0. { return h; }
        let high = smooth(FOOT, 60., h);
        let rough = |salt: u32, far: f64| noise(self.seed ^ salt, x / far, z / far);
        h += high * (7. * rough(704, 90.) + 2.6 * rough(705, 37.)) + 0.8 * rough(706, 21.) * smooth(0., 8., h);
        let up = h / self.tall;
        let build = Build { cliff: mix(30., 66., smooth(0.1, 0.8, up)), rocky: high };
        weathered(self.seed, x, z, h, gx.hypot(gz), build)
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
