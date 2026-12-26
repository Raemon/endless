//! What keeps a door shut. Each is a puzzle from `puzzle.rs`, proved there, made into something that stands in a place with its clues about it.
//! Any of them can shut any door; which it is comes from `trick` and `bench_trick` in the grammar. `site/puzzles.js` acts them out by the same rules.
use crate::grow::{Pen, Space};
use crate::kit::*;
use crate::mesh::*;
use crate::noise::*;
use crate::people::*;
use crate::puzzle::{self, Light, Lock, Proof};
use crate::sites::B;
use std::f32::consts::{PI, TAU};

pub enum Made {
    /** the odd piece of wall */ Push, /** from inside only */ Latch, Wheels(Lock), /** and the picture, as rows of eight */ Figure(Lock, [u8; 8]), Bells(puzzle::Bells, Proof), Tally(puzzle::Tally, Proof), Scales(puzzle::Scales, Proof),
    // these want room, out of doors
    Mirrors(Light), Shade(puzzle::Shade), Flow(puzzle::Flow, Proof), /** rooms that turn, one inside the other */ Rings(Lock),
}
use Made::*;

const WHEEL: f32 = 0.86; const TILE: f32 = 0.62; const BELL: f32 = 0.62; const COUNT: f32 = 0.66;

impl Made {
    /// `word` is the grammar's. A bench is the space there is, for those that fill it.
    pub fn new(word: &str, level: usize, bench: Space, g: &mut Rng) -> Made {
        let mut own = Rng::new(g.u()); let g = &mut own; let level = level.min(4);
        match word {
            "wheels" => Wheels(puzzle::lock(g, level)), "figure" => { let l = puzzle::quarters(g, 4, level); Figure(l, picture(g)) } "bells" => { let (b, p) = puzzle::bells(g, level); Bells(b, p) } "tally" => { let (t, p) = puzzle::tally(g, level); Tally(t, p) } "scales" => { let (s, p) = puzzle::scales(g, level); Scales(s, p) }
            "mirrors" => Mirrors(puzzle::light(g, level)), "shade" => Shade(puzzle::shade(g, g_tall(bench), (bench.w.min(bench.d) - 1.6).max(1.) / 2.)), "flow" => { let (f, p) = puzzle::flow(g, if bench.d > 17. && level > 0 { 3 } else { 2 }); Flow(f, p) } "rings" => Rings(puzzle::quarters(g, 2 + (level > 2) as usize, level)),
            "latch" => Latch, _ => Push,
        }
    }
    /// The name the page knows it by.
    pub fn name(&self) -> &'static str { match self { Push => "push", Latch => "latch", Wheels(_) => "wheels", Figure(..) => "figure", Bells(..) => "bells", Tally(..) => "tally", Scales(..) => "scales", Mirrors(_) => "mirrors", Shade(_) => "shade", Flow(..) => "flow", Rings(_) => "rings" } }
    pub fn is_latch(&self) -> bool { matches!(self, Latch) }
    /// How it stands in a room, and how much room it takes: wide, high, deep.
    pub fn size(&self) -> Option<(&'static str, [f32; 3])> {
        let s = match self { Wheels(l) => [l.m.len() as f32 * WHEEL + 0.2, 2.1, 0.32], Figure(..) => [TILE * 2. + 0.4, 2.2, 0.3], Bells(b, _) => [b.n as f32 * BELL + 0.4, 2.35, 0.6], Tally(t, _) => [t.want.len() as f32 * COUNT + 0.2, 2., 0.3], Scales(..) => [2.7, 2.2, 0.95], _ => return None };
        Some(("by_wall", s))
    }
    /// What has to be seen somewhere before it can be done, other than by trying.
    pub fn clue_sizes(&self) -> Vec<[f32; 3]> { match self { Figure(..) => vec![[1.1, 1.95, 0.14]], Bells(b, _) => vec![[b.tune.len() as f32 * 0.34 + 0.2, 1.95, 0.14]], Tally(t, _) => t.want.iter().map(|_| [0.56, 1.8, 0.14]).collect(), _ => vec![] } }
    pub fn fits(&self, b: &Space) -> bool { let least = match self { Mirrors(p) => [p.n as f32 * 1.35 + 1.35; 2], Shade(_) => [5.; 2], Flow(f, _) => [11., 5. + f.deep as f32 * 3.8], Rings(_) => [8.; 2], Push | Latch => return false, _ => { let s = self.size().unwrap().1; [s[0] + 2.4, 2.4] } }; b.w >= least[0] && b.d >= least[1] || matches!(self, Mirrors(_)) && b.d >= least[0] && b.w >= least[1] }
    /// Where the clues stand when it is out of doors: down both sides, facing in.
    pub fn beside(&self, b: &Space) -> Vec<Space> { let r = b.rect(); self.clue_sizes().iter().enumerate().map(|(i, s)| { let q = (b.q + if i % 2 == 0 { 1 } else { 3 }) % 4; let side = Space::over(r, b.o[1], s[1], q); side.part(((side.w - s[0]) * [0.5, 0.5, 0.15, 0.15, 0.85][i.min(4)]).max(0.), 0., 0., s[0], s[1], s[2]) }).collect() }
}
fn g_tall(b: Space) -> f32 { (b.w.min(b.d) * 0.3).clamp(1.5, 3.4) }

