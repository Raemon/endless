//! Names, and where an errand goes.
use crate::noise::{hash, Rng};
use crate::world::{Kind, Region, World};

const STARTS: [&str; 26] = ["b", "br", "c", "ch", "d", "dr", "f", "g", "gr", "h", "k", "l", "m", "n", "p", "qu", "r", "s", "sh", "st", "t", "th", "v", "w", "y", "z"];
const VOWELS: [&str; 12] = ["a", "e", "i", "o", "u", "ea", "ou", "ai", "ae", "ei", "oa", "y"];
const ENDS: [&str; 16] = ["", "", "l", "n", "r", "m", "s", "th", "rn", "ld", "sk", "ck", "nd", "sh", "x", "ng"];
/// How one people's words sound: the few sounds they use, and how long they like a name.
pub struct Tongue { starts: Vec<&'static str>, vowels: Vec<&'static str>, ends: Vec<&'static str>, long: f32 }
impl Tongue {
    pub fn of(world: u32, people: usize) -> Tongue {
        let mut g = Rng::new(hash(world, people as i32, 3, 507)); let mut some = |all: &[&'static str], n: usize| { let mut v = all.to_vec(); g.shuffle(&mut v); v.truncate(n); v };
        Tongue { starts: some(&STARTS, 9), vowels: some(&VOWELS, 4), ends: some(&ENDS, 4), long: hash(world, people as i32, 4, 507) as f32 / u32::MAX as f32 }
    }
    pub fn name(&self, g: &mut Rng) -> String {
        let mut s = String::new(); let n = 1 + g.yes(0.9) as usize + g.yes(self.long * 0.6) as usize;
        for i in 0..n { s += g.pick(&self.starts); s += g.pick(&self.vowels); if i + 1 == n || g.yes(0.25) { s += g.pick(&self.ends); } }
        cap(&s)
    }
}
pub fn syll(g: &mut Rng) -> String { cap(&format!("{}{}{}{}{}", g.pick(&STARTS), g.pick(&VOWELS[..8]), g.pick(&STARTS), g.pick(&VOWELS[..8]), g.pick(&ENDS[..6]))) }

pub fn region(r: &Region) -> String { Tongue::of(r.seed, 9).name(&mut Rng::new(hash(r.seed, 1, 1, 61))) }
/// Every place has a name in the language of whoever founded its town.
pub fn place(w: &mut World, i: i32, j: i32) -> String {
    let s = w.site(i, j); let d = w.domain(i, j);
    match s.kind { Kind::Empty => String::new(), Kind::Town => d.story.town.clone(), _ => Tongue::of(w.seed, d.story.people).name(&mut Rng::new(s.seed ^ 0x4A3E)) }
}

/// How many sides everything the Makers made has, in one world.
pub fn makers_fold(world: u32) -> usize { 3 + Rng::new(hash(world, 5, 5, 506)).n(5) }

/// Where something is to be carried.
pub fn errand(w: &mut World, i: i32, j: i32, seed: u32, turn: usize) -> Option<String> {
    let mut g = Rng::new(seed ^ 0xE44A); let mut all = vec![];
    for a in -4i32..=4 { for b in -4i32..=4 { if a.abs().max(b.abs()) >= 2 && !matches!(w.kind(i + a, j + b), Kind::Empty | Kind::Camp | Kind::Ruin | Kind::Geyser) { all.push((i + a, j + b)); } } }
    if all.is_empty() { return None; }
    let (ti, tj) = all[(g.n(all.len()) + turn * all.len() / 2) % all.len()]; // two offers point different ways
    Some(format!("{{\"i\":{ti},\"j\":{tj}}}"))
}
/// Text as the page's JSON wants it.
pub fn q(s: &str) -> String { format!("\"{}\"", s.replace('"', "'")) }
fn cap(s: &str) -> String { s[..1].to_uppercase() + &s[1..] }
