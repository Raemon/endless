//! Landmarks nobody designed. A plan is a random sentence in a small grammar of shapes; the mesh, the way up,
//! the tune it plays when struck and the words people use for it are all read off the same plan.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone)]
pub struct Sec { pub shape: usize, pub r: f32, pub h: f32, pub y: f32, pub n: usize, pub gap: bool, pub spin: f32, pub tone: usize, prof: [f32; 5], twist: f32 }
pub struct Plan { pub secs: Vec<Sec>, pub copies: usize, pub climb: bool, pub tall: f32, pub ring: f32 }

const NOUN: [(&str, &str); 9] = [("drum", "drums"), ("colonnade", "colonnades"), ("ring", "rings"), ("ball", "balls"), ("funnel", "funnels"), ("wheel of arms", "wheels of arms"), ("twist of slabs", "twists of slabs"), ("cage", "cages"), ("heap of steps", "heaps of steps")];
const NUM: [&str; 9] = ["no", "a", "two", "three", "four", "five", "six", "seven", "eight"];
const SIDE: [&str; 9] = ["", "", "", "three-sided", "square", "five-sided", "six-sided", "", "eight-sided"];

pub fn plan(seed: u32) -> Plan {
    let mut g = Rng::new(seed ^ 0x51AB);
    let climb = g.yes(0.55);
    let count = 2 + g.n(4);
    let (mut y, mut r) = (0., g.r(3.6, 7.5));
    let home = if climb { *g.pick(&[5usize, 6, 8, 12]) } else { *g.pick(&[3, 4, 5, 6, 8, 12]) }; // one symmetry runs through the whole thing
    let mut secs: Vec<Sec> = vec![];
    for i in 0..count {
        let first = i == 0;
        let mut shape = if first { *g.pick(&[0, 0, 1, 6, 8, 7]) } else { g.n(8) };
        if first && climb { shape = 0; }
        if i > 0 && secs[i - 1].shape == shape && g.yes(0.6) { shape = (shape + 1 + g.n(6)) % 8; }
        let gap = !first && g.yes(0.28);
        if gap { y += g.r(1.5, 4.); }
        let h = match shape { 2 => r * g.r(0.25, 0.5), 3 | 7 => r * g.r(1.3, 2.), 5 => g.r(1.5, 3.), _ if first => g.r(9., 19.), _ => g.r(4., 12.) };
        let mut prof = [1f32; 5];
        for p in prof.iter_mut() { *p = g.r(0.62, 1.1); }
        if first { prof = [1.05, 0.95, 0.9, 0.93, 1.]; }
        secs.push(Sec { shape, r, h, y, n: home, gap, spin: if !first && g.yes(0.35) { g.r(0.08, 0.4) * if g.yes(0.5) { 1. } else { -1. } } else { 0. }, tone: g.n(4), prof, twist: g.r(0.05, 0.35) });
        y += h;
        r *= if g.yes(0.2) { g.r(1.1, 1.5) } else { g.r(0.55, 0.92) };
        r = r.clamp(1.1, 8.5);
    }
    let copies = if g.yes(0.3) { home.min(8) } else { 0 };
    Plan { tall: y, ring: g.r(15., 19.), secs, copies, climb }
}

