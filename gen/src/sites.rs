//! Builds each place from its people's story: blocks to stand on and climb, parts that move, and things to touch.
use crate::grow::{Call, Maker, Pen, Space};
use crate::house::{self, Built, Job};
use crate::kit::*;
use crate::mesh::*;
use crate::people::*;
use crate::words::{self, q};
use crate::world::*;
use crate::{outdoors, town, works};
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

pub const GIFTS: usize = 8; // feather, floats, greaves, coil, vine seed, slow glass, bell, glider: `GIFT` in site/game.js, in the same order

/// A place being built: its blocks, its moving parts, and what the page needs to know about it, as JSON.
pub struct B { pub mesh: Mesh, pub m: Maker, parts: String, hots: String, solids: String, folk: String, smoke: String, ways: String, extra: String, /** where the rules want a gift kept */ pub prizes: Vec<V3> }
impl B {
    /// A piece that moves, or that no block could make.
    pub fn part(&mut self, name: &str, p: V3, ry: f32, f: impl FnOnce(&mut Mesh)) { let o = self.mesh.v.len() / 7; f(&mut self.mesh); let c = self.mesh.v.len() / 7 - o; let _ = write!(self.parts, "{{\"n\":{},\"o\":{o},\"c\":{c},\"p\":[{},{},{}],\"ry\":{ry}}},", q(name), p[0], p[1], p[2]); }
    pub fn hot(&mut self, act: &str, p: V3, r: f32, label: &str, data: &str) { let _ = write!(self.hots, "{{\"act\":{},\"p\":[{},{},{}],\"r\":{r},\"label\":{},\"d\":{}}},", q(act), p[0], p[1], p[2], q(label), if data.is_empty() { "null" } else { data }); }
    /// Upright cylinder, for parts that are not blocks.
    pub fn cyl(&mut self, x: f32, z: f32, r: f32, y0: f32, y1: f32) { let _ = write!(self.solids, "[{x},{z},{r},{y0},{y1}],"); }
    pub fn say(&mut self, k: &str, v: &str) { let _ = write!(self.extra, ",\"{k}\":{v}"); }
    pub fn person(&mut self, x: f32, z: f32, ry: f32) { let s = self.m.k.g.u() % 1_000_000; let _ = write!(self.folk, "[{x},{z},{ry},{s},[]],"); }
    pub fn gift_on_plinth(&mut self, p: V3, id: usize, c: V3, acc: V3) { self.m.k.of(CARVED, c).stand(p[0], p[1], p[2], 0.34, 0.8, 0.34).stand(p[0], p[1] + 0.8, p[2], 0.42, 0.1, 0.42); self.part("gift", [p[0], p[1] + 1.25, p[2]], 0., |m| gift(m, id, acc)); self.hot("take", [p[0], p[1] + 1.2, p[2]], 3.2, "", &id.to_string()); }
    /// 0 a cord belt, 1 a tool belt, 2 a satchel, 3 a pack
    pub fn carrier(&mut self, p: V3, kind: usize) { let hide = hex([0x9a8460, 0x6b4226, 0x7a5236, 0x5d6b48][kind]); self.part("carrier", p, 0.6, |m| match kind { 0 | 1 => { m.col(hide).at(Xf::ID.rx(PI / 2.).mv(0., 0., 0.), |m| m.torus(0.17, 0.028 + 0.012 * kind as f32, 16, 5, 0., TAU)); if kind == 1 { for a in [0.6f32, 2.2, 4.] { m.at(Xf::ID.mv(a.cos() * 0.2, -0.07, a.sin() * 0.2).ry(-a), |m| m.bx(0.07, 0.13, 0.12)); } } } 2 => { m.col(hide).bx(0.36, 0.26, 0.12); m.col(mul(hide, 0.75)).at(Xf::ID.mv(0., 0.14, 0.02), |m| m.bx(0.38, 0.14, 0.12)); m.at(Xf::ID.mv(0., 0.26, 0.), |m| m.torus(0.17, 0.014, 10, 4, 0., PI)); } _ => { m.col(hide).bx(0.42, 0.52, 0.24); m.col(mul(hide, 0.8)).at(Xf::ID.mv(0., 0.52, 0.), |m| m.bx(0.4, 0.08, 0.26)); m.at(Xf::ID.mv(0., 0.06, 0.16), |m| m.bx(0.3, 0.22, 0.08)); m.col(hex(0xa89060)).at(Xf::ID.mv(-0.24, 0.66, 0.).rz(-PI / 2.), |m| m.cyl(0.08, 0.08, 0.48, 8)); } }); self.hot("wear", [p[0], p[1] + 0.2, p[2]], 3., "", &kind.to_string()); }
    pub fn flame(&mut self, p: V3, s: f32) { self.part("flame", p, 0., |m| { m.glow(hex(0xff8a2a), 1.).lathe(&[(0.36 * s, 0.), (0.42 * s, 0.25 * s), (0.16 * s, 0.8 * s), (0., 1.15 * s)], 6); m.glow(hex(0xffe08a), 1.).lathe(&[(0.2 * s, 0.), (0.24 * s, 0.2 * s), (0., 0.75 * s)], 5); }); }

