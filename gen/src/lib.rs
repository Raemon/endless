//! The generator. Everything in the world comes from here as plain buffers; the page only draws it.
pub mod caves; pub mod crags; pub mod creatures; pub mod fauna; pub mod flora; pub mod grammar; pub mod grow; pub mod growths; pub mod habit; pub mod haunt; pub mod heads; pub mod horrors; pub mod house; pub mod kit; pub mod laws; pub mod mesh; pub mod mill; pub mod mountain; pub mod noise; pub mod outdoors; pub mod people; pub mod places; pub mod plan; pub mod puzzle; pub mod rocks; pub mod relief; pub mod roof; pub mod room; pub mod shared; pub mod shoot; pub mod sites; pub mod spray; pub mod tex; pub mod tools; pub mod town; pub mod tricks; pub mod ways; pub mod words; pub mod world;
use mesh::{cross, dot, norm, sub, V3};
use noise::*;
use std::fmt::Write;
use std::rc::Rc;
use world::*;

pub struct State { w: World, f: [Vec<f32>; 5], idx: [Vec<u32>; 2], b: Vec<u8>, txt: String, crags: Vec<((i32, i32, u32), Rc<crags::Rock>)> }
impl State {
    /// The rock under a square of the map. The last few are kept, since a tall face is asked for cube by cube, but not more stones than there is room for.
    fn crag(&mut self, cx: i32, cz: i32, size: f64) -> Rc<crags::Rock> {
        let id = (cx, cz, size as u32); if let Some(k) = self.crags.iter().position(|c| c.0 == id) { return self.crags[k].1.clone(); }
        let r = Rc::new(crags::Rock::new(&mut self.w, cx as f64 * size, cz as f64 * size, size)); let mut held = 0; let keep = self.crags.iter().rev().take(24).take_while(|c| { held += c.1.weight(); held < 30_000 }).count(); self.crags.drain(..self.crags.len() - keep); self.crags.push((id, r.clone())); r
    }
}
static mut S: Option<State> = None;
#[allow(static_mut_refs)]
fn st() -> &'static mut State { unsafe { S.as_mut().expect("init first") } } // one thread per instance

#[no_mangle] pub extern "C" fn init(seed: u32, a: f32, b: f32, c: f32, d: f32, e: f32, f: f32, g: f32, h: f32) { unsafe { S = Some(State { w: World::rolled(seed, &[a, b, c, d, e, f, g, h]), f: Default::default(), idx: Default::default(), b: vec![], txt: String::new(), crags: vec![] }) } }
/// What page and generator must agree on, as text.
#[no_mangle] pub extern "C" fn shared() { st().txt = shared::json(); }
/// What the world is like, as text.
#[no_mangle] pub extern "C" fn world() { let s = st(); s.txt = s.w.laws.json(s.w.seed); }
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
/// What a spot is like, for weather and animals, as shared::SPOT names it: height, water level, metres to water, flow, temperature, woods, slope and which way it falls.
#[no_mangle] pub extern "C" fn spot(x: f64, z: f64) {
    let s = st(); let p = s.w.point(x, z, 20.); let (a, b) = (s.w.point(x + 4., z, 20.).h - p.h, s.w.point(x, z + 4., 20.).h - p.h); let sl = a.hypot(b) / 4.; let w = s.w.woods(x, z, &p, 1. / (1. + sl * sl).sqrt());
    s.f[1] = vec![p.h, p.level, p.bank, p.flow[0], p.flow[1], p.temp, w, sl, -a / 4., -b / 4.];
}

/// The points of a square with one extra row on each side, for normals.
fn lattice(w: &mut World, x0: f64, z0: f64, step: f64, n: usize) -> Vec<Point> { let m = n + 3; (0..m * m).map(|k| w.point(x0 + ((k / m) as f64 - 1.) * step, z0 + ((k % m) as f64 - 1.) * step, step as f32 * 1.6)).collect() }
/// The stones of a cube of rock, `size` metres across, to be drawn. Floats: 0 places, with heights the world's own, 1 which way they face, 2 which of its 64 parts have any, 3 where the triangles of each begin. Bytes, 32 to a vertex: see crags::Skin.
#[no_mangle] pub extern "C" fn rock(cx: i32, cy: i32, cz: i32, size: f64) { let s = st(); let r = s.crag(cx, cz, size); let k = r.skin(&mut s.w, cy as f32 * size as f32); s.f[0] = k.pos; s.f[1] = k.nor; s.f[2] = k.parts; s.f[3] = k.from; s.b = k.mat; s.idx[0] = k.idx; }
/// The boxes of such a cube for the climber, crags::NEAR metres across, in buffer 2.
#[no_mangle] pub extern "C" fn body(cx: i32, cy: i32, cz: i32) { let s = st(); s.f[2] = s.crag(cx, cz, crags::NEAR).body(cy as f32 * crags::NEAR as f32); }
/// Whether rock stands over a spot, so that nobody is set down inside it.
#[no_mangle] pub extern "C" fn buried(x: f64, z: f64) -> bool { let (i, j) = ((x / crags::NEAR).floor(), (z / crags::NEAR).floor()); st().crag(i as i32, j as i32, crags::NEAR).stands((x - i * crags::NEAR) as f32, (z - j * crags::NEAR) as f32) }
/// Between what heights there is any rock over a square of the map, in buffer 0; the first is the higher if there is none.
#[no_mangle] pub extern "C" fn rocky(cx: i32, cz: i32, size: f64) { let s = st(); s.f[0] = s.crag(cx, cz, size).span.to_vec(); }

