//! What grows where. Each province picks species that suit its temperature and rainfall, then varies them.
//! Vertices are 12 floats: position, normal, atlas uv, colour, sway. A negative u means a solid surface: -1 stone, -2 bark.
use crate::mesh::*;
use crate::noise::*;
use crate::world::Region;
use std::f32::consts::TAU;

/// Pictures in the leaf atlas, in reading order, four to a row.
#[derive(Clone, Copy)]
#[repr(usize)]
#[allow(dead_code)]
enum Tile { Broad, Small, Needle, Bough, Frond, Strand, Fine, Fern, Reed, Daisy, Spike, Heath, Tuft, Twig, Big, Tall }
use Tile::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tree { Oak, Birch, Spruce, Pine, Cypress, Acacia, Palm, Willow, Giant, Juniper, Cactus, Snag, Strange }
use Tree::*;

struct L { v: Vec<f32>, c: V3, mid: V3, squash: f32 }
impl L {
    fn put(&mut self, p: V3, n: V3, u: f32, v: f32, c: V3, s: f32) { self.v.extend_from_slice(&[p[0], p[1], p[2], n[0], n[1], n[2], u, v, c[0], c[1], c[2], s]); }
    /// One picture on a card spanned by two half-axes. Normals fan out from the middle of the crown, so many cards read as one soft mass.
    fn card(&mut self, p: V3, a: V3, b: V3, t: Tile, sway: f32) {
        let t = t as usize; let (u0, v0) = ((t % 4) as f32 * 0.25, 1. - (t / 4) as f32 * 0.25);
        let q = |x: f32, y: f32| add(p, add(mul(a, x), mul(b, y)));
        for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., -1.), (1., 1.), (-1., 1.)] {
            let w = q(x, y); let d = sub(w, self.mid); let n = norm([d[0], d[1] * self.squash + 0.15, d[2]]);
            let c = self.c; self.put(w, n, u0 + 0.25 * (x * 0.485 + 0.5), v0 - 0.25 * (0.5 - y * 0.485), c, sway);
        }
    }
    fn tube(&mut self, pts: &[V3], rad: &[f32], n: usize, c: V3, sway: f32) {
        let mut prev: Option<Vec<(V3, V3)>> = None;
        for i in 0..pts.len() {
            let d = norm(sub(pts[(i + 1).min(pts.len() - 1)], pts[i.saturating_sub(1)]));
            let u = norm(cross(d, if d[0].abs() < 0.8 { [1., 0., 0.] } else { [0., 0., 1.] })); let w = cross(d, u);
            let ring: Vec<(V3, V3)> = (0..=n).map(|k| { let (s, co) = (k as f32 / n as f32 * TAU).sin_cos(); let o = add(mul(u, co), mul(w, s)); (add(pts[i], mul(o, rad[i])), o) }).collect();
            if let Some(p) = &prev { for k in 0..n { for (r, j) in [(p, k), (p, k + 1), (&ring, k + 1), (p, k), (&ring, k + 1), (&ring, k)] { let (a, b) = r[j]; self.put(a, b, -2., 0., c, sway * a[1].max(0.) * 0.03); } } }
            prev = Some(ring);
        }
    }
}
fn any(g: &mut Rng) -> V3 { let (z, a) = (g.r(-1., 1.), g.r(0., TAU)); let r = (1. - z * z).sqrt(); [r * a.cos(), z, r * a.sin()] }

/// How unearthly a province's plants are, from its world's strangeness.
pub fn odd(r: &Region) -> f32 { r.strange }
pub fn trees(r: &Region) -> [Tree; 3] {
    let mut g = Rng::new(hash(r.seed, 1, 0, 51));
    let (t, m) = (r.t, r.m); let mut o: Vec<Tree> = vec![];
    if m < 0.28 { if t > 0.72 { o.extend([Cactus, Juniper, Acacia]); } o.extend([Juniper, Snag]); }
    else { if t > 0.68 && m > 0.68 { o.extend([Giant, Palm, Giant]); } if t > 0.68 && m <= 0.68 { o.extend([Acacia, Pine, Cypress]); } if t <= 0.72 && t > 0.44 { o.extend([Oak, Oak, Birch, Pine]); if m > 0.75 { o.push(Willow); } } if t <= 0.52 { o.extend([Spruce, Pine, Birch]); if t < 0.45 { o.extend([Spruce, Spruce]); } } if r.form == 7 { o.extend([Willow, Willow]); } }
    g.shuffle(&mut o); let a = o[0]; let b = *o.iter().find(|q| **q != a).unwrap_or(&a);
    let mut v = [a, b, if r.feature == 4 { Snag } else { *g.pick(&o) }]; for (k, t) in v.iter_mut().enumerate() { if g.f() < r.strange * [0.55, 0.8, 1.][k] - 0.12 { *t = Strange; } } v
}
pub fn radius(r: &Region, slot: usize) -> f32 { if slot > 2 { 0.55 } else { match trees(r)[slot] { Giant => 0.75, Strange => 0.4, Oak | Willow => 0.42, Spruce | Pine | Palm | Cactus => 0.27, _ => 0.2 } } }

