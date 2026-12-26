//! Who lives here, why they came, and what has happened to them since. A domain is five cells square: one town, founded
//! because something there was worth having, and the places that serve it. Buildings and words both come from its story.
use crate::laws::Laws;
use crate::mesh::{hex, lerp, mul, V3};
use crate::noise::*;
use crate::words;
use crate::world::{Kind, Region, World};

pub const SPAN: i32 = 5;
/// What a surveyor would note about a cell.
#[derive(Clone, Copy)]
pub struct Lie { pub h: f32, pub rough: f32, pub bank: f32, pub still: bool, pub m: f32, pub t: f32, pub trees: f32, pub form: usize, pub dry: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trade { Harbour, Milling, Mining, Salt, Caravan, Timber, Wool, Grain, Glass, Hot }
use Trade::*;
impl Trade {
    /// What they came for, what they call themselves, and what is stacked in the market.
    pub fn words(self) -> (&'static str, &'static str, &'static str) { match self {
        Harbour => ("the sheltered water", "boatwrights", "rope and dried fish"), Milling => ("the fall of the river", "millers", "flour"), Mining => ("the seam in the hill", "miners", "ore and lamp oil"), Salt => ("the salt", "salters", "salt in cones"), Caravan => ("the well, the only one for two days", "carriers", "cloth, dates and news"),
        Timber => ("the tall trees", "sawyers", "planks"), Wool => ("the grazing", "shepherds", "fleeces"), Grain => ("the deep soil", "farmers", "grain and apples"), Glass => ("the white sand", "glassmakers", "bottles, green and blue"), Hot => ("the hot springs", "bathkeepers", "sulphur and soap") } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event { Boom, Fire, Flood, Siege, Plague, Rule, Quake, Left }
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Fate { Living, Fading, Empty, Fallen }

pub struct Story { pub town: String, pub trade: Trade, pub born: i32, pub now: i32, pub events: Vec<(i32, Event)>, pub fate: Fate, pub hero: String, pub founders: Style, pub heirs: Style }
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

/// Links are kept as one bit for each way out of a cell; the last two cross into the next domain.
const WAYS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
pub fn roads(w: &mut World, i: i32, j: i32) -> impl Iterator<Item = (i32, i32)> { let d = w.domain(i, j); let b = d.links[d.at(i, j)]; (0..8).filter(move |k| b >> k & 1 == 1).map(|k| WAYS[k]) }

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
    let mut put = |kinds: &mut [Kind; 25], g: &mut Rng, kind: Kind, n: usize, like: &dyn Fn(usize, &Lie) -> f32| for _ in 0..n {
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
    Domain { id, town: (i0 + ti, j0 + tj), kinds, links, story }
}

fn live(world: u32, laws: &Laws, seed: u32, home: bool, trade: Trade, l: &Lie, r: &Region) -> Story {
    let mut g = Rng::new(seed ^ 0x57); let now = 900 + (hash(world, 2, 0, 503) % 700) as i32;
    let age = (g.r(60., 240.) + laws.age * g.r(100., 620.)) as i32; let born = now - age; let mut events = vec![];
    let (first, second) = { let n = 3; let a = g.n(n); (a, (a + 1 + g.n(n - 1)) % n) };
    let mut y = born + 15 + g.n(30) as i32;
    while y < now - 8 {
        let e = *g.pick(&[Event::Boom, Event::Boom, Event::Fire, Event::Fire, if l.bank < 120. { Event::Flood } else { Event::Boom }, Event::Siege, Event::Plague, Event::Rule, Event::Quake]);
        if !events.iter().any(|q: &(i32, Event)| q.1 == e) { events.push((y, e)); }
        y += 18 + g.n(90) as i32;
    }
    let luck = g.f() * 0.9 + laws.people * 0.7 - laws.age * 0.55 + if home { 1. } else { 0. };
    let fate = if luck > 0.42 { Fate::Living } else if luck > 0.24 { Fate::Fading } else if luck > 0.06 { Fate::Empty } else { Fate::Fallen };
    if fate >= Fate::Empty { events.push((now - 10 - g.n(if fate == Fate::Fallen { 200 } else { 40 }) as i32, Event::Left)); events.sort_by_key(|q| q.0); let end = events.iter().position(|q| q.1 == Event::Left).unwrap(); events.truncate(end + 1); }
    let name = { let a = words::syll(&mut g); let b = match trade { Harbour => ["haven", "hythe", "mouth"], Milling => ["mill", "ford", "weir"], Mining => ["delve", "scar", "pits"], Salt => ["wych", "pans", "salt"], Caravan => ["wells", "halt", "gate"], Timber => ["hurst", "ley", "holt"], Wool => ["fold", "wick", "cote"], Grain => ["ham", "ton", "stead"], Glass => ["sand", "kiln", "light"], Hot => ["bath", "steam", "well"] }; a + b[g.n(3)] };
    Story { town: name, trade, born, now, events, fate, hero: words::syll(&mut g), founders: Style::of(world, first, l, r, seed), heirs: Style::of(world, second, l, r, seed) }
}

/// How a people build: which pieces they choose, and how they put them together. Each world has three such habits, and each place bends them to what is lying about.
#[derive(Clone)]
pub struct Style { pub wall: usize, pub wallc: V3, pub trim: V3, pub frame: bool, pub wood: V3, pub roof: usize, pub roofm: usize, pub roofc: V3, pub pitch: f32, pub eave: f32, pub arch: usize, pub storey: f32, pub bay: f32, pub proud: f32, pub band: bool, pub quoin: bool, pub paint: V3, pub lamp: V3, pub shutters: bool }
pub const STONE: usize = 1; pub const BRICK: usize = 2; pub const PLASTER: usize = 3; pub const WOOD: usize = 4; pub const TILE: usize = 5; pub const THATCH: usize = 6; pub const METAL: usize = 7; pub const CLOTH: usize = 8; pub const GLASS: usize = 9; pub const SOIL: usize = 10; pub const RUBBLE: usize = 11; pub const MAKER: usize = 12; pub const CARVED: usize = 13;
impl Style {
    fn of(world: u32, n: usize, l: &Lie, r: &Region, place: u32) -> Style {
        let mut g = Rng::new(hash(world, n as i32, 7, 504)); let mut q = Rng::new(place ^ n as u32); // g is the people, q the place
        let rock = r.pal[3]; let clay = lerp(r.pal[2], hex(0x8f5a42), 0.62); let pale = mul(lerp(rock, hex(0xd8ccb2), 0.35), 0.8);
        let dry = l.m < 0.32; let wooded = l.trees > 0.35; let habit = g.n(5);
        let wall = if dry { [PLASTER, RUBBLE, PLASTER, STONE, BRICK][habit] } else if wooded { [PLASTER, RUBBLE, WOOD, STONE, BRICK][habit] } else { [STONE, RUBBLE, STONE, STONE, BRICK][habit] };
        let limes = [hex(0xcdc2a8), hex(0xc2a07c), hex(0xbd9080), hex(0xa8b0ab), hex(0xc7b284), hex(0xb08464)]; let lime = limes[g.n(6)];
        let wallc = match wall { PLASTER => lerp(if dry { lerp(r.pal[4], hex(0xc98f63), 0.35) } else { lime }, r.pal[2], 0.12), BRICK => mul(clay, q.r(0.9, 1.15)), WOOD => lerp(hex(0x7d6248), hex(0x54412f), q.f()), RUBBLE => mul(rock, 1.02), _ => pale };
        let roofm = if dry && g.yes(0.7) { PLASTER } else { match g.n(4) { 0 => THATCH, 1 => STONE, _ => TILE } }; let roof = if roofm == PLASTER { 1 } else { *g.pick(&[0, 0, 0, 2, 2, 3]) }; // 0 gable, 1 flat, 2 hip, 3 steps
        let paints = [0x74332c, 0x36545e, 0x47604a, 0x94703a, 0x54485f, 0x3b5068, 0x7d4e30]; let paint = mul(hex(paints[g.n(7)]), 1.);
        Style { wall, wallc, trim: if wall == STONE { mul(pale, 1.18) } else { lerp(pale, hex(0xd9cdb4), 0.3) }, frame: wall == PLASTER && !dry && g.yes(0.6), wood: lerp(hex(0x4c3a2a), hex(0x6e553c), g.f()), roof, roofm, roofc: match roofm { THATCH => lerp(hex(0xa38a58), hex(0x7d6c4a), q.f()), STONE => mul(lerp(rock, hex(0x5a6068), 0.6), 0.9), PLASTER => mul(wallc, 0.95), _ => [clay, mul(clay, 0.8), hex(0x565b5e), hex(0x4d5650)][g.n(4)] },
            pitch: if roofm == THATCH { g.r(0.85, 1.05) } else { g.r(0.5, 0.95) }, eave: g.r(0.25, 0.75), arch: g.n(4), storey: g.r(2.6, 3.2), bay: g.r(1.9, 2.7), proud: g.r(0.1, 0.24), band: g.yes(0.6), quoin: matches!(wall, STONE | RUBBLE | BRICK) || g.yes(0.3), paint, lamp: hex([0xffc46b, 0xffb050, 0xffd890][g.n(3)]), shutters: g.yes(0.6) }
    }
}

/// The town's years, in the words of whoever carved them.
pub fn chronicle(s: &Story) -> Vec<String> {
    let (why, who, _) = s.trade.words(); let mut g = Rng::new(hash(s.born as u32, s.now, 3, 505));
    let mut v = vec![format!("{} founded here by {}, {who}, for {why}. Year {}.", s.town, s.hero, s.born)];
    for (y, e) in &s.events { v.push(match e {
        Event::Boom => format!("Year {y}. Good years. The market was paved, and a storey put on half the street."),
        Event::Fire => format!("Year {y}. Fire, from {}. What burned was built again in stone where there was money for it.", g.pick(&["a bakehouse", "a lamp left in a loft", "the smithy", "nobody will say where"])),
        Event::Flood => format!("Year {y}. The water stood to a man's chest in the market. The mark is on the walls."),
        Event::Siege => format!("Year {y}. Walled in haste, and besieged for {} weeks. The breach was never mended.", 3 + g.n(20)),
        Event::Plague => format!("Year {y}. The sickness. {} buried in one season. Doors were bricked up.", 40 + g.n(300)),
        Event::Rule => format!("Year {y}. New people came over the hills, and stayed. The hall is theirs."),
        Event::Quake => format!("Year {y}. The ground shook at dawn. Everything tall came down, or leaned."),
        Event::Left => format!("Year {y}. {}", match s.trade { Harbour => "The harbour silted. The boats went, and then the people.", Mining => "The seam gave out. They left the lamps lit.", Caravan => "The well failed.", Milling => "The river moved. Nobody could make it move back.", _ => "The last family locked the door behind them, which was kind of them." }) }); }
    v
}
/// Something a person who lives with that history would say.
pub fn gossip(s: &Story, g: &mut Rng) -> Vec<String> {
    let (why, who, goods) = s.trade.words(); let ago = |y: i32| s.now - y; let mut v = vec![];
    for (y, e) in &s.events { v.push(match e {
        Event::Boom => "My grandmother's house is the ground floor. Ours is on top of it. She still knocks on the ceiling.".to_string(),
        Event::Fire => format!("You can tell what burned. Old wall to the waist, new wall above. That was {} years ago and people still sniff the air.", ago(*y)),
        Event::Flood => "See the stain on the plaster? That high. We keep the good things upstairs now.".into(),
        Event::Siege => "Half the stones in my kitchen came out of the town wall. They were only lying there.".into(),
        Event::Plague => "Some of the doors are bricked up. We do not ask about those, and you should not climb in.".into(),
        Event::Rule => format!("There are two ways of building here. The {} way, and the way of those who came after. My roof is one and my walls are the other.", s.town),
        Event::Quake => "Nothing here is quite upright. You stop noticing. Then you visit somewhere else and feel ill.".into(),
        Event::Left => "Nobody lives here now. I only come back to check the roofs.".into() }); }
    v.push(format!("We are {who} here. It has always been about {why}.")); v.push(format!("You will not find better {goods} between here and the edge of the map.")); g.shuffle(&mut v); v.truncate(2); v
}
