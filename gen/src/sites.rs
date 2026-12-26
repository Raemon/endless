//! Builds each place from its people's story: blocks to stand on and climb, parts that move, and things to touch.
use crate::grow::{Call, Maker, Pen, Space};
use crate::house::{self, Built, Job, Secret};
use crate::kit::*;
use crate::mesh::*;
use crate::people::*;
use crate::words::{self, q};
use crate::world::*;
use crate::tricks::{self, Made};
use crate::{outdoors, places, town};
use std::f32::consts::{PI, TAU};
use std::fmt::Write;

pub const GIFTS: usize = 8; // feather, floats, greaves, coil, vine seed, slow glass, bell, glider: `GIFT` in site/game.js, in the same order

/// A place being built: its blocks, its moving parts, and what the page needs to know about it, as JSON.
pub struct B {
    pub mesh: Mesh, pub m: Maker, parts: String, hots: String, solids: String, folk: String, smoke: String, ways: String, extra: String, pub level: usize,
    /** each secret, as the page wants it */ pub secrets: Vec<String>, /** boxes that are there only before (0) or after (1) a secret is done */ waits: String, /** for each thing to be found, what one does to get it and what it is */ pub known: Vec<(&'static str, &'static str)>,
    /** where the rules want something found, and where there is room for a puzzle */ pub finds: Vec<Call>, pub benches: Vec<Call>, /** the secret that lights the road */ pub lamps: Option<usize>, pub views: bool, parcel: bool, /** what must be done before what is being answered now can be touched */ by: Vec<usize>, /** what must be done before the parts being made now can be seen */ pub veil: Option<usize>, /** where each knob is */ works: Vec<V3>,
}
impl B {
    fn new(seed: u32, f: &Folk, level: usize) -> B { let t = String::new; B { mesh: Mesh::new(), m: Maker::new(seed, f.habit.clone(), f.look.clone()), parts: t(), hots: t(), solids: t(), folk: t(), smoke: t(), ways: t(), extra: t(), level, secrets: vec![], waits: t(), known: vec![], finds: vec![], benches: vec![], lamps: None, views: false, parcel: false, by: vec![], veil: None, works: vec![] } }
    fn add(&mut self, name: &str, p: V3, ry: f32, more: &str, f: impl FnOnce(&mut Mesh)) { let o = self.mesh.v.len() / 7; f(&mut self.mesh); let c = self.mesh.v.len() / 7 - o; if c == 0 { return; } let veil = self.veil.map_or(String::new(), |v| format!(",\"v\":{v}")); let _ = write!(self.parts, "{{\"n\":{},\"o\":{o},\"c\":{c},\"p\":[{},{},{}],\"ry\":{ry}{more}{veil}}},", q(name), p[0], p[1], p[2]); }
    /// A piece that moves, or that no block could make.
    pub fn part(&mut self, name: &str, p: V3, ry: f32, f: impl FnOnce(&mut Mesh)) { self.add(name, p, ry, "", f); }
    /// A piece of what works a secret.
    pub fn part_of(&mut self, sid: usize, name: &str, p: V3, ry: f32, f: impl FnOnce(&mut Mesh)) { self.add(name, p, ry, &format!(",\"s\":{sid}"), f); }
    pub fn hot(&mut self, act: &str, p: V3, r: f32, data: &str) { let by = if self.by.is_empty() { String::new() } else { format!(",\"by\":{:?}", self.by) }; let _ = write!(self.hots, "{{\"act\":{},\"p\":[{},{},{}],\"r\":{r},\"d\":{}{by}}},", q(act), p[0], p[1], p[2], if data.is_empty() { "null" } else { data }); }
    pub fn hot_of(&mut self, sid: usize, act: &str, p: V3, r: f32, data: &str) { let _ = write!(self.hots, "{{\"act\":{},\"p\":[{},{},{}],\"r\":{r},\"d\":{data},\"s\":{sid}}},", q(act), p[0], p[1], p[2]); }
    /// Something to turn, strike or lift: the `i`th knob of a secret.
    pub fn work(&mut self, sid: usize, i: usize, p: V3) { self.works.push(p); self.hot_of(sid, "work", p, 2.6, &i.to_string()); }
    /// Upright cylinder, for parts that are not blocks.
    pub fn cyl(&mut self, x: f32, z: f32, r: f32, y0: f32, y1: f32) { let _ = write!(self.solids, "[{x},{z},{r},{y0},{y1}],"); }
    pub fn say(&mut self, k: &str, v: &str) { let _ = write!(self.extra, ",\"{k}\":{v}"); }
    pub fn person(&mut self, x: f32, z: f32, ry: f32, y: f32) { let s = self.m.k.g.u() % 1_000_000; let _ = write!(self.folk, "[{x},{z},{ry},{s},{y}],"); }
    /// One of the eight, hanging in the air over a spot.
    pub fn gift_at(&mut self, p: V3, id: usize) { let acc = self.m.look.paint; let p = add(p, [0., 0.35, 0.]); self.part("gift", p, 0., |m| gift(m, id, acc)); self.hot("take", p, 3., &id.to_string()); }
    /// 0 a cord belt, 1 a tool belt, 2 a satchel, 3 a pack
    pub fn carrier(&mut self, p: V3, kind: usize) { let hide = hex([0x9a8460, 0x6b4226, 0x7a5236, 0x5d6b48][kind]); self.part("carrier", p, 0.6, |m| match kind { 0 | 1 => { m.col(hide).at(Xf::ID.rx(PI / 2.).mv(0., 0., 0.), |m| m.torus(0.17, 0.028 + 0.012 * kind as f32, 16, 5, 0., TAU)); if kind == 1 { for a in [0.6f32, 2.2, 4.] { m.at(Xf::ID.mv(a.cos() * 0.2, -0.07, a.sin() * 0.2).ry(-a), |m| m.bx(0.07, 0.13, 0.12)); } } } 2 => { m.col(hide).bx(0.36, 0.26, 0.12); m.col(mul(hide, 0.75)).at(Xf::ID.mv(0., 0.14, 0.02), |m| m.bx(0.38, 0.14, 0.12)); m.at(Xf::ID.mv(0., 0.26, 0.), |m| m.torus(0.17, 0.014, 10, 4, 0., PI)); } _ => { m.col(hide).bx(0.42, 0.52, 0.24); m.col(mul(hide, 0.8)).at(Xf::ID.mv(0., 0.52, 0.), |m| m.bx(0.4, 0.08, 0.26)); m.at(Xf::ID.mv(0., 0.06, 0.16), |m| m.bx(0.3, 0.22, 0.08)); m.col(hex(0xa89060)).at(Xf::ID.mv(-0.24, 0.66, 0.).rz(-PI / 2.), |m| m.cyl(0.08, 0.08, 0.48, 8)); } }); self.hot("wear", [p[0], p[1] + 0.2, p[2]], 3., &kind.to_string()); }
    pub fn flame(&mut self, p: V3, s: f32) { self.part("flame", p, 0., |m| { m.glow(hex(0xff8a2a), 1.).lathe(&[(0.36 * s, 0.), (0.42 * s, 0.25 * s), (0.16 * s, 0.8 * s), (0., 1.15 * s)], 6); m.glow(hex(0xffe08a), 1.).lathe(&[(0.2 * s, 0.), (0.24 * s, 0.2 * s), (0., 0.75 * s)], 5); }); }

