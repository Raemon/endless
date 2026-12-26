//! What grows where. Each region chooses its plants from stocks that suit its warmth and rain; world, region, species and plant each bend the
//! numbers further, and the stranger the country the further they leave what any stock allows. `shoot.rs` grows the result, `spray.rs` draws its leaves.
use crate::shoot::*;
use crate::habit::Habit;
use crate::mesh::*;
use crate::noise::*;
use crate::spray::{self, Bloom, Cut, Drawing};
use crate::world::Region;

/// How many individuals there are of each kind of tree, how many kinds of shrub and herb a region has, and how many individuals of each of those.
pub const POOL: usize = 8; /** the individual of each kind of tree that has died standing */ pub const DEAD: usize = 8; pub const KINS: usize = 3; pub const EACH: usize = 2;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stock { Spire, Pine, Column, Round, Vase, Slender, Weeping, Layered, Umbrella, Giant, Palm, TreeFern, Gnarled, Candelabra, Dragon, Bottle, Stilt, Cane, Snag, /* shrubs */ Bush, Thorn, Brake, Rosette, Heath, Reed, Cushion, Broom, Fallen, /* herbs */ Meadow, Tussock, Spikes, Ferns, Heads, Broadleaf, Caps }
use Stock::*;

/// A kind of plant: the numbers it grows by, its leaves, its colours.
pub struct Species { pub stock: Stock, pub plan: Plan, pub dress: Dress, pub drawing: Drawing, pub odd: f32, habit: Habit }

pub fn habit(r: &Region) -> Habit { Habit::new(r.world).bend(r.seed, 0.85) }

fn suits(r: &Region, slot: usize) -> Vec<(f32, Stock)> {
    let (t, m) = (r.t, r.m); let warm = |a: f32, b: f32| smooth(a - 0.06, a + 0.04, t) * smooth(b + 0.06, b - 0.04, t); let wet = |a: f32, b: f32| smooth(a - 0.08, a + 0.05, m) * smooth(b + 0.08, b - 0.05, m); let marsh = (r.form == 7) as u32 as f32; let heath = (r.form == 9) as u32 as f32;
    match slot {
        0..=2 => vec![(3. * warm(0., 0.5) * wet(0.25, 1.) + 5. * warm(0., 0.4), Spire), (1.6 * warm(0.2, 0.85) * wet(0.2, 0.75) + 2.5 * warm(0., 0.42), Pine), (warm(0.5, 1.) * wet(0.2, 0.7), Column), (2.6 * warm(0.42, 0.74) * wet(0.32, 1.), Round), (1.2 * warm(0.45, 0.85) * wet(0.35, 0.9), Vase), (2.2 * warm(0.25, 0.7) * wet(0.3, 1.), Slender), (marsh * 2. + 0.9 * warm(0.4, 0.8) * wet(0.55, 1.), Weeping), (0.9 * warm(0.35, 0.8) * wet(0.4, 0.95), Layered),
            (2.2 * warm(0.66, 1.) * wet(0.14, 0.62), Umbrella), (2.4 * warm(0.66, 1.) * wet(0.62, 1.), Giant), (1.3 * warm(0.74, 1.) * wet(0.3, 1.), Palm), (0.9 * warm(0.6, 0.95) * wet(0.74, 1.), TreeFern), (1.4 * warm(0.3, 1.) * wet(0., 0.36), Gnarled), (1.6 * warm(0.72, 1.) * wet(0., 0.28), Candelabra), (0.8 * warm(0.68, 1.) * wet(0.05, 0.4), Dragon), (0.7 * warm(0.7, 1.) * wet(0.1, 0.5), Bottle), (1.4 * marsh * warm(0.6, 1.) + 0.5 * warm(0.7, 1.) * wet(0.8, 1.), Stilt), (0.9 * warm(0.55, 1.) * wet(0.6, 1.), Cane), ((0.12 + 0.5 * wet(0., 0.2)) * if slot == 2 { 1. } else { 0.1 } + if r.feature == 4 { 3. } else { 0. }, Snag)],
        3 => vec![(2. * wet(0.28, 1.), Bush), (2. * wet(0., 0.36), Thorn), (1.6 * wet(0.55, 1.) * warm(0.3, 1.), Brake), (1.3 * warm(0.62, 1.) * wet(0., 0.6), Rosette), (heath * 4. + 0.7 * warm(0., 0.55) * wet(0.4, 1.), Heath), (marsh * 4. + 0.2, Reed), (0.7 * warm(0., 0.5) + 0.5 * wet(0., 0.3), Cushion), (0.9 * wet(0.2, 0.7), Broom), (if r.trees > 0.4 { 0.7 } else { 0. }, Fallen)],
        _ => vec![(2.4 * wet(0.3, 1.), Meadow), (0.6 + 2. * wet(0., 0.36), Tussock), (1.2 * wet(0.25, 0.9), Spikes), (1.2 * wet(0.55, 1.), Ferns), (1.2, Heads), (1. * wet(0.4, 1.), Broadleaf), (0.8 * wet(0.6, 1.) * r.trees + 0.8 * r.strange, Caps)],
    }
}
/// The kinds a region has in a slot, no two from one stock while there are others.
fn stock(r: &Region, slot: usize, kin: usize) -> Stock {
    let mut of = suits(r, slot); let h = habit(r); let turn = if slot < 3 { slot } else { kin };
    for k in 0..=turn { let q = h.pick(&format!("stock {} {k}", slot.max(2)), &of); if k == turn { return q; } for e in &mut of { if e.1 == q { e.0 *= 0.02; } } }
    unreachable!()
}

