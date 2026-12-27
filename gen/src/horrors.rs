//! What walks in a haunted wood, and what grows there. A horror is one mesh, bone after bone, and a list of the bones, which site/fiends.js moves.
//! Its number alone says what it is: the last three figures how great it is, the rest everything else.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

pub struct Horror { pub mesh: Mesh, pub json: String }

/// What a bone does, as fiends.js has it. Legs and arms hang down from where they join; everything else is about its own middle.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Role { Trunk, Spine, Head, Jaw, Thigh, Shin, Arm, Fore, Frond }
use Role::*;
struct Bone { parent: i32, at: V3, long: f32, role: Role, /** which one of its kind, or how far along a chain */ k: usize, side: f32, mesh: Mesh }

/// The build of a body. Each makes some of the parts below more or less likely; none is ever quite the same as the next.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Plan { /** upright, starved, too long in the arm */ Gaunt, /** many legs about a low body */ Crawler, /** a length of flesh with a mouth at the end */ Worm, /** a heap that drags itself */ Heap, /** hangs in the air and trails */ Drifter, /** goes on all fours, and should not */ Hound }
use Plan::*;

struct Look { flesh: V3, dark: V3, bone: V3, raw: V3, eye: V3 }
fn look(g: &mut Rng) -> Look {
    let (flesh, dark) = *g.pick(&[(0xa79c92, 0x5c4c4c), (0x241f29, 0x0d0b10), (0x5d2a26, 0x2a1012), (0x4a3b4a, 0x1c1420), (0x8c8a70, 0x3a3a2a), (0x3b332a, 0x16120f), (0xc9bfb0, 0x7c5450)]);
    let k = g.r(0.75, 1.2); Look { flesh: mul(hex(flesh), k), dark: mul(hex(dark), k), bone: mul(hex(0xc8bb9c), g.r(0.6, 1.)), raw: mul(hex(0x4e1a17), g.r(0.5, 1.)), eye: hex(*g.pick(&[0xffe2a0, 0xff5a2a, 0xd8f0ff, 0xf4f4e0, 0xb6ff8a, 0xff2a2a])) }
}

/// A length of limb hanging from its joint, knotted at both ends and thin between.
fn limb(m: &mut Mesh, long: f32, a: f32, b: f32, c: V3, end: V3, g: &mut Rng) {
    let q = g.r(0.45, 0.8); let n = 8; let mut last = (a * 1.05, 0.06 * long); m.col(c);
    for i in 1..=6 { let t = i as f32 / 6.; let r = mix(a, b, t) * mix(1., q, (t * PI).sin()) * g.r(0.86, 1.14); m.c = lerp(c, end, t * t); let next = (if i == 6 { b * 0.7 } else { r }, -long * t); m.lathe(&[next, last], n); last = next; }
    m.at(Xf::ID.mv(0., -long, 0.), |m| m.blob(b * 1.02, b * 1.2, b * 1.02, 7, 0.14, g.u())); m.c = c; m.blob(a * 1.06, a * 1.3, a * 1.06, 8, 0.14, g.u());
}
/// Claws spread from a wrist, pointing down and forward.
fn claws(m: &mut Mesh, long: f32, r: f32, n: usize, c: V3) { m.col(c); for i in 0..n { let a = (i as f32 / (n - 1).max(1) as f32 - 0.5) * 1.5; let out = [a.sin() * 0.7, -0.75, a.cos() * 0.55]; let knee = mul(out, long * 0.55); let tip = add(knee, [a.sin() * long * 0.08, -long * 0.5, -long * 0.05]); m.tube(&[[0., 0., 0.], knee, tip], &[r, r * 0.72, r * 0.08], 5); } }
fn eye(m: &mut Mesh, at: V3, r: f32, l: &Look) { m.at(Xf::ID.mv(at[0], at[1], at[2]), |m| { m.col(l.dark).blob(r * 1.5, r * 1.35, r * 1.2, 7, 0.1, 3); m.glow(l.eye, 1.).at(Xf::ID.mv(0., 0., r * 0.75), |m| m.blob(r, r, r * 0.8, 9, 0., 1)); m.glow([0.; 3], 0.).at(Xf::ID.mv(0., 0., r * 1.5), |m| m.blob(r * 0.24, r * 0.5, r * 0.14, 5, 0., 1)); }); }
/// Teeth round part of a ring that lies across z.
fn teeth(m: &mut Mesh, r: f32, long: f32, n: usize, a0: f32, a1: f32, tilt: f32, c: V3, g: &mut Rng) { m.col(c); for i in 0..n { let a = mix(a0, a1, (i as f32 + 0.5) / n as f32); let (s, k) = a.sin_cos(); let foot = [k * r, s * r, 0.]; let l = long * g.r(0.6, 1.3); let tip = [k * (r - l * tilt), s * (r - l * tilt), l * (1. - tilt * 0.6)]; let w = [-s * r * 0.9 / n as f32, k * r * 0.9 / n as f32, 0.]; m.tri(sub(foot, w), add(foot, w), tip); m.tri(add(foot, w), add(foot, [k * w[1].abs().max(0.01), s * 0.01, -0.01]), tip); } }
/// A branch of bone that forks.
fn antler(m: &mut Mesh, p: V3, d: V3, long: f32, r: f32, deep: usize, g: &mut Rng) {
    let bend = [g.r(-0.35, 0.35), g.r(0.0, 0.4), g.r(-0.35, 0.35)]; let mid = add(p, mul(norm(d), long * 0.5)); let e = add(mid, mul(norm(add(d, bend)), long * 0.5)); m.tube(&[p, mid, e], &[r, r * 0.8, if deep == 0 { r * 0.05 } else { r * 0.62 }], 5);
    if deep > 0 { for s in [-1f32, 1.] { let d = add(norm(d), [s * g.r(0.2, 0.9), g.r(0., 0.7), g.r(-0.6, 0.6)]); antler(m, if s > 0. { e } else { mid }, d, long * g.r(0.55, 0.85), r * 0.6, deep - 1, g); } }
}