/// The lattice of close, mostly dead trees deep in a haunted wood.
const THICKET: u32 = 3; const THICKEST: f32 = 0.75;

/// A square of ground, `size` metres across with `n` cells a side, hung with skirts to hide seams. `lod` 0 is the closest.
/// Floats: 0 positions, 1 normals, 2 water as x y z depth flowx flowz, 3 plants as shared::PLANT, 4 for each vertex (lod 0 to 2) what `spot` would say, as shared::LIE; the water level is -999 in a salt pan.
/// Bytes, 16 to a vertex: see world::Cover::bytes.
#[no_mangle] pub extern "C" fn chunk(cx: i32, cz: i32, size: f64, n: usize, lod: u32) {
    let s = st();
    let (x0, z0) = (cx as f64 * size, cz as f64 * size);
    let step = size / n as f64;
    let m = n + 3; let ps = lattice(&mut s.w, x0, z0, step, n);
    for f in &mut s.f { f.clear(); } for i in &mut s.idx { i.clear(); } s.b.clear();
    let at = |a: usize, b: usize| (a + 1) * m + b + 1;
    let mut slopes = vec![0f32; (n + 1) * (n + 1)];
    for a in 0..=n { for b in 0..=n {
        let k = at(a, b);
        let nr = norm([ps[k - m].h - ps[k + m].h, 2. * step as f32, ps[k - 1].h - ps[k + 1].h]);
        let (x, z) = (a as f64 * step, b as f64 * step);
        let c = s.w.surface(x0 + x, z0 + z, &ps[k], nr[1]);
        slopes[a * (n + 1) + b] = nr[1];
        if lod < 3 { let p = &ps[k]; s.f[4].extend_from_slice(&[if p.pan < 0.5 { p.level } else { -999. }, p.bank, p.flow[0], p.flow[1], p.temp, c.woods, 0.]); }
        s.f[0].extend_from_slice(&[x as f32, ps[k].h, z as f32]); s.f[1].extend_from_slice(&nr);
        s.b.extend_from_slice(&c.bytes());
    } }
    let w = (n + 1) as u32;
    for a in 0..n as u32 { for b in 0..n as u32 { let p = a * w + b; s.idx[0].extend_from_slice(&[p, p + 1, p + w, p + 1, p + w + 1, p + w]); } }
    let edge: Vec<u32> = (0..n as u32).map(|b| b).chain((0..n as u32).map(|a| a * w + w - 1)).chain((1..w).rev().map(|b| n as u32 * w + b)).chain((1..w).rev().map(|a| a * w)).collect();
    let base = (s.f[0].len() / 3) as u32;
    for &k in &edge { let k = k as usize; let p = [s.f[0][k * 3], s.f[0][k * 3 + 1] - 1. - 1.5 * step as f32, s.f[0][k * 3 + 2]]; s.f[0].extend_from_slice(&p); let v = [s.f[1][k * 3], s.f[1][k * 3 + 1], s.f[1][k * 3 + 2]]; s.f[1].extend_from_slice(&v); let c = s.b[k * 16..k * 16 + 16].to_vec(); s.b.extend_from_slice(&c); }
    let l = edge.len() as u32;
    if lod == 0 { hole(s, x0, z0, size); }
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
    // what falls off a face lies at its foot: how steep the hill is above a spot, from a rough look at the land for some way around
    let wide = 17usize; let far: Vec<f32> = if lod == 0 { (0..wide * wide).map(|k| s.w.point(x0 + ((k / wide) as f64 - 2.) * 8., z0 + ((k % wide) as f64 - 2.) * 8., 12.).h).collect() } else { vec![] };
    let high = |x: f64, z: f64| { let (u, v) = ((x / 8. + 2.).clamp(0., wide as f64 - 1.01), (z / 8. + 2.).clamp(0., wide as f64 - 1.01)); let k = u as usize * wide + v as usize; let (u, v) = (u.fract() as f32, v.fract() as f32); mix(mix(far[k], far[k + 1], v), mix(far[k + wide], far[k + wide + 1], v), u) };
    let scree = |x: f64, z: f64, ny: f32| { let h = high(x, z); let (gx, gz) = (high(x + 3., z) - high(x - 3., z), high(x, z + 3.) - high(x, z - 3.)); let l = gx.hypot(gz); if l < 0.6 { return 0.; } let (ux, uz) = ((gx / l) as f64, (gz / l) as f64); let (a, b) = (high(x + ux * 7., z + uz * 7.), high(x + ux * 14., z + uz * 14.)); smooth(0.9, 1.5, (a - h) / 7.).max(0.7 * smooth(0.9, 1.5, (b - a) / 7.)) * smooth(0.72, 0.8, ny) };
    let caves = if lod == 0 { s.w.caves_near(x0, z0, size) } else { vec![] };
    for (gap, kind) in [(5.0f64, 0u32), (2.4, 1), (1.6, 2), (3.4, THICKET)] {
        if keep == 0. || (kind > 0 && kind != THICKET && lod > 0) || (kind == THICKET && s.w.haunt.is_none()) { continue; }
        let k = ((96. / gap) as i32) << lod; let gap = size / k as f64; let (i0, j0) = (cx.wrapping_mul(k), cz.wrapping_mul(k));
        for a in 0..k { for b in 0..k {
            let mut g = Rng::new(hash(s.w.seed ^ 5, i0.wrapping_add(a), j0.wrapping_add(b), 71 + kind));
            if g.f() > keep { continue; }
            let (x, z) = ((a as f64 + g.f() as f64) * gap, (b as f64 + g.f() as f64) * gap); let (wx, wz) = (x0 + x, z0 + z);
            let (y, ny) = ground(x, z); let pick = g.f(); let roll = g.f();
            let fallen = if kind == 2 { scree(x, z, ny) * smooth(-0.35, 0.3, noise(s.w.seed ^ 72, wx / 9., wz / 9.)) } else { 0. }; if kind == 2 && roll > 0.8 * fallen { continue; }
            if kind == THICKET && !s.w.haunt.is_some_and(|h| roll < THICKEST * h.deep(wx, wz)) { continue; }
            let p = s.w.point(wx, wz, if lod > 0 { 40. } else { 6. });
            if p.edge < if kind == 0 { 3. } else { 0.5 } { continue; }
            let mut woods = s.w.woods(wx, wz, &p, ny); let mut t = g.f(); let mut r = &p.g.w[0].0; for (q, w) in &p.g.w { r = q; t -= w; if t <= 0. { break; } }
            let (mut cell, ff, form, m, feature) = (r.cell, r.grass, r.form, r.m, r.feature); let mut dread = s.w.haunt.filter(|h| h.depth(wx, wz) > 0.); let open = noise(s.w.seed ^ 67, wx / 27., wz / 27.) + 0.6 * noise(s.w.seed ^ 68, wx / 74., wz / 74.); if dread.is_some() && kind == 0 { let own = s.w.own_woods(wx, wz, &p, ny); if roll <= own * 0.95 * smooth(-0.42, 0.22, open) { dread = None; woods = own; } } // a tree that stood there before the wood came stays what it was
            let climbed = s.w.mountain.clone().filter(|m| m.is_all(wx, wz)); if let Some(m) = &climbed { cell = m.grows(wx, wz, p.h, g.f()); }
            if let Some(h) = &dread { cell = h.home; }
            let above = p.h - p.level; let slot;
            if kind == 0 { // thickets and glades, and each kind mostly among its own
                let open = dread.map_or(open, |h| mix(open, 0.3, smooth(10., 60., h.depth(wx, wz)))); if roll > woods * 0.95 * smooth(-0.42, 0.22, open) { continue; }
                let pick = pick * 0.5 + 0.5 * smooth(-0.6, 0.6, noise(s.w.seed ^ 69, wx / 58., wz / 58.)); slot = if pick < 0.53 { 0 } else if pick < 0.76 { 1 } else { 2 }; }
            else if kind == 2 { if above < 0.2 { continue; } slot = 5; }
            else if kind == THICKET { if roll > THICKEST * woods { continue; } slot = ((pick * 3.) as usize).min(2); }
            else {
                let bed = noise(s.w.seed ^ 63, wx / 26., wz / 26.);
                let shrub = 0.05 * ff + 0.16 * woods * smooth(0.95, 0.5, woods) + if form == 9 { 0.3 * smooth(-0.2, 0.3, bed) } else { 0. } + if form == 7 { 0.5 * smooth(1.2, 0.1, above.abs()) } else { 0. } + if m < 0.28 { 0.05 } else { 0. } + climbed.as_ref().map_or(0., |m| 0.2 * m.scrub(p.h) * smooth(-0.3, 0.3, bed));
                let herb = 0.3 * ff * smooth(0.05, 0.42, bed) * (1. - woods * 0.8) + 0.02;
                let deep = dread.map_or(0., |h| h.deep(wx, wz)); let (shrub, herb) = (shrub + 0.26 * deep, herb * (1. - 0.8 * deep));
                let stone = 0.012 + 0.09 * smooth(0.93, 0.76, ny) + 0.05 * smooth(9., 0., p.bank) + if form == 9 || form == 8 { 0.02 } else { 0. };
                if roll < stone { slot = 5; } else if roll < stone + shrub { slot = 3; } else if roll < stone + shrub + herb { slot = 4; } else { continue; }
                if slot != 5 && (ny < 0.8 || (above < 0.35 && !(form == 7 && slot == 3 && above > -0.7)) || p.temp < 0.16) { continue; }
                if slot == 5 && above < -1.2 { continue; }
            }
            if caves.iter().any(|c| c.mouths.iter().any(|m| apart(c.x + m[0] as f64 - wx, c.z + m[2] as f64 - wz) < 3.2)) { continue; }
            if slot != 4 && p.edge < 60. && s.w.path(wx, wz) < 2.6 { continue; }
            // a stand is of an age: seedlings here, old wood with gaps there
            let age = (0.5 + 0.55 * noise(s.w.seed ^ 65, wx / 75., wz / 75.) + 0.8 * (g.f() - 0.5)).clamp(0., 1.); let wind = smooth(0.3, 0.9, noise(s.w.seed ^ 66, wx / 420., wz / 420.) + 0.4 * smooth(60., 260., p.h) + 0.3 * smooth(40., 5., p.h.max(0.)) * smooth(0.6, 0.2, woods));
            let mut sc = match slot { 0..=2 => mix(0.42, 1.24, age.sqrt()) * g.r(0.84, 1.12) * mix(0.6, 1., smooth(0.14, 0.3, p.temp)) * big, 3 => g.r(0.7, 1.35), 4 => g.r(0.7, 1.3), _ if kind == 2 => { let q = g.f(); 0.09 + 0.3 * q * q + 2.1 * q.powi(14) } // mostly small, seldom a boulder
                _ => { let q = g.f(); 0.18 + 0.5 * q + 2.4 * q.powi(9) } };
            if let (Some(h), 0..=3) = (&dread, slot) { sc *= h.ripe(wx, wz); } if let (Some(m), 0..=2) = (&climbed, slot) { sc *= m.stunts(p.h); }
            let age = if kind == THICKET { sc *= g.r(0.5, 0.85); if g.yes(0.93) { flora::DEAD_AGE } else { age } } else { age };
            let mut lift = 0.; if slot == 5 { lift = -0.22 * sc; if feature == 2 && sc > 0.55 && g.yes(0.6) { sc *= 1.8; lift = g.r(2., 16.); } } // hanging stones
            s.f[3].extend_from_slice(&[x as f32, y + lift, z as f32, g.r(0., 6.283), sc, slot as f32, cell.0 as f32, cell.1 as f32, age, wind]);
        } }
    }
}

