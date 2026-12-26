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
pub enum Tree { Oak, Birch, Spruce, Pine, Cypress, Acacia, Palm, Willow, Giant, Juniper, Cactus, Snag }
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

pub fn trees(r: &Region) -> [Tree; 3] {
    let mut g = Rng::new(hash(r.seed, 1, 0, 51));
    let (t, m) = (r.t, r.m); let mut o: Vec<Tree> = vec![];
    if m < 0.28 { if t > 0.72 { o.extend([Cactus, Juniper, Acacia]); } o.extend([Juniper, Snag]); }
    else { if t > 0.68 && m > 0.68 { o.extend([Giant, Palm, Giant]); } if t > 0.68 && m <= 0.68 { o.extend([Acacia, Pine, Cypress]); } if t <= 0.72 && t > 0.44 { o.extend([Oak, Oak, Birch, Pine]); if m > 0.75 { o.push(Willow); } } if t <= 0.52 { o.extend([Spruce, Pine, Birch]); if t < 0.45 { o.extend([Spruce, Spruce]); } } if r.form == 7 { o.extend([Willow, Willow]); } }
    g.shuffle(&mut o); let a = o[0]; let b = *o.iter().find(|q| **q != a).unwrap_or(&a);
    [a, b, if r.feature == 4 { Snag } else { *g.pick(&o) }]
}
pub fn radius(r: &Region, slot: usize) -> f32 { if slot > 2 { 0.55 } else { match trees(r)[slot] { Giant => 0.75, Oak | Willow => 0.42, Spruce | Pine | Palm | Cactus => 0.27, _ => 0.2 } } }

/// Slots: 0 to 2 trees, 3 shrubs, 4 herbs, 5 rock.
pub fn species(r: &Region, slot: usize) -> Vec<f32> {
    let mut g = Rng::new(hash(r.seed, slot as i32, 0, 53));
    let mut l = L { v: vec![], c: r.pal[5], mid: [0., 1., 0.], squash: 1. };
    match slot { 0..=2 => tree(r, trees(r)[slot], &mut g, &mut l), 3 => shrub(r, &mut g, &mut l), 4 => herb(r, &mut g, &mut l), _ => rock(r, &mut g, &mut l) }
    l.v
}

fn tree(r: &Region, k: Tree, g: &mut Rng, l: &mut L) {
    let (f1, f2) = (r.pal[5], r.pal[6]);
    let evergreen = matches!(k, Spruce | Pine | Cypress | Juniper | Palm | Giant | Cactus | Acacia);
    let green = lerp(hex(0x4a5f38), hex(0x6d7d45), g.f()); let blue = lerp(hex(0x46553a), hex(0x64724a), g.f());
    let base = if evergreen { if matches!(k, Spruce | Pine) { blue } else { green } } else { f1 }; let alt = if evergreen { mul(green, 1.25) } else { f2 };
    let bark = match k { Birch => hex(0xd9d3c6), Pine => hex(0x8a5a3c), Snag => hex(0x9a9186), Palm => hex(0x8b7355), Giant => hex(0x8d8272), _ => mul(hex(0x5e4a3a), g.r(0.8, 1.2)) };
    let h = match k { Oak => g.r(9., 15.), Birch => g.r(9., 14.), Spruce => g.r(13., 22.), Pine => g.r(13., 21.), Cypress => g.r(9., 15.), Acacia => g.r(6., 9.), Palm => g.r(8., 13.), Willow => g.r(8., 12.), Giant => g.r(22., 32.), Juniper => g.r(2.5, 4.5), Cactus => g.r(3.5, 6.), Snag => g.r(6., 12.) } * if r.feature == 1 { 1.7 } else { 1. };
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