fn plan(s: Stock, h: &Habit) -> (Plan, Tip, Cut) {
    let r = |k: &str, a: f32, b: f32| h.r(k, a, b); let turn = h.pick("turn", &[(3., 2.39996), (1., 1.5708), (0.6, 3.1416), (0.6, 1.88)]);
    let tree = Plan { tall: 10., girth: r("girth", 0.017, 0.027), taper: r("taper", 0.12, 0.3), flare: r("flare", 0.3, 0.9), bend: r("bend", 0., 0.35), wind: r("wind", 0.05, 0.3), stems: 1., lead: 0.86, whorl: 1., turn, kink: r("kink", 0.2, 0.6), boughs: 3., bough_open: r("bough open", 0.6, 1.), bough: r("bough", 0.42, 0.6), flat: r("flat", 0.1, 0.5), cards: 5., card: 0.14, spread: r("spread", 0.5, 0.95), low: 0.5, high: 0.5, ..Default::default() };
    let broad = [(2.6, Cut::Simple), (1.4, Cut::Lobed), (1.3, Cut::Fanned), (1.2, Cut::Feathered)]; let leaf = h.pick("leaf", &broad);
    match s {
        Spire => (Plan { tall: r("tall", 11., 24.), clear: r("clear", 0.03, 0.2), lead: 1., taper: 0.06, limbs: r("limbs", 84., 112.), whorl: r("whorl", 2.6, 4.4), turn: 2.39996, open: r("open", 1.5, 1.95), close: r("close", 0.8, 1.2), reach: r("reach", 0.16, 0.26), low: 0.02, high: r("point", 0.7, 1.15), rise: r("rise", 0., 0.5), sag: r("sag", 0., 0.35), kink: 0.1, wind: 0.02, bend: 0.02, boughs: 0., cards: r("cards", 1.8, 2.4), card: r("card", 0.1, 0.14), flat: r("flat", 0.4, 0.75), spread: r("spread", 0.5, 1.1), hang: r("hang", 0.3, 1.3), girth: r("girth", 0.013, 0.019), sweep: 1., ..tree }, Tip::Spray, Cut::Needles),
        Pine => (Plan { tall: r("tall", 11., 23.), clear: r("clear", 0.3, 0.66), lead: r("lead", 0.88, 1.), limbs: r("limbs", 11., 17.), whorl: r("whorl", 1., 4.4), open: r("open", 1.2, 1.75), close: r("close", 0.5, 1.), reach: r("reach", 0.17, 0.28), low: r("low", 0.1, 0.7), high: r("high", 0.3, 0.8), rise: r("rise", 0.2, 0.9), boughs: r("boughs", 1.6, 2.6), cards: r("cards", 9.0, 12.0), card: r("card", 0.11, 0.14), flat: 0.35, puff: r("puff", 0.085, 0.11), ..tree }, Tip::Spray, Cut::Tufted),
        Column => (Plan { tall: r("tall", 9., 19.), clear: r("clear", 0.03, 0.12), lead: 1., taper: 0.1, limbs: r("limbs", 44., 64.), open: r("open", 0.35, 0.7), close: 0.25, reach: r("reach", 0.16, 0.27), low: r("low", 0.15, 0.4), high: r("high", 0.25, 0.6), rise: 0.7, boughs: 0., cards: 3., card: r("card", 0.1, 0.14), flat: 0.05, spread: 0.9, sweep: 1., girth: r("girth", 0.015, 0.022), ..tree }, Tip::Spray, h.pick("leaf", &[(2., Cut::Scales), (1., Cut::Simple), (0.6, Cut::Needles)])),
        Round => (Plan { tall: r("tall", 9., 19.), girth: r("girth", 0.027, 0.038), clear: r("clear", 0.18, 0.36), lead: r("lead", 0.6, 0.85), limbs: r("limbs", 10., 14.), open: r("open", 1.1, 1.5), close: r("close", 0.2, 0.6), reach: r("reach", 0.34, 0.45), low: r("low", 0.3, 0.6), high: r("high", 0.1, 0.45), rise: r("rise", 0.2, 0.7), boughs: r("boughs", 1.8, 2.8), cards: r("cards", 10.0, 13.0), card: r("card", 0.17, 0.205), puff: r("puff", 0.14, 0.18), flat: r("flat", 0.1, 0.4), ..tree }, Tip::Spray, leaf),
        Vase => (Plan { tall: r("tall", 10., 20.), girth: r("girth", 0.02, 0.03), clear: r("clear", 0.2, 0.36), lead: r("lead", 0.4, 0.6), limbs: r("limbs", 9., 13.), open: r("open", 0.5, 0.8), close: r("close", 0.15, 0.4), reach: r("reach", 0.44, 0.58), low: 0.1, high: 0., rise: 0.1, sag: r("sag", 0.25, 0.7), boughs: r("boughs", 1.8, 2.8), cards: r("cards", 10.0, 13.0), card: r("card", 0.15, 0.18), puff: r("puff", 0.12, 0.16), ..tree }, Tip::Spray, leaf),
        Slender => (Plan { tall: r("tall", 9., 18.), girth: r("girth", 0.012, 0.018), stems: h.pick("stems", &[(3., 1.), (1., 2.), (1., 3.)]), splay: r("splay", 0.08, 0.3), clear: r("clear", 0.2, 0.45), lead: 0.97, limbs: r("limbs", 13., 18.), open: r("open", 0.7, 1.15), close: r("close", 0.3, 0.6), reach: r("reach", 0.17, 0.28), low: 0.35, high: 0.6, rise: r("rise", 0., 0.6), sag: r("sag", 0., 0.6), boughs: r("boughs", 1., 2.), cards: r("cards", 8.0, 10.0), card: r("card", 0.135, 0.165), hang: 0., puff: r("puff", 0.1, 0.13), ..tree }, Tip::Spray, h.pick("leaf", &[(3., Cut::Simple), (1., Cut::Feathered)])),
        Weeping => (Plan { tall: r("tall", 8., 15.), girth: r("girth", 0.028, 0.038), clear: r("clear", 0.22, 0.36), lead: 0.7, limbs: r("limbs", 10., 14.), open: r("open", 0.9, 1.2), close: 0.5, reach: r("reach", 0.4, 0.52), low: 0.3, high: 0.1, rise: 0.3, sag: r("sag", 0.1, 0.5), boughs: r("boughs", 1.8, 2.6), cards: r("cards", 9.0, 11.0), card: r("card", 0.16, 0.19), hang: 0., puff: r("puff", 0.12, 0.155), curtain: r("curtain", 0.2, 0.36), ..tree }, Tip::Spray, h.pick("leaf", &[(3., Cut::Strands), (1., Cut::Simple)])),
        Layered => (Plan { tall: r("tall", 9., 20.), girth: r("girth", 0.019, 0.029), clear: r("clear", 0.12, 0.3), lead: r("lead", 0.86, 1.), limbs: r("limbs", 16., 24.), whorl: r("whorl", 3., 5.4), open: r("open", 1.35, 1.6), close: 1.2, reach: r("reach", 0.3, 0.46), low: 0.15, high: r("high", 0.4, 0.8), rise: r("rise", 0., 0.25), kink: 0.25, boughs: r("boughs", 1.6, 2.6), flat: r("flat", 0.8, 1.), cards: r("cards", 9.0, 11.0), card: r("card", 0.14, 0.165), puff: r("puff", 0.1, 0.13), ..tree }, Tip::Spray, h.pick("leaf", &[(1., Cut::Simple), (1., Cut::Scales), (1., Cut::Needles), (0.6, Cut::Fanned)])),
        Umbrella => (Plan { tall: r("tall", 6.5, 13.), girth: r("girth", 0.022, 0.032), stems: h.pick("stems", &[(3., 1.), (1., 2.)]), splay: 0.35, clear: r("clear", 0.36, 0.58), lead: r("lead", 0.55, 0.72), limbs: r("limbs", 9., 13.), open: r("open", 0.55, 0.85), close: r("close", 0.75, 1.1), reach: r("reach", 0.56, 0.78), low: 0.1, high: 0., rise: 0.1, sag: r("sag", 0.1, 0.4), boughs: r("boughs", 1.8, 2.6), flat: r("flat", 0.9, 1.1), cards: r("cards", 10.0, 13.0), card: r("card", 0.2, 0.24), puff: r("puff", 0.17, 0.21), ..tree }, Tip::Spray, h.pick("leaf", &[(3., Cut::Lace), (1., Cut::Feathered), (0.5, Cut::Simple)])),
        Giant => (Plan { tall: r("tall", 21., 35.), girth: r("girth", 0.024, 0.034), flare: r("flare", 0.6, 1.4), roots: r("roots", 3., 7.), clear: r("clear", 0.42, 0.6), lead: r("lead", 0.74, 0.86), limbs: r("limbs", 11., 15.), open: r("open", 1., 1.4), close: r("close", 0.3, 0.6), reach: r("reach", 0.24, 0.38), low: 0.3, high: 0.15, rise: 0.4, boughs: r("boughs", 1.8, 2.6), cards: r("cards", 11.0, 14.0), card: r("card", 0.1, 0.125), puff: r("puff", 0.1, 0.13), flat: r("flat", 0.2, 0.5), ..tree }, Tip::Spray, h.pick("leaf", &[(2., Cut::Simple), (1., Cut::Fanned), (1., Cut::Feathered)])),
        Palm => (Plan { tall: r("tall", 6., 14.), girth: r("girth", 0.012, 0.026), taper: r("taper", 0.55, 0.85), bend: r("bend", 0.05, 1.), wind: 0.08, stems: h.pick("stems", &[(4., 1.), (1., 3.)]), splay: 0.4, lead: 1., cards: r("cards", 14., 30.), card: r("card", 0.24, 0.38), spread: r("spread", 1.3, 2.2), hang: r("hang", 0.5, 1.4), ..tree }, Tip::Frond, h.pick("leaf", &[(3., Cut::Frond), (1.2, Cut::Tufted)])),
        TreeFern => (Plan { tall: r("tall", 3., 7.), girth: r("girth", 0.022, 0.034), taper: 0.7, lead: 1., cards: r("cards", 13., 22.), card: r("card", 0.44, 0.66), spread: r("spread", 1.1, 1.5), hang: r("hang", 0.4, 0.9), ..tree }, Tip::Frond, Cut::Lace),
        Gnarled => (Plan { tall: r("tall", 3.4, 8.), girth: r("girth", 0.034, 0.055), taper: 0.35, bend: r("bend", 0.2, 1.3), wind: r("wind", 0.5, 1.2), clear: r("clear", 0.12, 0.34), lead: r("lead", 0.6, 0.9), limbs: r("limbs", 8., 12.), open: r("open", 0.8, 1.3), close: 0.5, reach: r("reach", 0.4, 0.66), low: 0.3, high: 0.2, kink: r("kink", 0.8, 1.6), boughs: r("boughs", 1.6, 2.6), flat: r("flat", 0.2, 0.7), cards: r("cards", 9.0, 12.0), card: r("card", 0.22, 0.29), puff: r("puff", 0.15, 0.2), ..tree }, Tip::Spray, h.pick("leaf", &[(1.5, Cut::Scales), (1., Cut::Simple), (1., Cut::Tufted)])),
        Candelabra => (Plan { tall: r("tall", 3., 8.), girth: r("girth", 0.03, 0.055), taper: 0.75, flare: 0., wind: 0.05, bend: 0.05, clear: r("clear", 0.2, 0.5), lead: 1., limbs: r("limbs", 1., 9.), open: r("open", 1.1, 1.5), close: 0.9, reach: r("reach", 0.32, 0.56), low: 0.05, high: r("high", 0.2, 0.8), rise: r("rise", 1.8, 3.4), kink: 0.1, boughs: 0., cards: 1., card: 0.05, ..tree }, Tip::Nothing, Cut::Bare),
        Dragon => (Plan { tall: r("tall", 4., 9.), girth: r("girth", 0.032, 0.052), taper: 0.7, clear: r("clear", 0.36, 0.55), lead: 0.55, limbs: r("limbs", 6., 9.), open: r("open", 0.7, 1.), close: 0.6, reach: r("reach", 0.4, 0.55), rise: 0.5, low: 0.1, high: 0., boughs: r("boughs", 2., 3.4), cards: r("cards", 9., 14.), card: r("card", 0.12, 0.2), spread: 1.4, hang: 0.3, ..tree }, Tip::Frond, Cut::Strap),
        Bottle => (Plan { tall: r("tall", 6., 13.), girth: r("girth", 0.045, 0.075), taper: 0.24, swell: r("swell", 0.2, 1.2), flare: 0.2, clear: r("clear", 0.62, 0.78), lead: 0.92, limbs: r("limbs", 9., 13.), open: r("open", 0.9, 1.3), close: 0.5, reach: r("reach", 0.26, 0.42), boughs: r("boughs", 1.6, 2.4), kink: r("kink", 0.6, 1.1), cards: 6., card: r("card", 0.1, 0.14), puff: r("puff", 0.07, 0.1), ..tree }, Tip::Spray, h.pick("leaf", &[(1.5, Cut::Fanned), (1., Cut::Simple), (0.7, Cut::Bare)])),
        Stilt => (Plan { tall: r("tall", 5., 11.), girth: r("girth", 0.02, 0.03), roots: r("roots", 6., 11.), clear: r("clear", 0.3, 0.45), lead: 0.75, limbs: r("limbs", 10., 14.), open: 1.2, close: 0.4, reach: r("reach", 0.32, 0.46), rise: 0.3, boughs: r("boughs", 1.6, 2.4), cards: r("cards", 10.0, 12.0), card: r("card", 0.15, 0.18), puff: r("puff", 0.11, 0.15), ..tree }, Tip::Spray, Cut::Simple),
        Cane => (Plan { tall: r("tall", 5., 12.), girth: r("girth", 0.005, 0.009), taper: 0.4, stems: r("stems", 7., 13.), splay: r("splay", 0.15, 0.5), bend: r("bend", 0.2, 0.7), clear: r("clear", 0.3, 0.5), lead: 1., limbs: r("limbs", 6., 10.), open: 0.8, close: 0.5, reach: 0.09, boughs: 0., cards: 3., card: r("card", 0.09, 0.13), hang: 0.7, ..tree }, Tip::Spray, Cut::Strands),
        Snag => (Plan { tall: r("tall", 5., 13.), girth: r("girth", 0.015, 0.026), bend: r("bend", 0., 0.7), wind: 0.4, clear: 0.25, lead: r("lead", 0.7, 1.), limbs: r("limbs", 7., 13.), open: r("open", 0.9, 1.6), close: 0.6, reach: r("reach", 0.2, 0.36), high: 0.5, kink: r("kink", 0.8, 1.5), boughs: 3., cards: 1., card: 0.13, ..tree }, Tip::Nothing, Cut::Bare),
        Bush => (Plan { tall: r("tall", 0.9, 2.4), girth: 0.016, stems: r("stems", 5., 8.), splay: r("splay", 0.4, 1.), clear: 0.12, lead: 0.9, limbs: r("limbs", 2., 3.4), open: 0.9, close: 0.5, reach: r("reach", 0.3, 0.5), boughs: 0., cards: 5., card: r("card", 0.36, 0.48), hang: 0., puff: r("puff", 0.17, 0.24), ..tree }, Tip::Spray, leaf),
        Thorn => (Plan { tall: r("tall", 0.6, 1.5), girth: 0.02, stems: r("stems", 4., 7.), splay: r("splay", 0.6, 1.3), wind: 0.8, clear: 0.15, lead: 0.9, limbs: r("limbs", 2., 3.4), open: 1., close: 0.7, reach: r("reach", 0.3, 0.5), kink: 1.2, boughs: 0., cards: 4., card: r("card", 0.3, 0.42), puff: r("puff", 0.15, 0.22), ..tree }, Tip::Spray, h.pick("leaf", &[(1., Cut::Lace), (1., Cut::Scales), (1., Cut::Bare), (0.7, Cut::Simple)])),
        Brake => (Plan { tall: r("tall", 0.6, 1.4), girth: 0.02, lead: 0.08, taper: 0.5, cards: r("cards", 9., 15.), card: r("card", 0.95, 1.3), spread: r("spread", 0.7, 1.2), hang: r("hang", 0.3, 1.), ..tree }, Tip::Frond, h.pick("leaf", &[(3., Cut::Lace), (1.4, Cut::Feathered), (1., Cut::Frond)])),
        Rosette => (Plan { tall: r("tall", 0.6, 1.5), girth: 0.05, lead: 0.12, taper: 0.8, cards: r("cards", 15., 26.), card: r("card", 0.8, 1.2), spread: r("spread", 1.1, 1.5), hang: r("hang", -0.3, 0.6), ..tree }, Tip::Frond, Cut::Strap),
        Heath => (Plan { tall: r("tall", 0.45, 0.9), reach: r("reach", 0.7, 1.2), cards: r("cards", 9., 14.), spread: r("spread", 0.3, 0.8), ..tree }, Tip::Clump, Cut::Scales),
        Reed => (Plan { tall: r("tall", 1.2, 2.6), reach: r("reach", 0.2, 0.4), cards: r("cards", 6., 9.), spread: r("spread", 0.05, 0.3), ..tree }, Tip::Clump, Cut::Grass),
        Cushion => (Plan { tall: r("tall", 0.25, 0.6), reach: r("reach", 0.9, 1.6), cards: r("cards", 10., 15.), spread: r("spread", 0.8, 1.4), ..tree }, Tip::Clump, h.pick("leaf", &[(1., Cut::Scales), (1., Cut::Simple), (0.6, Cut::Tufted)])),
        Broom => (Plan { tall: r("tall", 0.9, 2.), reach: r("reach", 0.2, 0.45), cards: r("cards", 7., 10.), spread: r("spread", 0.3, 0.7), ..tree }, Tip::Clump, h.pick("leaf", &[(1., Cut::Scales), (1., Cut::Strands), (1., Cut::Feathered)])),
        Fallen => (Plan { tall: r("tall", 2.6, 7.), girth: r("girth", 0.026, 0.06), taper: 0.6, limbs: r("limbs", 1., 5.), kink: 1., ..tree }, Tip::Nothing, Cut::Bare),
        Meadow | Spikes | Heads | Tussock => (Plan { tall: if s == Tussock { r("tall", 0.35, 0.8) } else { r("tall", 0.35, 0.95) }, reach: r("reach", 0.5, 1.2), cards: r("cards", 6., 9.), spread: r("spread", 0.1, 0.5), ..tree }, Tip::Clump, if s == Tussock { Cut::Grass } else { h.pick("leaf", &[(2., Cut::Grass), (1., Cut::Strap), (1., Cut::Simple), (0.8, Cut::Lace)]) }),
        Ferns => (Plan { tall: r("tall", 0.35, 0.7), girth: 0.01, lead: 0.05, cards: r("cards", 6., 9.), card: 1.2, spread: r("spread", 0.8, 1.3), hang: r("hang", 0.3, 0.9), ..tree }, Tip::Frond, h.pick("leaf", &[(2., Cut::Lace), (1., Cut::Feathered)])),
        Broadleaf => (Plan { tall: r("tall", 0.35, 0.8), girth: 0.01, lead: 0.05, cards: r("cards", 6., 10.), card: 1.1, spread: r("spread", 0.8, 1.3), hang: r("hang", 0.2, 0.9), ..tree }, Tip::Frond, h.pick("leaf", &[(1., Cut::Strap), (1., Cut::Fanned)])),
        Caps => (Plan { tall: r("tall", 0.14, 0.6), girth: r("girth", 0.05, 0.12), taper: 0.7, wind: 0.5, flare: 0.3, stems: r("stems", 3., 8.), splay: r("splay", 0.3, 0.9), lead: 0.9, cards: 1., card: r("card", 0.4, 0.9), hang: r("hang", 0., 1.), ..tree }, Tip::Cap, Cut::Simple),
    }
}
/// Numbers no field guide would allow.
fn wild(h: &Habit) -> Plan {
    let r = |k: &str, a: f32, b: f32| h.r(k, a, b);
    Plan { tall: r("w tall", 3., 30.), girth: r("w girth", 0.009, 0.06), taper: r("w taper", 0.1, 1.1), flare: r("w flare", 0., 2.4), swell: r("w swell", -0.4, 1.6), bend: r("w bend", 0., 2.2), wind: r("w wind", 0., 0.9), coil: if h.yes("w coils", 0.4) { r("w coil", 0.05, 0.22) } else { 0. }, turns: r("w turns", -2.6, 2.6), stems: if h.yes("w many", 0.3) { r("w stems", 2., 7.) } else { 1. }, splay: r("w splay", 0.1, 0.9), roots: if h.yes("w rooted", 0.3) { r("w roots", 3., 12.) } else { 0. },
        clear: r("w clear", 0.1, 0.8), lead: r("w lead", 0.45, 1.), limbs: r("w limbs", 3., 20.), whorl: r("w whorl", 1., 7.), turn: r("w turn", 0.2, 3.14), open: r("w open", 0.3, 2.2), close: r("w close", 0.2, 2.), reach: r("w reach", 0.15, 0.7), low: r("w low", 0., 1.4), high: r("w high", 0., 1.4), rise: r("w rise", 0., 3.), sag: r("w sag", 0., 2.4), kink: r("w kink", 0., 1.8), boughs: r("w boughs", 0., 5.), bough_open: r("w bough open", 0.3, 1.6), bough: r("w bough", 0.3, 0.8), flat: r("w flat", 0., 1.), twigs: 0., cards: r("w cards", 3., 9.), card: r("w card", 0.08, 0.26), spread: r("w spread", 0.2, 1.6), hang: r("w hang", -0.6, 2.4), sweep: h.f("w sweep"), puff: r("w puff", 0.07, 0.2), curtain: r("w curtain", -0.5, 0.35).max(0.) }
}

