//! The haunted wood, in worlds that are set to have one: where it stands, and the coast one starts from.
//! What sets its outline is in shared.rs, for site/haunt.js works out the same.
use crate::flora::{self, Stock::*};
use crate::noise::*;
use crate::shared::wood::*;
use crate::world::{Point, World, REGION};
use std::f64::consts::{PI, TAU};

/// Metres of open ground between the start and the wood on the first morning.
const OPEN: f64 = 95.;

/// Never less sea than this, or some worlds would have no coast to start from.
const SEA: f32 = 0.4;
const COASTAL: usize = 4;

/* ---- The wood ---- */

#[derive(Clone, Copy, Debug)]
pub struct Haunt { pub x: f64, pub z: f64, pub r: f32, pub phase: f32, /** the region whose trees it has */ pub home: (i32, i32) }

impl Haunt {
    fn from_heart(&self, x: f64, z: f64) -> (f32, f32) { ((x - self.x) as f32, (z - self.z) as f32) }

    /// Metres in from its edge; less than nothing outside.
    pub fn depth(&self, x: f64, z: f64) -> f32 {
        let ((u, v), p) = (self.from_heart(x, z), self.phase);
        let bays = BAY * (u / BAY_U + p).sin() * (v / BAY_V + p * BAY_TURN).cos();
        let ripples = RIPPLE * ((u + v) / RIPPLE_UV + p * RIPPLE_TURN).sin();
        self.r + bays + ripples - u.hypot(v)
    }

    pub fn glade(&self, x: f64, z: f64) -> f32 {
        let ((u, v), p) = (self.from_heart(x, z), self.phase);
        let open = (u / GLADE_U + p).sin() * (v / GLADE_V + p * GLADE_TURN).sin();
        smooth(GLADE_FROM, GLADE_FULL, open) * smooth(HEART_FROM, HEART_FULL, u.hypot(v))
    }

    pub fn is_in(&self, x: f64, z: f64) -> bool { self.depth(x, z) > 0. }
    pub fn wood(&self, x: f64, z: f64) -> f32 { smooth(0., 40., self.depth(x, z)) * (1. - self.glade(x, z)) }

    /// How deep in, 0 to 1, for what gets thicker towards the heart.
    pub fn deep(&self, x: f64, z: f64) -> f32 { smooth(40., 120., self.depth(x, z)) * (1. - self.glade(x, z)) }

    /// New trees come up small at the edge.
    pub fn ripe(&self, x: f64, z: f64) -> f32 { mix(0.3, 1., smooth(0., 55., self.depth(x, z))) }
}

/// Whether trees of the wood can stand somewhere, 0 to 1, by its slope, water and buildings.
pub fn bears_trees(p: &Point, ny: f32) -> f32 {
    smooth(0.55, 0.75, ny) * smooth(p.level + 0.3, p.level + 1., p.h) * smooth(0., 8., p.edge)
}

/// The same for all the ground the wood can ever reach, as a square map of bytes about its heart.
pub fn crowns(w: &mut World, at: Haunt) -> Vec<u8> {
    let n = CROWNS as usize;
    let step = (BREADTH / CROWNS) as f64;
    let (x0, z0) = (at.x - BREADTH as f64 / 2., at.z - BREADTH as f64 / 2.);
    let spots: Vec<Point> = (0..(n + 1) * (n + 1)).map(|k| w.point(x0 + ((k % (n + 1)) as f64 + 0.5) * step, z0 + ((k / (n + 1)) as f64 + 0.5) * step, 20.)).collect();
    (0..n * n).map(|k| crown(&spots, k / n * (n + 1) + k % n, n + 1, step as f32)).collect()
}

fn crown(spots: &[Point], k: usize, row: usize, step: f32) -> u8 {
    let p = &spots[k];
    let slope = (spots[k + 1].h - p.h).hypot(spots[k + row].h - p.h) / step;
    (bears_trees(p, 1. / (1. + slope * slope).sqrt()) * 255.) as u8
}

/* ---- The coast ---- */

/// `lax`: how many of its wishes had to be given up to find it.
pub struct Coast { pub x: f64, pub z: f64, pub yaw: f64, pub wood: Haunt, pub lax: u32 }

/// Before anything is asked about the land, or two copies of the generator would disagree.
pub fn flood(w: &mut World) {
    if w.laws.sea < SEA { w.laws.sea = SEA; w.forget(); }
    if !w.laws.forms.contains(&COASTAL) { w.laws.forms[5] = COASTAL; }
}

const GAP: f64 = 80.;
const FARTHEST: i32 = 260;

/// Goes out from the middle of the world in rings, and is less choosy the further it has gone.
pub fn find(w: &mut World) -> Coast {
    let phase = chance(w.seed, 0, 0, 611) * 6.283;
    let mut best = nowhere(w, phase);
    for ring in 0..FARTHEST {
        search(w, ring, phase, &mut best);
        if best.lax == 0 || ring as u32 > 20 * best.lax { break; }
    }
    with_trees(w, best)
}