    /// Puts up a building, and notes what it leaves: smoke, people, bags, and the ways through it.
    pub fn build(&mut self, job: &Job) -> Built {
        let mut h = house::build(&mut self.m, job); let calls = std::mem::take(&mut h.calls); self.answer(calls);
        for s in &h.smokes { let _ = write!(self.smoke, "[{},{},{}],", s[0], s[1], s[2]); }
        for w in &h.ways { let _ = write!(self.ways, "[{}],", w.iter().flatten().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(",")); }
        h
    }
    /// Follows a rule out of doors, and answers what it asks for.
    pub fn grow(&mut self, rule: &str, at: Space, pen: Pen) { let n = self.m.calls.len(); self.m.grow(rule, at, pen); let calls = self.m.take(n); self.answer(calls); }
    fn answer(&mut self, calls: Vec<Call>) {
        for c in calls {
            let (p, f) = (c.at.middle(), c.at.facing());
            match c.word {
                "someone" => self.person(p[0], p[2], f[0].atan2(f[1])),
                "smoke" => { let _ = write!(self.smoke, "[{},{},{}],", p[0], p[1], p[2]); }
                "prize" => self.prizes.push(p),
                "bag" => { let kind = self.m.k.g.n(4); self.carrier([p[0], p[1] + if kind < 2 { 0.1 } else { 0. }, p[2]], kind); }
                _ => {}
            }
        }
    }
    /// Turns to a people's ways.
    pub fn as_folk(&mut self, f: &Folk) { self.m.habit = f.habit.clone(); self.m.look = f.look.clone(); }
}

