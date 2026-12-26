//! Loose stones. A block comes off the hill bounded by its joints, breaks along them again and again, and then weather knocks its edges off:
//! once and it is a fresh boulder, three times and it is a cobble. The kind of country says which way it splits and how long it has lain.
use crate::flora;
use crate::shoot::{any, Green};
use crate::habit::Habit;
use crate::mesh::*;
use crate::noise::*;
use crate::world::Region;

fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }

/// A convex solid: each face its outward normal and its corners in order.
#[derive(Clone)]
pub struct Lump { pub faces: Vec<(V3, Vec<V3>)> }
impl Lump {
    fn block(h: V3) -> Lump {
        let faces = (0..6).map(|f| { let (ax, s) = (f / 2, if f % 2 == 0 { 1. } else { -1. }); let (b, c) = ((ax + 1) % 3, (ax + 2) % 3); let mut n = [0.; 3]; n[ax] = s; let q = |i: f32, j: f32| { let mut p = [0.; 3]; p[ax] = s * h[ax]; p[b] = i * h[b]; p[c] = j * h[c]; p }; let v = vec![q(-1., -1.), q(1., -1.), q(1., 1.), q(-1., 1.)]; (n, if s > 0. { v } else { v.into_iter().rev().collect() }) }).collect(); Lump { faces }
    }
    /// What is left on the near side of a plane.
    fn cut(&self, n: V3, d: f32) -> Lump {
        let mut faces = vec![]; let mut rim: Vec<V3> = vec![];
        for (m, v) in &self.faces { let mut out: Vec<V3> = vec![]; for k in 0..v.len() { let (a, b) = (v[k], v[(k + 1) % v.len()]); let (p, q) = (dot(n, a) - d, dot(n, b) - d); if p <= 0. { out.push(a); } if (p < 0.) != (q < 0.) && (p - q).abs() > 1e-7 { let e = lerp(a, b, p / (p - q)); out.push(e); rim.push(e); } }
            if out.len() > 2 { faces.push((*m, out)); } }
        if rim.len() > 2 && !faces.is_empty() { let c = mul(rim.iter().fold([0.; 3], |a, b| add(a, *b)), 1. / rim.len() as f32); let u = norm(cross(n, if n[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 0., 1.] })); let w = cross(n, u); let mut r: Vec<(f32, V3)> = rim.into_iter().map(|p| { let q = sub(p, c); (dot(q, w).atan2(dot(q, u)), p) }).collect();
            r.sort_by(|a, b| a.0.total_cmp(&b.0)); let mut f: Vec<V3> = vec![]; for (_, p) in r { if f.last().map_or(true, |q| len(sub(*q, p)) > 1e-4) { f.push(p); } } if f.len() > 1 && len(sub(f[0], f[f.len() - 1])) < 1e-4 { f.pop(); } if f.len() > 2 { faces.push((n, f)); } }
        Lump { faces }
    }
    /// Takes every edge off, by about `by`, more here and less there.
    fn weather(&self, by: f32, g: &mut Rng) -> Lump {
        let mut l = self.clone(); let f = &self.faces;
        for i in 0..f.len() { for j in 0..i { let (n, m) = (f[i].0, f[j].0); if dot(n, m) > 0.94 { continue; } let dn = dot(m, f[j].1[0]); let shared: Vec<&V3> = f[i].1.iter().filter(|p| (dot(m, **p) - dn).abs() < 2e-3).collect(); if shared.len() < 2 { continue; }
            let q = norm(add(n, m)); let top = shared.iter().map(|p| dot(q, **p)).fold(f32::MIN, f32::max); l = l.cut(q, top - by * g.r(0.35, 1.3)); } }
        l
    }
    fn reach(&self, n: V3) -> f32 { self.faces.iter().flat_map(|f| &f.1).map(|p| dot(n, *p)).fold(f32::MIN, f32::max) }
    fn moved(&self, t: V3, tilt: f32) -> Lump { let x = Xf::ID.mv(t[0], t[1], t[2]).rz(tilt); Lump { faces: self.faces.iter().map(|(n, v)| (x.dir(*n), v.iter().map(|p| x.p(*p)).collect())).collect() } }
}