/// Stops at the first that wants for nothing.
fn search(w: &mut World, ring: i32, phase: f32, best: &mut Coast) {
    for (i, j) in around(ring) {
        for c in shores(w, i as f64 * GAP, j as f64 * GAP, phase) { if c.lax < best.lax { *best = c; } }
        if best.lax == 0 { return; }
    }
}

fn around(ring: i32) -> impl Iterator<Item = (i32, i32)> {
    (-ring..=ring).flat_map(move |i| (-ring..=ring).map(move |j| (i, j))).filter(move |(i, j)| i.abs().max(j.abs()) == ring)
}

/// For a world with no sea to be found at all.
fn nowhere(w: &mut World, phase: f32) -> Coast {
    let mut x = 0.;
    while w.raw(x, 0., 30.).h < 2. { x += 40.; }
    Coast { x, z: 0., yaw: 0., wood: wood_from(x, 0., 0., phase), lax: 99 }
}

fn wood_from(x: f64, z: f64, inland: f64, phase: f32) -> Haunt {
    let to = FIRST as f64 + OPEN;
    Haunt { x: x + inland.sin() * to, z: z + inland.cos() * to, r: FIRST, phase, home: (0, 0) }
}

/* ---- Choosing a shore ---- */

fn is_sea(p: &Point) -> bool { p.h < -0.8 && p.level <= 0.01 }

fn shores(w: &mut World, x: f64, z: f64, phase: f32) -> Vec<Coast> {
    if !(0.4..14.).contains(&w.raw(x, z, 60.).h) { return vec![]; }
    let Some(sea) = way_to_open_water(w, x, z) else { return vec![] };
    let Some((x, z)) = beach(w, x, z, sea) else { return vec![] };
    [0., 0.4, -0.4, 0.8, -0.8].iter().filter_map(|turn| settle(w, x, z, sea + PI + turn, phase)).collect()
}

fn way_to_open_water(w: &mut World, x: f64, z: f64) -> Option<f64> {
    let far = [70., 120., 180., 260., 360.];
    let mut best = (3, None);
    for k in 0..16 {
        let a = k as f64 / 16. * TAU;
        let wet = far.iter().filter(|d| is_sea(&w.raw(x + a.sin() * **d, z + a.cos() * **d, 60.))).count();
        if wet > best.0 { best = (wet, Some(a)); }
    }
    best.1
}

/// Down to the water's edge, and a few strides back up.
fn beach(w: &mut World, x: f64, z: f64, sea: f64) -> Option<(f64, f64)> {
    let along = |d: f64| (x + sea.sin() * d, z + sea.cos() * d);
    let edge = (-15..50).map(|k| k as f64 * 4.).find(|d| { let (x, z) = along(*d); w.point(x, z, 6.).h <= 0.4 })?;
    if edge <= -60. { return None; }
    let (x, z) = [10., 14., 18., 24., 30., 38.].iter().map(|back| along(edge - back)).find(|(x, z)| is_good_to_stand(w, *x, *z))?;
    let is_by_the_sea = [20., 30., 40., 50.].iter().any(|d| is_sea(&w.point(x + sea.sin() * d, z + sea.cos() * d, 6.)));
    is_by_the_sea.then_some((x, z))
}

fn is_good_to_stand(w: &mut World, x: f64, z: f64) -> bool {
    let p = w.point(x, z, 6.);
    if p.h < 1.3 || p.h < p.level + 0.8 || p.h > 9. || p.edge < 2. { return false; }
    [(3., 0.), (-3., 0.), (0., 3.), (0., -3.)].iter().all(|(a, b)| (w.point(x + a, z + b, 6.).h - p.h).abs() < 1.35)
}

fn settle(w: &mut World, x: f64, z: f64, inland: f64, phase: f32) -> Option<Coast> {
    let wood = wood_from(x, z, inland, phase);
    let (dry, soft) = ground_for_trees(w, &wood);
    let (steep, wet) = way_there(w, x, z, inland);
    if dry < 0.7 || soft < 0.5 || steep + wet > 6 { return None; }

    let p = w.point(x, z, 6.);
    let is_hidden = w.woods(x, z, &p, 1.) > 0.3; // the sea should be seen from there
    let lax = [dry < 0.9, soft < 0.75, steep > 1, wet > 0, is_hidden, is_hidden].iter().filter(|x| **x).count() as u32;
    Some(Coast { x, z, yaw: (x - wood.x).atan2(z - wood.z), wood, lax })
}

