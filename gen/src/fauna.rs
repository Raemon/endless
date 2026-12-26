//! Animals. Each region has three kinds that graze and one that hunts them, bred from stocks that suit it and bent by its habits; now and then two stocks
//! are crossed, and in strange country the numbers go where no stock does. The page then gives every animal its own build, coat and horns.
//! All face +z. Parts: 0 body, 1 upper leg, 2 lower leg, 3 neck and head, which pivots so it can graze, drink and look up, and 4 horns, about the crown of the head.
//! A vertex's glow says how far the coat's pattern reaches there, 0 to 1.
use crate::flora;
use crate::habit::{numbers, Habit};
use crate::mesh::*;
use crate::noise::*;
use crate::world::Region;
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

numbers! { /// How an animal is made. Lengths are shares of the length of its body.
Build {
    size, heavy, leg, shank, hump, rump, tuck, pairs, // body: metres long, girth, legs and how thick, the line of the back and belly, pairs of legs
    neck, up, thick, head, muzzle, snout, brow, // neck, how it is held, and the head
    ear, ear_out, tail, tail_thick, tuft, fan, mane, beard, crest, plates, // what hangs off it
    horn, stout, back, out, curl, twist, forks, order, // horns: the same rule as branches
    foot, // 0 a hoof, 0.5 a pad, 1 toes
    count, walk, run,
} }
#[derive(Clone, Copy, PartialEq, Debug)]
enum Stock { Deer, Antelope, Goat, Ox, Horse, Giraffe, Camel, Pig, Hare, Strider, Tank, Trunk, Cat, Dog, Bear, Raptor, Drake }
use Stock::*;

pub struct Beast { pub parts: [Mesh; 5], pub json: String }