/// A head about its own middle, looking along z, some `r` across; and its lower jaw, if that is a part of its own.
fn head(m: &mut Mesh, jaw: &mut Mesh, r: f32, kind: usize, l: &Look, g: &mut Rng) {
    match kind {
        0 => { // the skull of some animal
            let long = g.r(1.3, 2.2) * r; let s = g.u(); m.col(l.bone).blob(r * 0.8, r * 0.78, r * 0.95, 11, 0.07, s); let path = [[0., -r * 0.05, r * 0.4], [0., -r * 0.2, long * 0.7], [0., -r * 0.34, long]]; m.tube(&path, &[r * 0.62, r * 0.38, r * 0.26], 9); m.at(Xf::ID.mv(0., -r * 0.34, long), |m| m.blob(r * 0.26, r * 0.24, r * 0.12, 7, 0.1, s));
            for s in [-1f32, 1.] { m.col([0.004; 3]).at(Xf::ID.mv(s * r * 0.5, r * 0.08, r * 0.62), |m| m.blob(r * 0.27, r * 0.25, r * 0.24, 8, 0.1, 5)); m.glow(l.eye, 1.).at(Xf::ID.mv(s * r * 0.57, r * 0.08, r * 0.85), |m| m.blob(r * 0.055, r * 0.055, r * 0.05, 6, 0., 1)); m.col([0.004; 3]).at(Xf::ID.mv(s * r * 0.1, -r * 0.2, long * 0.99), |m| m.blob(r * 0.07, r * 0.1, r * 0.13, 5, 0., 1)); }
            jaw.col(mul(l.bone, 0.8)); for s in [-1f32, 1.] { jaw.tube(&[[s * r * 0.5, 0., -r * 0.1], [s * r * 0.36, -r * 0.12, long * 0.45], [s * r * 0.12, -r * 0.1, long * 0.86]], &[r * 0.13, r * 0.1, r * 0.08], 6); } jaw.col(l.bone); for i in 0..7 { for s in [-1f32, 1.] { let t = i as f32 / 7.; let x = s * mix(r * 0.38, r * 0.12, t); let z = mix(long * 0.35, long * 0.84, t); jaw.tri([x, -r * 0.05, z - r * 0.05], [x, -r * 0.05, z + r * 0.05], [x * 0.95, r * g.r(0.08, 0.2), z]); } }
        }
        1 => { // nothing on it but a mouth
            let s = g.u(); m.col(l.flesh).blob(r, r * 1.12, r * 0.9, 12, 0.09, s); m.at(Xf::ID.mv(0., -r * 0.12, r * 0.62), |m| { m.col([0.004, 0.001, 0.001]).blob(r * 0.56, r * 0.72, r * 0.4, 12, 0., 2); m.col(l.raw).torus(r * 0.56, r * 0.12, 14, 5, 0., TAU); }); m.at(Xf::ID.mv(0., -r * 0.12, r * 0.76), |m| { let n = 9 + g.n(8); teeth(m, r * 0.58, r * 0.5, n, 0., TAU, 0.62, l.bone, g); });
        }
        2 => { // far too many eyes
            let s = g.u(); m.col(l.flesh).blob(r, r * 0.9, r, 12, 0.13, s); let n = 5 + g.n(9); for _ in 0..n { let (a, b) = (g.r(-1.2, 1.2), g.r(-0.7, 0.9)); let d = [a.sin() * b.cos(), b.sin() * 0.9, a.cos() * b.cos()]; eye(m, mul(d, r * 0.9), r * g.r(0.07, 0.22), l); }
            jaw.col(l.raw).at(Xf::ID.mv(0., -r * 0.1, r * 0.3).sc(1., 0.35, 1.), |m| m.blob(r * 0.55, r * 0.55, r * 0.7, 9, 0.1, s)); jaw.at(Xf::ID.mv(0., 0., r * 0.35).rx(-PI / 2.), |m| teeth(m, r * 0.5, r * 0.3, 11, -PI, 0., 0.1, l.bone, g));
        }
        3 => { // split down the middle, and open
            let n = 3 + g.n(3); m.col(l.flesh).blob(r * 0.62, r * 0.62, r * 0.6, 9, 0.1, 7); m.col([0.01, 0.002, 0.002]).at(Xf::ID.mv(0., 0., r * 0.35), |m| m.blob(r * 0.42, r * 0.42, r * 0.35, 8, 0., 7));
            for i in 0..n { let a = i as f32 / n as f32 * TAU + 0.5; m.at(Xf::ID.rz(a), |m| { m.col(l.flesh).tube(&[[0., r * 0.35, r * 0.1], [0., r * 0.75, r * 0.7], [0., r * 0.8, r * 1.35], [0., r * 0.55, r * 1.8]], &[r * 0.34, r * 0.36, r * 0.22, r * 0.04], 7); m.col(l.raw).tube(&[[0., r * 0.25, r * 0.3], [0., r * 0.58, r * 0.75], [0., r * 0.66, r * 1.3]], &[r * 0.2, r * 0.3, r * 0.12], 6); m.col(l.bone); for k in 0..5 { let t = k as f32 / 4.; for s in [-1f32, 1.] { let q = [s * r * mix(0.26, 0.1, t), r * mix(0.5, 0.66, t), r * mix(0.6, 1.4, t)]; m.tri(add(q, [0., 0., -r * 0.06]), add(q, [0., 0., r * 0.06]), add(q, [-s * r * 0.05, -r * 0.24, 0.])); } } }); }
        }
        _ => { // a face, nearly
            m.col(l.flesh).blob(r * 0.74, r * 1.1, r * 0.82, 13, 0.05, g.u()); let low = g.r(0.1, 0.3); for s in [-1f32, 1.] { m.col(l.dark).at(Xf::ID.mv(s * r * 0.3, r * 0.15, r * 0.62), |m| m.blob(r * 0.2, r * g.r(0.16, 0.34), r * 0.16, 8, 0.05, 1)); m.glow(l.eye, 1.).at(Xf::ID.mv(s * r * 0.3, r * 0.12, r * 0.74), |m| m.blob(r * 0.05, r * 0.05, r * 0.05, 6, 0., 1)); }
            m.col([0.006, 0.003, 0.003]).at(Xf::ID.mv(0., -r * (0.3 + low), r * 0.56), |m| m.blob(r * 0.2, r * g.r(0.25, 0.5), r * 0.2, 8, 0.08, 1)); if g.yes(0.6) { m.col(l.dark); for i in 0..26 { let a = i as f32 * 2.4; let q = [a.sin() * r * 0.6, r * g.r(0.4, 1.), a.cos() * r * 0.6 - r * 0.25]; let e = [q[0] * 1.4, -r * g.r(0.6, 2.4), q[2] * 1.25]; m.tube(&[q, [e[0], r * 0.2, e[2]], e], &[r * 0.035, r * 0.04, r * 0.006], 3); } }
        }
    }
}