/// How a region's stone breaks.
struct Grain { /** its joints */ joints: Vec<V3>, size: V3, /** how many times it splits */ splits: usize, chips: usize, weather: usize, soft: f32, /** how far pieces have come apart */ gape: f32 }
fn grain(r: &Region, h: &Habit) -> Grain {
    let form = r.form; let bedded = matches!(form, 2 | 5 | 10); let column = form == 8 && h.yes("columns", 0.7); let round = matches!(form, 0 | 3 | 7 | 9) || (matches!(form, 1 | 4 | 6 | 11) && h.yes("rounded", 0.35));
    let turn = h.r("strike", 0., 3.14); let lean = h.r("lean", 0., 0.35); let across = |a: f32, up: f32| norm([(turn + a).cos(), up, (turn + a).sin()]);
    let mut joints = vec![norm([lean, 1., lean * 0.5]), across(0., lean), across(if column { 1.047 } else { h.r("second set", 1.1, 1.75) }, -lean)]; if column { joints.push(across(2.094, 0.)); }
    Grain { joints, size: [1., if bedded { h.r("thick", 0.3, 0.6) } else if column { h.r("tall", 0.6, 1.2) } else { h.r("thick", 0.55, 0.9) }, h.r("broad", 0.6, 1.)], splits: h.n("splits", 3), chips: 3 + h.n("chips", 5), weather: if round { 2 } else { 1 }, soft: if round { h.r("soft", 0.16, 0.26) } else { h.r("soft", 0.03, 0.1) }, gape: h.r("gape", 0.02, 0.14) }
}
/// Breaks along one of its joints, and each part may break again.
fn fracture(l: Lump, k: usize, s: &Grain, g: &mut Rng, out: &mut Vec<Lump>) {
    if k == 0 { out.push(l); return; }
    let n = norm(add(*g.pick(&s.joints), mul(any(g), 0.12))); let (a, b) = (-l.reach(mul(n, -1.)), l.reach(n)); let d = mix(a, b, g.r(0.3, 0.7)); let (p, q) = (l.cut(n, d), l.cut(mul(n, -1.), -d)); let gone = g.f();
    if p.faces.len() > 3 { fracture(p, k - 1, s, g, out); } if q.faces.len() > 3 && gone > 0.18 { let fall = g.r(-0.12, 0.02) * s.gape * 6.; let q = q.moved(add(mul(n, s.gape * g.r(0.3, 1.6)), [0., fall, 0.]), g.r(-0.5, 0.5) * s.gape * 3.); fracture(q, k - 1, s, g, out); }
}
fn stone(s: &Grain, g: &mut Rng, splits: usize) -> Vec<Lump> {
    let mut l = Lump::block([s.size[0] * g.r(0.8, 1.1), s.size[1] * g.r(0.8, 1.2), s.size[2] * g.r(0.85, 1.15)]);
    for j in &s.joints { for e in [-1f32, 1.] { let n = norm(add(mul(*j, e), mul(any(g), 0.16))); let top = l.reach(n); l = l.cut(n, top * g.r(0.72, 0.97)); } } // its own joints first, then whatever has been knocked off it
    for _ in 0..s.chips { let n = any(g); let top = l.reach(n); l = l.cut(n, top * g.r(0.74, 0.96)); }
    let mut out = vec![]; fracture(l, splits, s, g, &mut out); out.into_iter().map(|mut l| { for k in 0..s.weather { l = l.weather(s.soft * if k == 0 { 1. } else { 0.4 }, g); } l }).collect()
}

/// One stone or a few that were one, about a metre to a side, sitting on the ground.
pub fn boulder(r: &Region, one: usize) -> Green {
    let h = flora::habit(r).bend(7, 0.3); let s = grain(r, &h); let mut g = Rng::new(hash(r.seed, 5, one as i32, 53)); let c = mul(r.pal[3], g.r(0.85, 1.12)); let mut m = Green { d: h.colour("lichen", 0x8a8a4a, 0xb0a890), k: 0.45 * h.f("lichens"), ..Default::default() };
    let splits = if one % 3 == 0 { 0 } else { (s.splits + one % 2).min(3) }; let parts = stone(&s, &mut g, splits); let low = parts.iter().map(|l| -l.reach([0., -1., 0.])).fold(f32::MAX, f32::min);
    for l in &parts { m.c = mul(c, g.r(0.92, 1.08)); let round = if s.weather > 1 { 0.9 } else { 0.25 }; for (n, v) in &l.faces { let o = m.count(); for p in v { let q = [p[0], p[1] - low - 0.55, p[2]]; m.put(q, norm(add(*n, mul(norm(*p), round))), -1., 0., 0.); } for k in 1..v.len() as u32 - 1 { m.i.extend_from_slice(&[o, o + k, o + k + 1]); } } }
    m
}
/// A stone that would roll, about its own middle, a metre in radius.
pub fn cobble(r: &Region, seed: u32) -> Mesh {
    let h = flora::habit(r).bend(7, 0.3); let mut g = Rng::new(seed ^ 0x5710); let mut l = Lump::block([1.; 3]); for k in 0..16 { let y = 1. - (k as f32 + 0.5) / 8.; let a = k as f32 * 2.4; let e = (1. - y * y).sqrt(); let n = norm(add([a.cos() * e, y, a.sin() * e], mul(any(&mut g), 0.35))); l = l.cut(n, g.r(0.86, 1.)); } l = l.weather(0.09, &mut g).weather(0.03, &mut g); let mut m = Mesh::new(); m.col(mul(r.pal[3], h.r("cobble", 0.85, 1.1)));
    for (_, v) in &l.faces { for k in 1..v.len() - 1 { m.tri(v[0], v[k], v[k + 1]); } } m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stones_are_solid_and_all_different() {
        let mut w = crate::world::World::new(5); let mut seen = std::collections::HashSet::new(); let (mut most, mut sum) = (0, 0);
        for i in 0..12 { for j in 0..6 { let r = w.region(i, j); for one in 0..6 { let m = boulder(&r, one); assert!(m.v.iter().all(|x| x.is_finite()) && m.tris() > 20); most = most.max(m.tris()); sum += m.tris(); let wide = m.v.chunks(crate::shoot::SIZE).map(|p| p[0].hypot(p[2])).fold(0., f32::max); assert!(wide > 0.5 && wide < 2.6, "{wide}"); assert!(seen.insert(m.v.iter().take(200).map(|x| (x * 500.) as i32).collect::<Vec<_>>())); } let c = cobble(&r, 3); assert!(c.v.chunks(7).all(|p| (0.6..1.3).contains(&len([p[0], p[1], p[2]])))); } }
        println!("{} stones, {} triangles on average, {most} at most", seen.len(), sum / seen.len()); assert!(most < 1400);
    }
}