/// A picture of eight by eight, no quarter of which looks the same turned round.
fn picture(g: &mut Rng) -> [u8; 8] {
    let quarter = |p: &[u8; 8], k: usize| -> [[bool; 4]; 4] { let mut q = [[false; 4]; 4]; for (y, row) in q.iter_mut().enumerate() { for (x, c) in row.iter_mut().enumerate() { *c = p[y + k / 2 * 4] >> (x + k % 2 * 4) & 1 == 1; } } q };
    let turned = |q: &[[bool; 4]; 4]| { let mut t = [[false; 4]; 4]; for y in 0..4 { for x in 0..4 { t[x][3 - y] = q[y][x]; } } t };
    loop {
        // a few lines wandering over it, so that it reads as one thing
        let mut p = [0u8; 8]; for _ in 0..3 { let (mut x, mut y) = (g.n(8) as i32, g.n(8) as i32); let (mut dx, mut dy) = if g.yes(0.5) { (1, 0) } else { (0, 1) }; for k in 0..13 { p[y as usize] |= 1 << x; if k % 3 == 2 && g.yes(0.6) { (dx, dy) = if g.yes(0.5) { (dy, dx) } else { (-dy, -dx) }; } if x + dx < 0 || x + dx > 7 { dx = -dx; } if y + dy < 0 || y + dy > 7 { dy = -dy; } x += dx; y += dy; } }
        let ok = (0..4).all(|k| { let q = quarter(&p, k); let n = q.iter().flatten().filter(|c| **c).count(); let a = turned(&q); let b = turned(&a); let c = turned(&b); (3..12).contains(&n) && a != q && b != q && c != q }); if ok { return p; }
    }
}