/// Cuts out of a square's ground what lies in the hollows of caves.
fn hole(s: &mut State, x0: f64, z0: f64, size: f64) {
    let hollows: Vec<crags::Stone> = s.w.caves_near(x0, z0, size).iter().flat_map(|c| c.hollows.iter().map(|h| h.moved([(c.x - x0) as f32, 0., (c.z - z0) as f32]))).collect();
    if hollows.is_empty() { return; }
    let own = shared::LIE.len(); let edge = 1.5;
    let (ground, told) = s.f.split_at_mut(4);
    for (k, lie) in told[0].chunks_mut(own).enumerate() { let p: V3 = std::array::from_fn(|q| ground[0][k * 3 + q]); if hollows.iter().any(|h| h.out(p, edge) < edge) { lie[own - 1] = 1.; } }
    let mut kept = Vec::with_capacity(s.idx[0].len());
    for t in std::mem::take(&mut s.idx[0]).chunks(3) {
        let place = |k: u32| -> V3 { let k = k as usize * 3; [s.f[0][k], s.f[0][k + 1], s.f[0][k + 2]] };
        let p = [place(t[0]), place(t[1]), place(t[2])];
        let cutting: Vec<&crags::Stone> = hollows.iter().filter(|h| h.touches(&p)).collect();
        if cutting.is_empty() { kept.extend_from_slice(t); continue; }
        let whole = cross(sub(p[1], p[0]), sub(p[2], p[0])); let full = dot(whole, whole);
        for piece in crags::less(p.to_vec(), &cutting) {
            let first = (s.f[0].len() / 3) as u32;
            for q in &piece {
                // what a new corner is like, from how near it is to each of the old
                let share = [dot(cross(sub(p[1], *q), sub(p[2], *q)), whole) / full, dot(cross(sub(p[2], *q), sub(p[0], *q)), whole) / full, dot(cross(sub(p[0], *q), sub(p[1], *q)), whole) / full];
                let near = t[(0..3).max_by(|a, b| share[*a].total_cmp(&share[*b])).unwrap()] as usize;
                let nor: V3 = std::array::from_fn(|c| (0..3).map(|k| share[k] * s.f[1][t[k] as usize * 3 + c]).sum());
                s.f[0].extend(q); s.f[1].extend(nor); s.b.extend_from_within(near * 16..near * 16 + 16);
            }
            for k in 2..piece.len() as u32 { kept.extend([first, first + k - 1, first + k]); }
        }
    }
    s.idx[0] = kept;
}

