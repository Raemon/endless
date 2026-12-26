//! Three arches, three inscriptions, and a promise about how many are true. Every riddle is checked by brute force:
//! exactly one arch can be the way.
use crate::noise::Rng;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Say { Way(usize), Not(usize), True(usize), False(usize), Same(usize, usize) }

pub struct Riddle { pub says: [Say; 3], pub truths: usize, pub way: usize }

fn holds(s: Say, way: usize, t: [bool; 3]) -> bool {
    match s { Say::Way(i) => way == i, Say::Not(i) => way != i, Say::True(i) => t[i], Say::False(i) => !t[i], Say::Same(a, b) => t[a] == t[b] }
}

/// Every arch that could be the way, given the inscriptions.
pub fn solve(says: &[Say; 3], truths: usize) -> Vec<usize> {
    (0..3).filter(|&way| (0..8u8).any(|b| {
        let t = [b & 1 > 0, b & 2 > 0, b & 4 > 0];
        t.iter().filter(|x| **x).count() == truths && (0..3).all(|i| holds(says[i], way, t) == t[i])
    })).collect()
}

pub fn make(g: &mut Rng) -> Riddle {
    loop {
        let mut one = |me: usize| { let o = (me + 1 + g.n(2)) % 3; let any = g.n(3); match g.n(7) { 0 => Say::Way(me), 1 => Say::Not(me), 2 => Say::Way(any), 3 => Say::Not(any), 4 => Say::False(o), 5 => Say::True(o), _ => Say::Same((me + 1) % 3, (me + 2) % 3) } };
        let says = [one(0), one(1), one(2)];
        let truths = 1 + g.n(2);
        let about = says.iter().filter(|s| matches!(s, Say::Way(_) | Say::Not(_))).count();
        if says[0] == says[1] || says[1] == says[2] || says[0] == says[2] || about == 0 { continue; }
        let a = solve(&says, truths);
        if a.len() == 1 { return Riddle { says, truths, way: a[0] }; }
    }
}

const N: [&str; 3] = ["left", "middle", "right"];
pub fn text(s: Say, me: usize) -> String {
    match s {
        Say::Way(i) if i == me => "The way is through me.".into(),
        Say::Not(i) if i == me => "The way is not through me.".into(),
        Say::Way(i) => format!("The way is through the {} arch.", N[i]),
        Say::Not(i) => format!("The way is not through the {} arch.", N[i]),
        Say::True(i) => format!("What the {} arch says is true.", N[i]),
        Say::False(i) => format!("What the {} arch says is false.", N[i]),
        Say::Same(a, b) => format!("The {} and {} arches are both honest or both lying.", N[a], N[b]),
    }
}
