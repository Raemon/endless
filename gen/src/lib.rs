//! The generator. Everything in the world comes from here as plain buffers; the page only draws it.
pub mod creatures; pub mod fauna; pub mod flora; pub mod mesh; pub mod monument; pub mod noise; pub mod riddle; pub mod sites; pub mod tex; pub mod words; pub mod world;
use mesh::{lerp, norm};
use noise::*;
use std::fmt::Write;
use world::*;

pub struct State { w: World, f: [Vec<f32>; 4], idx: [Vec<u32>; 2], b: Vec<u8>, txt: String }
static mut S: Option<State> = None;
#[allow(static_mut_refs)]
fn st() -> &'static mut State { unsafe { S.as_mut().expect("init first") } } // one thread per instance

#[no_mangle] pub extern "C" fn init(seed: u32) { unsafe { S = Some(State { w: World::new(seed), f: Default::default(), idx: Default::default(), b: vec![], txt: String::new() }) } }
#[no_mangle] pub extern "C" fn fptr(i: usize) -> *const f32 { st().f[i].as_ptr() }
#[no_mangle] pub extern "C" fn flen(i: usize) -> usize { st().f[i].len() }
#[no_mangle] pub extern "C" fn iptr(i: usize) -> *const u32 { st().idx[i].as_ptr() }
#[no_mangle] pub extern "C" fn ilen(i: usize) -> usize { st().idx[i].len() }
#[no_mangle] pub extern "C" fn bptr() -> *const u8 { st().b.as_ptr() }
#[no_mangle] pub extern "C" fn blen() -> usize { st().b.len() }
#[no_mangle] pub extern "C" fn tptr() -> *const u8 { st().txt.as_ptr() }
#[no_mangle] pub extern "C" fn tlen() -> usize { st().txt.len() }
#[no_mangle] pub extern "C" fn height(x: f64, z: f64) -> f32 { st().w.height(x, z) }
/// Height with coarse detail only: quick, for looking far ahead.
#[no_mangle] pub extern "C" fn rough(x: f64, z: f64) -> f32 { st().w.point(x, z, 60.).h }
/// Where the water's surface is, or -999 on dry land.
#[no_mangle] pub extern "C" fn water(x: f64, z: f64) -> f32 { let p = st().w.point(x, z, 0.); if p.h < p.level && p.pan < 0.5 { p.level } else { -999. } }
/// What a spot is like, for weather and animals: height, water level, metres to water, flow x, flow z, temperature, woods, slope.
#[no_mangle] pub extern "C" fn spot(x: f64, z: f64) {
    let s = st(); let p = s.w.point(x, z, 20.); let (a, b) = (s.w.point(x + 4., z, 20.).h - p.h, s.w.point(x, z + 4., 20.).h - p.h); let sl = a.hypot(b) / 4.; let w = s.w.woods(x, z, &p, 1. / (1. + sl * sl).sqrt());
    s.f[1] = vec![p.h, p.level, p.bank, p.flow[0], p.flow[1], p.temp, w, sl, -a / 4., -b / 4.];
}

