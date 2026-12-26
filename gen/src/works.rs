//! Great works, what the Makers left, and the places that open to a puzzle.
use crate::grow::{Decay, Space};
use crate::house::{Job, State};
use crate::kit::*;
use crate::mesh::*;
use crate::noise::*;
use crate::people::*;
use crate::puzzle;
use crate::sites::{Place, B, GIFTS};
use crate::world::World;
use std::f32::consts::{PI, TAU};

const WHOLE: Wear = &|_, _| f32::MAX;
fn gap(u0: f32, u1: f32, y1: f32) -> Hole { Hole { u0, u1, y0: 0.1, y1, blocked: false } }
fn lamp(b: &mut B, x: f32, y: f32, z: f32) { let p = b.m.pen(); let p = b.m.tagged(p, &["lived"]); b.grow("lantern", Space::over([x - 0.1, z - 0.1, x + 0.1, z + 0.1], y, 0.34, 0), p); }

/// Work too big for any one reason, raised when a town was at its proudest. A gift is kept wherever the rules ask for a `prize`.
pub fn great(b: &mut B, w: &mut World, p: &mut Place) {
    let st = p.st; let ruin = match st.fate { Fate::Fallen => 0.45, Fate::Empty => 0.2, _ => 0. }; let f = &st.founders; b.as_folk(f);
    let shore = w.ground(p.s.x, p.s.z).w[0].0.form == 4 || p.s.base < 14. && st.trade == Trade::Harbour; let mut pen = b.m.pen(); if shore { pen = b.m.tagged(pen, &["shore"]); }
    let kind = b.m.word("great_work", pen);
    if ["keep", "signal_tower", "lighthouse"].contains(&kind) {
        let state = State { ruin, lived: false, ..Default::default() }; let half = match kind { "keep" => 15., "lighthouse" => 5., _ => 4.4 };
        let done = b.build(&Job { plot: [-half, -half, half, half], face: p.quarter, rule: kind, tags: &[], low: f, high: f, state, party: [false; 4], closed: [false; 4], seed: p.s.seed });
        if kind == "lighthouse" {
            let pen = b.m.pen(); b.grow("lamp_house", Space::over([-1.9, -1.9, 1.9, 1.9], done.deck, 4.2, p.quarter), pen);
            if p.lived { b.part("lamp", [0., done.deck + 2., 0.], 0., |m| { m.glow(hex(0xfff0b8), 1.).blob(0.7, 0.9, 0.7, 12, 0., 1); }); }
        }
        let id = p.g.n(GIFTS); b.gift_on_plinth([1.6, done.deck, 1.6], id, f.look.trim, p.acc);
    } else {
        b.m.decay = Decay { ruin, seed: p.s.seed, mid: [0.; 2], half: [20.; 2], turn: p.g.r(0., TAU), tall: 14. }; b.m.k.g = Rng::new(p.s.seed);
        let pen = b.m.pen(); b.grow(kind, Space::over([-19.5, -19.5, 19.5, 19.5], 0., 24., p.quarter), pen); b.m.decay = Decay::NONE;
    }
    for at in std::mem::take(&mut b.prizes) { let id = p.g.n(GIFTS); b.gift_on_plinth(at, id, f.look.trim, p.acc); }
}

/// A door that a solved puzzle opens, and what is behind it.
pub fn gate(b: &mut B, x: f32, z: f32, w: f32, h: f32, along_x: bool, c: V3, acc: V3) { b.part("door", [x, 0.12, z], if along_x { 0. } else { PI / 2. }, |m| { m.col(c).bx(w * 2., h, 0.22); m.glow(acc, 0.25).at(Xf::ID.mv(0., h * 0.55, 0.13).rx(PI / 2.), |m| m.lathe(&[(0.34, 0.), (0.34, 0.03), (0.26, 0.03)], 20)); m.at(Xf::ID.mv(0., h * 0.55, -0.13).rx(PI / 2.), |m| m.lathe(&[(0.34, 0.), (0.34, 0.03), (0.26, 0.03)], 20)); }); let (a, d) = if along_x { (w, 0.14) } else { (0.14, w) }; b.say("door", &format!("[{},{},{},{},{},{}]", x - a, 0., z - d, x + a, h + 0.12, z + d)); }