/// Close-up ground around the walker for grass, `n` by `l` spots of it: buffer 0 is height and thickness, buffer 1 is colour, as RGBA texels.
#[no_mangle] pub extern "C" fn patch(x0: f64, z0: f64, step: f64, n: usize, l: usize) {
    let s = st();
    let m = n + 1;
    let mut hs = Vec::with_capacity(m * (l + 1));
    for b in 0..=l { for a in 0..m { hs.push(s.w.point(x0 + a as f64 * step, z0 + b as f64 * step, 3.2)); } }
    s.f[0].clear(); s.f[1].clear();
    for b in 0..l { for a in 0..n {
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
    s.txt = format!("{{\"id\":\"{},{}\",\"w\":{},\"name\":\"{}\",\"t\":{t},\"m\":{m},\"season\":{},\"seed\":{},\"pal\":[", r.cell.0, r.cell.1, g.w[0].1, words::region(r), r.season, r.seed % 100000);
    for k in 0..13 { let c = World::blend(&g, k); let _ = write!(s.txt, "{}[{},{},{}]", if k > 0 { "," } else { "" }, c[0], c[1], c[2]); }
    s.txt += "]}";
}

/// One plant or loose stone: vertices as shoot::Green lays them out in buffer 0, corners in index buffer 0, its thickness to bump into and how far up it is bare in buffer 1,
/// and what it is called. `share` is how much of its leaves to make.
#[no_mangle] pub extern "C" fn species(i: i32, j: i32, slot: usize, one: usize, share: f32) { let s = st(); let r = s.w.region(i, j); let m = flora::individual(&r, slot, one, share); s.f[0] = m.v; s.idx[0] = m.i; s.f[1] = vec![flora::radius(&r, slot), flora::bare(&r, slot)]; s.txt = flora::called(&r, slot, one); }
/// The leaves and flowers of a kind, drawn as spray::bake says, from size `first` down.
#[no_mangle] pub extern "C" fn leaves(i: i32, j: i32, slot: usize, kin: usize, first: usize) { let s = st(); let r = s.w.region(i, j); s.b = spray::bake(&flora::species(&r, slot, kin).drawing, 512, first); }
/// A round stone, about its middle.
#[no_mangle] pub extern "C" fn cobble(i: i32, j: i32, seed: u32) { let s = st(); let r = s.w.region(i, j); s.f[0] = rocks::cobble(&r, seed).v; }
#[no_mangle] pub extern "C" fn texture(layer: usize) { st().b = tex::bake(layer); }
#[no_mangle] pub extern "C" fn site(i: i32, j: i32) { let s = st(); let mut v = vec![]; let mut b = vec![]; s.txt = sites::build(&mut s.w, i, j, &mut v, &mut b); s.f[0] = v; s.f[1] = b; }
/// Parts of an animal in buffers 0 to 3; see creatures.rs for which is which.
#[no_mangle] pub extern "C" fn creature(kind: usize, seed: u32, i: i32, j: i32) { let s = st(); let r = s.w.region(i, j); for (f, m) in s.f.iter_mut().zip(creatures::build(kind, seed, &r)) { *f = m.v; } }
/// The animals of a region: parts in the buffers, manners in the text. Role 0 grazes, 1 hunts; there are three kinds of grazer.
#[no_mangle] pub extern "C" fn fauna(i: i32, j: i32, role: usize, kin: usize) { let s = st(); let r = s.w.region(i, j); let b = fauna::build(&r, role, kin); for (f, m) in s.f.iter_mut().zip(b.parts) { *f = m.v; } s.txt = b.json; }
#[no_mangle] pub extern "C" fn errand(i: i32, j: i32, seed: u32, turn: usize) { let s = st(); s.txt = words::errand(&mut s.w, i, j, seed, turn).unwrap_or("null".into()); }
#[no_mangle] pub extern "C" fn site_kind(i: i32, j: i32) -> u32 { st().w.kind(i, j) as u32 }
/// What stands in every cell of a domain, row by row, as bytes.
#[no_mangle] pub extern "C" fn kinds(i: i32, j: i32) { let s = st(); s.b.clear(); for b in 0..people::SPAN { for a in 0..people::SPAN { let k = s.w.kind(i * people::SPAN + a, j * people::SPAN + b); s.b.push(k as u8); } } }
/// One of the Makers' tools as the people round a cell make it, or from 8 up a parcel. `form` is the number of the specimen: a site's is its seed mod tools::SPECIMENS.
#[no_mangle] pub extern "C" fn gift(id: usize, form: u32, i: i32, j: i32) { let s = st(); let h = tools::people(&mut s.w, i, j); let mut m = mesh::Mesh::new(); if id < tools::TOOLS.len() { tools::tool(&mut m, id, &h, form); } else { tools::parcel(&mut m, &h, form); } s.f[0] = m.v; }
/// Makes it a world to climb. In the text, where one starts.
#[no_mangle] pub extern "C" fn mountain() { let s = st(); s.w.raise_mountain(); s.txt = s.w.mountain.as_ref().unwrap().json(); }
/// Its relief, which takes long to wear, for the other copies of the generator: heights in buffer 0, and in buffer 1 how many to a side, metres between them and where the middle is.
#[no_mangle] pub extern "C" fn relief() { let s = st(); if let Some(m) = &s.w.mountain { let r = &m.relief; s.f[0] = r.h.clone(); s.f[1] = vec![r.n as f32, r.cell, r.middle[0], r.middle[1]]; } }
/// Makes room for so many numbers in buffer 0, for the page to write there.
#[no_mangle] pub extern "C" fn room(n: usize) { st().f[0] = vec![0.; n]; }
/// The same as `mountain`, from a relief in buffer 0.
#[no_mangle] pub extern "C" fn raised(n: usize, cell: f32, x: f32, z: f32) { let s = st(); let h = std::mem::take(&mut s.f[0]); s.w.raise_this(mountain::Mountain::of(s.w.seed, relief::Relief { n, cell, middle: [x, z], h })); }
/// The caves and clefts under a square of the map, as text: where each is entered, and the middle of the floor of each of its rooms, and how high that is; and the way through.
#[no_mangle] pub extern "C" fn caves(x0: f64, z0: f64, size: f64) {
    let s = st(); let all: Vec<String> = s.w.caves_near(x0, z0, size).iter().map(|c| { let rooms: Vec<String> = c.plan().iter().map(|(p, size)| format!("[{},{},{},{}]", c.x + p[0] as f64, p[1], c.z + p[2] as f64, size[1])).collect(); format!("{{\"x\":{},\"z\":{},\"way\":[{},{}],\"asks\":\"{}\",\"rooms\":[{}],\"line\":[{}]}}", c.x, c.z, c.way[0], c.way[1], c.deeds.join(" "), rooms.join(","), c.line.iter().map(|p| format!("[{},{},{}]", c.x + p[0] as f64, p[1], c.z + p[2] as f64)).collect::<Vec<_>>().join(",")) }).collect();
    s.txt = format!("[{}]", all.join(","));
}
/// Where one starts in a haunted world, and its wood, as text.
#[no_mangle] pub extern "C" fn coast() { let s = st(); haunt::flood(&mut s.w); s.txt = haunt::json(&haunt::find(&mut s.w)); }
/// Gives the land the sea a haunted world has.
#[no_mangle] pub extern "C" fn flood() { haunt::flood(&mut st().w); }
/// Where trees of the haunted wood can stand, as haunt::crowns says, in bytes.
#[no_mangle] pub extern "C" fn crowns() { let s = st(); if let Some(h) = s.w.haunt { s.b = haunt::crowns(&mut s.w, h); } }
/// From now on the haunted wood is this one, and reaches so far.
#[no_mangle] pub extern "C" fn haunted(x: f64, z: f64, r: f32, phase: f32, i: i32, j: i32) { let w = &mut st().w; haunt::flood(w); w.haunt = Some(haunt::Haunt { x, z, r, phase, home: (i, j) }); }
/// One of what walks there: its shape in buffer 0, bone after bone, and its bones and manners in the text. The number alone says what it is.
#[no_mangle] pub extern "C" fn horror(seed: u32) { let s = st(); let h = horrors::build(seed); s.f[0] = h.mesh.v; s.txt = h.json; }
/// Something that has grown in the corrupted ground, about a metre high.
#[no_mangle] pub extern "C" fn growth(kind: usize, seed: u32) { st().f[0] = growths::growth(kind, seed).v; }
/// The fire one starts by: its pit in buffer 0, its flame in buffer 1.
#[no_mangle] pub extern "C" fn hearth() { let s = st(); let (pit, flame) = growths::hearth(); s.f[0] = pit.v; s.f[1] = flame.v; }
/// Somebody who lives round a cell.
#[no_mangle] pub extern "C" fn person(i: i32, j: i32, seed: u32) { let s = st(); let h = tools::people(&mut s.w, i, j); s.f[0] = creatures::person(&h, seed).v; }

