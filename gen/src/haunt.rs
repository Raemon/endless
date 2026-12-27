//! The haunted wood, in worlds that are set to have one: where it stands, how far it has crept, and the coast one starts from.
//! site/haunt.js works out the same depth from the same numbers, on the page and in its shaders: change `depth`, `glade` and `ripe` in both.
use crate::flora::{self, Stock::*};
use crate::noise::*;
use crate::world::{Point, World, REGION};

/// How far the wood reaches from its heart on the first morning, and how wide the open ground is between it and the start, in metres.
pub const FIRST: f64 = 170.; const OPEN: f64 = 95.;
/// How far its edge strays in and out.
#[cfg(test)] const STRAY: f32 = 40.;

/// The wood: its heart, how far it reaches from there, what sets its outline apart from another's, and the region whose trees it is made of.
#[derive(Clone, Copy, Debug)]
pub struct Haunt { pub x: f64, pub z: f64, pub r: f32, pub phase: f32, pub home: (i32, i32) }
impl Haunt {
    /// Metres in from its edge; less than nothing outside.
    pub fn depth(&self, x: f64, z: f64) -> f32 { let (u, v, p) = ((x - self.x) as f32, (z - self.z) as f32, self.phase); self.r + 26. * (u / 47. + p).sin() * (v / 59. + p * 1.3).cos() + 14. * ((u + v) / 23. + p * 2.1).sin() - u.hypot(v) }
    /// Clearings, 0 to 1. There is none at its heart.
    pub fn glade(&self, x: f64, z: f64) -> f32 { let (u, v, p) = ((x - self.x) as f32, (z - self.z) as f32, self.phase); smooth(0.7, 0.86, (u / 29. + p).sin() * (v / 34. + p * 1.7).sin()) * smooth(30., 60., u.hypot(v)) }
    /// How wooded it makes a place.
    pub fn wood(&self, x: f64, z: f64) -> f32 { smooth(0., 40., self.depth(x, z)) * (1. - self.glade(x, z)) }
    /// How much of its height a tree there has: those at the edge have only just come up.
    pub fn ripe(&self, x: f64, z: f64) -> f32 { mix(0.3, 1., smooth(0., 55., self.depth(x, z))) }
}

/// Where one starts, and the wood nearby.
pub struct Coast { pub x: f64, pub z: f64, /** which way the wood is */ pub yaw: f64, pub wood: Haunt, /** how many of its wishes had to be given up to find it */ pub lax: u32 }

/// Trees for a wood nobody should go into.
fn dark(w: &mut World, i: i32, j: i32) -> usize { let r = w.region(i, j); (0..3).filter(|s| matches!(flora::species(&r, *s, 0).stock, Spire | Pine | Round | Slender | Weeping | Gnarled | Giant | Layered | Vase | Snag)).count() }
/// The nearest region that has them.
fn home(w: &mut World, x: f64, z: f64) -> (i32, i32) {
    let (ci, cj) = ((x / REGION).round() as i32, (z / REGION).round() as i32); let mut best = (0, (ci, cj));
    for r in 0..14i32 { for i in -r..=r { for j in -r..=r { if i.abs().max(j.abs()) != r { continue; } let n = dark(w, ci + i, cj + j); if n == 3 { return (ci + i, cj + j); } if n > best.0 { best = (n, (ci + i, cj + j)); } } } }
    best.1
}

/// A haunted world begins on a coast, so its sea never stands lower than this, whatever its laws say, and there is always some coastal country dealt.
/// Said once, before anything is asked about the land.
const SEA: f32 = 0.4; const COASTAL: usize = 4;
pub fn flood(w: &mut World) { w.laws.sea = w.laws.sea.max(SEA); if !w.laws.forms.contains(&COASTAL) { w.laws.forms[5] = COASTAL; } }
const WAYS: usize = 16;
fn is_sea(p: &Point) -> bool { p.h < -0.8 && p.level <= 0.01 }
/// Looks out from the middle of the world, ring after ring, for a shore with the sea on one side and room for a wood on the other.
pub fn find(w: &mut World) -> Coast {
    const GAP: f64 = 80.; let phase = chance(w.seed, 0, 0, 611) * 6.283;
    let mut spare: Option<Coast> = None;
    for ring in 0..260i32 {
        for i in -ring..=ring { for j in -ring..=ring {
            if i.abs().max(j.abs()) != ring { continue; } let (x, z) = (i as f64 * GAP, j as f64 * GAP); let h = w.raw(x, z, 60.).h; if !(0.4..14.).contains(&h) { continue; }
            // the way to the most open water
            let mut sea = (0, 0.); for k in 0..WAYS { let a = k as f64 / WAYS as f64 * std::f64::consts::TAU; let n = [70., 120., 180., 260., 360.].iter().filter(|d| { let p = w.raw(x + a.sin() * **d, z + a.cos() * **d, 60.); is_sea(&p) }).count(); if n > sea.0 { sea = (n, a); } }
            if sea.0 < 4 { continue; }
            for turn in [0., 0.4, -0.4, 0.8, -0.8] { if let Some(c) = settle(w, x, z, sea.1, sea.1 + std::f64::consts::PI + turn, phase) { if c.lax == 0 { return with_trees(w, c); } if spare.as_ref().is_none_or(|s| c.lax < s.lax) { spare = Some(c); } } }
        } }
        // the further off, the less it is choosy
        if let Some(c) = &spare { if ring as u32 > 20 * c.lax { return with_trees(w, spare.unwrap()); } }
    }
    // a world with no shore at all, for all that was seen of it: somewhere dry
    let (mut x, z) = (0., 0.); while w.raw(x, z, 30.).h < 2. { x += 40.; } with_trees(w, Coast { x, z, yaw: 0., wood: Haunt { x, z: z + FIRST + OPEN, r: FIRST as f32, phase, home: (0, 0) }, lax: 99 })
}
fn with_trees(w: &mut World, mut c: Coast) -> Coast { c.wood.home = home(w, c.wood.x, c.wood.z); c }