pub fn gift(m: &mut Mesh, id: usize, acc: V3) {
    let white = hex(0xfff7e8); let wood = hex(0x7a4f33); let gold = hex(0xf0b63a);
    match id {
        0 => { m.glow(white, 0.25).beam([0., -0.36, 0.], [0.1, 0.4, 0.], 0.015, 4); for i in 0..9 { let t = i as f32 / 9.; let y = -0.18 + 0.56 * t; let w = 0.17 * (1.1 - t); let x = 0.03 + 0.07 * t; m.leaf([x, y, 0.], [x + w, y + 0.14, 0.], 0.045, 0.); m.leaf([x, y, 0.], [x - w, y + 0.14, 0.], 0.045, 0.); } }
        1 => for s in [-0.16, 0.16] { m.at(Xf::ID.mv(s, -0.25, 0.), |m| { m.col(hex(0x5f8f6a)).bx(0.17, 0.1, 0.42); m.at(Xf::ID.mv(0., 0.08, -0.12), |m| { m.lathe(&[(0.1, 0.), (0.12, 0.36), (0.15, 0.4)], 8); }); m.col(gold).beam([-0.1, 0.4, -0.12], [0.1, 0.4, -0.12], 0.03, 4); }); },
        2 => for x in [-0.15f32, 0.15] { m.col(hex(0x4a4652)).at(Xf::ID.mv(x, -0.3, 0.), |m| m.lathe(&[(0.1, 0.), (0.12, 0.3), (0.09, 0.62)], 8)); m.glow(gold, 0.5); for y in [-0.2f32, 0., 0.2] { m.at(Xf::ID.mv(x, y, 0.).rx(PI / 2.), |m| m.torus(0.125, 0.014, 12, 4, 0., TAU)); } },
        3 => { m.col(gold); let p: Vec<V3> = (0..=60).map(|i| { let a = i as f32 * 0.52; [a.cos() * 0.17, -0.32 + i as f32 * 0.0108, a.sin() * 0.17] }).collect(); m.tube(&p, &[0.024; 61], 5); m.col(hex(0x4a4652)); for y in [-0.38, 0.3] { m.at(Xf::ID.mv(0., y, 0.), |m| m.cyl(0.21, 0.21, 0.06, 10)); } }
        4 => { m.col(hex(0xb98d5c)).blob(0.24, 0.26, 0.2, 9, 0.05, 2); m.at(Xf::ID.mv(0., 0.24, 0.), |m| { m.lathe(&[(0.06, 0.), (0.15, 0.16)], 8); }); m.glow(hex(0x8ed05a), 0.6); for i in 0..3 { m.at(Xf::ID.mv(-0.07 + 0.07 * i as f32, 0.38, 0.02), |m| m.blob(0.05, 0.07, 0.05, 6, 0., 1)); } }
        5 => { m.col(wood); for y in [-0.36, 0.3] { m.at(Xf::ID.mv(0., y, 0.), |m| m.cyl(0.2, 0.2, 0.06, 8)); } for i in 0..3 { let a = i as f32 / 3. * TAU; m.beam([a.cos() * 0.17, -0.32, a.sin() * 0.17], [a.cos() * 0.17, 0.32, a.sin() * 0.17], 0.015, 4); } m.glow(gold, 0.5).lathe(&[(0.13, -0.28), (0.1, -0.14), (0.02, 0.), (0.1, 0.14), (0.13, 0.28)], 8); }
        6 => { m.glow(gold, 0.15).lathe(&[(0.28, -0.28), (0.2, -0.12), (0.16, 0.12), (0.08, 0.22), (0., 0.24)], 10); m.col(wood).beam([0., 0.22, 0.], [0., 0.44, 0.], 0.035, 5); m.at(Xf::ID.mv(0., -0.28, 0.), |m| m.blob(0.06, 0.06, 0.06, 6, 0., 1)); }
        _ => { m.glow(white, 0.3); for s in [-1., 1.] { m.tri([0., 0., 0.4], [0., -0.05, -0.3], [s * 0.42, 0.2, -0.24]); } m.col(acc).tri([0., 0., 0.4], [0., -0.17, -0.12], [0., -0.03, -0.3]); }
    }
}