pub fn species(r: &Region, slot: usize, kin: usize) -> Species {
    let mut s = stock(r, slot, kin); let h = habit(r).bend(hash(s as u32, slot as i32, kin as i32, 55), 0.25);
    let (mut p, mut tip, mut cut) = plan(s, &h); let grand = if r.feature == 1 && slot < 3 { 1.6 } else { 1. }; p.tall *= grand;
    let chance = r.strange * [0.55, 0.8, 1., 0.8, 0.8][slot.min(4)] - 0.12; let own = Rng::new(h.seed()).f(); let odd = if own < chance { mix(0.45, 1., own / chance.max(0.01)) * mix(0.6, 1., r.strange) } else { 0. };
    if odd > 0. && s != Fallen {
        if slot < 3 { let tall = p.tall; p = p.cross(&wild(&h), odd * 0.85); p.tall = mix(tall, p.tall, 0.6); tip = h.pick("w tip", &[(1.6, tip), (1.3, Tip::Spray), (0.9, Tip::Cap), (0.8, Tip::Lantern), (0.5, Tip::Frond)]); if s == Spire { p.cards = p.cards.min(5.); p.limbs = p.limbs.min(34.); }
            if tip != Tip::Frond { p.taper = p.taper.min(0.6); } if tip == Tip::Frond { p.cards = p.cards.clamp(12., 18.); p.card = p.card.max(0.17); p.boughs = p.boughs.min(2.); if s != Palm && s != TreeFern { p.limbs = p.limbs.min(6.); } } if tip == Tip::Lantern { p.cards = p.cards.min(4.); } if tip == Tip::Cap { p.card = p.card.max(0.16); p.boughs = 0.; p.limbs = p.limbs.min(12.); } }
        else if slot == 4 && h.yes("w caps", 0.35) { s = Caps; (p, tip, _) = plan(s, &h); p.tall *= 1.6; }
        else { p.tall *= h.r("w low tall", 0.7, 1.9); p.bend += h.r("w bend", 0., 1.); }
        if h.yes("w leaf", 0.6) && tip != Tip::Clump { cut = h.pick("w cut", &[(1., Cut::Lace), (1., Cut::Fanned), (1., Cut::Strands), (1., Cut::Scales), (0.8, Cut::Tufted), (0.8, Cut::Strap)]); if cut == Cut::Strap && tip == Tip::Spray { cut = Cut::Feathered; } }
        if tip == Tip::Frond && slot < 3 { cut = h.pick("w frond", &[(1.2, Cut::Strap), (1.2, Cut::Frond), (0.6, Cut::Lace)]); } // broad leaves this long would be a giant's
    }
    let bloom = match s { Spikes | Broom | Heath => Bloom { orders: 1., spike: 1., ..spray::bloom(&h) }, Heads => Bloom { orders: h.pick("head", &[(1., 1.), (1., 2.)]), spike: 0., ..spray::bloom(&h) }, Meadow => Bloom { orders: 0., ..spray::bloom(&h) }, Reed | Tussock => Bloom { orders: 1., spike: 1., petals: 3., wide: 0.4, rings: 1., eye: 0., heads: h.r("heads", 6., 11.), ..spray::bloom(&h) }, _ if slot < 3 => Bloom { orders: h.pick("head", &[(2., 1.), (1., 2.)]), heads: h.r("heads", 7., 13.), spike: 0., ..spray::bloom(&h) }, Bush | Thorn => Bloom { orders: 1., spike: 0., ..spray::bloom(&h) }, _ => spray::bloom(&h) };
    let (clump, flowers) = match s { Heath => (22., 0.), Reed => (24., h.r("flowers", 2., 6.)), Cushion => (18., h.r("flowers", 0., 7.)), Broom => (14., 0.), Meadow => (if cut == Cut::Grass { 26. } else { 8. }, h.r("flowers", 7., 15.)), Spikes | Heads => (if cut == Cut::Grass { 24. } else { 7. }, h.r("flowers", 6., 13.)), Tussock => (44., h.r("flowers", 0., 7.)), _ => (0., 0.) };
    let mut leaf = spray::foliage(cut, &h); if slot < 3 && tip == Tip::Frond && leaf.orders < 0.5 { leaf.wide *= 0.5; } let curtain = tip == Tip::Spray && p.curtain > 0.03; if tip == Tip::Spray || tip == Tip::Lantern { if p.sweep >= 0.5 && cut == Cut::Needles { leaf.ragged = leaf.ragged.max(h.r("ragged", 0.3, 0.7)); } else { leaf = spray::loose(cut, leaf, &h); } } if tip == Tip::Clump && leaf.orders > 1.5 { leaf.orders = 2.; leaf.long = leaf.long.min(h.r("fine", 0.22, 0.29)); leaf.nodes = leaf.nodes.clamp(13., 17.); } let drawing = Drawing { leaf, curtain, bloom, clump, flowers, seed: h.seed() };
    Species { stock: s, plan: p, dress: dress(r, s, tip, &h, odd, slot), drawing, odd, habit: h }
}