fn stock(s: Stock, h: &Habit) -> Build {
    let r = |k: &str, a: f32, b: f32| h.r(k, a, b);
    let b = Build { size: 1.4, heavy: r("heavy", 0.9, 1.15), leg: r("leg", 0.7, 0.95), shank: 1., rump: r("rump", 0., 0.05), tuck: 0.2, pairs: 2., neck: r("neck", 0.45, 0.62), up: r("up", 0.75, 1.1), thick: 1., head: 0.155, muzzle: r("muzzle", 1.35, 1.75), snout: r("snout", 0.2, 0.3), ear: r("ear", 0.8, 1.4), ear_out: 0.6, tail: r("tail", 0.1, 0.3), tail_thick: 0.5, foot: 0., count: r("count", 5., 11.), run: 9.5, walk: 1.2, horn: r("horn", 1., 2.2), stout: r("stout", 0.07, 0.11), back: r("back", 0.2, 0.7), out: r("out", 0.2, 0.7), curl: r("curl", -0.6, 1.), ..Default::default() };
    match s {
        Deer => Build { size: r("size", 1.1, 1.9), horn: r("horn", 1.8, 3.6), stout: 0.08, forks: r("forks", 2., 5.), order: if h.yes("fine tines", 0.4) { 2. } else { 1. }, back: 0.35, out: r("out", 0.45, 0.9), curl: r("curl", -1.4, -0.5), tuft: 0.2, ..b },
        Antelope => Build { size: r("size", 1., 1.6), heavy: r("heavy", 0.78, 0.95), leg: r("leg", 0.85, 1.05), horn: r("horn", 1.2, 3.4), twist: r("twist", 0., 5.), curl: r("curl", -0.9, 1.2), shank: 0.85, tuft: 0.4, ..b },
        Goat => Build { size: r("size", 0.8, 1.3), heavy: r("heavy", 0.95, 1.2), leg: r("leg", 0.6, 0.78), horn: r("horn", 1.6, 3.6), stout: r("stout", 0.11, 0.17), curl: r("curl", 1.4, 4.6), back: 0.6, twist: r("twist", 0., 2.), beard: r("beard", 0., 1.), tail: 0.09, count: 9., ..b },
        Ox => Build { size: r("size", 1.9, 2.7), heavy: r("heavy", 1.2, 1.5), leg: r("leg", 0.52, 0.68), hump: r("hump", 0., 0.13), neck: r("neck", 0.36, 0.44), up: r("up", 0.35, 0.65), thick: 1.3, head: 0.17, horn: r("horn", 0.9, 2.6), stout: r("stout", 0.12, 0.17), out: r("out", 0.9, 1.4), back: r("back", -0.2, 0.3), curl: r("curl", -2.4, -0.8), mane: r("mane", 0., 0.7), beard: r("beard", 0., 0.8), tail: 0.36, tuft: 1., run: 9., ..b },
        Horse => Build { size: r("size", 1.4, 2.1), leg: r("leg", 0.82, 0.98), neck: r("neck", 0.52, 0.64), mane: r("mane", 0.5, 1.), horn: if h.yes("one", 0.2) { 0.6 } else { 0. }, tail: r("tail", 0.3, 0.45), tuft: 1.6, muzzle: r("muzzle", 1.7, 2.), run: 12.5, ..b },
        Giraffe => Build { size: r("size", 2.4, 4.4), heavy: 0.95, leg: r("leg", 1.05, 1.5), hump: r("hump", 0.05, 0.12), rump: -0.05, neck: r("neck", 1.2, 1.9), up: r("up", 0.85, 1.2), thick: 0.95, head: 0.125, horn: r("horn", 0.4, 0.8), stout: 0.09, curl: 0., mane: 0.5, tail: 0.35, tuft: 1., count: 4., run: 11., ..b },
        Camel => Build { size: r("size", 1.9, 2.6), leg: r("leg", 0.85, 1.05), hump: r("hump", 0.14, 0.26), neck: r("neck", 0.72, 0.95), up: r("up", 0.5, 0.8), horn: 0., foot: 0.5, ear: 0.5, muzzle: 1.6, tail: 0.25, tuft: 0.6, beard: 0.4, ..b },
        Pig => Build { size: r("size", 0.8, 1.6), heavy: r("heavy", 1.1, 1.4), leg: r("leg", 0.36, 0.5), neck: r("neck", 0.3, 0.36), up: r("up", 0.15, 0.4), thick: 1.35, head: 0.2, muzzle: r("muzzle", 1.6, 2.1), snout: 0.26, crest: r("crest", 0., 0.8), horn: 0., tail: 0.14, tail_thick: 0.3, count: 8., ..b },
        Hare => Build { size: r("size", 0.42, 0.62), heavy: r("heavy", 1.1, 1.35), leg: r("leg", 0.5, 0.72), rump: 0.1, neck: 0.32, up: 0.7, thick: 1.1, head: r("head", 0.22, 0.26), muzzle: 1.1, snout: 0.3, ear: r("ear", 0.7, 3.), ear_out: 0.1, horn: 0., tail: 0.07, foot: 1., count: 12., run: 8., ..b },
        Strider => Build { pairs: 1., size: r("size", 0.9, 1.6), heavy: r("heavy", 1.05, 1.3), leg: r("leg", 1.15, 1.5), shank: 0.72, rump: 0.06, neck: r("neck", 0.8, 1.2), up: r("up", 0.95, 1.3), thick: 0.6, head: 0.12, muzzle: r("muzzle", 1.5, 2.4), snout: 0.14, brow: r("crown", 0., 1.), ear: 0., horn: 0., tail: r("tail", 0.2, 0.5), fan: r("fan", 0.4, 1.), foot: 1., count: 7., run: 12., ..b },
        Tank => Build { size: r("size", 1., 2.6), heavy: r("heavy", 1.25, 1.5), leg: r("leg", 0.34, 0.46), shank: 1.3, neck: 0.32, up: 0.15, thick: 1., head: 0.16, horn: 0., plates: r("plates", 0.7, 1.), ear: 0.3, tail: r("tail", 0.35, 0.7), tail_thick: 1.3, foot: 0.5, count: 3., run: 6., ..b },
        Trunk => Build { size: r("size", 3., 5.2), heavy: r("heavy", 1.2, 1.45), leg: r("leg", 0.74, 0.9), shank: 1.5, neck: 0.36, up: 0.45, thick: 1.6, head: 0.21, muzzle: r("muzzle", 2.2, 3.4), snout: 0.13, ear: r("ear", 1.2, 2.4), ear_out: 1., horn: r("horn", 1., 2.4), stout: 0.09, back: -1.5, out: 0.35, curl: r("curl", -1.6, -0.6), tail: 0.3, tuft: 0.6, foot: 0.5, count: 4., run: 8., ..b },
        Cat => Build { size: r("size", 1., 1.7), heavy: r("heavy", 0.78, 0.95), leg: r("leg", 0.5, 0.6), neck: 0.3, up: 0.45, thick: 1., head: r("head", 0.15, 0.18), muzzle: r("muzzle", 0.95, 1.2), snout: 0.27, ear: 0.6, ear_out: 0.35, tail: r("tail", 0.3, 0.7), tail_thick: 0.8, tuft: r("tuft", -0.6, 1.), mane: r("mane", -0.8, 0.9), horn: 0., foot: 1., count: r("count", 1., 3.6), run: 11.8, ..b },
        Dog => Build { size: r("size", 0.8, 1.3), heavy: r("heavy", 0.75, 0.95), leg: r("leg", 0.58, 0.7), tuck: 0.35, neck: r("neck", 0.3, 0.38), up: 0.6, head: 0.155, muzzle: r("muzzle", 1.45, 1.8), snout: 0.18, ear: r("ear", 0.8, 1.6), ear_out: 0.3, tail: r("tail", 0.35, 0.5), tail_thick: r("bush", 0.8, 1.9), mane: r("mane", -0.5, 0.6), horn: 0., foot: 1., count: r("count", 2., 5.6), run: 11.5, ..b },
        Bear => Build { size: r("size", 1.4, 2.2), heavy: r("heavy", 1.15, 1.35), leg: r("leg", 0.46, 0.56), shank: 1.5, hump: r("hump", 0.02, 0.1), neck: 0.3, up: 0.35, thick: 1.4, head: 0.17, muzzle: 1.3, snout: 0.22, ear: 0.45, ear_out: 0.4, tail: 0.06, horn: 0., foot: 1., count: r("count", 1., 2.4), run: 10.5, ..b },
        Raptor => Build { pairs: 1., size: r("size", 1., 1.8), heavy: r("heavy", 0.78, 0.95), leg: r("leg", 0.78, 0.98), shank: 0.95, tuck: 0.3, neck: r("neck", 0.42, 0.62), up: r("up", 0.6, 1.), thick: 0.85, head: 0.16, muzzle: r("muzzle", 1.5, 2.1), snout: 0.2, ear: 0., crest: r("crest", -0.3, 1.), brow: r("crown", -0.4, 1.), horn: 0., tail: r("tail", 0.7, 1.1), tail_thick: 1.5, foot: 1., count: r("count", 1., 4.), run: 12., ..b },
        Drake => Build { size: r("size", 1.2, 2.2), heavy: r("heavy", 0.8, 1.), leg: r("leg", 0.34, 0.44), shank: 1.2, neck: r("neck", 0.34, 0.5), up: 0.3, thick: 1.1, head: 0.15, muzzle: r("muzzle", 1.6, 2.2), snout: 0.24, ear: 0., crest: r("crest", 0.2, 1.), plates: r("plates", -0.4, 0.5), horn: r("horn", -0.8, 1.2), tail: r("tail", 0.7, 1.2), tail_thick: 1.7, foot: 1., count: r("count", 1., 2.6), run: 10., ..b },
    }
}
fn wild(h: &Habit) -> Build {
    let r = |k: &str, a: f32, b: f32| h.r(k, a, b);
    Build { size: r("w size", 0.6, 4.), heavy: r("w heavy", 0.6, 1.5), leg: r("w leg", 0.4, 1.7), shank: r("w shank", 0.5, 1.6), hump: r("w hump", -0.05, 0.3), rump: r("w rump", -0.1, 0.12), tuck: r("w tuck", 0., 0.5), pairs: h.pick("w pairs", &[(2., 2.), (1.4, 3.), (1., 1.)]), neck: r("w neck", 0.3, 1.8), up: r("w up", 0.2, 1.4), thick: r("w thick", 0.5, 1.4), head: r("w head", 0.09, 0.22), muzzle: r("w muzzle", 0.9, 3.), snout: r("w snout", 0.1, 0.4), brow: r("w brow", -0.5, 1.5), ear: r("w ear", 0., 3.), ear_out: r("w ear out", 0., 1.), tail: r("w tail", 0.05, 1.3), tail_thick: r("w tail thick", 0.3, 2.), tuft: r("w tuft", -1., 2.), fan: r("w fan", -1., 1.), mane: r("w mane", -1., 1.), beard: r("w beard", -1., 1.), crest: r("w crest", -0.6, 1.4), plates: r("w plates", -1., 1.),
        horn: r("w horn", -0.5, 5.), stout: r("w stout", 0.05, 0.18), back: r("w back", -1., 1.4), out: r("w out", 0., 1.5), curl: r("w curl", -5., 5.), twist: r("w twist", -6., 6.), forks: r("w forks", 0., 7.), order: h.r("w order", 0., 2.6), foot: r("w foot", 0., 1.), count: r("w count", 1., 12.), walk: 1.2, run: r("w run", 7., 13.) }
}

