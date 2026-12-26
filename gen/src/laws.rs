//! What a whole world is like. Rolled from the seed, or set by hand; everything else reads these.
use crate::noise::{hash, mix, Rng};
use crate::words;

pub const NAMES: [&str; 8] = ["relief", "cliffs", "warmth", "wet", "sea", "people", "age", "strange"];

/// Each from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Laws { pub relief: f32, pub cliffs: f32, pub warmth: f32, pub wet: f32, pub sea: f32, pub people: f32, pub age: f32, pub strange: f32, /** which kinds of country there are, by lattice slot */ pub forms: [usize; 12] }

impl Laws {
    /// `set` holds a value for each law, or something negative to leave it to the seed.
    pub fn new(seed: u32, set: &[f32; 8]) -> Laws {
        let mut g = Rng::new(hash(seed, 0, 0, 501));
        // most worlds lean hard one way in two or three things and are ordinary in the rest
        let mut v = [0f32; 8]; for x in &mut v { *x = (0.5 + 0.17 * (g.f() + g.f() - 1.)).clamp(0., 1.); }
        for _ in 0..2 + g.n(2) { let k = g.n(8); v[k] = if g.yes(0.5) { g.r(0.02, 0.2) } else { g.r(0.8, 0.98) }; }
        for (x, s) in v.iter_mut().zip(set) { if *s >= 0. { *x = s.min(1.); } }
        // twelve slots dealt from the countries that suit such a world, so some worlds have no desert and others little else
        let (warm, wet, relief) = (v[2], v[3], v[0]);
        let suits = |f: usize| -> f32 { let (t, m, r) = [(0.5, 0.6, 0.3), (0.35, 0.6, 1.), (0.8, 0.2, 0.7), (0.95, 0.05, 0.2), (0.55, 0.6, 0.4), (0.8, 0.2, 0.8), (0.8, 0.85, 0.8), (0.55, 0.95, 0.05), (0.6, 0.5, 0.8), (0.3, 0.75, 0.4), (0.8, 0.2, 0.6), (0.35, 0.7, 1.)][f];
            (1.35 - 1.1f32 * (warm - t).abs() - 1.1 * (wet - m).abs() - 0.7 * (relief - r).abs()).clamp(0.03, 1.) };
        let mut forms = [0usize; 12]; let mut used = [0u32; 12];
        for f in &mut forms { let w: Vec<f32> = (0..12).map(|k| suits(k).powi(2) * 0.3f32.powi(used[k] as i32)).collect(); let mut t = g.f() * w.iter().sum::<f32>(); *f = 11; for (k, q) in w.iter().enumerate() { t -= q; if t <= 0. { *f = k; break; } } used[*f] += 1; }
        Laws { relief: v[0], cliffs: v[1], warmth: v[2], wet: v[3], sea: v[4], people: v[5], age: v[6], strange: v[7], forms }
    }
    pub fn all(&self) -> [f32; 8] { [self.relief, self.cliffs, self.warmth, self.wet, self.sea, self.people, self.age, self.strange] }
    /// How much taller or flatter than usual.
    pub fn tall(&self) -> f32 { mix(0.45, 1.6, self.relief) }
    /// Metres the sea stands above its usual level.
    pub fn flood(&self) -> f32 { mix(-14., 26., self.sea) }

    pub fn name(seed: u32) -> String { let mut g = Rng::new(hash(seed, 1, 0, 502)); words::syll(&mut g) + g.pick(&["ar", "en", "ia", "os", "und", "eth", "ora", "im"]) }
    /// What a traveller would say of it, the most striking things first.
    pub fn say(&self) -> String {
        const SAY: [[&str; 2]; 8] = [["Low, rolling country under a big sky", "Country on a giant's scale, with peaks that keep their snow"], ["The hills are smooth and easily walked", "Rock breaks out everywhere; the short way is always up a cliff"], ["Cold, with a low sun", "Hot, and slow in the afternoons"], ["Dry. Rivers are rare, and everything is built near one", "Wet and green, with water always in earshot"], ["The sea has drawn back and left its bed", "The sea has come in, and the hills are islands"], ["Hardly anyone lives here", "Well settled, with smoke on most horizons"], ["A young country, its walls still sharp", "Very old. Most of what was built has been built on, or left"], ["Nothing here would surprise a farmer", "Things grow here that have no business growing"]];
        let mut v: Vec<(f32, usize, usize)> = self.all().iter().enumerate().map(|(i, x)| ((x - 0.5).abs(), i, (*x > 0.5) as usize)).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let s: Vec<&str> = v.iter().take(3).filter(|q| q.0 > 0.13).map(|q| SAY[q.1][q.2]).collect();
        if s.is_empty() { "A temperate, middling sort of world, which is rarer than it sounds.".into() } else { s.join(". ") + "." }
    }
    pub fn json(&self, seed: u32) -> String { format!("{{\"name\":\"{}\",\"say\":\"{}\",\"laws\":{:?},\"names\":{:?}}}", Laws::name(seed), self.say(), self.all(), NAMES) }
}