    /// Puts up a building, and notes what it leaves: smoke, people, bags, the ways through it, and its secrets.
    pub fn build(&mut self, job: &Job) -> Built {
        let mut h = house::build(&mut self.m, job); let from = self.secrets.len(); let loose = h.secrets.iter().any(|s| s.loose); for s in std::mem::take(&mut h.secrets) { self.keep(s); } let calls = std::mem::take(&mut h.calls);
        let own: Vec<usize> = if loose { vec![] } else { (from..self.secrets.len()).collect() }; self.waiting(from); let sealed = self.m.g.tag("sealed"); let (inside, out): (Vec<Call>, Vec<Call>) = calls.into_iter().partition(|c| c.pen.tags & sealed != 0); self.by = own; self.answer(inside); self.by.clear(); self.answer(out);
        for s in &h.smokes { let _ = write!(self.smoke, "[{},{},{}],", s[0], s[1], s[2]); }
        for w in &h.ways { let _ = write!(self.ways, "[{}],", w.iter().flatten().map(|v| format!("{v:.2}")).collect::<Vec<_>>().join(",")); }
        h
    }
    /// Puts up what shuts a door and what opens it.
    pub fn keep(&mut self, s: Secret) {
        let sid = self.secrets.len(); let g = s.gate; let ry = g.q as f32 * PI / 2.; let look = self.m.look.clone(); let hidden = matches!(s.how, Made::Push); let thick = if hidden { g.d + 0.03 } else { (g.d * 0.6).min(0.2) }; let kind = self.m.k.g.n(4); let pen = self.m.pen(); let was = std::mem::replace(&mut self.m.decay, crate::grow::Decay::NONE);
        let base = g.at(g.w / 2., 0., g.d / 2.); let (w, h) = (g.w + 0.04, g.h);
        self.part_of(sid, if hidden { "slab" } else { "door" }, base, ry, |m| { let c = if hidden { mul(look.wallc, 0.93) } else { [mul(look.trim, 0.7), look.wood, mul(look.paint, 0.8), mul(look.stone, 0.6)][kind] }; m.col(c).bx(w, h, thick); if hidden { return; }
            let glow = look.made.unwrap_or(look.lamp); for side in [-1f32, 1.] { let z = side * (thick / 2. + 0.015); match kind { 0 => m.at(Xf::ID.mv(0., h * 0.55, z).rx(PI / 2.), |m| { m.glow(glow, 0.2).lathe(&[(0.34, -0.01), (0.34, 0.015), (0.26, 0.015)], 20); }), 1 => { m.col([0.09, 0.085, 0.09]); for y in [0.4, 1.1, 1.8] { m.at(Xf::ID.mv(0., y, z), |m| m.bx(w * 0.96, 0.09, 0.03)); } } 2 => { m.col(mul(look.second, 0.9)); for x in [-0.25f32, 0.25] { for y in [0.25, 1.15] { m.at(Xf::ID.mv(x, y, z), |m| m.bx(0.36, 0.72, 0.03)); } } } _ => { m.col(mul(look.trim, 0.85)); for i in 0..4 { m.at(Xf::ID.mv(0., 0.2 + i as f32 * 0.5, z), |m| m.bx(w * (0.9 - 0.16 * i as f32), 0.24, 0.03)); } } } } });
        let r = Space { d: thick, ..g.part(0., 0., (g.d - thick) / 2., g.w, g.h, 0.) }.rect(); self.wait_box(sid, false, [r[0], g.o[1], r[1]], [r[2], g.o[1] + h, r[3]]);
        if hidden || s.how.is_latch() { self.hot_of(sid, "work", g.at(g.w / 2., 1.15, g.d / 2. + thick / 2.), 2.4, "0"); }
        if s.how.is_latch() { let (c, dark) = (look.wood, [0.09, 0.085, 0.09]); self.part_of(sid, "latch", g.at(g.w / 2., 1.1, g.d / 2. + thick / 2. + 0.05), ry, |m| { m.col(c).bx(w * 0.94, 0.12, 0.07); m.col(dark).at(Xf::ID.mv(0., 0.02, 0.06), |m| m.bx(0.12, 0.08, 0.05)); }); }
        self.secrets.push(String::new()); let more = tricks::stand(self, &s.how, sid, s.at, &s.clues, pen); self.tell(sid, s.how.name(), s.outcome, base, &more); self.m.decay = was;
    }
    pub fn tell(&mut self, sid: usize, how: &'static str, gives: &'static str, p: V3, more: &str) { self.known.push((how, gives)); if gives == "lamps" { self.lamps = Some(sid); } self.secrets[sid] = format!("{{\"how\":\"{how}\",\"gives\":\"{gives}\",\"p\":[{},{},{}]{}{more}}}", p[0], p[1], p[2], if more.is_empty() { "" } else { "," }); }
    /// Something solid that is there only after a secret is done, or only before.
    pub fn wait_box(&mut self, sid: usize, on: bool, a: V3, b: V3) { let _ = write!(self.waits, "[{sid},{},{},{},{},{},{},{}],", on as u8, a[0], a[1], a[2], b[0], b[1], b[2]); }
    /// What is answered from now on can be touched only when one of these is done.
    pub fn by_only(&mut self, by: Vec<usize>) { self.by = by; }
    /// Whether anything that works a secret stands on a piece of ground.
    pub fn stands_on(&self, r: &[f32; 4]) -> bool { self.works.iter().any(|p| p[0] > r[0] - 0.3 && p[0] < r[2] + 0.3 && p[2] > r[1] - 0.3 && p[2] < r[3] + 0.3) }
    /// Everyone has gone, and left it all as it was.
    pub fn nobody(&mut self) { self.folk.clear(); }
    /// Everything but the blocks, that much bigger.
    pub fn scaled(&mut self, k: f32) {
        self.ways = self.ways.split(',').map(|v| { let n = v.trim_matches(|c| c == '[' || c == ']'); match n.parse::<f32>() { Ok(x) => v.replace(n, &format!("{:.2}", x * k)), _ => v.to_string() } }).collect::<Vec<_>>().join(","); (self.hots, self.parts, self.folk, self.smoke) = Default::default(); self.mesh.v.clear();
        for c in self.finds.iter_mut() { c.at.o = c.at.o.map(|v| v * k); c.at.w *= k; c.at.d *= k; }
    }
    /// What comes or goes when a secret is done. With no secret to wait for, what would have come is there already.
    pub fn waiting(&mut self, sid: usize) {
        for (on, blocks) in std::mem::take(&mut self.m.waits) {
            if sid >= self.secrets.len() { if on { self.m.k.b.extend(blocks); } continue; }
            for b in &blocks { if b.solid != AIR && b.axis == 0 { self.wait_box(sid, on, sub(b.p, b.h), add(b.p, b.h)); } }
            // what is stone, and what is anything else: the page draws the two differently
            let (stone, other): (Vec<Block>, Vec<Block>) = blocks.into_iter().partition(|b| [STONE, BRICK, RUBBLE, CARVED, MAKER].contains(&b.mat));
            for (name, blocks) in [(if on { "late" } else { "early" }, stone), (if on { "later" } else { "earlier" }, other)] {
                if blocks.is_empty() { continue; }
                let low = blocks.iter().map(|b| b.p[1] - b.h[1]).fold(f32::MAX, f32::min); let mid = blocks.iter().fold([0f32; 3], |a, b| add(a, mul(b.p, 1. / blocks.len() as f32)));
                self.add(name, [mid[0], low, mid[2]], 0., &format!(",\"s\":{sid}"), |m| for b in &blocks { if b.glow > 0. { m.glow(b.c, b.glow); } else { m.col(b.c); } let x = Xf::ID.mv(b.p[0] - mid[0], b.p[1] - low, b.p[2] - mid[2]); let x = match b.axis { 0 => x.ry(b.ang), 1 => x.rx(b.ang), _ => x.rz(b.ang) }; m.at(x.mv(0., -b.h[1], 0.), |m| m.bx(2. * b.h[0], 2. * b.h[1], 2. * b.h[2])); });
            }
        }
    }
    /// Follows a rule out of doors, and answers what it asks for.
    pub fn grow(&mut self, rule: &str, at: Space, pen: Pen) { let n = self.m.calls.len(); self.m.grow(rule, at, pen); let calls = self.m.take(n); self.answer(calls); }
    pub fn answer(&mut self, calls: Vec<Call>) {
        for c in calls {
            let (p, f) = (c.at.middle(), c.at.facing());
            match c.word {
                "someone" => self.person(p[0], p[2], f[0].atan2(f[1]), p[1]),
                "smoke" => { let _ = write!(self.smoke, "[{},{},{}],", p[0], p[1], p[2]); }
                "prize" => { let id = self.m.k.g.n(GIFTS); self.gift_at(p, id); }
                "bag" => { let kind = self.m.k.g.n(4); self.carrier([p[0], p[1] + if kind < 2 { 0.1 } else { 0. }, p[2]], kind); }
                // one to a place: the page keeps count by the place
                "parcel" => if !std::mem::replace(&mut self.parcel, true) { let acc = self.m.look.paint; self.part("parcel", p, f[0].atan2(f[1]) + 0.4, |m| { crate::creatures::parcel(m, acc); }); self.hot("errand", add(p, [0., 0.25, 0.]), 3., ""); },
                "rest" => self.hot("rest", add(p, [0., 0.5, 0.]), 3., ""),
                "view" => { self.views = true; self.hot("view", add(p, [0., 0.2, 0.]), 2.6, ""); }
                "flame" => { let s = c.at.w; self.flame(p, s); }
                "find" => self.finds.push(c), "workings" => self.benches.push(c),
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
pub struct Place<'a> { pub i: i32, pub j: i32, pub s: Site, pub st: &'a Story, pub g: crate::noise::Rng, pub lived: bool, /** how far gone it is, 0 to 1 */ pub gone: f32, pub quarter: usize, pub rock: V3, pub pale: V3, pub dark: V3, pub acc: V3, pub sand: V3, pub water: V3, pub soil: V3 }
impl<'a> Place<'a> {
    fn new(i: i32, j: i32, s: Site, st: &'a Story, gr: &Ground) -> Place<'a> {
        let mut g = crate::noise::Rng::new(s.seed ^ 77); let quarter = g.n(4); let pal = &gr.w[0].0.pal; let rock = World::blend(gr, 3);
        let gone = match st.fate { Fate::Living => 0., Fate::Fading => 0.12, Fate::Empty => 0.35, Fate::Fallen => 0.65 };
        Place { i, j, s, st, lived: st.fate <= Fate::Fading, gone, quarter, rock, pale: lerp(rock, hex(0xf3ead8), 0.55), dark: mul(rock, 0.45), acc: pal[8], sand: World::blend(gr, 4), water: World::blend(gr, 12), soil: World::blend(gr, 2), g }
    }
    pub fn face(&self) -> f32 { self.quarter as f32 * PI / 2. }
    /// The founders, or whoever came after.
    pub fn folk(&mut self) -> &'a Folk { if self.g.yes(0.5) { &self.st.founders } else { &self.st.heirs } }
}

/// Returns the site as JSON; vertices of moving parts go in `out`, blocks in `blocks`.
pub fn build(w: &mut World, i: i32, j: i32, out: &mut Vec<f32>, blocks: &mut Vec<f32>) -> String { build_known(w, i, j, out, blocks).0 }
/// The same, and what there is to find there: how each thing is come by, and what it is.
pub fn build_known(w: &mut World, i: i32, j: i32, out: &mut Vec<f32>, blocks: &mut Vec<f32>) -> (String, Vec<(&'static str, &'static str)>) {
    let s = w.site(i, j); let d = w.domain(i, j); let st = &d.story; let gr = w.ground(s.x, s.z);
    let mut b = B::new(s.seed, &st.founders, ((i as f32).hypot(j as f32) / 6.) as usize);
    let mut p = Place::new(i, j, s, st, &gr);
    match s.kind {
        Kind::Empty => {}
        Kind::Town => town::town(&mut b, w, &mut p),
        Kind::Beacon => outdoors::beacon(&mut b, &mut p),
        Kind::Table => outdoors::table(&mut b, w, &mut p),
        Kind::Geyser => outdoors::geyser(&mut b, &mut p),
        _ => places::place(&mut b, w, &mut p),
    }
    places::finish(&mut b, w, &mut p);
    let t = |v: &str| format!("[{}]", v.trim_end_matches(',')); let names = b.m.names.list.iter().map(|n| q(n)).collect::<Vec<_>>().join(",");
    let form = b.m.names.list.iter().filter(|n| n.starts_with("place/")).find_map(|n| n.split('/').nth(1)).unwrap_or(""); let tall = b.m.k.b.iter().map(|b| b.p[1] + b.h[1]).fold(0., f32::max);
    out.append(&mut b.mesh.v); pack(&mut b.m.k.b, blocks);
    (format!("{{\"i\":{i},\"j\":{j},\"x\":{},\"z\":{},\"y\":{},\"r\":{},\"kind\":\"{:?}\",\"form\":\"{form}\",\"tall\":{tall},\"seed\":{},\"name\":{},\"alive\":{},\"secrets\":[{}],\"waits\":{},\"parts\":{},\"hots\":{},\"solids\":{},\"folk\":{},\"smokes\":{},\"ways\":{},\"pieces\":[{names}]{}}}",
        s.x, s.z, s.base, s.r, s.kind, s.seed, q(&words::place(w, i, j)), p.lived, b.secrets.join(","), t(&b.waits), t(&b.parts), t(&b.hots), t(&b.solids), t(&b.folk), t(&b.smoke), t(&b.ways), b.extra), b.known)
}

/// Blocks as the page takes them, twelve floats each: middle xyz, turn; half sizes xyz, material + 32 axis + 128 solid + 512 room + 2048 name; colour, glow.
/// The names are in the JSON as `pieces`. The biggest blocks come first, so that far away the rest can be left out. Unpacked by `kindOf` in site/shape.js and `block()` in site/look.js.
pub fn pack(v: &mut [Block], out: &mut Vec<f32>) { v.sort_by(|a, b| { let k = |q: &Block| { let mut h = q.h; h.sort_by(|x, y| y.total_cmp(x)); h[0] * h[1] }; k(b).total_cmp(&k(a)) }); for q in v.iter() { out.extend_from_slice(&[q.p[0], q.p[1], q.p[2], q.ang, q.h[0], q.h[1], q.h[2], (q.mat + 32 * q.axis + 128 * q.solid + 512 * q.room) as f32, q.c[0], q.c[1], q.c[2], q.glow]); } }