/// Skin over rings along z: place, height, half width, half height. The colour is darker above and paler below, and smooth from one to the other.
fn skin(m: &mut Mesh, rings: &[(f32, f32, f32, f32)], n: usize, steps: usize, c: V3, belly: V3, mark: f32) {
    let mut all: Vec<Vec<(V3, V3, f32)>> = vec![];
    for w in 0..rings.len() - 1 { let (a, b) = (rings[w], rings[w + 1]); let (p, q) = (rings[w.saturating_sub(1)], rings[(w + 2).min(rings.len() - 1)]);
        for s in 0..if w == rings.len() - 2 { steps + 1 } else { steps } { let t = s as f32 / steps as f32; let cr = |p: f32, a: f32, b: f32, q: f32| 0.5 * (2. * a + (b - p) * t + (2. * p - 5. * a + 4. * b - q) * t * t + (3. * a - p - 3. * b + q) * t * t * t); let (z, y, wx, wy) = (cr(p.0, a.0, b.0, q.0), cr(p.1, a.1, b.1, q.1), cr(p.2, a.2, b.2, q.2).max(0.003), cr(p.3, a.3, b.3, q.3).max(0.003));
            all.push((0..n).map(|k| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); let up = smooth(-0.9, 0.1, co); (m.x.p([s * wx * (1. - 0.12 * co), y + co * wy, z]), mul(lerp(belly, c, up), 0.94 + 0.12 * co), mark * mix(0.15, 1., up)) }).collect()); } }
    for w in all.windows(2) { for k in 0..n { let k2 = (k + 1) % n; for (r, i) in [(0, k), (1, k2), (0, k2), (0, k), (1, k), (1, k2)] { let (p, c, g) = w[r][i]; m.v.extend_from_slice(&[p[0], p[1], p[2], c[0], c[1], c[2], g]); } } }
}
/// A horn is a branch: it goes on, bending, and bears smaller ones.
fn horn(m: &mut Mesh, mut p: V3, mut d: V3, side: f32, l: f32, r: f32, b: &Build, order: usize, c: V3, tip: V3) {
    let tine = r < b.stout; let n = if tine { 4 } else if order > 0 || b.curl.abs() > 1.5 { 9 } else { 6 }; let mut pts = vec![p]; let mut w = vec![r]; let step = l / n as f32; let ax = norm([1., side * b.twist * 0.16, 0.12]); let tines = b.forks.round() as usize;
    for k in 0..n { let t = (k + 1) as f32 / n as f32; let a = -b.curl / n as f32; let (s, co) = a.sin_cos(); let q = add(add(mul(d, co), mul(cross(ax, d), s)), mul(ax, (ax[0] * d[0] + ax[1] * d[1] + ax[2] * d[2]) * (1. - co))); let tw = b.twist * 0.05 * (t * b.twist.abs()).sin(); d = norm(add(q, [side * tw, 0., 0.])); p = add(p, mul(d, step)); pts.push(p); w.push(r * (1. - 0.85 * t.powf(1.4)) * if order == 0 && k % 2 == 0 { 1.1 } else { 0.96 });
        if order > 0 && tines > 0 && k > 0 && k < n - 1 && (k * tines) / (n - 1) != ((k - 1) * tines) / (n - 1) { let e = norm(add(mul(d, 0.55), [side * 0.25 * ((k % 2) as f32 * 2. - 1.), 0.45, 0.75])); horn(m, p, e, side, l * (0.42 - 0.2 * t), w[k + 1] * 0.7, b, order - 1, c, tip); } }
    for k in 0..n { m.glow(lerp(c, tip, (k as f32 / n as f32).powi(2)), 0.).tube(&pts[k..k + 2], &w[k..k + 2], if tine { 4 } else { 6 }); }
}