fn dress(r: &Region, s: Stock, tip: Tip, h: &Habit, odd: f32, slot: usize) -> Dress {
    let evergreen = matches!(s, Spire | Pine | Column | Palm | TreeFern | Giant | Umbrella | Candelabra | Dragon | Stilt | Cane | Gnarled | Rosette | Thorn) && !(s == Spire && h.yes("sheds", 0.12));
    let green = match s { Spire | Pine => h.colour("green", 0x2c4030, 0x4c6140), Gnarled | Thorn => h.colour("green", 0x55624a, 0x7a7c58), Rosette | Dragon | Candelabra => h.colour("green", 0x4a6a4e, 0x7a8f6e), Column | Umbrella => h.colour("green", 0x3c5230, 0x62703c), _ => h.colour("green", 0x3f5a2c, 0x64783c) };
    let green = if slot < 4 { lerp(green, hex(h.pick("cast", &[(1., 0x35502cu32), (0.8, 0x748238), (0.8, 0x4c6a50), (0.7, 0x6c7348), (1., 0x4a6a2c)])), 0.5) } else { green };
    let turned = h.pick("turned", &[(1., 0xb8651fu32), (1.2, 0xc89a2c), (0.9, 0x9c3a1e), (0.8, 0x8a5a2c), (0.7, 0xb88a48), (0.6, 0x7f7a2c)]);
    let mut leaf = if evergreen { lerp(green, r.pal[5], if r.season == 2 { 0. } else { 0.1 }) } else if r.season == 2 { lerp(lerp(r.pal[5], hex(turned), 0.65), green, h.r("late", 0., 0.4)) } else { lerp(green, r.pal[5], 0.4) };
    let mut leaf2 = if !evergreen && r.season == 2 { lerp(r.pal[6], hex(turned), h.r("turned more", 0.1, 0.8)) } else { mul(lerp(leaf, h.colour("young", 0x6a8640, 0x8c9850), 0.35), 1.08) };
    if matches!(s, Tussock | Reed) || (r.m < 0.3 && slot == 4) { leaf = lerp(h.colour("straw", 0x9a8658, 0x7f7444), leaf, smooth(0.2, 0.75, r.m) * 0.7); leaf2 = lerp(leaf, hex(0xb4a478), 0.35); }
    let mut flower = h.pick("flower", &[(1.4, 0xe9e2d0u32), (1.2, 0xd0a42c), (1., 0x8a70b0), (0.9, 0xb8453c), (1., 0xc9849f), (0.8, 0x5f7bb8), (0.6, 0xd97a30), (0.5, 0x6a2f4a)]); if matches!(s, Reed | Tussock) { flower = 0x8a6a48; } let mut flower = lerp(hex(flower), r.pal[8], 0.3);
    let mut bark = match h.pick("bark", &[(if s == Slender { 9. } else { 0.05 }, 0), (1.2, 1), (1., 2), (0.8, 3), (0.5, 4)]) { 0 => h.colour("barked", 0xd9d3c6, 0xb8b09c), 1 => h.colour("barked", 0x54463a, 0x42382f), 2 => h.colour("barked", 0x8d8272, 0x77705f), 3 => h.colour("barked", 0x745240, 0x5e463a), _ => h.colour("barked", 0x94846c, 0x7c786a) };
    let mut barks = 0.1 * match s { Slender => 2, Pine => 1, Palm | TreeFern | Cane => 3, Candelabra | Bottle => 2, Snag => 0, _ => h.pick("bark kind", &[(2., 0), (1., 1), (0.8, 2)]) } as f32;
    if matches!(s, Candelabra) { bark = lerp(green, hex(0x6b8a5c), 0.3); barks = 0.4; } if matches!(s, Snag | Fallen) { bark = lerp(bark, hex(0x9a9186), 0.55); } if s == Cane { bark = h.colour("barked", 0x7d8a3c, 0xb0a050); } if s == Caps { bark = h.colour("barked", 0xd8ccb4, 0xb09a7c); barks = 0.2; }
    if odd > 0. || s == Caps { // hues that go together: one, its neighbour, and its opposite
        let hue = h.f("hue"); let wheel = |q: f32, sat: f32, v: f32| { let c = |o: f32| v * (1. - sat + sat * (0.5 + 0.5 * ((q + o) * std::f32::consts::TAU).cos())); [c(0.), c(0.33), c(0.67)] }; let (sat, v) = (h.r("sat", 0.45, 0.85), h.r("light", 0.1, 0.34)); let k = if odd > 0. { odd * 0.8 } else { 0.7 };
        leaf = lerp(leaf, wheel(hue, sat, v), k); leaf2 = lerp(leaf2, wheel(hue + 0.09, sat, v * 1.6), k); flower = lerp(flower, wheel(hue + 0.45, 0.8, 0.6), k); bark = lerp(bark, wheel(hue + h.r("bark hue", -0.2, 0.5), sat * 0.5, h.r("bark light", 0.05, 0.4)), k * 0.7);
    }
    if odd == 0. { for c in [&mut leaf, &mut leaf2] { if c[1] > c[0] { c[0] = c[0].min(c[1] * 0.72); c[2] = c[2].max(c[1] * 0.28); } } } // sun through a leaf makes its green sharper: kept from turning lime
    leaf = mul(leaf, 0.86); leaf2 = mul(leaf2, 0.86); let blossom = match s { _ if slot > 3 => 0., Bush => h.r("blossom", -0.4, 0.8), Broom | Heath => 0., _ if r.season == 0 && !evergreen => h.r("blossom", -0.6, 0.9), _ => h.r("blossom", -1.4, 0.35) }.max(if odd > 0. { h.r("w blossom", -0.4, 0.7) } else { 0. });
    if matches!(s, Heath | Broom) { let k = if s == Heath { 0.75 } else { h.r("in flower", 0., 0.8) }; let c = lerp(flower, hex(0x8a5a86), if s == Heath { 0.6 } else { 0. }); leaf2 = lerp(leaf2, c, k); leaf = lerp(leaf, c, k * 0.35); }
    Dress { leaf, leaf2, bark, flower, barks, tip, glow: if odd > 0. && h.yes("w glows", 0.4) { odd * h.r("w glow", 0.15, 0.45) } else { 0. }, blossom }
}