/// A square of ground, `size` metres across with `n` cells a side, hung with skirts to hide seams. `lod` 0 is the closest.
/// Floats: 0 positions, 1 normals, 2 water as x y z depth flowx flowz, 3 plants as x y z turn scale slot region_i region_j.
/// Bytes, 16 to a vertex: grass colour and bare, rock colour and sand, snow, leaf litter, wet, strata, then the colour of loose ground. Colours are square-rooted.
#[no_mangle] pub extern "C" fn chunk(cx: i32, cz: i32, size: f64, n: usize, lod: u32) {
    let s = st();
    let (x0, z0) = (cx as f64 * size, cz as f64 * size);
    let step = size / n as f64;
    let m = n + 3; // one extra row on each side, for normals
    let mut ps = Vec::with_capacity(m * m);
    for a in 0..m { for b in 0..m { ps.push(s.w.point(x0 + (a as f64 - 1.) * step, z0 + (b as f64 - 1.) * step, step as f32 * 1.6)); } }
    for f in &mut s.f { f.clear(); } for i in &mut s.idx { i.clear(); } s.b.clear();
    let at = |a: usize, b: usize| (a + 1) * m + b + 1;
    let mut slopes = vec![0f32; (n + 1) * (n + 1)];
    for a in 0..=n { for b in 0..=n {
        let k = at(a, b);
        let nr = norm([ps[k - m].h - ps[k + m].h, 2. * step as f32, ps[k - 1].h - ps[k + 1].h]);
        let (x, z) = (a as f64 * step, b as f64 * step);
        let c = s.w.surface(x0 + x, z0 + z, &ps[k], nr[1]);
        slopes[a * (n + 1) + b] = nr[1];
        s.f[0].extend_from_slice(&[x as f32, ps[k].h, z as f32]); s.f[1].extend_from_slice(&nr);
        let q = |v: f32| (v.clamp(0., 1.).sqrt() * 255.) as u8; let l = |v: f32| (v.clamp(0., 1.) * 255.) as u8;
        s.b.extend_from_slice(&[q(c.grass[0]), q(c.grass[1]), q(c.grass[2]), l(c.bare), q(c.rock[0]), q(c.rock[1]), q(c.rock[2]), l(c.sand), l(c.snow), l(c.floor), l(c.wet), l(c.strata), q(c.loose[0]), q(c.loose[1]), q(c.loose[2]), 255]);
    } }
    let w = (n + 1) as u32;
    for a in 0..n as u32 { for b in 0..n as u32 { let p = a * w + b; s.idx[0].extend_from_slice(&[p, p + 1, p + w, p + 1, p + w + 1, p + w]); } }
    let edge: Vec<u32> = (0..n as u32).map(|b| b).chain((0..n as u32).map(|a| a * w + w - 1)).chain((1..w).rev().map(|b| n as u32 * w + b)).chain((1..w).rev().map(|a| a * w)).collect();
    let base = (s.f[0].len() / 3) as u32;
    for &k in &edge { let k = k as usize; let p = [s.f[0][k * 3], s.f[0][k * 3 + 1] - 1. - 1.5 * step as f32, s.f[0][k * 3 + 2]]; s.f[0].extend_from_slice(&p); let v = [s.f[1][k * 3], s.f[1][k * 3 + 1], s.f[1][k * 3 + 2]]; s.f[1].extend_from_slice(&v); let c = s.b[k * 16..k * 16 + 16].to_vec(); s.b.extend_from_slice(&c); }
    let l = edge.len() as u32;
    for k in 0..l { let k2 = (k + 1) % l; let (a, b, c, d) = (edge[k as usize], edge[k2 as usize], base + k, base + k2); s.idx[0].extend_from_slice(&[a, b, c, b, d, c]); }

    // Water, only where there is some
    let mut id = vec![u32::MAX; (n + 1) * (n + 1)];
    for a in 0..n { for b in 0..n {
        let q = [(a, b), (a, b + 1), (a + 1, b), (a + 1, b + 1)];
        if !q.iter().any(|&(i, j)| { let p = &ps[at(i, j)]; p.h < p.level && p.pan < 0.5 }) { continue; }
        let v = q.map(|(i, j)| { let k = i * (n + 1) + j; if id[k] == u32::MAX { let p = &ps[at(i, j)]; id[k] = (s.f[2].len() / 6) as u32; let y = if p.level <= 0. && p.bank < step as f32 * 2. + 2. && p.rim > 0. { p.rim } else { p.level }; s.f[2].extend_from_slice(&[(i as f64 * step) as f32, y, (j as f64 * step) as f32, y - p.h, p.flow[0] * smooth(8., 0., p.bank), p.flow[1] * smooth(8., 0., p.bank)]); } id[k] });
        s.idx[1].extend_from_slice(&[v[0], v[1], v[2], v[1], v[3], v[2]]);
    } }

    // Plants. Every level of detail uses the same lattice of chances, so a wood keeps its shape as you walk up to it.
    let ground = |x: f64, z: f64| -> (f32, f32) { let (u, v) = ((x / step).clamp(0., n as f64 - 0.001), (z / step).clamp(0., n as f64 - 0.001)); let (a, b) = (u as usize, v as usize); let (u, v) = ((u - a as f64) as f32, (v - b as f64) as f32); let h = |a, b| ps[at(a, b)].h; let y = if u + v < 1. { h(a, b) + u * (h(a + 1, b) - h(a, b)) + v * (h(a, b + 1) - h(a, b)) } else { h(a + 1, b + 1) + (1. - u) * (h(a, b + 1) - h(a + 1, b + 1)) + (1. - v) * (h(a + 1, b) - h(a + 1, b + 1)) }; (y, slopes[a * (n + 1) + b]) };
    let keep = [1., 1., 0.42, 0.11, 0.028, 0., 0., 0.][lod.min(7) as usize]; let big = [1., 1., 1.12, 1.35, 1.6, 1., 1., 1.][lod.min(7) as usize];
    for (gap, kind) in [(5.0f64, 0u32), (2.4, 1)] {
        if keep == 0. || (kind == 1 && lod > 0) { continue; }
        let k = (size / gap) as i32; let gap = size / k as f64; let (i0, j0) = (cx.wrapping_mul(k), cz.wrapping_mul(k));
        for a in 0..k { for b in 0..k {
            let mut g = Rng::new(hash(s.w.seed ^ 5, i0.wrapping_add(a), j0.wrapping_add(b), 71 + kind));
            if g.f() > keep { continue; }
            let (x, z) = ((a as f64 + g.f() as f64) * gap, (b as f64 + g.f() as f64) * gap); let (wx, wz) = (x0 + x, z0 + z);
            let (y, ny) = ground(x, z); let pick = g.f(); let roll = g.f();
            let p = s.w.point(wx, wz, if lod > 0 { 40. } else { 6. });
            if p.edge < if kind == 0 { 3. } else { 0.5 } { continue; }
            let woods = s.w.woods(wx, wz, &p, ny); let mut t = g.f(); let mut r = &p.g.w[0].0; for (q, w) in &p.g.w { r = q; t -= w; if t <= 0. { break; } }
            let (cell, ff, form, m, feature) = (r.cell, r.grass, r.form, r.m, r.feature);
            let above = p.h - p.level; let slot;
            if kind == 0 { if roll > woods * 0.62 { continue; } slot = if pick < 0.55 { 0 } else if pick < 0.88 { 1 } else { 2 }; }
            else {
                let bed = noise(s.w.seed ^ 63, wx / 26., wz / 26.);
                let shrub = 0.05 * ff + 0.16 * woods * smooth(0.95, 0.5, woods) + if form == 9 { 0.3 * smooth(-0.2, 0.3, bed) } else { 0. } + if form == 7 { 0.5 * smooth(1.2, 0.1, above.abs()) } else { 0. } + if m < 0.28 { 0.05 } else { 0. };
                let herb = 0.3 * ff * smooth(0.05, 0.42, bed) * (1. - woods * 0.8) + 0.02;
                let stone = 0.012 + 0.09 * smooth(0.93, 0.76, ny) + 0.05 * smooth(9., 0., p.bank) + if form == 9 || form == 8 { 0.02 } else { 0. };
                if roll < stone { slot = 5; } else if roll < stone + shrub { slot = 3; } else if roll < stone + shrub + herb { slot = 4; } else { continue; }
                if slot != 5 && (ny < 0.8 || (above < 0.35 && !(form == 7 && slot == 3 && above > -0.7)) || p.temp < 0.16) { continue; }
                if slot == 5 && above < -1.2 { continue; }
            }
            if slot != 4 && p.edge < 60. && s.w.path(wx, wz) < 2.6 { continue; }
            let mut sc = match slot { 0..=2 => g.r(0.62, 1.2) * mix(0.6, 1., smooth(0.14, 0.3, p.temp)) * big, 3 => g.r(0.7, 1.35), 4 => g.r(0.7, 1.3), _ => { let q = g.f(); 0.18 + 0.5 * q + 2.4 * q.powi(9) } };
            let mut lift = 0.; if slot == 5 { lift = -0.22 * sc; if feature == 2 && sc > 0.55 && g.yes(0.6) { sc *= 1.8; lift = g.r(2., 16.); } } // hanging stones
            s.f[3].extend_from_slice(&[x as f32, y + lift, z as f32, g.r(0., 6.283), sc, slot as f32, cell.0 as f32, cell.1 as f32]);
        } }
    }
}