pub fn build(seed: u32) -> Horror {
    let size = (seed % 1000) as f32 / 999.; let g = &mut Rng::new(hash(seed / 1000, 0, 0, 1201)); let l = look(g);
    let plan = *g.pick(&[Gaunt, Gaunt, Crawler, Crawler, Worm, Heap, Drifter, Hound, Hound]);
    let tall = match plan { Gaunt => mix(1.5, 7.5, size * size), Crawler => mix(0.45, 3.4, size * size), Worm => mix(0.35, 1.7, size), Heap => mix(0.7, 3.6, size * size), Drifter => mix(1.3, 5.5, size * size), Hound => mix(0.7, 3.8, size * size) } * g.r(0.9, 1.1); // to the top of its back, or its shoulders
    let mut b: Vec<Bone> = vec![]; let mut bone = |parent: usize, at: V3, long: f32, role: Role, k: usize, side: f32| -> usize { b.push(Bone { parent: if role == Trunk { -1 } else { parent as i32 }, at, long, role, k, side, mesh: Mesh::new() }); b.len() - 1 };
    let kinds = match plan { Worm => vec![1, 1, 3], Drifter => vec![0, 1, 2, 4], Heap => vec![1, 2, 2, 3], Crawler => vec![1, 2, 3, 4, 4], Hound => vec![0, 0, 1, 3], Gaunt => vec![0, 0, 1, 2, 3, 4, 4] }; let kind = *g.pick(&kinds);
    let thick = g.r(0.75, 1.3); let trunk = bone(0, [0., tall * match plan { Gaunt => 0.56, Crawler => 0.62, Worm => 0.4, Heap => 0.36, Drifter => 0.85, Hound => 0.8 }, 0.], 0., Trunk, 0, 0.);

    // the trunk and the chain of the spine: where each length of it joins the last, how thick it is, and which way it runs
    let (n, step, wide) = match plan { Gaunt => (3, [0., tall * 0.135, tall * 0.012], tall * 0.066 * thick), Crawler => (1 + g.n(3), [0., tall * 0.08, -tall * 0.34], tall * 0.26 * thick), Worm => (7 + g.n(5), [0., 0., -tall * 1.05], tall * 0.44), Heap => (1, [0., tall * 0.3, 0.], tall * 0.5 * thick), Drifter => (3, [0., -tall * 0.13, -tall * 0.02], tall * 0.12 * thick), Hound => (3, [0., tall * 0.015, -tall * 0.3], tall * 0.17 * thick) };
    let lump = if plan == Heap { 0.2 } else { 0.1 }; let mut chain = vec![trunk];
    for i in 1..=n { let up = chain[i - 1]; chain.push(bone(up, step, len(step), Spine, i, 0.)); }
    let girth = |i: usize| -> f32 { let t = i as f32 / n as f32; wide * match plan { Gaunt => [0.95, 0.7, 1.05, 1.2][i.min(3)], Crawler => [0.75, 1.25, 1., 0.7][i.min(3)], Worm => mix(1., 0.24, t * t) * (1. + 0.08 * (i % 2) as f32), Heap => [1.15, 0.8][i.min(1)], Drifter => [1., 0.75, 0.55, 0.3][i.min(3)], Hound => [1.08, 0.9, 0.62, 0.86][i.min(3)] } };
    let ribs = matches!(plan, Gaunt | Hound | Drifter) && g.yes(0.65); let spiny = g.yes(0.45); let sore = g.yes(0.5);
    for (i, &at) in chain.iter().enumerate() {
        let r = girth(i); let upright = matches!(plan, Gaunt | Drifter); let deep = if upright { len(step) * 0.98 } else { r * if plan == Worm { 0.95 } else { 1. } }; let long = if upright { r * 0.8 } else { (len(step) * 0.72).max(r * 0.9) }; let s = g.u();
        let chest = ribs && (if upright { i + 1 >= n } else { i < 2 }); b[at].mesh.col(if chest { l.dark } else { lerp(l.flesh, l.dark, 0.5 * g.f()) }).blob(if chest { r * 0.72 } else { r }, if chest { deep * 0.85 } else { deep }, if chest { long * 0.8 } else { long }, if plan == Heap { 16 } else { 12 }, lump, s);
        if upright && i < n { b[at].mesh.tube(&[[0., 0., 0.], mul(step, 0.5), step], &[r * 0.8, r * 0.72, girth(i + 1) * 0.8], 10); } // sinew between, so that it is one body and not beads
        if chest { for k in 0..4 { let t = (k as f32 - 1.5) / 4.; for s in [-1f32, 1.] { let p: Vec<V3> = (0..=5).map(|q| { let a = q as f32 / 5. * 2.7; if upright { [s * a.sin() * r * 1.12, t * deep * 2. - 0.12 * a * deep, -a.cos() * long * 1.15] } else { [s * a.sin() * r * 1.1, a.cos() * deep * 1.08, t * long * 1.9] } }).collect(); b[at].mesh.col(l.bone).tube(&p, &[r * 0.085, r * 0.09, r * 0.085, r * 0.075, r * 0.06, r * 0.02], 5); } } }
        if spiny { for k in 0..3 { let t = (k as f32 - 1.) / 3.; let high = r * g.r(0.5, 1.5) * if plan == Worm { 0.6 } else { 1. }; let (f, d) = if upright { ([0., t * deep * 2., -long * 0.8], [0., 0.35, -1.]) } else { ([0., deep * 0.8, t * long * 2.], [0., 1., -0.45]) }; b[at].mesh.col(l.bone).tube(&[f, add(f, mul(norm(d), high * 0.6)), add(f, mul(norm(add(d, [0., -0.3, -0.2])), high))], &[r * 0.13, r * 0.08, r * 0.01], 5); } }
        if sore || plan == Heap { for _ in 0..if plan == Heap { 9 } else { 2 } { let (a, c) = (g.r(0., TAU), g.r(-0.9, 1.2)); let d = [a.sin() * c.cos() * r, c.sin() * deep, a.cos() * c.cos() * long]; if plan == Heap && g.yes(0.4) { eye(&mut b[at].mesh, mul(d, 0.96), r * g.r(0.05, 0.13), &l); } else { let q = r * g.r(0.12, 0.28); b[at].mesh.glow(l.raw, if g.yes(0.3) { 0.25 } else { 0. }).at(Xf::ID.mv(d[0] * 0.92, d[1] * 0.92, d[2] * 0.92), |m| m.blob(q, q, q, 7, 0.15, s)); } } }
        if plan == Worm { b[at].mesh.col(lerp(l.dark, l.raw, 0.4)).torus(r * 0.93, r * 0.1, 12, 4, 0., TAU); }
    }

    // the head, or heads
    let heads = if plan == Worm { 1 } else if g.yes(0.14) { 2 + g.n(2) } else { 1 }; let r0 = match plan { Gaunt => tall * g.r(0.055, 0.085), Crawler => tall * g.r(0.2, 0.34), Worm => wide * 1.02, Heap => tall * g.r(0.2, 0.3), Drifter => tall * g.r(0.11, 0.2), Hound => tall * g.r(0.13, 0.2) };
    let (on, base) = match plan { Gaunt => (chain[n], [0., len(step) * 1.35, wide * 0.75]), Heap => (chain[1], [0., tall * 0.12, wide * 0.8]), Drifter => (trunk, [0., tall * 0.13, wide * 0.4]), Hound => (trunk, [0., tall * g.r(0.02, 0.22), tall * g.r(0.38, 0.55)]), Crawler => (trunk, [0., tall * g.r(-0.05, 0.2), tall * 0.34]), Worm => (trunk, [0., 0., wide * 0.95]) };
    let horns = kind == 0 && g.yes(0.65); let mut top = 0f32;
    for h in 0..heads {
        let off = if heads == 1 { 0. } else { h as f32 - (heads - 1) as f32 / 2. }; let r = r0 * if heads > 1 { 0.8 } else { 1. }; let at = add(base, [off * r * 2.1, -off.abs() * r * 0.7, 0.]);
        // a neck, in the space of what it grows from
        if plan != Worm { let foot = [off * wide * 0.4, if matches!(plan, Gaunt | Drifter) { len(step) * 0.3 } else { 0. }, 0.]; let mid = add(lerp(foot, at, 0.5), [0., -r * 0.12, r * 0.1]); b[on].mesh.col(l.flesh).tube(&[foot, mid, at], &[wide * 0.5, r * 0.42, r * 0.48], 9); }
        let q = { b.push(Bone { parent: on as i32, at, long: r, role: Head, k: h, side: off, mesh: Mesh::new() }); b.len() - 1 }; let mut jaw = Mesh::new(); let mut skull = Mesh::new(); head(&mut skull, &mut jaw, r, kind, &l, g);
        if horns { skull.col(mul(l.bone, 0.75)); let deep = 1 + g.n(3); let long = r * g.r(1.1, 2.2); for s in [-1f32, 1.] { antler(&mut skull, [s * r * 0.35, r * 0.55, -r * 0.1], [s * 0.7, 1., -0.25], long, r * 0.15, deep, g); } }
        b[q].mesh = skull; if !jaw.v.is_empty() { b.push(Bone { parent: q as i32, at: [0., -r * 0.5, r * 0.05], long: r, role: Jaw, k: h, side: 0., mesh: jaw }); }
        top = top.max(at[1] + r);
    }

    // legs, each in two lengths, both told where to be by the page: `at` is the hip, `side` which side, and `long` how long each is
    let pairs = match plan { Gaunt => 1, Hound => 2 + g.yes(0.2) as usize, Crawler => 2 + g.n(4), Heap | Worm | Drifter => 0 }; let hip = b[trunk].at[1];
    let long = match plan { Gaunt => hip * 0.54, Hound => hip * 0.62, _ => hip * g.r(0.95, 1.3) }; let stout = match plan { Gaunt => tall * 0.03, Hound => tall * 0.05, _ => tall * 0.055 } * g.r(0.8, 1.25);
    for p in 0..pairs { for s in [-1f32, 1.] {
        let z = if pairs == 1 { 0. } else { mix(tall * 0.28, if plan == Hound { -tall * 0.75 } else { -tall * 0.3 * n as f32 }, p as f32 / (pairs - 1) as f32) }; let at = [s * wide * if plan == Crawler { 0.6 } else { 0.62 }, if plan == Hound { -tall * 0.02 } else { 0. }, z];
        for (role, a, c) in [(Thigh, 1.25, 0.8), (Shin, 0.8, 0.5)] { let mut m = Mesh::new(); limb(&mut m, long, stout * a, stout * c, lerp(l.flesh, l.dark, if role == Shin { 0.5 } else { 0.15 }), l.dark, g); if role == Shin { if plan == Crawler { m.col(l.bone).lathe(&[(0., -long * 1.12), (stout * 0.45, -long * 0.9)], 5); } else { m.at(Xf::ID.mv(0., -long * 0.97, 0.).rx(-0.9), |m| claws(m, long * 0.3, stout * 0.4, 3, l.dark)); } } b.push(Bone { parent: trunk as i32, at, long, role, k: p, side: s, mesh: m }); }
    } }
    // arms, that reach
    let arms = match plan { Gaunt => if g.yes(0.25) { 2 } else { 1 }, Heap => 1 + g.n(3), Drifter => g.n(3), Worm => if g.yes(0.3) { 3 } else { 0 }, Crawler => g.yes(0.3) as usize, Hound => g.yes(0.15) as usize };
    let reach = match plan { Gaunt => tall * g.r(0.27, 0.4), Heap => tall * g.r(0.45, 0.8), Drifter => tall * g.r(0.25, 0.4), Worm => wide * 1.2, _ => tall * 0.4 };
    for p in 0..arms { for s in [-1f32, 1.] {
        let on = match plan { Gaunt => chain[n - p.min(1)], Heap => chain[p % 2], Worm => chain[1 + p], _ => trunk }; let r = girth(if on == trunk { 0 } else { 1 }); let at = match plan { Gaunt => [s * girth(n) * 1.05, len(step) * 0.42 - p as f32 * 0.1, 0.], Heap => [s * r * 0.8, r * 0.25, r * 0.3], _ => [s * r * 0.8, r * 0.1, r * 0.4] };
        let r = stout.max(tall * 0.022) * if plan == Heap { 1.8 } else { 0.85 }; let mut m = Mesh::new(); limb(&mut m, reach, r * 1.1, r * 0.75, l.flesh, lerp(l.flesh, l.dark, 0.4), g); b.push(Bone { parent: on as i32, at, long: reach, role: Arm, k: p, side: s, mesh: m }); let up = b.len() - 1;
        let mut m = Mesh::new(); let far = reach * g.r(0.95, 1.25); limb(&mut m, far, r * 0.78, r * 0.55, lerp(l.flesh, l.dark, 0.4), l.dark, g); let n = 3 + g.n(3); m.at(Xf::ID.mv(0., -far, 0.), |m| claws(m, reach * 0.42, r * 0.36, n, l.dark)); b.push(Bone { parent: up as i32, at: [0., -reach, 0.], long: far, role: Fore, k: p, side: s, mesh: m });
    } }
    // what trails or feels about: chains of five
    let fronds = match plan { Drifter => 5 + g.n(4), Heap => 2 + g.n(4), Crawler | Gaunt => if g.yes(0.25) { 2 + g.n(3) } else { 0 }, Worm => if g.yes(0.5) { 4 } else { 0 }, Hound => if g.yes(0.5) { 1 + g.n(3) } else { 0 } };
    for f in 0..fronds {
        let a = (f as f32 + 0.5) / fronds as f32 * TAU; let (mut on, mut at, seg, r) = match plan { Drifter => (chain[n], [a.sin() * wide * 0.4, -tall * 0.02, a.cos() * wide * 0.4], tall * g.r(0.1, 0.17), tall * 0.02), Heap => (chain[0], [a.sin() * wide * 0.9, -tall * 0.1, a.cos() * wide * 0.9], tall * g.r(0.16, 0.26), tall * 0.05), Worm => (trunk, [a.sin() * wide * 0.8, a.cos() * wide * 0.8, wide * 0.7], tall * 0.3, tall * 0.05), Hound => (chain[n], [0., wide * 0.2, -wide * 0.8], tall * 0.2, tall * 0.03), _ => (chain[n], [a.sin() * wide * 0.7, wide * 0.3, -wide * 0.7], tall * 0.13, tall * 0.02) };
        for k in 0..5 { let t = k as f32 / 5.; let mut m = Mesh::new(); let (p, q) = (r * (1. - t * 0.85), r * (1. - (t + 0.2) * 0.85)); m.col(lerp(l.flesh, l.raw, t)).tube(&[[0., 0.02 * seg, 0.], [0., -seg * 0.5, 0.], [0., -seg, 0.]], &[p, (p + q) * 0.52, q], 6); if k == 4 { m.col(l.raw).at(Xf::ID.mv(0., -seg, 0.), |m| m.blob(q * 1.6, q * 2., q * 1.6, 6, 0.1, 1)); } b.push(Bone { parent: on as i32, at, long: seg, role: Frond, k, side: a, mesh: m }); on = b.len() - 1; at = [0., -seg, 0.]; }
    }

    // how it goes about. The small are quick and tire; the great are slow, but their stride is long
    let fast = match plan { Gaunt => mix(5., 6.6, size), Crawler => mix(6.4, 5.4, size), Worm => mix(4.4, 5.2, size), Heap => mix(3., 4.2, size), Drifter => mix(4.2, 5.4, size), Hound => mix(6.6, 6.9, size) } * g.r(0.92, 1.06); let far = match plan { Gaunt => reach * 1.6, Heap => reach * 1.5, _ => tall * 0.45 };
    let name = match plan { Gaunt => "upright", Crawler => if pairs > 3 { "many-legged" } else { "crawling" }, Worm => "limbless", Heap => "shapeless", Drifter => "hanging", Hound => "stooped" };
    let mut mesh = Mesh::new(); let mut json = format!("{{\"plan\":\"{plan:?}\",\"name\":\"{name}\",\"tall\":{},\"wide\":{wide},\"hip\":{hip},\"run\":{fast},\"reach\":{},\"stride\":{},\"bones\":[", (hip + step[1].max(0.) * n as f32 + top).max(tall), far.clamp(0.7, 2.6), long.max(tall * 0.5) * 2.);
    for (i, q) in b.iter().enumerate() { let _ = write!(json, "{}{{\"p\":{},\"at\":[{},{},{}],\"long\":{},\"role\":\"{:?}\",\"k\":{},\"s\":{},\"n\":{}}}", if i > 0 { "," } else { "" }, q.parent, q.at[0], q.at[1], q.at[2], q.long, q.role, q.k, q.side, q.mesh.v.len() / 7); mesh.v.extend_from_slice(&q.mesh.v); }
    json += "]}"; Horror { mesh, json }
}