/// One plant of a kind: the species' numbers, each bent a little for good.
pub fn individual(r: &Region, slot: usize, one: usize, share: f32) -> Green {
    if slot > 4 { return crate::rocks::boulder(r, one); }
    let (kin, me) = if slot < 3 { (0, one) } else { (one / EACH % KINS, one % EACH) }; let s = species(r, slot, kin); let own = Habit::new(s.habit.seed()).bend(me as u32, 1.);
    let mut p = s.plan.each(|k, x| x * (1. + 0.22 * (own.f(k) - 0.5))); p.stems = s.plan.stems; p.sweep = s.plan.sweep; if s.plan.curtain <= 0.03 { p.curtain = 0.; } p.bend = s.plan.bend * own.r("bend", 0.1, 1.9); p.lead = p.lead.min(1.); p.clear = p.clear.min(0.85); if s.dress.tip == Tip::Frond || s.stock == Spire { p.lead = s.plan.lead; }
    if s.stock == Fallen { return fallen(&s, p, own.seed()); }
    if slot < 3 && one == DEAD { let d = Dress { tip: Tip::Nothing, bark: lerp(s.dress.bark, hex(0x9a9186), 0.6), barks: 0., blossom: 0., ..s.dress }; p.limbs = (p.limbs * 0.6).clamp(3., 12.); p.boughs = p.boughs.clamp(1.5, 2.6); p.sweep = 0.; p.kink = p.kink.max(0.6); p.curtain = 0.; return Growth::new(p, &d, own.seed(), share).grow(); }
    Growth::new(p, &s.dress, own.seed(), share).grow()
}
/// A trunk that came down, and what is left of its limbs; or what it broke from.
fn fallen(s: &Species, p: Plan, seed: u32) -> Green {
    let mut g = Rng::new(seed); let mut m = Green { c: s.dress.bark, d: s.dress.leaf, k: 0., ..Default::default() }; let r = p.tall * p.girth; let n = 7;
    if g.yes(STUMPS) { let h = r * g.r(1.6, 4.); m.tube(&[[0., -0.4, 0.], [0., h * 0.3, 0.], [g.r(-0.1, 0.1), h, g.r(-0.1, 0.1)]], &[r * 1.7, r * 1.15, r], 9, 0.); m.c = mul(hex(0xa88a60), 0.9); m.turned([0., h, 0.], [0., 1., 0.], &[(r, 0.), (r * 0.7, -0.05), (r * 0.4, 0.12 * h), (0., 0.03)], 9, 0.); return m; }
    let pts: Vec<V3> = (0..=n).map(|k| { let t = k as f32 / n as f32; [(t - 0.5) * p.tall, r * 0.55 + 0.05 * p.tall * p.bend * (t * 3.1).sin(), 0.12 * p.tall * p.wind * (t * 5.).sin()] }).collect(); let w: Vec<f32> = (0..=n).map(|k| r * mix(1.15, p.taper, k as f32 / n as f32)).collect(); m.tube(&pts, &w, 9, 0.);
    for (e, w, s) in [(pts[0], w[0], -1f32), (pts[n], w[n], 1.)] { m.c = mul(hex(0xa88a60), 0.75); m.turned(e, [s, 0., 0.], &[(w, 0.), (w * 0.72, -0.04), (w * 0.3, -0.12), (0., -0.14)], 9, 0.); }
    m.c = s.dress.bark; for _ in 0..p.limbs as usize { let k = 1 + g.n(n - 1); let a = g.r(0.3, 2.8); let l = r * g.r(1.5, 6.); let d = norm([g.r(0.2, 0.8), a.sin(), a.cos()]); let q = add(pts[k], mul(d, l)); let e = add(q, mul(any(&mut g), l * 0.35)); m.tube(&[pts[k], q, e], &[w[k] * 0.4, w[k] * 0.2, 0.01], 5, 0.); }
    m
}