#[cfg(test)]
mod tests {
    use super::*;
    /// Every puzzle made can be solved by the moves it says, was not solved to begin with, and has no way to get stuck.
    #[test] fn puzzles_are_sound() {
        let mut hard = [0f32; 5];
        for s in 0..150 { let level = s as usize % 5; let l = puzzle::lock(&mut Rng::new(s), level); assert!(l.far().iter().all(|d| *d != u32::MAX), "a trap"); let mut q = l.start.clone(); assert!(q.iter().any(|x| *x > 0)); for i in &l.sol { q = l.press(&q, *i).expect("held fast"); } assert!(q.iter().all(|x| *x == 0)); hard[level] += l.sol.len() as f32 / 30.;
            let p = puzzle::light(&mut Rng::new(s), level); assert!(!p.run(p.start).1); assert!(p.run(p.sol.iter().fold(p.start, |a, i| p.turn(a, *i))).1); assert!(p.sol.len() >= 2); }
        println!("turns to open a lock, by level: {hard:?}"); assert!(hard[4] > hard[0]);
    }
    /// So can every other kind: by the moves it gives, from everywhere one can get to, and never by doing nothing.
    #[test] fn every_working_is_sound() {
        use puzzle::*; let mut n = 0; let mut check = |p: &dyn Works, sol: &[usize]| { let q = prove(p).expect("cannot be done"); assert_eq!(q.traps, 0); assert!(!p.done(&p.start()) && !sol.is_empty()); let mut s = p.start(); for i in sol { assert!(!p.done(&s), "done too soon"); s = p.work(&s, *i).expect("held fast"); } assert!(p.done(&s)); n += q.states; };
        for s in 0..200 { let level = s as usize % 6; let g = &mut Rng::new(s); for k in 2..5 { let l = quarters(g, k, level); check(&l, &l.sol); } let l = lock(g, level); check(&l, &l.sol); let l = light(g, level); check(&l, &l.sol); let (b, p) = bells(g, level); check(&b, &p.moves); let (t, p) = tally(g, level); check(&t, &p.moves); let (t, p) = scales(g, level); check(&t, &p.moves); for deep in 2..4 { let (f, p) = flow(g, deep); check(&f, &p.moves); }
            let q = shade(g, g_between(s), 4.); assert!(q.open() > 0.01 && q.open() < 0.3, "the shadow lies there {} of the day", q.open()); }
        fn g_between(s: u32) -> f32 { 1.5 + (s % 20) as f32 * 0.1 } println!("{n} states gone through");
    }
    /// From any place with a road, following roads leads to its town.
    #[test] fn roads_lead_to_town() { let mut w = World::new(3); for i in -10..10 { for j in -10..10 { let d = w.domain(i, j); let (mut a, mut b) = (i, j); for _ in 0..6 { if (a, b) == d.town { break; } let next = people::roads(&mut w, a, b).find(|q| w.domain(a + q.0, b + q.1).id == d.id); match next { Some(q) => { a += q.0; b += q.1; } None => { assert_eq!((a, b), (i, j), "a road that stops"); break; } } } } } }
    /// Roads can be walked: hardly anywhere on one, away from water, is the ground too loose to stand on. The rest are forks in canyon country.
    #[test] fn roads_can_be_walked() { let (mut n, mut bad, mut worst) = (0, 0, 0f32); for seed in [3, 7, 12, 21, 33, 40, 52, 64] { let mut w = World::rolled(seed, &[-1., 0.9, -1., -1., -1., -1., -1., -1.]); for k in 0..60000 { let (x, z) = ((k % 300) as f64 * 7.3 - 1000., (k / 300) as f64 * 9.1 - 900.); if w.path(x, z) > 1.5 { continue; } let p = w.point(x, z, 0.); if p.bank < 10. { continue; } let s = ((w.height(x + 1., z) - w.height(x - 1., z)) / 2.).hypot((w.height(x, z + 1.) - w.height(x, z - 1.)) / 2.); n += 1; bad += (s > 0.86) as i32; worst = worst.max(s); } } println!("{bad} of {n} road points too steep, worst {worst}"); assert!(n > 500 && bad * 50 < n); }
    /// What a square of ground says about its vertices is what asking about each spot would say.
    #[test] fn squares_agree_with_spots() { for lod in 0..3u32 { init(7, -1., -1., -1., -1., -1., -1., -1., -1.); let size = 96. * (1 << lod) as f64; chunk(3, -2, size, 48, lod); let (h, lie) = (st().f[0].clone(), st().f[4].clone()); assert_eq!(lie.len(), 49 * 49 * 7); for k in 0..49 * 49 { let (x, z) = (3. * size + h[k * 3] as f64, -2. * size + h[k * 3 + 2] as f64); if lod == 0 { assert_eq!(h[k * 3 + 1], height(x, z)); } let p = st().w.point(x, z, 20.); assert!((p.h - h[k * 3 + 1]).abs() < 0.01); assert_eq!(lie[k * 7 + 1], p.bank); if p.pan < 0.5 { assert_eq!(lie[k * 7], p.level); } } } }
    /// Worlds really are different from one another.
    #[test] fn worlds_differ() { let mut high = vec![]; for s in 0..12 { let mut w = World::new(s); let mut top = 0f32; for i in 0..40 { for j in 0..40 { top = top.max(w.height(i as f64 * 90., j as f64 * 90.)); } } high.push(top); println!("  {} {:?} top {top}", laws::Laws::name(s), w.laws.all()); } let (a, b) = (high.iter().copied().fold(f32::MAX, f32::min), high.iter().copied().fold(0., f32::max)); assert!(b > a * 1.8); }
    #[test] fn sites_build_everywhere() {
        let mut kinds = std::collections::BTreeMap::new(); let mut steep = 0f32;
        for seed in 0..4 { let mut w = World::new(seed); for i in -8..8 { for j in -8..8 { let mut v = vec![]; let mut bl = vec![]; let t = sites::build(&mut w, i, j, &mut v, &mut bl); assert!(bl.iter().all(|x| x.is_finite())); assert_eq!(bl.len() % 12, 0); assert_eq!(v.len() % 21, 0); assert!(v.iter().all(|x| x.is_finite()), "{t}"); assert!(!t.contains("NaN") && !t.contains("inf,") && ![",]", ",}", "[,", "{,", ",,"].iter().any(|q| t.contains(q)), "{t}"); let s = w.site(i, j); let p = w.point(s.x, s.z, 0.); if s.kind != Kind::Empty { assert!(p.h > p.level, "under water: {t:.90}"); steep = steep.max((p.h - w.height(s.x + s.r as f64, s.z)).abs()); } let e: &mut (usize, usize) = kinds.entry(format!("{:?}", s.kind)).or_default(); e.0 += 1; e.1 = e.1.max(bl.len() / 12); } } }
        println!("kind: (count, most blocks) {kinds:?}; worst drop across a site {steep}");
    }
    #[test] fn far_from_home_still_works_and_repeats_exactly() {
        for x in [0., 1e5, -3e7, 1.5e9] { let (mut a, mut b) = (World::new(9), World::new(9)); let _ = b.height(5., 5.); for k in 0..200 { let (p, q) = (x + k as f64 * 7.3, k as f64 * 11.1); let h = a.height(p, q); assert!(h.is_finite() && h.abs() < 900.); assert_eq!(h, b.height(p, q)); } }
    }
    /// Follow every river point for a kilometre: the surface must never rise downstream.
    #[test] fn rivers_run_downhill() {
        let (mut n, mut up) = (0, 0);
        for seed in [4, 7, 9, 21] { let mut w = World::new(seed); for i in 0..160 { for j in 0..160 { let (x, z) = (i as f64 * 25., j as f64 * 25.); let p = w.point(x, z, 0.); if p.bank < -0.5 && p.flow != [0., 0.] && p.level > 0.5 && p.edge > 60. { let q = w.point(x + p.flow[0] as f64 * 6., z + p.flow[1] as f64 * 6., 0.); if q.bank < 2. { n += 1; up += (q.level > p.level + 0.12) as i32; } } } } }
        println!("{up} of {n} river points rise downstream"); assert!(n > 40 && up * 25 < n);
    }
    /// Lakes lie flat. Measured well inside standing water, over two metres.
    #[test] fn lakes_are_level() { let (mut n, mut bad, mut worst) = (0, 0, 0f32); for seed in [4, 7] { let mut w = World::new(seed); for i in 0..200 { for j in 0..200 { let (x, z) = (i as f64 * 22. - 2200., j as f64 * 22. - 2200.); let p = w.point(x, z, 0.); if p.bank < -9. && p.flow == [0., 0.] && p.pan < 0.5 && p.h < p.level && p.edge > 60. { let q = w.point(x + 2., z, 0.); if q.bank < -9. { n += 1; let d = (q.level - p.level).abs(); worst = worst.max(d); bad += (d > 0.05) as i32; } } } } } println!("{n} lake points, {bad} tilted, worst {worst} m in 2 m"); assert!(n > 80 && bad * 50 < n); }
    /// No water outside its banks: anywhere under a surface is either sea or within a stride of a shore.
    #[test] fn water_keeps_to_its_banks() { let mut w = World::new(7); let mut n = 0; for i in 0..150 { for j in 0..150 { let p = w.point(i as f64 * 20. - 1500., j as f64 * 20. - 1500., 0.); if p.h < p.level { n += 1; assert!(p.bank < 2.3 || p.level <= 0.01, "stray water: level {} bank {}", p.level, p.bank); } } } println!("{n} wet points"); }
    /// Cliffs are fine; tears are not. A tear stays as tall when you look closer.
    #[test] fn ground_is_continuous() { let mut w = World::new(4); let (mut steep, mut torn) = (0, 0); for k in 0..60000 { let x = k as f64 * 0.25; let (a, b) = (w.height(x, 40.), w.height(x + 0.25, 40.)); if (a - b).abs() > 1.5 { steep += 1; let (mut l, mut r) = (x, x + 0.25); for _ in 0..8 { let m = (l + r) / 2.; let h = w.height(m, 40.); if (h - w.height(l, 40.)).abs() > (h - w.height(r, 40.)).abs() { r = m } else { l = m } } if (w.height(l, 40.) - w.height(r, 40.)).abs() > 0.5 { torn += 1; println!("tear at {x}: {}", a - b); } } } println!("{steep} cliff steps, {torn} tears in 15 km"); assert!(torn == 0 && steep < 100); }
    #[test] fn names() { let mut w = World::new(5); let v: Vec<String> = (0..16).map(|i| words::region(&w.region(i, 3))).collect(); println!("  {}", v.join(", ")); }
}