/// Kinds of thing that grow where the ground has gone bad.
pub const GROWTHS: usize = 6;
pub fn growth(kind: usize, seed: u32) -> Mesh {
    let g = &mut Rng::new(hash(seed, kind as i32, 0, 1202)); let mut m = Mesh::new(); let (black, raw, bone) = (hex(0x17131a), hex(0x5e1a18), mul(hex(0xb9ab8c), 0.7));
    match kind {
        0 => for i in 0..7 { let a = i as f32 * 0.9 + g.r(-0.3, 0.3); let (out, high) = (g.r(0.2, 0.9), g.r(0.5, 1.5)); let foot = [a.sin() * 0.12, -0.15, a.cos() * 0.12]; m.col(black).tube(&[foot, [a.sin() * out * 0.8, high * 0.55, a.cos() * out * 0.8], [a.sin() * out, high, a.cos() * out], [a.sin() * out * 0.7, high * 1.15, a.cos() * out * 0.7]], &[0.1, 0.07, 0.035, 0.004], 6); }, // thorns
        1 => for i in 0..6 { for s in [-1f32, 1.] { let z = (i as f32 - 2.5) * 0.3; let high = 0.75 + 0.45 * (1. - (z * 0.8).powi(2)); m.col(mul(bone, g.r(0.8, 1.1))).tube(&[[s * 0.42, -0.2, z], [s * 0.62, high * 0.55, z + 0.03], [s * 0.36, high * 0.98, z + 0.06], [s * 0.08, high * 1.06, z + 0.08]], &[0.05, 0.055, 0.04, 0.012], 5); } }, // the ribs of something
        2 => for _ in 0..11 { let (a, d, r) = (g.r(0., TAU), g.r(0., 0.6), g.r(0.07, 0.3)); let y = r * g.r(0.2, 0.9); let s = g.u(); m.glow(lerp(raw, hex(0x8a5a30), g.f() * 0.6), if g.yes(0.35) { 0.35 } else { 0. }).at(Xf::ID.mv(a.sin() * d, y, a.cos() * d), |m| m.blob(r, r * 1.1, r, 8, 0.1, s)); }, // sores
        3 => for i in 0..5 { let a = i as f32 * 1.3; let high = g.r(0.7, 1.9); let (x, z) = (a.sin() * 0.25, a.cos() * 0.25); let lean = [g.r(-0.3, 0.3), g.r(-0.3, 0.3)]; let p: Vec<V3> = (0..=6).map(|k| { let t = k as f32 / 6.; [x + lean[0] * t * t + 0.05 * (t * 9. + a).sin(), high * t - 0.1, z + lean[1] * t * t + 0.05 * (t * 8.).cos()] }).collect(); m.col(lerp(black, raw, 0.4)).tube(&p, &[0.06, 0.05, 0.045, 0.04, 0.032, 0.026, 0.02], 6); let e = p[6]; m.glow(hex(0xd8d0b8), 0.3).at(Xf::ID.mv(e[0], e[1], e[2]), |m| m.blob(0.085, 0.085, 0.085, 8, 0., 1)); m.col([0.004; 3]).at(Xf::ID.mv(e[0], e[1] + 0.02, e[2] + 0.06), |m| m.blob(0.045, 0.05, 0.04, 6, 0., 1)); }, // stalks that seem to look
        4 => for i in 0..8 { let a = i as f32 / 8. * TAU + g.r(-0.2, 0.2); let far = g.r(0.9, 2.); let p: Vec<V3> = (0..=6).map(|k| { let t = k as f32 / 6.; let w = a + 0.5 * (t * 4. + i as f32).sin() * t; [w.sin() * far * t, 0.24 * (1. - t) + 0.07 * (t * 11.).sin() * (1. - t) - 0.05, w.cos() * far * t] }).collect(); m.col(lerp(black, raw, 0.25 * g.f())).tube(&p, &[0.17, 0.13, 0.11, 0.085, 0.06, 0.035, 0.008], 6); }, // roots that have come up
        _ => { let high = g.r(1.2, 2.2); m.col(black).tube(&[[0., -0.2, 0.], [0.12, high * 0.5, 0.05], [0.5, high, 0.], [0.85, high * 0.92, 0.]], &[0.09, 0.07, 0.045, 0.02], 6); let s = g.u(); m.col(black).tube(&[[0.85, high * 0.92, 0.], [0.85, high * 0.7, 0.]], &[0.012, 0.012], 4); m.glow(lerp(raw, hex(0x8c7a60), 0.5), 0.12).at(Xf::ID.mv(0.85, high * 0.45, 0.), |m| m.blob(0.17, high * 0.27, 0.17, 10, 0.12, s)); } // something hung up in a sac
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn horrors_are_sound_and_all_different() {
        let mut seen = std::collections::HashSet::new(); let mut plans = std::collections::BTreeMap::new(); let (mut most, mut bones) = (0, 0); let mut high = (9e9f32, 0f32);
        for s in 0..900u32 { let seed = s * 7919 * 1000 + s * 37 % 1000; let h = build(seed); let n = h.mesh.v.len() / 21; assert!(h.mesh.v.iter().all(|x| x.is_finite()) && !h.json.contains("NaN") && !h.json.contains("inf"), "{}", h.json);
            assert!(seen.insert(h.mesh.v.iter().step_by(11).map(|x| (x * 1e3) as i32).collect::<Vec<_>>())); most = most.max(n); let k = h.json.matches("\"p\":").count(); bones = bones.max(k); assert!(k <= 72, "{k} bones"); let sum: usize = h.json.split("\"n\":").skip(1).map(|t| t.split('}').next().unwrap().parse::<usize>().unwrap()).sum(); assert_eq!(sum * 7, h.mesh.v.len());
            let tall: f32 = h.json.split("\"tall\":").nth(1).unwrap().split(',').next().unwrap().parse().unwrap(); high = (high.0.min(tall), high.1.max(tall)); *plans.entry(h.json.split('"').nth(3).unwrap().to_string()).or_insert(0) += 1; assert_eq!(build(seed).mesh.v, h.mesh.v); }
        println!("{plans:?}; {most} triangles and {bones} bones at most; {} to {} m tall", high.0, high.1); assert!(plans.len() == 6 && most < 9000 && high.0 < 0.8 && high.1 > 6.);
        for k in 0..GROWTHS { let v = growth(k, 3).v; assert!(!v.is_empty() && v.iter().all(|x| x.is_finite())); }
    }
}