pub fn section(m: &mut Mesh, s: &Sec, cols: &[V3; 4]) {
    let (r, h, n) = (s.r, s.h, s.n);
    let c = cols[s.tone]; let c2 = cols[(s.tone + 1) % 4];
    match s.shape {
        0 => { let q: Vec<(f32, f32)> = s.prof.iter().enumerate().map(|(i, p)| (r * p, h * i as f32 / 4.)).collect(); m.col(c).lathe(&q, n); m.lathe(&[(r * s.prof[4], h), (0., h)], n); m.col(c2).at(Xf::ID.mv(0., h * 0.86, 0.), |m| m.lathe(&[(r * 1.04, 0.), (r * 1.1, h * 0.03), (r * 1.04, h * 0.07)], n)); }
        1 => { for i in 0..n { let a = i as f32 / n as f32 * TAU; m.at(Xf::ID.mv(a.cos() * r * 0.85, 0., a.sin() * r * 0.85), |m| { m.col(c).cyl(r * 0.11, r * 0.09, h * 0.9, 6); }); } m.col(c2).at(Xf::ID.mv(0., h * 0.88, 0.), |m| m.lathe(&[(0., 0.), (r, 0.), (r * 1.08, h * 0.05), (r, h * 0.12), (0., h * 0.12)], n.max(6))); }
        2 => m.at(Xf::ID.mv(0., h * 0.5, 0.).rx(PI / 2. + s.twist), |m| { m.col(c).torus(r * 1.25, h * 0.2, n.max(8) * 2, 6, 0., TAU); }),
        3 => m.at(Xf::ID.mv(0., h * 0.5, 0.), |m| { m.col(c).blob(h * 0.5, h * 0.5, h * 0.5, 12, 0., 1); m.glow(c2, 0.5).at(Xf::ID.rx(PI / 2.), |m| m.torus(h * 0.5, h * 0.03, 18, 5, 0., TAU)); }),
        4 => { m.col(c).lathe(&[(r * 0.2, 0.), (r * 0.35, h * 0.5), (r * 1.2, h), (r, h * 0.94), (0., h * 0.6)], n.max(6)); }
        5 => { m.col(c).cyl(r * 0.3, r * 0.3, h, 7); for i in 0..n { let a = i as f32 / n as f32 * TAU; let e = [a.cos() * r * 2., h * 0.7, a.sin() * r * 2.]; m.col(c).beam([0., h * 0.5, 0.], e, r * 0.07, 5); m.col(c2).beam(e, add(e, [0., -r * 0.9, 0.]), 0.05, 3); m.glow(cols[2], 0.6).at(Xf::ID.mv(e[0], e[1] - r * 1.1, e[2]), |m| m.blob(r * 0.17, r * 0.24, r * 0.17, 7, 0., 1)); } }
        6 => { let k = (h / 0.9) as usize; for i in 0..k { let w = r * (1.5 - 0.5 * i as f32 / k as f32); m.col(if i % 2 == 0 { c } else { c2 }).at(Xf::ID.mv(0., i as f32 * h / k as f32, 0.).ry(i as f32 * s.twist), |m| m.lathe(&[(w * 0.75, 0.), (w * 0.75, h / k as f32 * 0.97), (0., h / k as f32 * 0.97)], n)); } }
        7 => { for i in 0..n { let a = i as f32 / n as f32 * TAU; let p: Vec<V3> = (0..=7).map(|k| { let t = k as f32 / 7.; let q = r * (0.25 + 0.85 * (t * PI).sin()); [a.cos() * q, t * h, a.sin() * q] }).collect(); m.col(c).tube(&p, &[r * 0.06; 8], 5); } m.glow(c2, 0.8).at(Xf::ID.mv(0., h * 0.5, 0.), |m| m.blob(r * 0.33, r * 0.33, r * 0.33, 8, 0.1, 3)); }
        _ => { for i in 0..5 { let t = i as f32 / 5.; m.col(if i % 2 == 0 { c } else { c2 }).at(Xf::ID.mv(0., t * h, 0.), |m| m.lathe(&[(r * (1.7 - t), 0.), (r * (1.7 - t), h / 5.), (0., h / 5.)], n)); } }
    }
}

fn join(v: &[String]) -> String { match v.len() { 0 => String::new(), 1 => v[0].clone(), n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]) } }

/// What someone would call it, from what it is; then the most useful true thing about it.
pub fn describe(p: &Plan) -> (String, String) {
    let mut parts: Vec<(usize, usize, bool, bool)> = vec![]; // shape, count, floating, turning
    for s in &p.secs { match parts.last_mut() { Some(l) if l.0 == s.shape && l.2 == s.gap && l.3 == (s.spin != 0.) => l.1 += 1, _ => parts.push((s.shape, 1, s.gap, s.spin != 0.)) } }
    let mut says: Vec<String> = parts.iter().map(|&(s, n, gap, spin)| { let mut a = String::new(); if gap { a += "floating "; } if spin { a += "turning "; } format!("{} {a}{}", NUM[n], if n == 1 { NOUN[s].0 } else { NOUN[s].1 }) }).collect();
    let side = SIDE.get(p.secs[0].n).copied().unwrap_or("");
    if !side.is_empty() && matches!(p.secs[0].shape, 0 | 6 | 8) { says[0] = says[0].replacen(' ', &format!(" {side} "), 1); }
    let top = says.pop().unwrap();
    let mut name = if says.is_empty() { top } else if says.len() > 2 { format!("{} carrying {} more things, with {top} at the top", says[0], NUM[says.len() - 1]) } else { format!("{} under {top}", join(&says)) };
    if p.copies > 0 { name += &format!(", with {} small ones round it", NUM[p.copies]); }
    name = name.replace("a eight", "an eight");
    let hint = if p.climb { "There is a way up the outside, and something kept on the ledge." } else if p.secs.iter().any(|s| s.spin != 0.) { "Nobody remembers starting it. Strike it and it will tell you how it goes." } else if p.secs.iter().any(|s| s.gap) { "The gap is not a mistake. Strike the bottom and listen to the top." } else { "It is tuned, from the ground up. Strike it." };
    (name, hint.into())
}