fn coats(r: &Region, h: &Habit) -> [V3; 3] {
    let base = if r.t > 0.68 { h.pick("coat", &[(1.4, 0xb98c56u32), (1., 0xc6a271), (1., 0x9c6f45), (0.7, 0x8a7a66), (0.8, 0xa85f36), (0.4, 0xd8c8a8)]) } else if r.t < 0.45 { h.pick("coat", &[(1., 0x6d5a48u32), (1., 0x8c8378), (1., 0x4e4038), (0.7, 0xb7aea0), (0.8, 0x77624a), (0.5, 0xe0dcd2)]) } else { h.pick("coat", &[(1., 0x86684cu32), (1., 0x6d5743), (1., 0x9a8060), (0.8, 0x5f554c), (0.8, 0x8f5a38), (0.4, 0x3a332e)]) };
    let c = mul(hex(base), h.r("shade", 0.8, 1.2)); let belly = lerp(c, hex(0xe6dcc8), h.r("pale", 0.2, 0.85)); let mark = h.pick("mark", &[(1.6, 0), (1., 1), (0.6, 2)]); let mark = match mark { 0 => mul(c, h.r("dark", 0.14, 0.45)), 1 => lerp(hex(0xe8dfcc), c, 0.1), _ => lerp(hex(0x9c4a24), c, 0.2) }; [c, belly, mark]
}

/// `role` 0 grazes, 1 hunts; `kin` is which of the region's grazers.
pub fn build(r: &Region, role: usize, kin: usize) -> Beast {
    let hunt = role == 1; let h = flora::habit(r).bend(900 + role as u32 * 10 + kin as u32, 0.6); let (t, m) = (r.t, r.m); let hot = smooth(0.55, 0.75, t); let cold = smooth(0.55, 0.4, t); let dry = smooth(0.45, 0.2, m); let wet = smooth(0.45, 0.8, m); let great = r.feature == 3 || r.strange > 0.7;
    let of: Vec<(f32, Stock)> = if hunt { vec![(1.4, Cat), (1.2 + cold, Dog), (0.4 + cold + wet * 0.5, Bear), (0.25 + hot * 0.7 + r.strange, Raptor), (0.1 + hot * dry + r.strange * 0.7, Drake)] } else { match kin {
        0 => vec![(1.4 * (1. - dry) + 0.1, Deer), (0.4 + hot * 1.2, Antelope), (0.4 + cold + dry * 0.6, Goat), (0.9, Horse), (0.5 * wet + 0.2, Pig), (hot * dry, Camel)],
        1 => vec![(1.2, Ox), (hot * 0.8 + great as u32 as f32, Giraffe), (0.3 + hot * 0.4 + great as u32 as f32 * 1.5, Trunk), (0.4 + dry * 0.5, Tank), (0.3 + hot * 0.5, Strider), (0.2 + hot * dry, Camel)],
        _ => vec![(1.4, Hare), (0.7, Goat), (0.6 + wet * 0.5, Pig), (0.5 + hot * 0.4, Strider), (0.4 + dry * 0.4, Tank), (0.5, Antelope)] } };
    let s = h.pick("stock", &of); let s2 = h.pick("other stock", &of); let mut b = stock(s, &h); if h.yes("crossed", 0.4) && s2 != s { let pairs = b.pairs; b = b.cross(&stock(s2, &h), h.r("cross", 0.15, 0.5)); b.pairs = pairs; }
    let chance = r.strange * 0.9 - 0.15; let own = h.f("odd"); if own < chance { let odd = mix(0.7, 0.25, own / chance); let w = wild(&h); let keep = (b.size, b.count, b.pairs); b = b.cross(&w, odd); b.size = mix(keep.0, w.size, 0.3); b.count = keep.1; b.pairs = if odd > 0.42 { w.pairs } else { keep.2 }; }
    if !hunt && great && kin == 1 { b.size *= h.r("great", 1.4, 2.2); } if !hunt && kin == 2 { b.size *= 0.72; b.count *= 1.2; } if hunt { b.neck = b.neck.min(0.7); } b.neck = b.neck.max(if b.leg > 0.6 { b.leg * 0.55 } else { 0.28 });
    make(r, role, &b, &h)
}