/// Slots: 0 to 2 trees, 3 shrubs, 4 herbs, 5 rock. Each grows as several individuals, told apart by `one`: the same kind, never the same plant.
pub fn species(r: &Region, slot: usize, one: usize) -> Vec<f32> {
    let mut g = Rng::new(hash(r.seed, slot as i32, one as i32, 53));
    let mut l = L { v: vec![], c: r.pal[5], mid: [0., 1., 0.], squash: 1. };
    match slot { 0..=2 => { let k = trees(r)[slot]; if k == Strange { strange(r, slot, &mut g, &mut l) } else { tree(r, k, &mut g, &mut l) } }, 3 => shrub(r, &mut g, &mut l), 4 => herb(r, &mut g, &mut l), _ => rock(r, &mut g, &mut l) }
    l.v
}

fn tree(r: &Region, k: Tree, g: &mut Rng, l: &mut L) {
    let (f1, f2) = (r.pal[5], r.pal[6]);
    let evergreen = matches!(k, Spruce | Pine | Cypress | Juniper | Palm | Giant | Cactus | Acacia);
    let green = lerp(hex(0x4a5f38), hex(0x6d7d45), g.f()); let blue = lerp(hex(0x46553a), hex(0x64724a), g.f());
    let base = if evergreen { if matches!(k, Spruce | Pine) { blue } else { green } } else { f1 }; let alt = if evergreen { mul(green, 1.25) } else { f2 };
    let bark = match k { Birch => hex(0xd9d3c6), Pine => hex(0x8a5a3c), Snag => hex(0x9a9186), Palm => hex(0x8b7355), Giant => hex(0x8d8272), _ => mul(hex(0x5e4a3a), g.r(0.8, 1.2)) };
    let h = match k { Oak => g.r(9., 15.), Birch => g.r(9., 14.), Spruce => g.r(13., 22.), Pine => g.r(13., 21.), Cypress => g.r(9., 15.), Acacia => g.r(6., 9.), Palm => g.r(8., 13.), Willow => g.r(8., 12.), Giant => g.r(22., 32.), Juniper => g.r(2.5, 4.5), Cactus => g.r(3.5, 6.), Snag => g.r(6., 12.), Strange => 9. } * if r.feature == 1 { 1.7 } else { 1. };
    let rad = h * match k { Oak | Willow => 0.036, Giant => 0.028, Palm => 0.017, Birch => 0.015, Juniper => 0.035, Cactus => 0.06, _ => 0.02 };
    let bend = g.r(-0.06, 0.06) * h * if matches!(k, Palm | Juniper | Snag) { 2.2 } else { 1. };
    let at = |t: f32| -> V3 { [bend * t * t, h * t, bend * 0.5 * (t * 2.6).sin()] };
    let trunk = |l: &mut L, top: f32, end: f32| { let p: Vec<V3> = (0..=6).map(|i| { let mut q = at(top * i as f32 / 6.); if i == 0 { q[1] = -0.8; } q }).collect(); let w: Vec<f32> = (0..=6).map(|i| { let t = i as f32 / 6.; rad * (mix(1., end, t) + 0.5 * (1. - t).powi(6)) }).collect(); l.tube(&p, &w, 8, bark, 0.15); };
    let sway = |p: V3| 0.12 + p[1] / h * 0.35;
    match k {
        Spruce | Cypress => {
            trunk(l, 0.98, 0.08); let slim = k == Cypress; let rows = if slim { 17 } else { 25 }; let wide = h * if slim { 0.085 } else { g.r(0.15, 0.21) }; let low = if slim { 0.05 } else { g.r(0.06, 0.16) };
            for i in 0..rows { let t = i as f32 / rows as f32; let y = low + (1. - low) * t; let len = wide * if slim { (t * 3.1).sin().max(0.15) + 0.2 } else { (1. - t).powf(0.8) + 0.07 }; let n = if t > 0.75 { 5 } else { 6 };
                for j in 0..n { let a = (j as f32 + 0.5 * (i % 2) as f32) / n as f32 * TAU + g.r(-0.25, 0.25); let ln = len * g.r(0.8, 1.15); let drop = if slim { 1.3 } else { mix(-0.42, 0.5, t * t) }; let d = norm([a.cos(), drop, a.sin()]); let c = at(y); l.mid = [c[0], c[1] - len * 0.6, c[2]]; l.squash = 0.8; let p = add(c, mul(d, ln * 0.52)); let side = [-a.sin(), 0., a.cos()]; l.c = mul(lerp(base, alt, g.f() * 0.6), 0.75 + 0.4 * t);
                    l.card(p, mul(side, ln * 0.3 + 0.1), mul(d, ln * 0.56), Bough, sway(p)); if !slim || j % 2 == 0 { let up = norm(cross(side, d)); l.card(p, mul(add(mul(up, 0.75), mul(side, 0.5)), ln * 0.24 + 0.08), mul(d, ln * 0.54), Bough, sway(p)); } } }
        }
        Palm => { trunk(l, 1., 0.62); let c = at(1.); l.mid = [c[0], c[1] - 1.5, c[2]]; for i in 0..17 { let a = i as f32 * 2.4; let up = g.r(-0.25, 1.1); let ln = h * g.r(0.24, 0.3); l.c = lerp(base, alt, g.f()); let side = [-a.sin(), 0., a.cos()]; let mut p = c; let mut e = up; for s in 0..3 { let d = [a.cos() * e.cos(), e.sin(), a.sin() * e.cos()]; let q = add(p, mul(d, ln / 3.)); let m = lerp(p, q, 0.5); let st = l.v.len(); l.card(m, mul(side, ln * 0.17), mul(d, ln / 6.), Frond, 0.3 + 0.2 * s as f32); for k in 0..6 { let v = &mut l.v[st + k * 12 + 7]; let v0 = 1. - 0.25; let f = (*v - v0) / 0.25; *v = v0 + (s as f32 + f) / 3. * 0.25; } p = q; e -= 0.62; } } }
        Cactus => { let green = lerp(hex(0x5d7a4a), hex(0x4c6b45), g.f()); let arm = |l: &mut L, p: &[V3], w: f32| { let n = p.len(); let r: Vec<f32> = (0..n).map(|i| if i == n - 1 { 0.02 } else if i == n - 2 { w * 0.75 } else { w }).collect(); l.tube(p, &r, 9, green, 0.); }; arm(l, &[[0., -0.5, 0.], [0., h * 0.5, 0.], [0., h * 0.96, 0.], [0., h, 0.]], rad); for i in 0..1 + g.n(4) { let a = i as f32 * 2.2 + g.f(); let y = h * g.r(0.3, 0.6); let o = rad * 3.2; let t = h * g.r(0.2, 0.36); let q = |d: f32, y: f32| [a.cos() * d, y, a.sin() * d]; arm(l, &[q(0., y), q(o * 0.8, y + 0.1), q(o, y + 0.5), q(o, y + t), q(o, y + t + 0.12)], rad * 0.65); } }
        _ => {
            // limbs, twigs, then leaves in clumps at the ends
            let (bare, spread, flat, limbs, leaf, size, clump, per) = match k { Oak => (0.28, 0.42, 0.8, 9, Broad, 0.095, 0.17, 16), Birch => (0.3, 0.2, 1.25, 12, Small, 0.075, 0.12, 9), Pine => (0.52, 0.24, 0.62, 10, Needle, 0.062, 0.095, 12), Acacia => (0.55, 0.62, 0.2, 10, Fine, 0.13, 0.2, 13), Willow => (0.3, 0.42, 0.65, 10, Small, 0.09, 0.15, 9), Giant => (0.6, 0.3, 0.5, 11, Big, 0.06, 0.12, 17), Juniper => (0.12, 0.42, 0.85, 8, Fine, 0.17, 0.2, 12), _ => (0.35, 0.3, 1., 8, Twig, 0.12, 0.05, 1) };
            trunk(l, 0.86, 0.22); let c = at(bare + (1. - bare) * 0.45);
            if k == Giant { for i in 0..5 { let a = i as f32 * 1.256; l.tube(&[[a.cos() * rad * 0.6, h * 0.13, a.sin() * rad * 0.6], [a.cos() * rad * 1.8, h * 0.04, a.sin() * rad * 1.8], [a.cos() * rad * 4.2, -0.6, a.sin() * rad * 4.2]], &[rad * 0.3, rad * 0.45, rad * 0.3], 5, bark, 0.); } }
            for i in 0..limbs { let t = i as f32 / limbs as f32; let a = i as f32 * 2.4 + g.r(-0.3, 0.3); let s = at(bare + (0.84 - bare) * t); let reach = h * spread * g.r(0.75, 1.1) * if flat < 0.4 { 0.6 + 0.4 * t } else { (1.05 - t * 0.75) * (0.75 + 0.5 * t).min(1.) };
                let rise = if flat < 0.4 { h * (0.97 - (s[1] / h)) } else { reach * flat * g.r(0.35, 0.95) + h * 0.05 }; let e = add(s, [a.cos() * reach, rise, a.sin() * reach]); let m = add(lerp(s, e, 0.5), [0., if flat < 0.4 { 0. } else { -reach * 0.09 }, 0.]); let w = rad * (0.42 - 0.2 * t);
                l.tube(&[s, m, e], &[w, w * 0.65, w * 0.22], 5, bark, 0.25);
                for tw in 0..3 { let q = if tw == 0 { e } else { add(lerp(m, e, 0.35 * tw as f32), mul(any(g), reach * 0.3)) }; if tw > 0 { l.tube(&[lerp(m, e, 0.3 * tw as f32), q], &[w * 0.35, w * 0.1], 4, bark, 0.3); }
                    if k == Snag { l.c = mul(bark, 0.6); if g.yes(0.7) { l.mid = c; let d = norm(add(any(g), [0., 0.6, 0.])); let sd = norm(cross(d, any(g))); l.card(q, mul(sd, h * 0.09), mul(d, h * 0.09), Twig, 0.3); } continue; }
                    for _ in 0..per / if tw == 0 { 1 } else { 2 } { let o = any(g); let rr = h * clump * g.f().powf(0.4); let p = add(q, [o[0] * rr, o[1] * rr * flat.clamp(0.35, 0.9), o[2] * rr]); l.mid = lerp(c, q, 0.55); l.squash = 1.1;
                        let depth = (len(sub(p, c)) / (h * (spread + clump))).min(1.); l.c = mul(lerp(base, alt, g.f().powi(2)), 0.55 + 0.55 * depth);
                        let ax = norm(add(any(g), mul(norm(sub(p, c)), 0.0))); let by = norm(cross(ax, any(g))); let z = h * size * g.r(0.75, 1.25); l.card(p, mul(ax, z), mul(by, z), leaf, sway(p) + 0.15); }
                    if k == Willow { for _ in 0..4 { let o = any(g); let p = add(q, [o[0] * h * 0.1, -h * 0.13, o[2] * h * 0.1]); let b = g.r(0., TAU); l.c = lerp(base, alt, g.f()); l.card(p, [b.cos() * h * 0.045, 0., b.sin() * h * 0.045], [0., h * 0.17, 0.], Strand, 1.); } }
                } }
        }
    }
}