/// The wheels of a lock, in a row along x, facing +z.
pub fn lock(b: &mut B, x: f32, y: f32, z: f32, level: usize, c: V3, acc: V3) {
    let mut g = Rng::new(b.m.k.g.u()); let p = puzzle::lock(&mut g, level); let n = p.m.len(); let gap = 0.86;
    for i in 0..n { let o = x + (i as f32 - (n as f32 - 1.) / 2.) * gap; b.m.k.of(CARVED, [0.8, 0.72, 0.5]).lit(0.15).how(AIR).stand(o, y + 0.44, z + 0.03, 0.03, 0.09, 0.04);
        b.part("dial", [o, y, z + 0.05], 0., |m| { m.col(mul(c, 0.8)).at(Xf::ID.rx(PI / 2.), |m| m.lathe(&[(0.4, 0.), (0.4, 0.07), (0.33, 0.1), (0.3, 0.07), (0., 0.07)], 24)); m.col([0.05, 0.05, 0.055]).at(Xf::ID.rx(PI / 2.), |m| m.lathe(&[(0.09, 0.06), (0.09, 0.16), (0., 0.17)], 12)); m.glow(acc, 0.9).at(Xf::ID.mv(0., 0.2, 0.09), |m| m.bx(0.07, 0.14, 0.03)); m.col([0.07, 0.065, 0.06]); for k in 1..p.m[i] { let a = k as f32 / p.m[i] as f32 * TAU; m.at(Xf::ID.rz(a).mv(0., 0.27, 0.09), |m| m.bx(0.035, 0.07, 0.02)); } });
        b.part("bar", [o, y - 0.47, z + 0.1], 0., |m| { m.col([0.1, 0.06, 0.04]).bx(0.34, 0.07, 0.07); });
        b.hot("dial", [o, y, z + 0.15], 2.6, "Turn the wheel", &i.to_string()); }
    let link = p.link.iter().map(|l| format!("[{}]", l.iter().map(|(j, d)| format!("[{j},{d}]")).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(","); let jam = p.jam.iter().map(|j| j.map_or("null".into(), |(w, p)| format!("[{w},{p}]"))).collect::<Vec<_>>().join(",");
    b.say("lock", &format!("{{\"m\":{:?},\"link\":[{link}],\"jam\":[{jam}],\"set\":{:?},\"sol\":{:?}}}", p.m, p.start, p.sol));
}
/// A floor of posts, some with mirrors, and light let in at one side. `o` is the corner; cells are `u` across.
pub fn light(b: &mut B, o: V3, u: f32, level: usize, c: V3, acc: V3) {
    let mut g = Rng::new(b.m.k.g.u()); let p = puzzle::light(&mut g, level); let n = p.n; let at = |k: usize| [o[0] + (k % n) as f32 * u, o[1], o[2] + (k / n) as f32 * u]; let y = o[1] + 1.25;
    for &k in &p.stones { let a = at(k); let h = g.r(1.7, 2.3); b.m.k.of(CARVED, mul(c, 0.8)).stand(a[0], o[1] - 0.2, a[2], 0.3, h, 0.3); }
    for (i, &k) in p.mirrors.iter().enumerate() { let a = at(k); b.m.k.of(CARVED, c).stand(a[0], o[1] - 0.2, a[2], 0.2, 1., 0.2); b.part("mirror", [a[0], y, a[2]], 0., |m| { m.col([0.35, 0.25, 0.1]).at(Xf::ID.mv(0., -0.36, 0.), |m| m.bx(0.66, 0.72, 0.05)); m.glow([0.75, 0.85, 0.9], 0.18); for s in [-0.03f32, 0.03] { m.at(Xf::ID.mv(0., -0.31, s), |m| m.bx(0.56, 0.62, 0.012)); } }); b.hot("mirror", [a[0], y, a[2]], 2.6, "Turn the mirror", &i.to_string()); }
    for &k in &p.lamps { let a = at(k); b.m.k.of(METAL, [0.16, 0.12, 0.05]).how(AIR).stand(a[0], o[1], a[2], 0.03, 1., 0.03); b.part("bulb", [a[0], y, a[2]], 0., |m| m.glow(acc, 0.12).blob(0.15, 0.2, 0.15, 10, 0., 1)); }
    let a = at(p.end); b.m.k.of(CARVED, c).stand(a[0], o[1] - 0.2, a[2], 0.34, 1.05, 0.34); b.part("prism", [a[0], y, a[2]], 0.4, |m| m.glow([0.7, 0.8, 0.9], 0.15).lathe(&[(0., -0.34), (0.24, -0.12), (0.24, 0.16), (0., 0.44)], 6));
    let s = [o[0] - u, o[2] + p.row as f32 * u]; b.m.k.of(CARVED, c).stand(s[0] - 0.1, o[1] - 0.2, s[1], 0.3, 1.2, 0.3).of(METAL, [0.3, 0.2, 0.07]).stand(s[0] - 0.1, y - 0.24, s[1], 0.26, 0.48, 0.26).of(GLASS, hex(0xfff0c8)).lit(1.).how(AIR).stand(s[0] + 0.17, y - 0.1, s[1], 0.02, 0.2, 0.1);
    let link = p.link.iter().map(|l| format!("{l:?}")).collect::<Vec<_>>().join(","); b.say("light", &format!("{{\"n\":{n},\"row\":{},\"o\":[{},{y},{}],\"u\":{u},\"mirrors\":{:?},\"lamps\":{:?},\"stones\":{:?},\"end\":{},\"link\":[{link}],\"set\":{},\"sol\":{:?}}}", p.row, o[0], o[2], p.mirrors, p.lamps, p.stones, p.end, p.start, p.sol));
}

/// What the Makers left. One geometry runs through all of it in any one world: how many sides, how it tapers, how it leans.
pub fn makers(b: &mut B, world: u32, p: &mut Place) {
    let face = p.face(); let g = &mut p.g;
    let mut w = Rng::new(hash(world, 5, 5, 506)); let fold = 3 + w.n(5); debug_assert_eq!(fold, crate::words::makers_fold(world)); let hue = [hex(0x3f6f74), hex(0x5a4a78), hex(0x7a6a3c), hex(0x2f3f4c), hex(0x6a3f4a), hex(0x4f6a58)][w.n(6)]; let glow = hex([0x7fe8ff, 0xffb46b, 0xb6ff9a, 0xff8ad0, 0xfff0a0][w.n(5)]); let lean = w.r(-0.32, 0.32); let taper = w.r(0.62, 0.92); let slab = w.r(0.25, 1.1); let habit = w.n(4);
    let h = g.r(16., 38.); let r = g.r(4.5, 8.); let tiers = 5 + g.n(5); let hue = mul(hue, 0.6);
    for t in 0..tiers { let k = t as f32 / tiers as f32; let y = k * h; let hh = h / tiers as f32; for i in 0..fold { let a = face + (i as f32 + match habit { 2 => k * 1.3, 3 => k * 0.35 * lean.signum(), _ => 0. }) / fold as f32 * TAU; let c = mul(hue, g.r(0.85, 1.2)); // four habits: spires that lean together, a cage that swells, a twist, a crown
            let d = match habit { 0 => mix(r, 1.1, k.powf(0.8)), 1 => r * (0.45 + 0.75 * (k * PI).sin()), 2 => r * taper.powf(t as f32 * 0.6), _ => mix(r * 0.5, r * 1.25, k * k) }; let w = slab * mix(1., 0.35, k); let reach = |q: f32| mix(d, match habit { 0 => mix(r, 1.1, (k + q / tiers as f32).powf(0.8)), _ => d }, 1.);
            let _ = reach; b.m.k.of(MAKER, c).stand(a.cos() * d, y - if t == 0 { 2. } else { 0. }, a.sin() * d, w * 0.6 + 0.12, hh * 1.04 + if t == 0 { 2. } else { 0. }, w + 0.3).turn(0, -a);
            if t % 2 == 1 { b.m.k.of(GLASS, glow).lit(0.65).how(AIR).stand(a.cos() * (d + w * 0.6 + 0.13), y + hh * 0.1, a.sin() * (d + w * 0.6 + 0.13), 0.02, hh * 0.8, 0.045).turn(0, -a); }
            if t % 3 == 2 { let a2 = a + TAU / fold as f32; let (p, q) = ([a.cos() * d, y, a.sin() * d], [a2.cos() * d, y, a2.sin() * d]); let l = (p[0] - q[0]).hypot(p[2] - q[2]) / 2.; b.m.k.of(MAKER, mul(hue, 1.3)).stand((p[0] + q[0]) / 2., y, (p[2] + q[2]) / 2., 0.14, 0.24, l).turn(0, -(q[0] - p[0]).atan2(q[2] - p[2]) * -1.); } } }
    let core = mul(hue, 0.6); b.m.k.of(MAKER, core).stand(0., -1., 0., 1.6, 1.5, 1.6).stand(0., 0.5, 0., 1.1, 0.4, 1.1); b.gift_on_plinth([0., 0.9, 0.], g.n(GIFTS), hue, glow); b.say("maker", &format!("[{},{},{}]", glow[0], glow[1], glow[2])); b.say("tall", &h.to_string());
}

/// A barrow: earth over a stone room, shut with a puzzle. Older than the town, usually.
pub fn vault(b: &mut B, p: &mut Place) {
    let st = p.st; let look = &st.founders.look; let c = mul(look.trim, 0.8); let wall = Style { wall: STONE, wallc: c, proud: 0.05, ..look.clone() }; let (hw, h) = (3.6, 3.1); let g = &mut p.g;
    // two rooms, one behind the other
    for x in [-hw, hw] { b.m.k.wall(true, x, -8.5, 6.5, -1., h, 0.6, &wall, &[], x.signum() * -1., WHOLE); }
    for (z, holes) in [(-8.2, vec![]), (6.2, vec![gap(-0.8, 0.8, 2.2)]), (-2.2, vec![gap(1.6, 2.9, 2.3)])] { b.m.k.wall(false, z, -hw, hw, -1., h, 0.6, &wall, &holes, 1., WHOLE); }
    b.m.k.room = 1; b.m.k.of(CARVED, mul(c, 0.8)).how(SMOOTH).span([-hw, -1., -8.5], [hw, 0.1, 6.5]);
    for i in 0..10 { let z = -8.5 + i as f32 * 1.5; b.m.k.of(CARVED, mul(c, g.r(0.8, 1.))).span([-hw - 0.4, h, z], [hw + 0.4, h + 0.5, z + 1.48]); }
    b.m.k.room = 0; let earth = [0.13, 0.1, 0.06];
    for i in 0..4 { let e = 3.6 - i as f32 * 1.15; let y = [-2., 1.3, 2.5, 3.5][i]; let top = [1.35, 2.55, 3.55, 4.1][i]; b.m.k.of(SOIL, earth).span([-hw - e, y, -8.8 - e], [-hw - 0.3, top, 6.2]).span([hw + 0.3, y, -8.8 - e], [hw + e, top, 6.2]).span([-hw - 0.3, y, -8.8 - e], [hw + 0.3, top, -8.5]); }
    b.m.k.of(SOIL, earth).span([-hw - 0.2, h + 0.5, -8.8], [hw + 0.2, 4.1, 5.9]);
    gate(b, 2.25, -2.2, 0.68, 2.2, true, mul(c, 0.7), p.acc); lock(b, -0.9, 1.35, -1.86, p.level, mul(c, 1.1), hex(0xffc46b));
    lamp(b, -3., 1.7, 1.); lamp(b, 3., 1.7, 3.); lamp(b, -2.9, 1.7, -7.);
    b.m.k.of(CARVED, c).stand(0., 0.1, -5.4, 0.7, 0.75, 1.3).stand(0., 0.85, -5.4, 0.78, 0.14, 1.4).of(WOOD, look.wood).stand(2.3, 0.1, -7.4, 0.5, 0.62, 0.35);
    let id = p.g.n(GIFTS); b.gift_on_plinth([-2., 0.1, -7.2], id, c, p.acc); b.carrier([2.3, 0.75, -7.4], [3, 1, 3, 2][p.g.n(4)]); b.person(0., 9.2, 0.);
}

/// A place for watching the sky, whose tower opens to light.
pub fn sky(b: &mut B, p: &mut Place) {
    let look = &p.st.heirs.look; b.as_folk(&p.st.heirs); let c = look.trim;
    b.m.k.of(CARVED, mul(c, 0.75)).how(SMOOTH).stand(-1.4, -1.5, 2.2, 8.6, 1.6, 6.8);
    for i in 0..9 { for j in 0..7 { let k = mul(c, p.g.r(0.72, 0.95)); b.m.k.of(CARVED, k).how(AIR).stand(-9. + i as f32 * 1.9, 0.08, -3.6 + j as f32 * 1.9, 0.93, 0.03, 0.93); } }
    light(b, [-5.2, 0.1, -1.6], 1.9, p.level, c, p.acc);
    let r = [-3., -13., 3., -7.]; let s = Style { wall: STONE, wallc: mul(c, 0.92), ..look.clone() }; let h = 7.;
    for (z, v, u0, u1, out) in [(true, 2.75, -13., -7., 1.), (true, -2.75, -13., -7., -1.), (false, -7.25, -2.5, 2.5, 1.), (false, -12.75, -2.5, 2.5, -1.)] { let holes = if v == -7.25 { vec![gap(-0.75, 0.75, 2.35)] } else { vec![] }; b.m.k.wall(z, v, u0, u1, -1., h, 0.5, &s, &holes, out, WHOLE); }
    let pen = b.m.pen(); let pen = b.m.named(pen, "observatory"); for q in 0..4 { let s = Space::over(r, 0., h, q); b.grow("corner", s.part(s.w - 0.5, 0., s.d - 0.5, 0.5, h, 0.5), pen); }
    for i in 0..7 { let a = i as f32 / 7. * 1.45; let q = 3.3 * a.cos(); let y = h + 3.3 * a.sin(); b.m.k.of(METAL, [0.16, 0.24, 0.2]).stand(0., y, -10., q, 0.75, q).stand(0., y, -10., q * 0.98, 0.75, q * 0.98).how(AIR).turn(0, 0.785); }
    b.m.k.of(METAL, [0.4, 0.28, 0.1]).how(AIR).beam([0., h + 2.2, -10.], [0., h + 4.4, -5.4], 0.28);
    gate(b, 0., -7.25, 0.78, 2.25, true, mul(c, 0.72), p.acc); let id = p.g.n(GIFTS); b.gift_on_plinth([0., 0.1, -10.5], id, c, p.acc);
    let pen = b.m.tagged(pen, &["lived"]); for x in [-2.4, 0.8] { b.grow("shelf", Space::over([x, -12.48, x + 1.6, -12.1], 0.1, 1.9, 0), pen); }
    lamp(b, 2.2, 1.7, -9.);
}