/// A start by the water's edge near a spot, with a wood `inland` of it, if the land allows.
fn settle(w: &mut World, x: f64, z: f64, sea: f64, inland: f64, phase: f32) -> Option<Coast> {
    // down to the water, and a few strides back
    let mut d = -60.; while d < 200. && w.point(x + sea.sin() * d, z + sea.cos() * d, 6.).h > 0.4 { d += 4.; } if d >= 200. || d <= -60. { return None; }
    let mut at = None; for back in [10., 14., 18., 24., 30., 38.] { let (x, z) = (x + sea.sin() * (d - back), z + sea.cos() * (d - back)); let p = w.point(x, z, 6.); let s = [(3., 0.), (-3., 0.), (0., 3.), (0., -3.)].iter().map(|(a, b)| (w.point(x + a, z + b, 6.).h - p.h).abs() / 3.).fold(0., f32::max); if p.h > 1.3 && p.h > p.level + 0.8 && p.h < 9. && s < 0.45 && p.edge > 2. { at = Some((x, z)); break; } } let (sx, sz) = at?; if ![20., 30., 40., 50.].iter().any(|d| is_sea(&w.point(sx + sea.sin() * d, sz + sea.cos() * d, 6.))) { return None; } // it was a pond
    let to = FIRST + OPEN; let wood = Haunt { x: sx + inland.sin() * to, z: sz + inland.cos() * to, r: FIRST as f32, phase, home: (0, 0) };
    // is the wood's ground dry, and gentle enough for trees and feet?
    let (mut dry, mut soft, mut all) = (0, 0, 0); for a in -5..=5 { for b in -5..=5 { let (u, v) = (a as f64 * 30., b as f64 * 30.); if u.hypot(v) > FIRST - 10. { continue; } let (x, z) = (wood.x + u, wood.z + v); let p = w.raw(x, z, 30.); all += 1; if p.h > p.level + 0.8 && p.temp > 0.2 { dry += 1; let s = (w.raw(x + 6., z, 30.).h - p.h).hypot(w.raw(x, z + 6., 30.).h - p.h) / 6.; if s < 0.62 { soft += 1; } } } }
    let (dry, soft) = (dry as f32 / all as f32, soft as f32 / all as f32); if dry < 0.7 || soft < 0.5 { return None; }
    // and can one walk there?
    let mut last = w.point(sx, sz, 6.).h; let (mut steep, mut wet) = (0, 0); for k in 1..=40 { let t = k as f64 * 5.; let p = w.point(sx + inland.sin() * t, sz + inland.cos() * t, 6.); steep += ((p.h - last).abs() / 5. > 0.7) as u32; wet += (p.h < p.level - 0.3) as u32; last = p.h; }
    if steep + wet > 6 { return None; }
    let lax = (dry < 0.9) as u32 + (soft < 0.75) as u32 + (steep > 1) as u32 + (wet > 0) as u32 + { let p = w.point(sx, sz, 6.); 2 * (w.woods(sx, sz, &p, 1.) > 0.3) as u32 }; // the sea is to be seen from there, and not through trees
    Some(Coast { x: sx, z: sz, yaw: (sx - wood.x).atan2(sz - wood.z), wood, lax })
}
/// What the page is told.
pub fn json(c: &Coast) -> String { let h = &c.wood; format!("{{\"x\":{},\"z\":{},\"yaw\":{},\"lax\":{},\"wood\":{{\"x\":{},\"z\":{},\"r\":{},\"phase\":{},\"i\":{},\"j\":{}}}}}", c.x, c.z, c.yaw, c.lax, h.x, h.z, h.r, h.phase, h.home.0, h.home.1) }

#[cfg(test)]
mod tests {
    use super::*;
    /// Whatever the world, and one in five here is as dry and hot as can be, one starts beside the sea with the wood a short walk away, and neither is under water.
    #[test] fn every_world_has_its_coast_and_wood() {
        let (mut far, mut lax) = (vec![], [0; 8]);
        for seed in 0..200u32 {
            let mut w = World::rolled(seed.wrapping_mul(2654435761), &if seed % 5 == 4 { [-1., -1., 0.95, 0.03, 0., -1., -1., -1.] } else { [-1.; 8] }); flood(&mut w); let c = find(&mut w); assert!(c.lax < 8, "seed {seed}: no shore"); lax[c.lax as usize] += 1; far.push(c.x.hypot(c.z) as u32);
            let p = w.point(c.x, c.z, 0.); assert!(p.h > p.level + 0.5 && p.h < 10., "seed {seed}: start at {} m", p.h);
            let sea = (0..32).any(|k| { let a = k as f64 / 32. * 6.2832; [20., 30., 40., 50., 60.].iter().any(|d| is_sea(&w.point(c.x + a.sin() * d, c.z + a.cos() * d, 6.))) }); assert!(sea, "seed {seed}: no sea within sixty metres");
            let edge = (0..300).find(|k| { let t = *k as f64; c.wood.depth(c.x - c.yaw.sin() * t, c.z - c.yaw.cos() * t) > 0. }).unwrap(); assert!((40..150).contains(&edge), "seed {seed}: {edge} m to the wood"); assert!(c.wood.depth(c.x, c.z) < -STRAY / 2.);
        }
        far.sort(); println!("metres from the middle of the world: median {}, most {}; wishes given up: {lax:?}", far[100], far[199]);
    }
}