fn list<T: std::fmt::Debug>(v: &[T]) -> String { format!("{v:?}") }
fn links(l: &Lock) -> String { format!("\"m\":{:?},\"link\":[{}],\"jam\":[{}],\"set\":{:?},\"sol\":{:?}", l.m, l.link.iter().map(|l| format!("[{}]", l.iter().map(|(j, d)| format!("[{j},{d}]")).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","), l.jam.iter().map(|j| j.map_or("null".into(), |(w, p)| format!("[{w},{p}]"))).collect::<Vec<_>>().join(","), l.start, l.sol) }

/// Four or so colours nobody mixes up, for telling one thing from another across a place.
const TELL: [V3; 5] = [[0.42, 0.06, 0.04], [0.05, 0.16, 0.4], [0.5, 0.36, 0.05], [0.07, 0.28, 0.12], [0.5, 0.48, 0.44]];

/// Puts one up, and gives what the page has to know of it.
pub fn stand(b: &mut B, how: &Made, sid: usize, at: Option<Space>, clues: &[Space], pen: Pen) -> String {
    let look = b.m.look.clone(); let (c, pale, acc) = (look.trim, mul(look.trim, 1.15), look.made.unwrap_or(look.lamp)); let dark = [0.05, 0.05, 0.055]; let mut g = Rng::new(b.m.k.g.u());
    let Some(s) = at else { return String::new() }; let ry = s.q as f32 * PI / 2.; let back = |b: &mut B, s: &Space, rule: &'static str| b.grow(rule, s.part(0., 0., 0., s.w, s.h, 0.14f32.min(s.d)), pen);
    // narrower than the space it was given, for those that stand at the back of a bench
    let s = match how.size() { Some((_, z)) if s.w > z[0] + 0.5 => s.part((s.w - z[0]) / 2., 0., 0.2, z[0], z[1], z[2]), _ => s }; let shape = 5 + g.n(9); let spokes = g.n(3);
    for (i, q) in clues.iter().enumerate() { clue(b, how, i, q, pen, sid); }
    match how {
        Push | Latch => String::new(),
        Wheels(l) => {
            back(b, &s, "works_back"); let n = l.m.len();
            for i in 0..n { let o = s.at(s.w / 2. + (i as f32 - (n as f32 - 1.) / 2.) * WHEEL, 1.3, 0.16);
                let top = s.at(s.w / 2. + (i as f32 - (n as f32 - 1.) / 2.) * WHEEL, 1.76, 0.18); b.m.k.of(GLASS, acc).lit(0.5).how(AIR).stand(top[0], top[1], top[2], 0.035, 0.13, 0.035);
                b.part_of(sid, "dial", o, ry, |m| { m.col(mul(c, 0.8)).at(Xf::ID.rx(PI / 2.), |m| m.lathe(&[(0.4, 0.), (0.4, 0.07), (0.33, 0.1), (0.3, 0.07), (0., 0.07)], shape.max(7) * 2)); m.col(dark).at(Xf::ID.rx(PI / 2.), |m| m.lathe(&[(0.09, 0.06), (0.09, 0.16), (0., 0.17)], shape));
                    if spokes > 0 { m.col(mul(c, 0.6)); for k in 0..spokes * 2 + 1 { m.at(Xf::ID.rz(k as f32 / (spokes * 2 + 1) as f32 * TAU).mv(0., 0.09, 0.08), |m| m.bx(0.05, 0.2, 0.025)); } }
                    m.glow(acc, 0.9).at(Xf::ID.mv(0., 0.2, 0.09), |m| m.bx(0.07, 0.14, 0.03)); m.col([0.07, 0.065, 0.06]); for k in 1..l.m[i] { let a = k as f32 / l.m[i] as f32 * TAU; m.at(Xf::ID.rz(a).mv(0., 0.27, 0.09), |m| m.bx(0.035, 0.07, 0.02)); } });
                b.part_of(sid, "bar", s.at(s.w / 2. + (i as f32 - (n as f32 - 1.) / 2.) * WHEEL, 0.83, 0.22), ry, |m| { m.col([0.1, 0.06, 0.04]).bx(0.34, 0.07, 0.07); });
                b.work(sid, i, s.at(s.w / 2. + (i as f32 - (n as f32 - 1.) / 2.) * WHEEL, 1.3, 0.28)); }
            links(l)
        }
        Figure(l, p) => {
            back(b, &s, "works_back"); for i in 0..4 { let (x, y) = ((i % 2) as f32 - 0.5, 0.5 - (i / 2) as f32); let o = s.at(s.w / 2. + x * TILE, 1.25 + y * TILE, 0.17);
                b.part_of(sid, "tile", o, ry, |m| { m.col(mul(c, 0.75)); m.at(Xf::ID.mv(0., -TILE / 2. + 0.01, 0.), |m| m.bx(TILE - 0.02, TILE - 0.02, 0.05)); m.glow(mix3(pale, acc, 0.45), 0.12); for cy in 0..4 { for cx in 0..4 { if p[cy + i / 2 * 4] >> (cx + i % 2 * 4) & 1 == 1 { let e = TILE / 4.2; m.at(Xf::ID.mv((cx as f32 - 1.5) * e, (1.5 - cy as f32) * e - e / 2., 0.03), |m| m.bx(e, e, 0.03)); } } } }); b.work(sid, i, s.at(s.w / 2. + x * TILE, 1.25 + y * TILE, 0.25)); }
            links(l)
        }
        Bells(p, proof) => {
            b.grow("bell_frame", s, pen); let y = s.h - 0.24; for i in 0..p.n { let k = i as f32 / (p.n - 1) as f32; let size = mix(1.15, 0.5, k); let x = s.w / 2. + (i as f32 - (p.n as f32 - 1.) / 2.) * BELL;
                b.part_of(sid, "bell", s.at(x, y, s.d / 2.), ry, |m| { m.col(look.wood).beam([0., 0., 0.], [0., -0.2, 0.], 0.018, 4); m.glow(hex(0xc9963a), 0.05); m.at(Xf::ID.mv(0., -0.2 - 0.5 * size, 0.).sc(size, size, size), |m| { m.lathe(&[(0.27, 0.), (0.2, 0.14), (0.16, 0.36), (0.08, 0.47), (0., 0.5)], shape + 5); m.col(dark).at(Xf::ID.mv(0., -0.02, 0.), |m| m.blob(0.06, 0.06, 0.06, 6, 0., 1)); }); }); b.work(sid, i, s.at(x, y - 0.2 - 0.25 * size, s.d / 2. + 0.15)); }
            format!("\"n\":{},\"tune\":{},\"sol\":{}", p.n, list(&p.tune), list(&proof.moves))
        }
        Tally(p, proof) => {
            back(b, &s, "works_back"); let n = p.want.len(); b.part_of(sid, "plate", s.at(s.w / 2., 0.62, 0.16), ry, |m| for i in 0..n { let h = plate(i); m.col(TELL[i]).at(Xf::ID.mv((i as f32 - (n as f32 - 1.) / 2.) * COUNT, 0., 0.), |m| m.bx(h.0, h.1, 0.05)); });
            for i in 0..n { let x = s.w / 2. + (i as f32 - (n as f32 - 1.) / 2.) * COUNT; let h = plate(i);
                for k in 0..5 { let e = pip(k); b.part_of(sid, "pip", s.at(x + e.0, 0.62 + h.1 / 2. + e.1, 0.2), ry, |m| m.glow([1., 0.9, 0.7], 0.7).blob(0.05, 0.05, 0.03, 8, 0., 1)); }
                b.part_of(sid, "crank", s.at(x, 0.62 + h.1 / 2. - 0.45, 0.2), ry, |m| { m.col(dark).at(Xf::ID.rx(PI / 2.), |m| m.lathe(&[(0.05, 0.), (0.05, 0.08), (0., 0.09)], 8)); m.beam([0., 0., 0.07], [0.12, 0.05, 0.09], 0.02, 5); }); b.work(sid, i, s.at(x, 0.62 + h.1 / 2., 0.25)); }
            format!("\"m\":{},\"set\":{},\"want\":{},\"sol\":{}", p.m, list(&p.start), list(&p.want), list(&proof.moves))
        }
        Scales(p, proof) => {
            b.grow("balance_frame", s, pen); let (x0, top) = (s.w / 2., 1.95); let n = p.w.len(); let z = 0.32; let arm = 0.85; let drop = 0.95; let stone = |m: &mut Mesh, w: u8, c: V3| { m.col(c).bx(0.17, 0.05 + 0.045 * w as f32, 0.17); };
            b.part_of(sid, "beam", s.at(x0, top, z), ry, |m| { m.col(look.wood).at(Xf::ID.mv(0., -0.04, 0.), |m| m.bx(2. * arm + 0.1, 0.08, 0.07)); m.glow(acc, 0.6).at(Xf::ID.mv(0., 0.04, 0.), |m| m.bx(0.05, 0.16, 0.03)); }); b.part_of(sid, "needle", s.at(x0, top + 0.24, z), ry, |m| m.glow(acc, 0.6).bx(0.05, 0.08, 0.03));
            for (k, side) in [-1f32, 1.].into_iter().enumerate() { let other = p.other; b.part_of(sid, "pan", s.at(x0 + side * arm, top, z), ry, |m| { m.col(dark); for (a, e) in [(-0.28, -0.12), (0.28, -0.12), (-0.28, 0.12), (0.28, 0.12)] { m.beam([0., 0., 0.], [a, -drop, e], 0.008, 3); } m.col([0.3, 0.2, 0.08]).at(Xf::ID.mv(0., -drop - 0.03, 0.), |m| m.bx(0.7, 0.04, 0.34)); if k == 1 { m.at(Xf::ID.mv(0., -drop + 0.01, 0.), |m| m.at(Xf::ID.sc(1.6, 1., 1.6), |m| { m.col(mul(c, 0.55)).bx(0.17, (0.05 + 0.045 * other as f32).min(0.9) / 1.5, 0.17); })); } }); }
            for i in 0..n { let at = s.at(x0 + (i as f32 - (n as f32 - 1.) / 2.) * 0.42, 0.5, 0.74); b.part_of(sid, "stone", at, ry, |m| stone(m, p.w[i], mul(pale, 0.85))); b.work(sid, i, add(at, [0., 0.2, 0.])); }
            let pan = s.at(x0 - arm, top - drop + 0.01, z); let r = s.right(); format!("\"w\":{},\"other\":{},\"set\":{},\"pan\":[{},{},{}],\"along\":[{},{}],\"arm\":{arm},\"sol\":{}", list(&p.w), p.other, list(&p.start), pan[0], pan[1], pan[2], r[0], r[1], list(&proof.moves))
        }
        Mirrors(p) => {
            // squared to the points of the compass, whichever way the bench lies
            let r = s.rect(); let n = p.n; let u = ((r[2] - r[0]) / (n as f32 + 1.)).min((r[3] - r[1]) / n as f32).min(1.95); let (ox, oz) = ((r[0] + r[2]) / 2. - u * (n as f32 - 2.) / 2., (r[1] + r[3]) / 2. - u * (n as f32 - 1.) / 2.); let y0 = s.o[1]; let at = |k: usize| [ox + (k % n) as f32 * u, y0, oz + (k / n) as f32 * u]; let y = y0 + 1.25; let post = |b: &mut B, a: V3, w: f32, h: f32| b.grow("works_post", Space::over([a[0] - w, a[2] - w, a[0] + w, a[2] + w], y0 - 0.2, h + 0.2, 0), pen);
            b.grow("works_floor", Space::over([ox - u * 1.5, oz - u * 0.5, ox + u * (n as f32 - 0.5), oz + u * (n as f32 - 0.5)], y0, 0.06, 0), pen);
            for &k in &p.stones { let h = g.r(1.7, 2.3); post(b, at(k), 0.28, h); }
            for (i, &k) in p.mirrors.iter().enumerate() { let a = at(k); post(b, a, 0.18, 0.86); b.part_of(sid, "mirror", [a[0], y, a[2]], 0., |m| { m.col([0.35, 0.25, 0.1]).at(Xf::ID.mv(0., -0.36, 0.), |m| m.bx(0.66, 0.72, 0.05)); m.glow([0.75, 0.85, 0.9], 0.18); for s in [-0.03f32, 0.03] { m.at(Xf::ID.mv(0., -0.31, s), |m| m.bx(0.56, 0.62, 0.012)); } }); b.work(sid, i, [a[0], y, a[2]]); }
            for &k in &p.lamps { let a = at(k); b.m.k.of(METAL, [0.16, 0.12, 0.05]).how(AIR).stand(a[0], y0, a[2], 0.03, 1., 0.03); b.part_of(sid, "bulb", [a[0], y, a[2]], 0., |m| m.glow(acc, 0.12).blob(0.15, 0.2, 0.15, 10, 0., 1)); }
            let a = at(p.end); post(b, a, 0.3, 0.85); b.part_of(sid, "prism", [a[0], y, a[2]], 0.4, |m| m.glow([0.7, 0.8, 0.9], 0.15).lathe(&[(0., -0.34), (0.24, -0.12), (0.24, 0.16), (0., 0.44)], 6));
            let o = [ox - u, oz + p.row as f32 * u]; post(b, [o[0] - 0.1, 0., o[1]], 0.28, 0.98); b.m.k.of(METAL, [0.3, 0.2, 0.07]).stand(o[0] - 0.1, y - 0.24, o[1], 0.26, 0.48, 0.26).of(GLASS, hex(0xfff0c8)).lit(1.).how(AIR).stand(o[0] + 0.17, y - 0.1, o[1], 0.02, 0.2, 0.1);
            format!("\"n\":{n},\"row\":{},\"o\":[{ox},{y},{oz}],\"u\":{u},\"mirrors\":{:?},\"lamps\":{:?},\"stones\":{:?},\"end\":{},\"link\":[{}],\"set\":{},\"sol\":{:?}", p.row, p.mirrors, p.lamps, p.stones, p.end, p.link.iter().map(|l| format!("{l:?}")).collect::<Vec<_>>().join(","), p.start, p.sol)
        }
        Shade(p) => {
            // the sun goes round by +z, so shadows fall toward -z whichever way anything faces
            let r = s.rect(); let (x, z) = ((r[0] + r[2]) / 2. - p.spot[0] / 2., (r[1] + r[3]) / 2. - p.spot[1] / 2.); let y0 = s.o[1]; b.grow("gnomon", Space::over([x - 0.3, z - 0.3, x + 0.3, z + 0.3], y0, p.tall, s.q), pen);
            let e = [x + p.spot[0], z + p.spot[1]]; b.grow("sun_stone", Space::over([e[0] - 0.55, e[1] - 0.55, e[0] + 0.55, e[1] + 0.55], y0, 0.1, s.q), pen); b.part_of(sid, "sunmark", [e[0], y0 + 0.1, e[1]], 0., |m| { m.glow(acc, 0.35).lathe(&[(0.3, 0.), (0.3, 0.015), (0.22, 0.015)], 18); for k in 0..8 { let a = k as f32 / 8. * TAU; m.at(Xf::ID.ry(a).mv(0., 0., 0.42), |m| m.bx(0.04, 0.012, 0.14)); } });
            format!("\"foot\":[{x},{z}],\"tall\":{},\"spot\":[{},{}],\"wide\":{}", p.tall, p.spot[0], p.spot[1], p.wide)
        }
        Flow(f, proof) => { let v = crate::mill::channels(b, f, sid, &s, pen); format!("\"deep\":{},\"goal\":{},\"set\":{},\"sol\":{}{v}", f.deep, f.goal, list(&f.start), list(&proof.moves)) }
        Rings(l) => {
            // each ring is a square room with one side open. A turn moves the opening round by one side
            let c = s.middle(); let n = l.m.len(); let most = s.w.min(s.d) / 2. - 1.; let mut half = vec![]; for i in 0..n { half.push(most - i as f32 * ((most - 1.3) / (n as f32 - 1.)).min(1.5)); } let h = g.r(2.3, 3.3); let t = g.r(0.2, 0.34); let crown = g.n(3); let mut boxes = String::new(); let open = 0.62;
            for (i, r) in half.iter().copied().enumerate() {
                let walls: Vec<[f32; 4]> = vec![[-r, -r, -r + t, r], [r - t, -r, r, r], [-r + t, -r, r - t, -r + t], [-r + t, r - t, -open, r], [open, r - t, r - t, r]]; let hue = mul(look.wallc, 0.85 + 0.15 * i as f32);
                b.part_of(sid, "ring", [c[0], c[1], c[2]], ry, |m| { m.col(hue); for w in &walls { m.at(Xf::ID.mv((w[0] + w[2]) / 2., 0., (w[1] + w[3]) / 2.), |m| m.bx(w[2] - w[0], h, w[3] - w[1])); } m.col(mul(pale, 0.85)); let n = (r * 1.4) as usize * 2 + 1; for side in 0..4 { let a = side as f32 * PI / 2.; for k in 0..n { let x = ((k as f32 + 0.5) / n as f32 * 2. - 1.) * r; let wide = r / n as f32; match crown { 0 if k % 2 == 0 => m.at(Xf::ID.ry(a).mv(x, h, r - t / 2.), |m| m.bx(wide * 1.7, 0.3, t * 0.95)), 1 if k == 0 => m.at(Xf::ID.ry(a).mv(0., h, r - t / 2.), |m| m.bx(2. * r + 0.08, 0.14, t + 0.1)), 2 if side != 0 || x.abs() > open => m.at(Xf::ID.ry(a).mv(x, 0., r - t / 2.), |m| m.bx(0.22, h + 0.12, t + 0.1)), _ => {} } } } m.col(mul(pale, 0.9)).at(Xf::ID.mv(0., h - 0.35, r - t / 2.), |m| m.bx(2. * open, 0.35, t)); m.glow(acc, 0.4); for x in [-open, open] { m.at(Xf::ID.mv(x, 0.2, r), |m| m.bx(0.06, 1.7, 0.03)); } });
                boxes += &format!("[{}],", walls.iter().map(|w| format!("[{},{},{},{}]", w[0], w[1], w[2], w[3])).collect::<Vec<_>>().join(","));
                let k = i as f32 - (n as f32 - 1.) / 2.; let o = s.at(s.w / 2. + if k < 0. { -1. } else { 1. } * (1.3 + k.abs() * 1.1), 0., s.d / 2. + most + 0.55); b.grow("works_post", Space::over([o[0] - 0.14, o[2] - 0.14, o[0] + 0.14, o[2] + 0.14], c[1], 0.75, 0), pen); b.part_of(sid, "lever", [o[0], c[1] + 0.7, o[2]], ry, |m| { m.col(look.wood).beam([0., 0., 0.], [0., 0.6, 0.], 0.04, 6); m.col(hue).at(Xf::ID.mv(0., 0.62, 0.), |m| m.blob(0.1, 0.1, 0.1, 9, 0., 1)); }); b.work(sid, i, [o[0], c[1] + 1.15, o[2]]);
            }
            format!("{},\"mid\":[{},{},{}],\"face\":{},\"tall\":{h},\"walls\":[{}]", links(l), c[0], c[1], c[2], s.q, boxes.trim_end_matches(','))
        }
    }
}
fn mix3(a: V3, b: V3, t: f32) -> V3 { lerp(a, b, t) }
/// Each wheel of a tally has a plate of its own shape and colour, and so has the stone that says what it should show.
fn plate(i: usize) -> (f32, f32) { [(0.5, 1.1), (0.4, 0.8), (0.56, 0.7), (0.34, 1.2), (0.5, 0.95)][i % 5] }
/// Where the `k`th mark is on it.
fn pip(k: usize) -> (f32, f32) { [(0., 0.), (-0.11, 0.14), (0.11, 0.14), (-0.11, -0.14), (0.11, -0.14)][k] }

fn clue(b: &mut B, how: &Made, i: usize, s: &Space, pen: Pen, sid: usize) {
    b.grow("clue_stone", s.part(0., 0., 0., s.w, s.h, 0.1), pen); let ry = s.q as f32 * PI / 2.; let look = b.m.look.clone(); let acc = look.made.unwrap_or(look.lamp);
    match how {
        Figure(_, p) => { let e = (s.w - 0.24) / 8.; let p = *p; b.part_of(sid, "sign", s.at(s.w / 2., 1.3, 0.11), ry, |m| { m.glow(lerp(look.trim, acc, 0.45), 0.12); for y in 0..8 { for x in 0..8 { if p[y] >> x & 1 == 1 { m.at(Xf::ID.mv((x as f32 - 3.5) * e, (3.5 - y as f32) * e - e / 2., 0.), |m| m.bx(e, e, 0.03)); } } } }); }
        Bells(p, _) => { let n = p.tune.len(); let (tune, bells) = (p.tune.clone(), p.n); b.part_of(sid, "sign", s.at(s.w / 2., 1.25, 0.11), ry, |m| { m.glow(hex(0xc9963a), 0.12); for (k, t) in tune.iter().enumerate() { let size = mix(1.15, 0.5, *t as f32 / (bells - 1) as f32) * 0.55; m.at(Xf::ID.mv((k as f32 - (n as f32 - 1.) / 2.) * 0.34, 0.25 - 0.5 * size, 0.).sc(size, size, 0.3), |m| m.lathe(&[(0.27, 0.), (0.2, 0.14), (0.16, 0.36), (0.08, 0.47), (0., 0.5)], 10)); } }); b.hot_of(sid, "hear", s.at(s.w / 2., 1.25, 0.2), 2.6, "null"); }
        Tally(p, _) => { let n = p.want[i] as usize; let h = plate(i); b.part_of(sid, "sign", s.at(s.w / 2., 0.55, 0.1), ry, |m| { m.col(TELL[i]).bx(h.0.min(s.w - 0.06), h.1, 0.04); m.glow([1., 0.9, 0.7], 0.25); for k in 0..n { let e = pip(k); m.at(Xf::ID.mv(e.0, h.1 / 2. + e.1, 0.03), |m| m.blob(0.05, 0.05, 0.02, 8, 0., 1)); } }); }
        _ => {}
    }
}