const STUMPS: f32 = 0.35;
/// What it is called, for the label: what the stem is of and what it is, the same for the crown, and the kind.
pub fn called(r: &Region, slot: usize, one: usize) -> String {
    if slot > 4 { return "stone|boulder|stone|boulder|".into(); } let (kin, me) = if slot < 3 { (0, one) } else { (one / EACH % KINS, one % EACH) }; let s = species(r, slot, kin);
    if s.stock == Fallen { let own = Habit::new(s.habit.seed()).bend(me as u32, 1.); let k = if Rng::new(own.seed()).yes(STUMPS) { "wood|stump" } else { "wood|fallen trunk" }; return format!("{k}|{k}|"); }
    let kind = match s.stock { Spire => "fir", Pine => "pine", Column => "cypress", Round => "broadleaf", Vase => "elm", Slender => "birch", Weeping => "willow", Layered => "cedar", Umbrella => "acacia", Giant => "forest giant", Palm => "palm", TreeFern => "tree fern", Gnarled => "olive", Candelabra => "cactus", Dragon => "dragon tree", Bottle => "bottle tree", Stilt => "mangrove", Cane => "cane", Snag => "dead tree",
        Bush => "bush", Thorn => "thorn bush", Brake => "bracken", Rosette => "agave", Heath => "heath", Reed => "reeds", Cushion => "cushion plant", Broom => "broom", Fallen => "", Meadow => "meadow plant", Tussock => "tussock", Spikes => "spiked flowers", Ferns => "fern", Heads => "flowers", Broadleaf => "broad leaves", Caps => "mushroom" };
    let stem = if s.stock == Candelabra { "flesh|stem" } else if s.stock == Caps { "flesh|stalk" } else if slot < 3 { "bark|trunk" } else { "stem|" };
    let crown = match s.dress.tip { Tip::Cap => "flesh|cap", Tip::Frond => "leaves|frond", Tip::Lantern => "leaves|lantern", Tip::Nothing if s.stock == Candelabra => "flesh|arm", Tip::Nothing => "wood|branch", Tip::Clump => "leaves|", Tip::Spray => if slot < 3 { "leaves|crown" } else { "leaves|" } };
    if slot < 3 && one == DEAD { return format!("wood|trunk|wood|branch|dead {kind}"); }
    format!("{stem}|{crown}|{}{kind}", if s.odd > 0. { "strange " } else { "" })
}
/// How high up its stem a plant is bare, 0 to 1.
pub fn bare(r: &Region, slot: usize) -> f32 { if slot > 2 { return 0.; } let s = species(r, slot, 0); if s.dress.tip == Tip::Frond && s.plan.limbs < 0.5 { 0.75 } else { s.plan.clear } }