/// What share of the wood's ground is dry, and what share is gentle as well.
fn ground_for_trees(w: &mut World, wood: &Haunt) -> (f32, f32) {
    let spots: Vec<(f64, f64)> = (0..121).map(|k| ((k % 11 - 5) as f64 * 30., (k / 11 - 5) as f64 * 30.)).filter(|(u, v)| u.hypot(*v) < FIRST as f64 - 10.).collect();
    let (mut dry, mut soft) = (0, 0);
    for (u, v) in &spots {
        let (x, z) = (wood.x + u, wood.z + v);
        let p = w.raw(x, z, 30.);
        if p.h < p.level + 0.8 || p.temp < 0.2 { continue; }
        dry += 1;
        soft += ((w.raw(x + 6., z, 30.).h - p.h).hypot(w.raw(x, z + 6., 30.).h - p.h) < 3.7) as usize;
    }
    (dry as f32 / spots.len() as f32, soft as f32 / spots.len() as f32)
}

/// How many steep and how many wet steps there are on the way to the wood.
fn way_there(w: &mut World, x: f64, z: f64, inland: f64) -> (usize, usize) {
    let steps: Vec<Point> = (0..=40).map(|k| k as f64 * 5.).map(|d| w.point(x + inland.sin() * d, z + inland.cos() * d, 6.)).collect();
    let steep = steps.windows(2).filter(|s| (s[1].h - s[0].h).abs() > 3.5).count();
    (steep, steps.iter().filter(|p| p.h < p.level - 0.3).count())
}

/* ---- Choosing its trees ---- */

fn with_trees(w: &mut World, mut c: Coast) -> Coast {
    c.wood.home = home(w, c.wood.x, c.wood.z);
    c
}

/// The nearest region all of whose trees are of kinds that make a dark wood, or most of them.
fn home(w: &mut World, x: f64, z: f64) -> (i32, i32) {
    let (ci, cj) = ((x / REGION).round() as i32, (z / REGION).round() as i32);
    let mut best = (0, (ci, cj));
    for (i, j) in (0..14).flat_map(around) {
        let dark = dark_trees(w, ci + i, cj + j);
        if dark > best.0 { best = (dark, (ci + i, cj + j)); }
        if dark == 3 { break; }
    }
    best.1
}

fn dark_trees(w: &mut World, i: i32, j: i32) -> usize {
    let r = w.region(i, j);
    let is_dark = |slot: &usize| matches!(flora::species(&r, *slot, 0).stock, Spire | Pine | Round | Slender | Weeping | Gnarled | Giant | Layered | Vase | Snag);
    (0..3).filter(is_dark).count()
}

/* ---- Telling the page ---- */

pub fn json(c: &Coast) -> String {
    let h = &c.wood;
    let wood = format!("{{\"x\":{},\"z\":{},\"phase\":{},\"i\":{},\"j\":{}}}", h.x, h.z, h.phase, h.home.0, h.home.1);
    format!("{{\"x\":{},\"z\":{},\"yaw\":{},\"lax\":{},\"wood\":{wood}}}", c.x, c.z, c.yaw, c.lax)
}

#[cfg(test)]
mod tests {
    use super::*;
    const WORLDS: u32 = 200;
    const HOT_DRY_AND_NO_SEA: [f32; 8] = [-1., -1., 0.95, 0.03, 0., -1., -1., -1.];

    fn world(n: u32) -> World {
        let mut w = World::rolled(n.wrapping_mul(2654435761), if n % 5 == 4 { &HOT_DRY_AND_NO_SEA } else { &[-1.; 8] });
        flood(&mut w);
        w
    }

    fn sees_the_sea(w: &mut World, c: &Coast) -> bool {
        (0..32).map(|k| k as f64 / 32. * TAU).any(|a| [20., 30., 40., 50., 60.].iter().any(|d| is_sea(&w.point(c.x + a.sin() * d, c.z + a.cos() * d, 6.))))
    }

    fn metres_to_wood(c: &Coast) -> f64 {
        (0..300).map(|k| k as f64).find(|t| c.wood.is_in(c.x - c.yaw.sin() * t, c.z - c.yaw.cos() * t)).unwrap()
    }

    #[test] fn every_world_starts_by_the_sea_with_the_wood_near() {
        let mut lax = [0; 8];
        for n in 0..WORLDS {
            let mut w = world(n);
            let c = find(&mut w);
            let p = w.point(c.x, c.z, 0.);
            assert!(p.h > p.level + 0.5 && p.h < 10., "world {n} starts at {} m", p.h);
            assert!(sees_the_sea(&mut w, &c), "world {n} has no sea within sixty metres");
            assert!((40. ..150.).contains(&metres_to_wood(&c)), "world {n} has {} m to the wood", metres_to_wood(&c));
            lax[c.lax as usize] += 1;
        }
        println!("wishes given up: {lax:?}");
    }

    #[test] fn most_of_the_wood_has_crowns_over_it() {
        let mut w = world(7);
        let c = find(&mut w);
        let map = crowns(&mut w, c.wood);
        let near = map.iter().enumerate().filter(|(k, _)| { let n = CROWNS as usize; (k % n).abs_diff(n / 2) < 15 && (k / n).abs_diff(n / 2) < 15 }).map(|(_, v)| *v as f32 / 255.);
        let mean = near.sum::<f32>() / 841.;
        assert!(mean > 0.6, "only {mean}");
    }
}