/// Close-up ground around the walker for grass: buffer 0 is height and thickness, buffer 1 is colour, as RGBA texels.
#[no_mangle] pub extern "C" fn patch(x0: f64, z0: f64, step: f64, n: usize) {
    let s = st();
    let m = n + 1;
    let mut hs = Vec::with_capacity(m * m);
    for b in 0..m { for a in 0..m { hs.push(s.w.point(x0 + a as f64 * step, z0 + b as f64 * step, 3.2)); } }
    s.f[0].clear(); s.f[1].clear();
    for b in 0..n { for a in 0..n {
        let k = b * m + a; let p = &hs[k];
        let (dx, dz) = (hs[k + 1].h - p.h, hs[k + m].h - p.h);
        let ny = 1. / (1. + (dx * dx + dz * dz) / (step * step) as f32).sqrt();
        let c = s.w.surface(x0 + a as f64 * step, z0 + b as f64 * step, p, ny);
        let tall = 0.6 + 0.55 * smooth(30., 3., p.bank) + 0.5 * noise(s.w.seed ^ 64, (x0 + a as f64 * step) / 31., (z0 + b as f64 * step) / 31.);
        let (nx, nz) = (-dx * ny / step as f32, -dz * ny / step as f32);
        s.f[0].extend_from_slice(&[p.h, c.turf, nx, nz]); s.f[1].extend_from_slice(&[c.grass[0], c.grass[1], c.grass[2], tall]);
    } }
}