fn make(r: &Region, role: usize, b: &Build, h: &Habit) -> Beast {
    let hunt = role == 1; let mut parts: [Mesh; 5] = std::array::from_fn(|_| Mesh::new()); let [c, belly, mc] = coats(r, h); let dark = mul(c, 0.3); let biped = b.pairs < 1.5;
    let (w, d) = (0.17 * b.heavy, 0.2 * b.heavy); let lift = b.hump; let chest = if biped { 0.9 } else { 1.04 };
    let m = &mut parts[0]; skin(m, &[(-0.53, 0.06 + b.rump, 0.02, 0.03), (-0.47, 0.05 + b.rump, w * 0.72, d * 0.72), (-0.32, 0.05 + b.rump, w * 1.04, d * 0.97), (-0.04, 0.02 + lift * 0.4 + b.tuck * 0.06, w * mix(1.06, 0.9, b.tuck * 2.), d * (1.0 - b.tuck * 0.55) + lift * 0.3), (0.24, 0.04 + lift, w * chest, d * 1.12 + lift * 0.4), (0.42, 0.08 + lift * 0.4, w * 0.8, d * 0.92), (0.53, 0.12, w * 0.35, d * 0.5)], 14, 5, c, belly, 1.);
    let back = |z: f32| 0.05 + d + if z > -0.1 { lift * 1.2 * (1. - ((z - 0.22) * 2.6).powi(2)).max(0.) } else { b.rump };
    if b.tail > 0.02 { let k = 6; let th = 0.026 * b.tail_thick; let up = 0.1 + b.rump + if b.tail_thick > 1.2 { 0. } else { 0.03 }; let p: Vec<V3> = (0..=k).map(|i| { let t = i as f32 / k as f32; let fall = if b.tail_thick > 1.2 || biped { 0.25 } else { 1.1 }; [0., up - b.tail * fall * t * t * 0.8, -0.47 - b.tail * (t - 0.42 * fall.min(1.) * t * t)] }).collect(); let wd: Vec<f32> = (0..=k).map(|i| { let t = i as f32 / k as f32; th * (1.2 + if b.tail_thick > 0.75 && b.tail_thick < 1.4 && !biped { 1.2 * (t * PI).sin() } else { 1.4 * (b.tail_thick - 1.).max(0.) } * (1. - t * 0.5)) * (1. - 0.8 * t.powi(3)) }).collect(); m.glow(c, 0.9).tube(&p, &wd, 8);
        let e = p[k]; if b.tuft > 0.1 { m.glow(dark, 0.); for i in 0..5 { let a = i as f32 * 1.2566; m.leaf(add(e, [0., 0.03, 0.]), add(e, [a.cos() * 0.03, -0.1 - 0.11 * b.tuft, a.sin() * 0.03 - 0.03]), 0.02 + 0.014 * b.tuft, 0.); } }
        if b.fan > 0.1 { for i in 0..9 { let a = (i as f32 / 8. - 0.5) * 2.; m.glow(if i % 2 == 0 { c } else { mc }, 0.5).leaf([0., up, -0.45], [a * 0.3 * b.fan, up + 0.14 * (1. - a * a), -0.52 - 0.36 * b.fan * (1. - 0.35 * a.abs())], 0.045, 0.02); } } }
    if b.crest > 0.1 { let n = 13; for i in 0..n { let t = i as f32 / (n - 1) as f32; let z = mix(-0.44, 0.4, t); let hi = 0.17 * b.crest * (t * PI).sin().max(0.15) * (0.7 + 0.3 * (i % 2) as f32); let y = back(z) - 0.05; m.glow(lerp(dark, mc, t), 0.); m.tri([0., y, z - 0.035], [0.008, y, z + 0.035], [0., y + hi, z - 0.05]); m.tri([-0.008, y, z + 0.035], [0., y, z - 0.035], [0., y + hi, z - 0.05]); } }
    if b.plates > 0.35 { let n = 8; for i in 0..n { let t = i as f32 / (n - 1) as f32; let z = mix(-0.46, 0.4, t); let q = 0.78 + 0.22 * (t * PI).sin(); let high = back(z) - 0.05; m.glow(mul(lerp(c, mc, 0.35), 0.85 + 0.2 * (i % 2) as f32), 0.35); for j in 0..7 { let (a0, a1) = (-1.75 + j as f32 * 0.5, -1.75 + (j + 1) as f32 * 0.5 - 0.02); let q = |a: f32, z: f32, o: f32| [a.sin() * (w * 1.08 * q + o), 0.05 + a.cos() * (if a.cos() > 0. { high } else { d } * q + o), z]; let v = 0.045 + 0.02 * b.plates; m.quad(q(a1, z - 0.075, v * 0.6), q(a0, z - 0.075, v * 0.6), q(a0, z + 0.06, v), q(a1, z + 0.06, v)); m.quad(q(a1, z + 0.06, v), q(a0, z + 0.06, v), q(a0, z + 0.055, 0.), q(a1, z + 0.055, 0.)); } } }

    // neck and head, pivoting about the withers
    let m = &mut parts[3]; let up = b.up; let hs = b.head; let e = [0., b.neck * up.sin(), b.neck * up.cos()]; let th = 0.085 * b.heavy * b.thick / (1. + 0.35 * (b.neck - 0.5).max(0.)); let bow = 0.16 * (b.neck - 0.3).max(0.);
    let base = (th * 1.7).min(w * 0.98); let line = [[0., -0.1, -0.2], [0., -0.05, -0.06], [0., e[1] * 0.3 - bow * 0.4, e[2] * 0.36 + bow * 0.5], [0., e[1] * 0.68, e[2] * 0.7 + bow * 0.5], [e[0], e[1] - 0.01, e[2]]]; let round = [base * 0.4, base, (th * 1.32).min(base * 0.9), th, th * 0.85];
    m.glow(c, 0.9).tube(&line, &round, 12);
    if b.mane > 0.1 { let long = b.mane; let ruff = hunt; let n = if ruff { 30 } else { 13 + (b.neck * 8.) as usize }; let hue = lerp(dark, mc, 0.25 * h.f("mane colour")); for i in 0..n { let t = (i as f32 + 0.5) / n as f32; if ruff { let a = i as f32 * 2.4; let z = mix(0.15, 0.95, t); let q = [a.sin() * th, e[1] * z + a.cos() * th, e[2] * z]; m.glow(mul(hue, 0.8 + 0.4 * (i % 3) as f32 / 2.), 0.); m.leaf(q, add(q, [a.sin() * 0.1 * long, a.cos() * 0.09 * long - 0.05, -0.1 * long]), 0.05, 0.02); } else { let u = 1. + t * 2.99; let k = u as usize; let (a, z) = (line[k], line[k + 1]); let along = norm(sub(z, a)); let q = add(lerp(a, z, u.fract()), mul([0., along[2], -along[1]], mix(round[k], round[k + 1], u.fract()) * 0.96)); for s in [-1f32, 1.] { m.glow(hue, 0.); m.leaf(add(q, mul(along, 0.03)), add(q, add(mul([0., along[2], -along[1]], 0.05 + 0.03 * long), [s * 0.06 * long, -0.1 * (long - 0.4).max(0.), 0.])), 0.045, 0.02); } } } }
    let tilt = mix(0.55, 0.12, smooth(1., 0.3, up)); let long = b.muzzle; let sn = b.snout; let eye = if hunt { (0.27, 0.42) } else { (0.38, 0.25) }; let drop = if long > 2.1 && b.heavy > 1.1 { 0.55 } else { 0.17 }; // a very long nose hangs
    m.at(Xf::ID.mv(e[0], e[1], e[2]).rx(tilt).sc(hs, hs, hs), |m| {
        skin(m, &[(-0.42, 0.05, 0.06, 0.08), (-0.2, 0.08, 0.4, 0.45), (0.15, 0.05, 0.43, 0.45), (0.15 + (long - 0.15) * 0.42, -0.08 - drop * 0.12, 0.12 + sn * 0.7, 0.14 + sn * 0.75), (long * 0.88, -drop, sn, sn), (long, -drop * 1.08, sn * 0.4, sn * 0.45)], 12, 3, c, belly, 0.5);
        let beak = b.ear < 0.05 && !hunt; m.glow(if beak { hex(0x6a5a3c) } else { dark }, 0.).at(Xf::ID.mv(0., -drop * 0.9 + sn * 0.25, long * 0.985), |m| m.blob(sn * 0.55, sn * 0.45, sn * 0.35, 8, 0., 1));
        for s in [-1f32, 1.] { m.at(Xf::ID.mv(s * eye.0, 0.17, eye.1), |m| { m.glow(mul(c, 0.6), 0.).blob(0.1, 0.11, 0.12, 8, 0., 1); m.glow(if hunt { hex(0x9a7420) } else { hex(0x120d0c) }, 0.).at(Xf::ID.mv(s * 0.03, 0., 0.015), |m| m.blob(0.08, 0.08, 0.09, 8, 0., 1)); if hunt { m.glow(hex(0x080606), 0.).at(Xf::ID.mv(s * 0.085, 0., 0.03), |m| m.blob(0.03, 0.06, 0.035, 6, 0., 1)); } }); }
        if b.brow > 0.1 { m.glow(mc, 0.); for i in 0..5 { let a = (i as f32 - 2.) * 0.3; m.leaf([0., 0.4, 0.1 - 0.1 * i as f32], [a * 0.2, 0.5 + 0.8 * b.brow, -0.5 - 0.15 * i as f32], 0.1, 0.1); } }
        if b.beard > 0.1 { m.glow(lerp(dark, mc, 0.3), 0.); for i in 0..5 { let z = 0.35 + 0.1 * i as f32; m.leaf([0., -0.25, z], [(i as f32 - 2.) * 0.06, -0.45 - 0.5 * b.beard, z - 0.12], 0.08, 0.); } }
        if hunt { m.glow(hex(0xe6dcc6), 0.); for s in [-1f32, 1.] { m.tri([s * sn * 0.6, -drop - sn * 0.5, long * 0.9], [s * sn * 0.6, -drop - sn * 0.5, long * 0.9 - 0.09], [s * sn * 0.62, -drop - sn * 0.5 - 0.17, long * 0.9 - 0.03]); } }
    });
    if b.ear > 0.05 { m.at(Xf::ID.mv(e[0], e[1], e[2]).sc(hs, hs, hs), |m| for s in [-1f32, 1.] { let (l, o) = (b.ear, b.ear_out); let foot = [s * 0.27, 0.3, -0.08]; let tip = add(foot, mul(norm([s * (0.25 + o), 1.05 - 0.75 * o, -0.25]), 0.35 + 0.42 * l)); let wide = mul(norm([1., 0., 0.35 * s]), 0.13 + 0.07 * l.min(1.4)); let mid = lerp(foot, tip, 0.45); let hollow = add(mid, [0., -0.02, -0.07]);
        for (g, f) in [(c, 0.), (lerp(belly, hex(0xb08878), 0.4), 0.025)] { m.glow(g, 0.3); let z = [0., 0., f]; m.tri(add(foot, z), add(sub(mid, wide), z), add(hollow, z)); m.tri(add(foot, z), add(hollow, z), add(add(mid, wide), z)); m.tri(add(sub(mid, wide), z), add(tip, z), add(hollow, z)); m.tri(add(hollow, z), add(tip, z), add(add(mid, wide), z)); } }); }
    // horns, about the crown
    let crown = [0., e[1] + 0.38 * hs, e[2] - 0.02 * hs]; let horned = b.horn > 0.25; if horned { let one = h.yes("one", 0.12) && b.back < 0.5; let (bone, tip) = (h.colour("horn", 0x8f7f66, 0x3a322c), h.colour("horn tip", 0xb8a888, 0x1c1614)); let tusk = b.back < -0.8;
        parts[4].at(Xf::ID.sc(hs, hs, hs), |m| for s in if one { [0f32, 0.].iter().take(1) } else { [-1f32, 1.].iter().take(2) } { let p = if tusk { [s * 0.22, -0.55, 0.75] } else { [s * 0.18, 0., 0.] }; let d = if tusk { norm([s * b.out, -0.5, 1.]) } else { norm([s * b.out, 1., -b.back]) }; horn(m, p, d, *s, b.horn, b.stout * 1.15, b, b.order.round() as usize, bone, tip); }); }
    // legs: each one unit long, hanging down
    let t = 0.052 * b.heavy.max(0.8) * mix(1., 1.35, smooth(2.5, 5., b.size)) * if biped { 1.25 } else { 1. }; let k = b.shank; let shin = lerp(c, if h.yes("socks", 0.3) { mc } else { dark }, h.r("sock", 0., 0.7));
    parts[1].glow(c, 0.8).lathe(&[(0., -1.03), (t * 0.78 * k, -0.97), (t * 0.86 * k, -0.8), (t * 1.08, -0.5), (t * 1.55, -0.2), (t * 2.05, -0.04), (t * 1.7, 0.1), (0., 0.19)], 10);
    let m = &mut parts[2]; m.glow(shin, 0.35).lathe(&[(t * 0.68 * k, -0.9), (t * 0.55 * k, -0.84), (t * 0.5 * k, -0.6), (t * 0.62 * k, -0.25), (t * 0.8 * k, 0.), (0., 0.04)], 9); let q = t * k;
    if b.foot < 0.33 { m.glow(hex(0x2a2320), 0.); for s in [-1f32, 1.] { m.at(Xf::ID.mv(s * q * 0.36, 0., q * 0.1).sc(0.62, 1., 1.15), |m| m.lathe(&[(0., -1.), (q * 0.95, -1.), (q * 0.7, -0.88)], 8)); } } else if b.foot < 0.7 { m.glow(mul(shin, 0.8), 0.).lathe(&[(0., -1.), (q * 1.25, -1.), (q * 1.25, -0.96), (q * 0.68, -0.88)], 10); for i in -1..2 { m.glow(hex(0x4a4238), 0.).at(Xf::ID.mv(i as f32 * q * 0.55, -0.975, q * 0.95), |m| m.blob(q * 0.32, 0.02, q * 0.3, 6, 0., 1)); } }
    else { let far = if biped { 2.3 } else { 1.3 }; let thin = if biped { 0.34 } else { 0.5 }; m.glow(mul(shin, 0.85), 0.).at(Xf::ID.mv(0., -0.95, 0.), |m| m.blob(q * 0.9, 0.05, q * 1.05, 9, 0., 1)); for i in -1..2 { let a = i as f32 * if biped { 0.5 } else { 0.38 }; let (x, z) = (a.sin() * q * far, a.cos() * q * far); m.glow(mul(shin, 0.8), 0.).at(Xf::ID.mv(x * 0.75, -0.972, z * 0.75).ry(a), |m| m.blob(q * thin, 0.028, q * far * 0.45, 7, 0., 1)); m.glow(hex(0x1c1816), 0.).at(Xf::ID.mv(x * 1.15, -0.975, z * 1.15).ry(a), |m| m.blob(q * 0.12, 0.018, q * 0.3, 5, 0., 1)); } }

    let look = if b.size > 4.4 { "enormous" } else if horned && b.order.round() > 0. && b.forks.round() > 1. { "antlered" } else if horned && b.back < -0.8 { "tusked" } else if horned && b.curl.abs() > 1.6 { "curl-horned" } else if horned && b.horn > 1.5 { "long-horned" } else if horned { "horned" } else if b.plates > 0.35 { "plated" } else if biped { "two-legged" } else if b.pairs > 2.5 { "six-legged" } else if b.neck > 0.75 { "long-necked" } else if b.hump > 0.12 { "humped" } else if b.ear > 1.9 { "long-eared" } else if b.heavy > 1.2 { "thickset" } else { "slender" };
    let shade = if c[0] < 0.09 { "dark" } else if c[0] > 0.42 { "pale" } else if r.t > 0.68 { "sandy" } else { "brown" }; let name = format!("{} {look} {shade} {}", if look.starts_with(['a', 'e']) { "an" } else { "a" }, if hunt { "hunter" } else { "grazer" });
    let kind = h.pick("pattern", &[(1.5, 0), (1., 1), (1., 2), (0.9, 3), (0.9, 4), (1., 5), (0.6, 6)]); let grain = h.r("pattern size", 0.6, 1.6); let strong = h.r("pattern strength", 0.35, 0.95);
    let call: Vec<usize> = (0..1 + h.n("calls", 3)).map(|k| h.n(["call a", "call b", "call c"][k], 5)).collect();
    // how far the neck must swing for the mouth to reach the ground
    let reach = b.neck + hs * long * 0.6; let down = up + ((b.leg + 0.02).min(reach * 0.98) / reach).asin();
    let mut json = format!("{{\"role\":{role},\"size\":{},\"leg\":{},\"wide\":{w},\"back\":{},\"count\":{},\"walk\":{},\"run\":{},\"call\":{call:?},\"down\":{down},\"neck\":[{},0.4],\"crown\":[{},{}],\"horned\":{},\"coat\":[{kind},{grain},{strong}],\"mark\":[{},{},{}],\"name\":\"{name}\",\"hips\":[", b.size, b.leg, 0.06 + d + b.hump, b.count.round().max(1.) as usize, (0.75 + 0.35 * b.size.sqrt()) * (0.7 + 0.35 * b.leg), b.run, 0.13 + b.hump * 0.5, crown[1], crown[2], if horned { if h.yes("both horned", 0.4) { 2 } else { 1 } } else { 0 }, mc[0], mc[1], mc[2]);
    let hips: &[(f32, f32, f32)] = if biped { &[(-1., -0.05, 0.), (1., -0.05, 0.5)] } else if b.pairs > 2.5 { &[(-1., 0.36, 0.), (1., 0.36, 0.5), (-1., 0., 0.66), (1., 0., 0.16), (-1., -0.37, 0.33), (1., -0.37, 0.83)] } else { &[(-1., 0.34, 0.), (1., 0.34, 0.5), (-1., -0.36, 0.75), (1., -0.36, 0.25)] };
    for (i, (x, z, p)) in hips.iter().enumerate() { let _ = write!(json, "{}[{},{z},{p}]", if i > 0 { "," } else { "" }, x * w * 0.62); } json += "]}";
    Beast { parts, json }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn animals_are_sound_and_all_different() {
        let mut w = crate::world::World::rolled(5, &[-1., -1., -1., -1., -1., -1., -1., 0.7]); let mut seen = std::collections::HashSet::new(); let (mut most, mut sum) = (0, 0); let mut names = std::collections::BTreeMap::new();
        for i in -8..8 { for j in -8..8 { let r = w.region(i, j); for (role, kin) in [(0, 0), (0, 1), (0, 2), (1, 0)] { let b = build(&r, role, kin); assert!(b.parts.iter().all(|m| m.v.iter().all(|x| x.is_finite())), "{}", b.json); assert!(!b.json.contains("NaN")); let n: usize = b.parts.iter().map(|m| m.v.len() / 21).sum(); most = most.max(n); sum += n; assert!(seen.insert(b.parts[0].v.iter().chain(&b.parts[3].v).step_by(5).map(|x| (x * 1e4) as i32).collect::<Vec<_>>())); *names.entry(b.json.split("\"name\":\"").nth(1).unwrap().split('"').next().unwrap().to_string()).or_insert(0) += 1; } } }
        println!("{} animals, {} triangles on average, {most} at most; {} descriptions", seen.len(), sum / seen.len(), names.len()); assert!(most < 5200);
    }
}