/// What everything built at one place goes by.
pub struct Place<'a> { pub i: i32, pub j: i32, pub s: Site, pub st: &'a Story, pub g: crate::noise::Rng, pub lived: bool, /** how far gone it is, 0 to 1 */ pub gone: f32, pub level: usize, pub quarter: usize, pub rock: V3, pub pale: V3, pub dark: V3, pub acc: V3, pub trunk: V3, pub flower: V3, pub sand: V3, pub water: V3, pub soil: V3 }
impl<'a> Place<'a> {
    fn new(i: i32, j: i32, s: Site, st: &'a Story, gr: &Ground) -> Place<'a> {
        let mut g = crate::noise::Rng::new(s.seed ^ 77); let quarter = g.n(4); let pal = &gr.w[0].0.pal; let rock = World::blend(gr, 3);
        let gone = match st.fate { Fate::Living => 0., Fate::Fading => 0.12, Fate::Empty => 0.35, Fate::Fallen => 0.65 };
        Place { i, j, s, st, lived: st.fate <= Fate::Fading, gone, level: ((i as f32).hypot(j as f32) / 6.) as usize, quarter, rock, pale: lerp(rock, hex(0xf3ead8), 0.55), dark: mul(rock, 0.45), acc: pal[8], trunk: pal[7], flower: pal[5], sand: World::blend(gr, 4), water: World::blend(gr, 12), soil: World::blend(gr, 2), g }
    }
    pub fn face(&self) -> f32 { self.quarter as f32 * PI / 2. }
    /// The founders, or whoever came after.
    pub fn folk(&mut self) -> &'a Folk { if self.g.yes(0.5) { &self.st.founders } else { &self.st.heirs } }
}

/// Returns the site as JSON; vertices of moving parts go in `out`, blocks in `blocks`.
pub fn build(w: &mut World, i: i32, j: i32, out: &mut Vec<f32>, blocks: &mut Vec<f32>) -> String {
    let s = w.site(i, j); let d = w.domain(i, j); let st = &d.story; let gr = w.ground(s.x, s.z);
    let mut b = B { mesh: Mesh::new(), m: Maker::new(s.seed, st.founders.habit.clone(), st.founders.look.clone()), parts: String::new(), hots: String::new(), solids: String::new(), folk: String::new(), smoke: String::new(), ways: String::new(), extra: String::new(), prizes: vec![] };
    let mut p = Place::new(i, j, s, st, &gr);
    match s.kind {
        Kind::Empty => {}
        Kind::Town => town::town(&mut b, w, &mut p),
        Kind::Farm => outdoors::farm(&mut b, &mut p),
        Kind::Graves => outdoors::graves(&mut b, &mut p),
        Kind::Quarry => outdoors::quarry(&mut b, &mut p),
        Kind::Beacon => outdoors::beacon(&mut b, &mut p),
        Kind::Shrine => outdoors::shrine(&mut b, &mut p),
        Kind::Ruin => outdoors::ruin(&mut b, &mut p),
        Kind::Camp => outdoors::camp(&mut b, &mut p),
        Kind::Table => outdoors::table(&mut b, w, &mut p),
        Kind::Geyser => outdoors::geyser(&mut b, &mut p),
        Kind::Mill => crate::mill::mill(&mut b, &mut p),
        Kind::Landmark => works::great(&mut b, w, &mut p),
        Kind::Relic => works::makers(&mut b, w.seed, &mut p),
        Kind::Vault => works::vault(&mut b, &mut p),
        Kind::Sky => works::sky(&mut b, &mut p),
    }
    let t = |v: &str| format!("[{}]", v.trim_end_matches(',')); let names = b.m.names.list.iter().map(|n| q(n)).collect::<Vec<_>>().join(",");
    out.append(&mut b.mesh.v); pack(&mut b.m.k.b, blocks);
    format!("{{\"i\":{i},\"j\":{j},\"x\":{},\"z\":{},\"y\":{},\"r\":{},\"kind\":\"{:?}\",\"sub\":{},\"seed\":{},\"name\":{},\"alive\":{},\"parts\":{},\"hots\":{},\"solids\":{},\"folk\":{},\"smokes\":{},\"ways\":{},\"pieces\":[{names}]{}}}",
        s.x, s.z, s.base, s.r, s.kind, s.sub, s.seed, q(&words::place(w, i, j)), p.lived, t(&b.parts), t(&b.hots), t(&b.solids), t(&b.folk), t(&b.smoke), t(&b.ways), b.extra)
}

/// Blocks as the page takes them, twelve floats each: middle xyz, turn; half sizes xyz, material + 32 axis + 128 solid + 512 room + 2048 name; colour, glow.
/// The names are in the JSON as `pieces`. The biggest blocks come first, so that far away the rest can be left out. Unpacked by `kindOf` in site/shape.js and `block()` in site/look.js.
pub fn pack(v: &mut [Block], out: &mut Vec<f32>) { v.sort_by(|a, b| { let k = |q: &Block| { let mut h = q.h; h.sort_by(|x, y| y.total_cmp(x)); h[0] * h[1] }; k(b).total_cmp(&k(a)) }); for q in v.iter() { out.extend_from_slice(&[q.p[0], q.p[1], q.p[2], q.ang, q.h[0], q.h[1], q.h[2], (q.mat + 32 * q.axis + 128 * q.solid + 512 * q.room) as f32, q.c[0], q.c[1], q.c[2], q.glow]); } }