/// How thick the trunk is at the height of a shoulder, to walk into.
pub fn radius(r: &Region, slot: usize) -> f32 { if slot > 2 { return 0.55; } let s = species(r, slot, 0); let p = s.plan; (p.tall * p.girth * (1. + 0.5 * p.swell.max(0.)) * if p.stems > 1.5 { 1. + p.stems.sqrt() } else { 1. }).clamp(0.08, 1.4) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::World;
    #[test] fn all_different_and_within_budget() {
        let mut w = World::rolled(5, &[-1., -1., -1., -1., -1., -1., -1., 0.8]); let (mut most, mut sum, mut n) = ((0, String::new()), 0, 0); let mut seen = std::collections::HashSet::new(); let mut stocks = std::collections::BTreeMap::new();
        for i in -7..7 { for j in -7..7 { let r = w.region(i, j); for slot in 0..5 { for one in 0..if slot < 3 { 2 } else { KINS * EACH } { let m = individual(&r, slot, one, 0.72); let s = species(&r, slot, if slot < 3 { 0 } else { one / EACH });
            assert!(m.v.iter().all(|x| x.is_finite()) && m.tris() > 0 && m.i.iter().all(|k| *k < m.count()), "{:?} {:?}", s.stock, s.plan);
            if slot < 3 { sum += m.tris(); n += 1; } if m.tris() > most.0 { most = (m.tris(), format!("{:?} {} {:?}", s.stock, s.odd, s.plan)); } *stocks.entry(format!("{:?}", s.stock)).or_insert(0) += 1;
            let key: Vec<i32> = m.v.iter().step_by(7).take(400).map(|x| (x * 200.) as i32).collect(); assert!(seen.insert(key), "two alike: {:?} in {i},{j}", s.stock); } } } }
        println!("{} plants, trees of {} triangles on average, most {most:?}\n{stocks:?}", seen.len(), sum / n); assert!(most.0 < 4200 && sum / n < 1700);
    }
    /// Species of one region are more alike than those of two, and pictures are not blank or full.
    #[test] fn regions_differ() {
        let mut w = World::new(5); let mut drawn = 0.; for i in 0..8 { let r = w.region(i * 3, 1); for slot in 0..5 { let s = species(&r, slot, 0); let px = spray::bake(&s.drawing, 512, 2); let n = 128 * 128; let full = (0..n).filter(|k| px[k * 2] & 31 > 13).count() as f32 / n as f32; assert!(full > 0.02 && full < 0.85, "{:?} covers {full}", s.stock); drawn += full; } } println!("pictures cover {} on average", drawn / 40.);
        let (mut a, mut b, mut n) = (0f32, 0f32, 0); let gap = |p: &Plan, q: &Plan| p.all().iter().zip(q.all()).map(|(x, y)| (x - y).abs() / (x.abs() + y.abs() + 0.05)).sum::<f32>() / p.all().len() as f32;
        for i in 0..12 { let r = w.region(i, 5); let q = w.region(i + 40, -9); let h = |r: &Region, k| plan(Round, &habit(r).bend(k, 0.25)).0; a += gap(&h(&r, 1), &h(&r, 2)); b += gap(&h(&r, 1), &h(&q, 1)); n += 1; } println!("the same stock differs by {} within a region and {} between", a / n as f32, b / n as f32); assert!(b > a * 1.15);
    }
}