/// Trees from no field guide. The kind is drawn once for the province: how it stands, how it branches, what it carries and what colour that is. The individual then grows to that plan.
fn strange(r: &Region, slot: usize, g: &mut Rng, l: &mut L) {
    let mut k = Rng::new(hash(r.seed, slot as i32, 9, 57)); let (habit, h0, crown, stem) = (k.n(6), k.r(5., 24.), k.n(4), k.r(0.018, 0.04)); let h = h0 * g.r(0.75, 1.25);
    let hue = [0x7a3f52, 0x3f6f73, 0x8a7a3a, 0x54407a, 0xa85a38, 0x4a7a5a, 0x9a9488, 0x2f4a5f][k.n(8)]; let leaf = lerp(hex(hue), r.pal[5], k.r(0., 0.45)); let leaf2 = lerp(mul(leaf, 1.5), r.pal[8], k.r(0., 0.4)); let bark = lerp(hex([0x4a3d3a, 0x8f8577, 0x2f3338, 0x7a4a3a, 0xb0a48f][k.n(5)]), leaf, 0.15);
    let tile = *k.pick(&[Broad, Small, Needle, Fine, Fern, Heath, Big, Strand]); let (arms, sweep, coil, tiers) = (3 + k.n(6), k.r(-0.5, 0.9), k.r(0.6, 2.4), 2 + k.n(5)); let rad = h * stem;
    let tuft = |l: &mut L, g: &mut Rng, p: V3, size: f32, n: usize| for _ in 0..n { let o = any(g); let q = add(p, mul(o, size * 0.55 * g.f().sqrt())); l.mid = p; l.squash = 1.; l.c = mul(lerp(leaf, leaf2, g.f().powi(2)), g.r(0.75, 1.15)); let a = any(g); let b = norm(cross(a, any(g))); let z = size * g.r(0.4, 0.62); l.card(q, mul(a, z), mul(b, z), tile, 0.3); };
    let cap = |l: &mut L, g: &mut Rng, p: V3, w: f32| { let n = 11; for i in 0..n { let a = i as f32 / n as f32 * TAU + g.r(-0.1, 0.1); let d = [a.cos(), -0.22, a.sin()]; let side = [-a.sin(), 0., a.cos()]; l.mid = add(p, [0., -w * 0.7, 0.]); l.squash = 1.6; l.c = mul(lerp(leaf, leaf2, 0.2 + 0.5 * (i % 2) as f32), g.r(0.85, 1.1)); l.card(add(p, mul(d, w * 0.5)), mul(side, w * 0.34), mul(d, w * 0.54), Frond, 0.25); } }; // an umbrella
    let mut ends: Vec<(V3, f32)> = vec![];
    match habit {
        0 => { let turn = g.r(0., TAU); let p: Vec<V3> = (0..=16).map(|i| { let t = i as f32 / 16.; let a = turn + t * coil * TAU; let q = h * 0.13 * (1. - t * 0.5) * t.sqrt(); [a.cos() * q, h * t - if i == 0 { 0.8 } else { 0. }, a.sin() * q] }).collect(); let w: Vec<f32> = (0..=16).map(|i| rad * (1.3 - i as f32 / 15.)).collect(); l.tube(&p, &w, 9, bark, 0.1); for i in 5..=16 { if i % 2 == 0 || crown == 0 { ends.push((p[i], h * 0.1 * (1.6 - i as f32 / 16.))); } } } // a corkscrew
        1 => { for i in 0..arms { let a = i as f32 / arms as f32 * TAU + g.r(-0.2, 0.2); let t = g.r(0.7, 1.); let f = |u: f32| { let q = h * 0.34 * u.powf(1.6 + sweep); [a.cos() * q, h * t * u - if u == 0. { 0.6 } else { 0. }, a.sin() * q] }; let p: Vec<V3> = (0..=8).map(|k| f(k as f32 / 8.)).collect(); let w: Vec<f32> = (0..=8).map(|k| rad * (1. - 0.09 * k as f32)).collect(); l.tube(&p, &w, 7, bark, 0.15); ends.push((p[8], h * 0.17)); } } // many stems from one root
        2 => { l.tube(&[[0., -0.8, 0.], [0., h * 0.5, 0.], [0., h, 0.]], &[rad * 1.3, rad, rad * 0.5], 9, bark, 0.1); for i in 0..tiers { let t = 0.3 + 0.7 * (i as f32 + 0.6) / tiers as f32; cap(l, g, [0., h * t, 0.], h * 0.26 * (1.25 - 0.75 * t)); } } // parasols, one above another
        3 => { l.tube(&[[0., -0.8, 0.], [0., h * 0.25, 0.], [0., h * 0.55, 0.], [0., h * 0.8, 0.], [0., h * 0.96, 0.]], &[rad * 1.6, rad * 3.4, rad * 4.2, rad * 2.2, rad * 0.5], 12, bark, 0.03); for i in 0..arms + 3 { let a = i as f32 * 2.4; ends.push(([a.cos() * h * 0.09, h * g.r(0.92, 1.02), a.sin() * h * 0.09], h * 0.14)); } } // a bottle
        4 => { let mut tips = vec![([0., -0.6, 0.], [0f32, 1., 0.], h * 0.36, rad * 1.4)]; for d in 0..4 { let mut next = vec![]; for (p, dir, len, w) in tips { let e = add(p, mul(dir, len)); l.tube(&[p, e], &[w, w * 0.72], if d < 2 { 7 } else { 5 }, bark, 0.15); if d == 3 { ends.push((e, h * 0.085)); continue; } let a0 = g.r(0., TAU); for s in 0..2 + (d == 0) as usize { let a = a0 + s as f32 * TAU / if d == 0 { 3. } else { 2. }; next.push((e, norm(add(mul(dir, 1.1), [a.cos() * 0.8, 0.1 * sweep, a.sin() * 0.8])), len * g.r(0.58, 0.74), w * 0.68)); } } tips = next; } } // coral, forking
        _ => { let top = [0., h * 0.86, 0.]; l.tube(&[[0., -0.8, 0.], [0., h * 0.45, 0.], top], &[rad * 1.2, rad * 0.9, rad * 0.7], 8, bark, 0.1); for i in 0..arms + 2 { let a = i as f32 / (arms + 2) as f32 * TAU; let q = |d: f32, y: f32| [a.cos() * h * d, h * y, a.sin() * h * d]; let p = [top, q(0.12, 0.97), q(0.25, 0.94), q(0.33, 0.78), q(0.35, g.r(0.4, 0.62))]; l.tube(&p, &[rad * 0.5, rad * 0.4, rad * 0.3, rad * 0.2, rad * 0.1], 5, bark, 0.4); ends.push((p[4], h * 0.1)); ends.push((p[2], h * 0.07)); } } // a fountain, weeping
    }
    for (p, s) in ends { match crown { 0 | 1 => tuft(l, g, p, s * 1.5, 12), 2 => cap(l, g, p, s * 1.5), _ => { let n = 7; for i in 0..n { let a = i as f32 / n as f32 * TAU; l.tube(&[add(p, [0., s * 0.5, 0.]), add(p, [a.cos() * s * 0.5, s * 0.1, a.sin() * s * 0.5]), add(p, [0., -s * 0.55, 0.])], &[s * 0.05, s * 0.24, s * 0.05], 5, if i % 2 == 0 { leaf } else { leaf2 }, 0.3); } } } } // leaves, parasols, or fruit like lanterns
}