/// The mood of a place: blended colours plus the ruling province's name and climate.
#[no_mangle] pub extern "C" fn mood(x: f64, z: f64) {
    let s = st();
    let g = s.w.ground(x, z);
    let r = &g.w[0].0; let (t, m) = g.w.iter().fold((0., 0.), |a, (r, w)| (a.0 + r.t * w, a.1 + r.m * w));
    s.txt = format!("{{\"id\":\"{},{}\",\"w\":{},\"name\":\"{}\",\"form\":{},\"t\":{t},\"m\":{m},\"season\":{},\"feature\":{},\"seed\":{},\"pal\":[", r.cell.0, r.cell.1, g.w[0].1, words::region(r), r.form, r.season, r.feature, r.seed % 100000);
    for k in 0..13 { let c = World::blend(&g, k); let _ = write!(s.txt, "{}[{},{},{}]", if k > 0 { "," } else { "" }, c[0], c[1], c[2]); }
    s.txt += "]}";
}

#[no_mangle] pub extern "C" fn species(i: i32, j: i32, slot: usize) { let s = st(); let r = s.w.region(i, j); s.f[0] = flora::species(&r, slot); s.f[1] = vec![flora::radius(&r, slot)]; }
#[no_mangle] pub extern "C" fn texture(layer: usize) { st().b = tex::bake(layer); }
#[no_mangle] pub extern "C" fn site(i: i32, j: i32) { let s = st(); let mut v = vec![]; s.txt = sites::build(&mut s.w, i, j, &mut v); s.f[0] = v; }
/// Parts of an animal in buffers 0 to 3; see creatures.rs for which is which.
#[no_mangle] pub extern "C" fn creature(kind: usize, seed: u32, i: i32, j: i32) { let s = st(); let r = s.w.region(i, j); s.f = creatures::build(kind, seed, &r).map(|m| m.v); }
/// The animals of a province: parts in the buffers, manners in the text. Role 0 grazes, 1 hunts.
#[no_mangle] pub extern "C" fn fauna(i: i32, j: i32, role: usize) { let s = st(); let r = s.w.region(i, j); let b = fauna::build(&r, role); s.f = b.parts.map(|m| m.v); s.txt = b.json; }
#[no_mangle] pub extern "C" fn errand(i: i32, j: i32, seed: u32, turn: usize) { let s = st(); s.txt = words::errand(&mut s.w, i, j, seed, turn).unwrap_or("null".into()); }
#[no_mangle] pub extern "C" fn site_kind(i: i32, j: i32) -> u32 { st().w.site(i, j).kind as u32 }
#[no_mangle] pub extern "C" fn letter(seed: u32) { st().txt = words::letter(&mut Rng::new(seed)); }
/// A single gift, for hands and for things that fall out of the sky.
#[no_mangle] pub extern "C" fn gift(id: usize) { let mut m = mesh::Mesh::new(); sites::gift(&mut m, id, lerp(mesh::hex(0xff6f59), [1.; 3], 0.)); st().f[0] = m.v; }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn riddles_have_one_answer() { for s in 0..5000 { let r = riddle::make(&mut Rng::new(s)); assert_eq!(riddle::solve(&r.says, r.truths), vec![r.way]); } }
    #[test] fn sites_build_everywhere() {
        let mut kinds = std::collections::BTreeMap::new(); let mut steep = 0f32;
        for seed in 0..4 { let mut w = World::new(seed); for i in -8..8 { for j in -8..8 { let mut v = vec![]; let t = sites::build(&mut w, i, j, &mut v); assert_eq!(v.len() % 21, 0); assert!(v.iter().all(|x| x.is_finite()), "{t}"); assert!(!t.contains("NaN") && !t.contains("inf,")); let s = w.site(i, j); let p = w.point(s.x, s.z, 0.); if s.kind != Kind::Empty { assert!(p.h > p.level, "under water: {t:.90}"); steep = steep.max((p.h - w.height(s.x + s.r as f64, s.z)).abs()); } let e: &mut (usize, usize) = kinds.entry(format!("{:?}", s.kind)).or_default(); e.0 += 1; e.1 = e.1.max(v.len() / 21); } } }
        println!("kind: (count, most triangles) {kinds:?}; worst drop across a site {steep}");
    }
    #[test] fn far_from_home_still_works_and_repeats_exactly() {
        for x in [0., 1e5, -3e7, 1.5e9] { let (mut a, mut b) = (World::new(9), World::new(9)); let _ = b.height(5., 5.); for k in 0..200 { let (p, q) = (x + k as f64 * 7.3, k as f64 * 11.1); let h = a.height(p, q); assert!(h.is_finite() && h.abs() < 900.); assert_eq!(h, b.height(p, q)); } }
    }
    /// Follow every river point for a kilometre: the surface must never rise downstream.
    #[test] fn rivers_run_downhill() {
        let mut w = World::new(4); let (mut n, mut up) = (0, 0);
        for i in 0..160 { for j in 0..160 { let (x, z) = (i as f64 * 25., j as f64 * 25.); let p = w.point(x, z, 0.); if p.bank < -0.5 && p.flow != [0., 0.] && p.level > 0.5 && p.edge > 60. { let q = w.point(x + p.flow[0] as f64 * 6., z + p.flow[1] as f64 * 6., 0.); if q.bank < 2. { n += 1; up += (q.level > p.level + 0.12) as i32; } } } }
        println!("{up} of {n} river points rise downstream"); assert!(n > 40 && up * 25 < n);
    }
    /// Lakes lie flat. Measured well inside standing water, over two metres.
    #[test] fn lakes_are_level() { let (mut n, mut bad, mut worst) = (0, 0, 0f32); for seed in [4, 7] { let mut w = World::new(seed); for i in 0..200 { for j in 0..200 { let (x, z) = (i as f64 * 22. - 2200., j as f64 * 22. - 2200.); let p = w.point(x, z, 0.); if p.bank < -9. && p.flow == [0., 0.] && p.pan < 0.5 && p.h < p.level && p.edge > 60. { let q = w.point(x + 2., z, 0.); if q.bank < -9. { n += 1; let d = (q.level - p.level).abs(); worst = worst.max(d); bad += (d > 0.05) as i32; } } } } } println!("{n} lake points, {bad} tilted, worst {worst} m in 2 m"); assert!(n > 80 && bad * 50 < n); }
    /// No water outside its banks: anywhere under a surface is either sea or within a stride of a shore.
    #[test] fn water_keeps_to_its_banks() { let mut w = World::new(7); let mut n = 0; for i in 0..150 { for j in 0..150 { let p = w.point(i as f64 * 20. - 1500., j as f64 * 20. - 1500., 0.); if p.h < p.level { n += 1; assert!(p.bank < 2.3 || p.level <= 0.01, "stray water: level {} bank {}", p.level, p.bank); } } } println!("{n} wet points"); }
    /// Cliffs are fine; tears are not. A tear stays as tall when you look closer.
    #[test] fn ground_is_continuous() { let mut w = World::new(4); let (mut steep, mut torn) = (0, 0); for k in 0..60000 { let x = k as f64 * 0.25; let (a, b) = (w.height(x, 40.), w.height(x + 0.25, 40.)); if (a - b).abs() > 1.5 { steep += 1; let (mut l, mut r) = (x, x + 0.25); for _ in 0..8 { let m = (l + r) / 2.; let h = w.height(m, 40.); if (h - w.height(l, 40.)).abs() > (h - w.height(r, 40.)).abs() { r = m } else { l = m } } if (w.height(l, 40.) - w.height(r, 40.)).abs() > 0.5 { torn += 1; println!("tear at {x}: {}", a - b); } } } println!("{steep} cliff steps, {torn} tears in 15 km"); assert!(torn == 0 && steep < 100); }
    #[test] fn plants_and_animals() { let mut w = World::new(5); let mut most = 0; let mut set = std::collections::HashSet::new(); for i in -9..9 { for j in -9..9 { let r = w.region(i, j); for s in 0..6 { let v = flora::species(&r, s); assert!(v.len() % 36 == 0 && !v.is_empty() && v.iter().all(|x| x.is_finite())); most = most.max(v.len() / 36); } for role in 0..2 { let b = fauna::build(&r, role); assert!(b.parts.iter().all(|m| m.v.iter().all(|x| x.is_finite()))); if i == 3 && role == 0 { println!("  {:?} | {}", flora::trees(&r), b.json.split("\"name\":").nth(1).unwrap().split("\",").next().unwrap()); } set.insert(b.json); } } } println!("{} animals; biggest plant {most} triangles", set.len()); }
    #[test] fn names() { let mut w = World::new(5); let v: Vec<String> = (0..16).map(|i| words::region(&w.region(i, 3))).collect(); println!("  {}", v.join(", ")); }
}
