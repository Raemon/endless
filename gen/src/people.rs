//! Who lives here, why they came, and what has happened to them since. A domain is five cells square: one town, founded
//! because something there was worth having, and the places that serve it. Its buildings come from its story.
use crate::grammar::Custom;
use crate::kit::{AIR, BODY, HAND, SMOOTH};
use crate::laws::Laws;
use crate::mesh::{hex, lerp, mul, V3};
use crate::noise::*;
use crate::words;
use crate::world::{Kind, Region, World};

pub const SPAN: i32 = 5;
/// How many peoples share a world.
pub const PEOPLES: usize = 4;
/// What a surveyor would note about a cell.
#[derive(Clone, Copy)]
pub struct Lie { pub h: f32, pub rough: f32, pub bank: f32, pub still: bool, pub m: f32, pub t: f32, pub trees: f32, pub form: usize, pub dry: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trade { Harbour, Milling, Mining, Salt, Caravan, Timber, Wool, Grain, Glass, Hot }
use Trade::*;
impl Trade {
    pub fn tag(self) -> &'static str { match self { Harbour => "harbour", Milling => "milling", Mining => "mining", Salt => "salt", Caravan => "caravan", Timber => "timber", Wool => "wool", Grain => "grain", Glass => "glass", Hot => "hot" } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event { Boom, Fire, Flood, Siege, Plague, Rule, Quake, Left }
impl Event { fn tag(self) -> &'static str { match self { Event::Boom => "boom", Event::Fire => "fire", Event::Flood => "flood", Event::Siege => "siege", Event::Plague => "plague", Event::Rule => "rule", Event::Quake => "quake", Event::Left => "empty" } } }
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Fate { Living, Fading, Empty, Fallen }

pub struct Story { pub town: String, pub trade: Trade, pub born: i32, pub now: i32, pub events: Vec<(i32, Event)>, pub fate: Fate, pub people: usize, pub founders: Folk, pub heirs: Folk }
impl Story {
    pub fn when(&self, e: Event) -> Option<i32> { self.events.iter().find(|q| q.1 == e).map(|q| q.0) }
    pub fn had(&self, e: Event) -> bool { self.when(e).is_some() }
    pub fn age(&self) -> f32 { (self.now - self.born) as f32 }
}

pub struct Domain { pub id: (i32, i32), pub town: (i32, i32), kinds: [Kind; 25], links: [u8; 25], pub story: Story }
impl Domain {
    fn at(&self, i: i32, j: i32) -> usize { ((j - self.id.1 * SPAN) * SPAN + i - self.id.0 * SPAN) as usize }
    pub fn kind(&self, i: i32, j: i32) -> Kind { self.kinds[self.at(i, j)] }
}

/// The ways out of a cell. `links` keeps one bit for each.
const WAYS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
pub fn roads(w: &mut World, i: i32, j: i32) -> impl Iterator<Item = (i32, i32)> { let d = w.domain(i, j); let b = d.links[d.at(i, j)]; let lost: Vec<bool> = WAYS.iter().map(|(a, b)| w.is_wild(i, j) || w.is_wild(i.wrapping_add(*a), j.wrapping_add(*b))).collect(); (0..8).filter(move |k| b >> k & 1 == 1 && !lost[*k]).map(|k| WAYS[k]) }

pub fn settle(w: &mut World, id: (i32, i32)) -> Domain {
    let seed = hash(w.seed, id.0, id.1, 301); let mut g = Rng::new(seed); let home = id == (0, 0); let laws = w.laws;
    let (i0, j0) = (id.0 * SPAN, id.1 * SPAN);
    let lie: Vec<Lie> = (0..25).map(|k| w.survey(i0 + k % SPAN, j0 + k / SPAN)).collect();
    // The town goes where there is level ground and something to live by.
    let mut best = (f32::MIN, 12usize);
    for a in 0..SPAN { for b in 0..SPAN { if !(1..4).contains(&a) || !(1..4).contains(&b) || (home && (a, b) == (1, 1)) { continue; } let k = (b * SPAN + a) as usize; let l = &lie[k]; let v = -l.rough * 0.12 + smooth(160., 40., l.bank) * 1.5 - if l.dry { 0. } else { 9. } + g.f() * 0.8; if v > best.0 { best = (v, k); } } }
    let t = best.1; let l = lie[t]; let steep = lie.iter().map(|l| l.rough).fold(0., f32::max);
    let sea = lie.iter().filter(|l| l.h < 0.).count(); let river = lie.iter().any(|l| l.bank < 60. && !l.still);
    let mut trades: Vec<(Trade, f32)> = vec![(Harbour, if sea > 2 { 3. } else { 0. }), (Milling, if river { 1.4 } else { 0. }), (Mining, smooth(9., 24., steep) * 1.6), (Salt, if l.still && l.m < 0.3 && l.bank < 200. { 2. } else { 0. }), (Caravan, smooth(0.3, 0.12, l.m) * 2.), (Timber, l.trees * 1.4), (Wool, smooth(0.45, 0.8, l.m) * smooth(0.6, 0.3, l.t)), (Grain, smooth(0.4, 0.7, l.m) * smooth(14., 4., l.rough)), (Glass, if l.m < 0.4 { 0.7 } else { 0. }), (Hot, if l.form == 8 { 3. } else { 0. })];
    for t in &mut trades { t.1 *= 0.5 + g.f(); }
    let trade = trades.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    let story = live(w.seed, &laws, seed, home, trade, &l, &w.region((i0 + 2) / 5, (j0 + 2) / 5));

    // Then what serves it, each where the land suits.
    let mut kinds = [Kind::Empty; 25]; kinds[t] = Kind::Town; let (ti, tj) = (t as i32 % SPAN, t as i32 / SPAN);
    let away = |k: usize| ((k as i32 % SPAN - ti).abs().max((k as i32 / SPAN - tj).abs())) as f32;
    if home { kinds[0] = Kind::Beacon; }
    let put = |kinds: &mut [Kind; 25], g: &mut Rng, kind: Kind, n: usize, like: &dyn Fn(usize, &Lie) -> f32| for _ in 0..n {
        let mut b = (0.15f32, 99); for k in 0..25 { if kinds[k] != Kind::Empty || !lie[k].dry { continue; } let v = like(k, &lie[k]) + 0.35 * g.f(); if v > b.0 { b = (v, k); } } if b.1 < 99 { kinds[b.1] = kind; } };
    let many = laws.people; let top = lie.iter().map(|l| l.h).fold(f32::MIN, f32::max);
    if g.yes(0.85) { put(&mut kinds, &mut g, Kind::Mill, 1, &|_, l| if l.still { 0. } else { smooth(150., 30., l.bank) }); }
    if !home { put(&mut kinds, &mut g, Kind::Beacon, 1, &|_, l| 1. - (top - l.h) / 40.); }
    put(&mut kinds, &mut g, Kind::Farm, (many * 4.2) as usize + 1, &|k, l| smooth(16., 3., l.rough) + smooth(3.5, 1., away(k)) * 0.5);
    put(&mut kinds, &mut g, Kind::Graves, 1, &|k, _| smooth(2.5, 1., away(k)));
    if trade == Mining || g.yes(0.5) { put(&mut kinds, &mut g, Kind::Quarry, 1, &|_, l| l.rough * 0.06); }
    put(&mut kinds, &mut g, Kind::Sky, 1, &|k, l| 0.4 + away(k) * 0.12 - (top - l.h) / 90.);
    put(&mut kinds, &mut g, Kind::Landmark, 1, &|k, _| 0.2 + away(k) * 0.15);
    put(&mut kinds, &mut g, Kind::Vault, 1, &|k, _| 0.2 + away(k) * 0.12);
    if g.yes(0.7) { put(&mut kinds, &mut g, Kind::Shrine, 1, &|_, l| 0.3 + smooth(90., 25., l.bank) * 0.5); }
    if g.f() < 0.25 + laws.strange { put(&mut kinds, &mut g, Kind::Relic, 1, &|k, _| away(k) * 0.3); }
    put(&mut kinds, &mut g, Kind::Ruin, 1 + (laws.age * 3.5) as usize, &|_, _| 0.3);
    put(&mut kinds, &mut g, Kind::Camp, 2, &|_, _| 0.4); put(&mut kinds, &mut g, Kind::Table, 1, &|_, _| 0.3);

    // Roads run cell to cell toward the town, and on over the border where both sides agree to meet.
    let mut links = [0u8; 25]; let bit = |a: i32, b: i32| 1u8 << WAYS.iter().position(|q| *q == (a, b)).unwrap();
    let walk = |links: &mut [u8; 25], k: usize| { let (mut a, mut b) = (k as i32 % SPAN, k as i32 / SPAN); while (a, b) != (ti, tj) { let (dx, dz) = ((ti - a).signum(), (tj - b).signum()); links[(b * SPAN + a) as usize] |= bit(dx, dz); a += dx; b += dz; } };
    for k in 0..25 { if !matches!(kinds[k], Kind::Empty | Kind::Relic | Kind::Ruin | Kind::Vault) { walk(&mut links, k); } }
    for (side, a, b) in [(0, 0, 0), (0, 1, 0), (1, 0, 0), (1, 0, 1)] { // west, east, north, south
        let h = hash(w.seed, id.0 + a, id.1 + b, 311 + side); if h % 10 < 2 { continue; } let r = (h >> 8) as i32 % SPAN; let k = if side == 0 { r * SPAN + a * 4 } else { b * 4 * SPAN + r }; walk(&mut links, k as usize);
        if a == 1 { links[k as usize] |= bit(1, 0); } if b == 1 { links[k as usize] |= bit(0, 1); } }
    // and nowhere dry is there nothing at all
    for k in 0..25 { if kinds[k] == Kind::Empty && lie[k].dry { kinds[k] = Kind::Way; } }
    Domain { id, town: (i0 + ti, j0 + tj), kinds, links, story }
}

fn live(world: u32, laws: &Laws, seed: u32, home: bool, trade: Trade, l: &Lie, r: &Region) -> Story {
    let mut g = Rng::new(seed ^ 0x57); let now = 900 + (hash(world, 2, 0, 503) % 700) as i32;
    let age = (g.r(60., 240.) + laws.age * g.r(100., 620.)) as i32; let born = now - age; let mut events = vec![];
    let (first, second) = { let n = PEOPLES; let a = g.n(n); (a, (a + 1 + g.n(n - 1)) % n) };
    let mut y = born + 15 + g.n(30) as i32;
    while y < now - 8 {
        let e = *g.pick(&[Event::Boom, Event::Boom, Event::Fire, Event::Fire, if l.bank < 120. { Event::Flood } else { Event::Boom }, Event::Siege, Event::Plague, Event::Rule, Event::Quake]);
        if !events.iter().any(|q: &(i32, Event)| q.1 == e) { events.push((y, e)); }
        y += 18 + g.n(90) as i32;
    }
    let luck = g.f() * 0.9 + laws.people * 0.7 - laws.age * 0.55 + if home { 1. } else { 0. };
    let fate = if luck > 0.42 { Fate::Living } else if luck > 0.24 { Fate::Fading } else if luck > 0.06 { Fate::Empty } else { Fate::Fallen };
    if fate >= Fate::Empty { events.push((now - 10 - g.n(if fate == Fate::Fallen { 200 } else { 40 }) as i32, Event::Left)); events.sort_by_key(|q| q.0); let end = events.iter().position(|q| q.1 == Event::Left).unwrap(); events.truncate(end + 1); }
    let mut tags = vec![trade.tag(), if fate <= Fate::Fading { "lived" } else { "empty" }]; tags.extend(events.iter().map(|e| e.1.tag()));
    for (on, t) in [(l.m < 0.32, "dry"), (l.m > 0.7, "wet"), (l.trees > 0.35, "wooded"), (l.t < 0.44, "cold"), (l.rough > 11., "stony"), (age > 330, "old"), (luck > 0.8, "rich"), (luck < 0.35, "poor")] { if on { tags.push(t); } }
    let town = words::Tongue::of(world, first).name(&mut g);
    Story { town, trade, born, now, events, fate, people: first, founders: Folk::new(world, first, seed, &tags, r), heirs: Folk::new(world, second, seed, &tags, r) }
}

pub const STONE: usize = 1; pub const BRICK: usize = 2; pub const PLASTER: usize = 3; pub const WOOD: usize = 4; pub const TILE: usize = 5; pub const THATCH: usize = 6; pub const METAL: usize = 7; pub const CLOTH: usize = 8; pub const GLASS: usize = 9; pub const SOIL: usize = 10; pub const RUBBLE: usize = 11; pub const MAKER: usize = 12; pub const CARVED: usize = 13;
/// What each is called, by its number. There is no 0.
pub const MATTER: [&str; 14] = ["", "stone", "brick", "plaster", "wood", "tile", "thatch", "metal", "cloth", "glass", "earth", "rubble", "maker stone", "cut stone"];

/// A people as they build in one town.
pub struct Folk { pub custom: Custom, pub look: Style }
impl Folk {
    fn new(world: u32, n: usize, place: u32, tags: &[&str], r: &Region) -> Folk {
        let mut custom = Custom::of(world, 1 + n as i32, place ^ n as u32);
        for t in tags { custom = custom.also(t); }
        let look = Style::of(&custom, r, place ^ 0xA1 ^ n as u32); Folk { custom, look }
    }
}

/// Whoever was here before anyone. They build by the same rules as all others, with leanings of their own that are the same all over a world.
pub fn makers(world: u32, place: u32) -> Folk {
    let custom = Custom::of(world, 99, place).also("made"); let mut g = Rng::new(hash(world, 5, 5, 506)); let c = mul(hsv(g.f(), g.r(0.2, 0.55), g.r(0.3, 0.6)), 0.8); let light = hex([0x7fe8ff, 0xffb46b, 0xb6ff9a, 0xff8ad0, 0xfff0a0][g.n(5)]);
    let look = Style { wall: MAKER, wallc: c, trim: mul(c, 1.25), frame: false, wood: mul(c, 0.8), roofm: MAKER, roofc: mul(c, 0.7), proud: 0.12, paint: mul(c, 1.1), second: light, lamp: light, stone: mul(c, 1.1), turf: mul(c, 0.5), made: Some(light) }; Folk { custom, look }
}

/// What things are made of here, and in what colours.
#[derive(Clone)]
pub struct Style { pub wall: usize, pub wallc: V3, pub trim: V3, pub frame: bool, pub wood: V3, pub roofm: usize, pub roofc: V3, pub proud: f32, pub paint: V3, pub second: V3, pub lamp: V3, pub stone: V3, pub turf: V3, /** the light in what the Makers made, if they made this */ pub made: Option<V3> }
/// What a rule can ask to build with, as `@name`.
pub const PAINTS: [&str; 26] = ["wall", "trim", "wood", "paint", "second", "roofing", "stone", "rubble", "brick", "plaster", "metal", "gold", "glass", "lamp", "ember", "cloth", "linen", "straw", "soil", "soot", "water", "leaf", "earthenware", "frame", "turf", "glow"];
impl Style {
    /// Each people has its materials and colours, which each place bends to what is lying about.
    pub fn of(h: &Custom, r: &Region, seed: u32) -> Style {
        let mut g = Rng::new(seed); let mut n = |rule: &str| h.number(rule, 0, &mut g);
        let rock = r.pal[3]; let clay = lerp(r.pal[2], hsv(n("clay_hue"), 0.55, 0.56), 0.6); let pale = mul(lerp(rock, hex(0xd8ccb2), n("stone_pale")), 0.85);
        let lime = lerp(hsv(n("wash_hue"), n("wash_strong"), n("wash_light")), r.pal[2], 0.1); let wood = hsv(n("wood_hue"), n("wood_strong"), n("wood_light"));
        let paint = hsv(n("paint_hue"), n("paint_strong"), n("paint_light")); let second = hsv(n("second_hue"), n("paint_strong"), n("paint_light")); let lamp = hsv(n("lamp_hue"), n("lamp_strong"), 1.); let proud = n("proud_stones"); let (slate, straw) = (n("slate_light"), n("straw_light"));
        let mut g = Rng::new(seed ^ 9); let (walling, covering) = (h.word("walling", 0, &mut g), h.word("covering", 0, &mut g));
        let (wall, wallc) = match walling { "brick" => (BRICK, clay), "rubble" => (RUBBLE, rock), "plank" => (WOOD, mul(wood, 1.25)), "stone" => (STONE, pale), "earth" => (PLASTER, lerp(r.pal[4], hsv(0.07, 0.45, 0.75), 0.35)), _ => (PLASTER, lime) };
        let (roofm, roofc) = match covering { "thatch" => (THATCH, hsv(0.11, 0.4, straw)), "slate" => (TILE, mul(lerp(rock, hex(0x5a6068), 0.6), slate)), "flags" => (STONE, mul(lerp(rock, hex(0x5a6068), 0.3), 0.9)), "shingle" => (TILE, mul(wood, 1.1)), "copper" => (METAL, hsv(0.44, 0.35, 0.45)), "earth" => (PLASTER, mul(wallc, 0.95)), "glazed" => (TILE, mul(lerp(second, clay, 0.25), 0.7)), _ => (TILE, clay) };
        Style { wall, wallc, trim: if wall == STONE { mul(pale, 1.18) } else { lerp(pale, hex(0xd9cdb4), 0.3) }, frame: walling == "timbered", wood, roofm, roofc, proud, paint, second, lamp, stone: pale, turf: mul(lerp(r.pal[0], r.pal[2], 0.25), 0.8), made: None }
    }
    /// Material, colour, glow, and how solid it is.
    pub fn paint(&self, k: usize, lived: bool) -> (usize, V3, f32, usize) {
        let body = |m: usize, c: V3| (m, c, 0., BODY);
        // the Makers had one stuff for everything, and one light
        if let Some(light) = self.made { match PAINTS[k] { "glass" | "lamp" | "glow" | "ember" => return (GLASS, light, 0.8, AIR), "soil" | "turf" | "water" | "soot" | "leaf" | "cloth" | "linen" | "straw" => {} p => return body(MAKER, mul(self.wallc, [1., 1.25, 0.8, 1.1, 0.7][p.len() % 5])) } }
        match PAINTS[k] {
            "trim" => body(CARVED, self.trim), "wood" => body(WOOD, self.wood), "paint" => body(WOOD, self.paint), "second" => body(WOOD, self.second), "roofing" => body(self.roofm, self.roofc), "stone" => body(CARVED, self.stone), "rubble" => body(RUBBLE, mul(self.stone, 0.75)),
            "brick" => body(BRICK, hex(0x8f5a42)), "plaster" => body(PLASTER, self.wallc), "metal" => body(METAL, [0.09, 0.085, 0.09]), "gold" => body(METAL, [0.3, 0.2, 0.08]), "frame" => if self.frame { body(WOOD, self.wood) } else { body(CARVED, self.trim) },
            "glass" => (GLASS, if lived { self.lamp } else { [0.02, 0.03, 0.035] }, if lived { 0.5 } else { 0. }, HAND), "lamp" => (GLASS, if lived { self.lamp } else { [0.1, 0.09, 0.07] }, if lived { 1. } else { 0. }, AIR), "ember" => (GLASS, if lived { hex(0xff6a1c) } else { [0.03; 3] }, if lived { 1. } else { 0. }, AIR),
            "cloth" => (CLOTH, self.paint, 0., AIR), "linen" => (CLOTH, [0.68, 0.62, 0.52], 0., AIR), "straw" => (THATCH, hex(0xb49a5a), 0., AIR), "leaf" => (SOIL, hex(0x5c6b38), 0., AIR), "earthenware" => (PLASTER, hex(0x9a5a3a), 0., AIR),
            "soil" => (SOIL, [0.12, 0.09, 0.06], 0., SMOOTH), "turf" => body(SOIL, self.turf), "glow" => (GLASS, self.lamp, 0.7, AIR), "soot" => (SOIL, [0.022, 0.02, 0.018], 0., AIR), "water" => (GLASS, [0.03, 0.09, 0.1], 0., AIR), _ => body(self.wall, self.wallc),
        }
    }
}
/// Hue, how strong and how light, each from 0 to 1.
fn hsv(h: f32, s: f32, v: f32) -> V3 { [0f32, 2. / 3., 1. / 3.].map(|o| { let t = ((h + o).fract() * 6. - 3.).abs() - 1.; (v * mix(1., t.clamp(0., 1.), s)).powf(2.2) }) }