fn shrub(r: &Region, g: &mut Rng, l: &mut L) {
    let wild = |g: &mut Rng| lerp(r.pal[5], r.pal[6], g.f());
    let kind = if r.form == 9 { 2 } else if r.m < 0.28 { 3 } else if r.form == 7 { 4 } else if r.m > 0.65 { *g.pick(&[1, 1, 0]) } else { *g.pick(&[0, 0, 1, 2]) };
    match kind {
        0 | 3 => { let h = if kind == 3 { g.r(0.5, 0.9) } else { g.r(0.8, 1.6) }; let t = if kind == 3 { Fine } else { *g.pick(&[Broad, Small]) }; let dry = lerp(hex(0x8a8355), hex(0x6f7a4a), g.f()); l.mid = [0., h * 0.2, 0.]; for i in 0..5 { let a = i as f32 * 1.3; l.tube(&[[0., -0.1, 0.], [a.cos() * h * 0.5, h * 0.7, a.sin() * h * 0.5]], &[0.03, 0.01], 4, hex(0x5a4838), 0.2); } for _ in 0..34 { let o = any(g); let p = [o[0] * h * 0.75, h * 0.5 + o[1] * h * 0.42, o[2] * h * 0.75]; l.c = mul(if kind == 3 { dry } else { wild(g) }, 0.6 + 0.5 * (p[1] / h)); let a = any(g); let b = norm(cross(a, any(g))); let z = h * g.r(0.24, 0.36); l.card(p, mul(a, z), mul(b, z), t, 0.5); } }
        1 => { l.c = hex(0x4d6f2c); l.mid = [0., -0.6, 0.]; for i in 0..11 { let a = i as f32 * 2.4; let s = g.r(0.6, 1.05); let d = [a.cos(), 0., a.sin()]; let side = [-a.sin() * s * 0.24, 0., a.cos() * s * 0.24]; l.c = mul(hex(0x4d6f2c), g.r(0.8, 1.25)); l.card(add(mul(d, s * 0.45), [0., s * 0.42, 0.]), side, add(mul(d, s * 0.46), [0., s * 0.3, 0.]), Fern, 0.7); } }
        2 => { let c = if r.season == 2 { hex(0x7a4a5c) } else { hex(0x8a5a86) }; l.mid = [0., -0.5, 0.]; for i in 0..14 { let a = i as f32 * 2.4; let d = 0.13 * (i as f32).sqrt() * 1.6; let b = g.r(0., TAU); let s = g.r(0.28, 0.42); l.c = lerp(c, hex(0x6a5a3a), g.f() * 0.5); l.card([a.cos() * d, s * 0.85, a.sin() * d], [b.cos() * s, 0., b.sin() * s], [g.r(-0.1, 0.1), s, g.r(-0.1, 0.1)], Heath, 0.25); } }
        _ => { l.mid = [0., -2., 0.]; for i in 0..7 { let a = g.r(0., TAU); let s = g.r(0.8, 1.2); let d = 0.35 * (i as f32).sqrt(); l.c = lerp(hex(0x6f7a3c), hex(0x9a8a4c), g.f()); l.card([(i as f32 * 2.4).cos() * d, s * 0.95, (i as f32 * 2.4).sin() * d], [a.cos() * 0.55, 0., a.sin() * 0.55], [0., s, 0.], Reed, 0.9); } }
    }
}
fn herb(r: &Region, g: &mut Rng, l: &mut L) {
    let dry = r.m < 0.3; let t = if dry { Tuft } else if r.season == 2 { *g.pick(&[Tuft, Fern, Heath]) } else { *g.pick(&[Daisy, Spike, Daisy, Tall]) };
    l.mid = [0., -1.5, 0.]; let c = if dry { hex(0xb8a06a) } else if matches!(t, Tuft | Fern) { r.pal[6] } else { r.pal[8] };
    for i in 0..if dry { 4 } else { 6 } { let a = g.r(0., TAU); let s = g.r(0.24, 0.4) * if matches!(t, Spike | Tall) { 1.35 } else { 1. }; let d = 0.24 * (i as f32).sqrt(); l.c = mul(c, g.r(0.85, 1.15)); l.card([(i as f32 * 2.4).cos() * d, s * 0.93, (i as f32 * 2.4).sin() * d], [a.cos() * s, 0., a.sin() * s], [0., s, 0.], t, 0.7); }
}
fn rock(r: &Region, g: &mut Rng, l: &mut L) {
    let c = r.pal[3]; let seed = g.u(); let sharp = matches!(r.form, 1 | 8 | 11); let slab = matches!(r.form, 2 | 5 | 10);
    let cuts: Vec<(V3, f32)> = (0..if sharp { 13 } else { 8 }).map(|_| { let n = any(g); (n, g.r(0.55, 0.86)) }).collect(); let n = 18; let m = 11;
    let pt = |i: usize, j: usize| -> V3 { let (a, b) = (i as f32 / m as f32 * std::f32::consts::PI, (j % n) as f32 / n as f32 * TAU); let mut p = [a.sin() * b.cos(), a.cos(), a.sin() * b.sin()];
        for (q, d) in &cuts { let k = p[0] * q[0] + p[1] * q[1] + p[2] * q[2] - d; if k > 0. { p = sub(p, mul(*q, k * if sharp { 1. } else { 0.82 })); } } // knock the corners off
        let w = 1. + 0.09 * noise(seed, p[0] as f64 * 2.6 + 9., (p[1] * 2.6 + p[2] * 3.1) as f64); [p[0] * w, p[1] * w * if slab { 0.5 } else { 0.78 }, p[2] * w * 0.88] };
    let mut tri = |a: V3, b: V3, d: V3| { let q = norm(cross(sub(b, a), sub(d, a))); let q = if q[0] * a[0] + q[1] * a[1] + q[2] * a[2] < 0. { mul(q, -1.) } else { q }; for p in [a, b, d] { let nn = norm(add(mul(q, 1.4), norm(p))); l.put(p, nn, -1., 0., c, 0.); } };
    for i in 0..m { for j in 0..n { let (a, b, d, e) = (pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)); if i > 0 { tri(a, b, d); } if i < m - 1 { tri(a, d, e); } } }
}
