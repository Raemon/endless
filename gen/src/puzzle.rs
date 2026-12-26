//! Makes puzzles that are proved solvable. Each is the best of many tries.
//! `site/puzzles.js` acts out the same rules, so change both together.
use crate::noise::Rng;
use std::collections::{HashMap, VecDeque};

/// Anything with knobs, for proving. A state is a number for each knob, or for how far one has got.
pub trait Works { fn start(&self) -> Vec<u8>; fn knobs(&self) -> usize; /** what working a knob makes of a state; nothing if it is held fast */ fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>>; fn done(&self, s: &[u8]) -> bool; }
/// The fewest moves that will do it, and how many of the states one can get into have no way out.
pub struct Proof { pub moves: Vec<usize>, pub states: usize, pub traps: usize }
/// Goes everywhere one could get to, then back from every end. Nothing if it cannot be done.
pub fn prove(p: &dyn Works) -> Option<Proof> {
    let mut all = vec![p.start()]; let mut at: HashMap<Vec<u8>, usize> = HashMap::from([(p.start(), 0)]); let mut back: Vec<Vec<(usize, usize)>> = vec![vec![]]; let mut k = 0;
    while k < all.len() { if !p.done(&all[k]) { for i in 0..p.knobs() { if let Some(t) = p.work(&all[k], i) { let j = *at.entry(t.clone()).or_insert_with(|| { all.push(t); back.push(vec![]); all.len() - 1 }); back[j].push((k, i)); } } } k += 1; }
    let mut next: Vec<Option<(usize, usize)>> = vec![None; all.len()]; let mut far = vec![u32::MAX; all.len()]; let mut q: VecDeque<usize> = (0..all.len()).filter(|k| p.done(&all[*k])).collect(); for k in &q { far[*k] = 0; }
    while let Some(j) = q.pop_front() { for &(k, i) in &back[j] { if far[k] == u32::MAX { far[k] = far[j] + 1; next[k] = Some((j, i)); q.push_back(k); } } }
    if far[0] == u32::MAX { return None; } let mut moves = vec![]; let mut k = 0; while let Some((j, i)) = next[k] { moves.push(i); k = j; }
    Some(Proof { moves, states: all.len(), traps: far.iter().filter(|f| **f == u32::MAX).count() })
}
/// The best of many tries that can be done, in no fewer moves than `least`, with no trap in it.
fn best<T: Works>(tries: usize, least: usize, mut make: impl FnMut() -> T, score: impl Fn(&T, &Proof) -> f32) -> (T, Proof) {
    let mut best: Option<(f32, T, Proof)> = None; let mut n = 0;
    while n < tries || best.is_none() { n += 1; let t = make(); let Some(p) = prove(&t) else { continue }; if p.traps > 0 || p.moves.len() < least { continue; } let s = score(&t, &p); if best.as_ref().map_or(true, |b| s > b.0) { best = Some((s, t, p)); } }
    let (_, t, p) = best.unwrap(); (t, p)
}

/// Wheels that must all come to rest with their mark at the top. A wheel may carry others round with it, and may be held fast until another stands at a certain mark.
#[derive(Clone, Debug)]
pub struct Lock { pub m: Vec<u8>, pub link: Vec<Vec<(usize, i8)>>, pub jam: Vec<Option<(usize, u8)>>, pub start: Vec<u8>, pub sol: Vec<usize>, pub score: f32 }
impl Lock {
    pub fn press(&self, s: &[u8], i: usize) -> Option<Vec<u8>> {
        if let Some((w, p)) = self.jam[i] { if s[w] != p { return None; } }
        let mut s = s.to_vec(); s[i] = (s[i] + 1) % self.m[i];
        for &(j, d) in &self.link[i] { s[j] = (s[j] as i8 + d).rem_euclid(self.m[j] as i8) as u8; } Some(s)
    }
    fn id(&self, s: &[u8]) -> usize { s.iter().zip(&self.m).fold(0, |a, (x, m)| a * *m as usize + *x as usize) }
    fn at(&self, mut k: usize) -> Vec<u8> { let mut s = vec![0; self.m.len()]; for i in (0..s.len()).rev() { s[i] = (k % self.m[i] as usize) as u8; k /= self.m[i] as usize; } s }
    /// Fewest turns to open it from every state, walking back from open.
    pub(crate) fn far(&self) -> Vec<u32> {
        let n: usize = self.m.iter().map(|x| *x as usize).product(); let mut back = vec![vec![]; n];
        for k in 0..n { let s = self.at(k); for i in 0..s.len() { if let Some(t) = self.press(&s, i) { back[self.id(&t)].push(k); } } }
        let mut d = vec![u32::MAX; n]; d[0] = 0; let mut q = VecDeque::from([0]); while let Some(k) = q.pop_front() { for &p in &back[k] { if d[p] == u32::MAX { d[p] = d[k] + 1; q.push_back(p); } } } d
    }
}
impl Works for Lock { fn start(&self) -> Vec<u8> { self.start.clone() } fn knobs(&self) -> usize { self.m.len() } fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>> { self.press(s, i) } fn done(&self, s: &[u8]) -> bool { s.iter().all(|x| *x == 0) } }
/// Things that each turn by quarters: the pieces of a picture, or rooms one inside the other. No piece is ever held fast.
pub fn quarters(g: &mut Rng, n: usize, level: usize) -> Lock {
    let (mut l, p) = best(24, 2 + level.min(3), || { let mut link = vec![vec![]; n]; for i in 0..n { for j in 0..n { if j != i && g.yes(if n > 2 { 0.3 } else { 0.55 }) { link[i].push((j, if g.yes(0.6) { 1 } else { -1 })); } } } Lock { m: vec![4; n], link, jam: vec![None; n], start: (0..n).map(|_| g.n(4) as u8).collect(), sol: vec![], score: 0. } }, |l, p| l.link.iter().filter(|k| !k.is_empty()).count() as f32 - (p.moves.len() as f32 - 3. - level.min(4) as f32).abs());
    l.sol = p.moves; l
}
pub fn lock(g: &mut Rng, level: usize) -> Lock {
    let n = [3, 3, 4, 4, 5][level.min(4)]; let want = [4u32, 5, 6, 8, 9][level.min(4)]; let mut best: Option<Lock> = None; let mut tries = 0;
    while tries < 60 || best.is_none() { tries += 1;
        let m: Vec<u8> = (0..n).map(|_| if n > 4 { 3 } else { 3 + g.n(2) as u8 }).collect();
        let link = (0..n).map(|i| { let mut v = vec![]; for j in 0..n { if j != i && g.yes(1.1 / n as f32) { v.push((j, if g.yes(0.6) { 1 } else { -1 })); } } v }).collect();
        let jam = (0..n).map(|i| if i > 0 && g.yes(0.35) { let w = (i + 1 + g.n(n - 1)) % n; Some((w, g.n(m[w] as usize) as u8)) } else { None }).collect();
        let mut l = Lock { m, link, jam, start: vec![], sol: vec![], score: 0. }; let far = l.far();
        // fair only if no state is a trap
        if far.iter().any(|d| *d == u32::MAX) { continue; }
        let at: Vec<usize> = (0..far.len()).filter(|k| far[*k] == want).collect(); if at.is_empty() { continue; }
        l.start = l.at(*g.pick(&at)); let (mut s, mut false_steps, mut used, mut held) = (l.start.clone(), 0, vec![false; n], 0); let right = |s: &[u8]| s.iter().filter(|x| **x == 0).count();
        while far[l.id(&s)] > 0 { held += (0..n).filter(|i| l.press(&s, *i).is_none()).count(); let (i, t) = (0..n).filter_map(|i| l.press(&s, i).map(|t| (i, t))).min_by_key(|(_, t)| far[l.id(t)]).unwrap(); false_steps += (right(&t) < right(&s)) as usize; used[i] = true; l.sol.push(i); s = t; }
        l.score = false_steps as f32 * 1.5 + used.iter().filter(|u| **u).count() as f32 + (held as f32).min(4.) * 0.4 + (right(&l.start) as f32) * 0.5;
        if best.as_ref().map_or(true, |b| l.score > b.score) { best = Some(l); }
    }
    best.unwrap()
}

/// A beam on a square floor. Turning a mirror may turn another with it. Every lamp must be on the beam, and the beam must end on the glass.
#[derive(Clone, Debug)]
pub struct Light { pub n: usize, pub row: usize, pub mirrors: Vec<usize>, pub lamps: Vec<usize>, pub stones: Vec<usize>, pub end: usize, pub link: Vec<Vec<usize>>, pub start: u32, pub sol: Vec<usize>, pub score: f32 }
impl Light {
    /// The cells the beam crosses, and whether that is a solution.
    pub fn run(&self, set: u32) -> (Vec<usize>, bool) {
        let n = self.n as i32; let (mut x, mut y, mut dx, mut dy) = (0i32, self.row as i32, 1i32, 0i32); let mut path = vec![];
        for _ in 0..n * n * 2 { if x < 0 || y < 0 || x >= n || y >= n { break; } let c = (y * n + x) as usize; path.push(c); if c == self.end { return (path.clone(), self.lamps.iter().all(|l| path.contains(l))); } if self.stones.contains(&c) { break; }
            if let Some(m) = self.mirrors.iter().position(|q| *q == c) { let t = (dx, dy); if set >> m & 1 == 0 { dx = t.1; dy = t.0; } else { dx = -t.1; dy = -t.0; } } x += dx; y += dy; }
        (path, false)
    }
    pub fn turn(&self, set: u32, i: usize) -> u32 { self.link[i].iter().fold(set ^ 1 << i, |s, j| s ^ 1 << j) }
}
impl Works for Light { fn start(&self) -> Vec<u8> { vec![self.start as u8] } fn knobs(&self) -> usize { self.mirrors.len() } fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>> { Some(vec![self.turn(s[0] as u32, i) as u8]) } fn done(&self, s: &[u8]) -> bool { self.run(s[0] as u32).1 } }
pub fn light(g: &mut Rng, level: usize) -> Light {
    let n = 5 + (level > 2) as usize; let want = 2 + level.min(3) as u32; let mut best: Option<Light> = None; let mut tries = 0;
    while tries < 300 || best.is_none() { tries += 1;
        // let a beam wander, turning where it likes, and put a mirror at each turn
        let row = g.n(n); let (mut x, mut y, mut dx, mut dy) = (0i32, row as i32, 1i32, 0i32); let (mut path, mut mirrors) = (vec![], vec![]); let turns = 3 + g.n(2 + level.min(2)); let mut run = 0;
        let ok = loop { let c = (y * n as i32 + x) as usize; if path.contains(&c) { break false; } path.push(c); if mirrors.len() == turns && run > 1 { break true; }
            if run > 0 && mirrors.len() < turns && g.yes(0.55) { mirrors.push(c); let s = if g.yes(0.5) { 1 } else { -1 }; (dx, dy) = (dy * s, dx * s); run = 0; }
            x += dx; y += dy; run += 1; if x < 0 || y < 0 || x >= n as i32 || y >= n as i32 { break false; } };
        if !ok { continue; }
        let end = *path.last().unwrap(); let mut free: Vec<usize> = path[..path.len() - 1].iter().copied().filter(|c| !mirrors.contains(c) && *c != row * n).collect(); g.shuffle(&mut free); let lamps: Vec<usize> = free.into_iter().take(1 + g.n(2)).collect();
        let mut off: Vec<usize> = (0..n * n).filter(|c| !path.contains(c)).collect(); g.shuffle(&mut off); mirrors.extend(off.iter().take(1 + g.n(2))); let stones = off.iter().skip(2).take(2 + g.n(3)).copied().collect(); let k = mirrors.len();
        let mut p = Light { n, row, link: (0..k).map(|i| (0..k).filter(|j| *j != i && g.yes(0.9 / k as f32)).collect()).collect(), mirrors, lamps, stones, end, start: 0, sol: vec![], score: 0. };
        let good: Vec<bool> = (0..1u32 << k).map(|s| p.run(s).1).collect(); let count = good.iter().filter(|q| **q).count(); if count == 0 { continue; }
        // turning a mirror twice puts it back, so distances run both ways
        let mut far = vec![u32::MAX; 1 << k]; let mut q: VecDeque<u32> = VecDeque::new(); for (s, y) in good.iter().enumerate() { if *y { far[s] = 0; q.push_back(s as u32); } } while let Some(s) = q.pop_front() { for i in 0..k { let t = p.turn(s, i); if far[t as usize] == u32::MAX { far[t as usize] = far[s as usize] + 1; q.push_back(t); } } }
        let at: Vec<u32> = (0..1u32 << k).filter(|s| far[*s as usize] == want).collect(); if at.is_empty() { continue; } p.start = *g.pick(&at);
        let mut s = p.start; while far[s as usize] > 0 { let i = (0..k).min_by_key(|i| far[p.turn(s, *i) as usize]).unwrap(); p.sol.push(i); s = p.turn(s, i); }
        p.score = 6. - (count as f32 / (1u32 << k) as f32 * 64.).min(6.) + p.lamps.len() as f32 + p.link.iter().filter(|l| !l.is_empty()).count() as f32 * 0.5 + path.len() as f32 * 0.15;
        if best.as_ref().map_or(true, |b| p.score > b.score) { best = Some(p); }
    }
    best.unwrap()
}

/// Bells to be struck in the order of a tune. A wrong one, and it begins again.
#[derive(Clone, Debug)]
pub struct Bells { pub n: usize, pub tune: Vec<u8> }
impl Works for Bells {
    fn start(&self) -> Vec<u8> { vec![0] } fn knobs(&self) -> usize { self.n } fn done(&self, s: &[u8]) -> bool { s[0] as usize == self.tune.len() }
    fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>> { Some(vec![if self.tune[s[0] as usize] as usize == i { s[0] + 1 } else { (self.tune[0] as usize == i) as u8 }]) }
}
pub fn bells(g: &mut Rng, level: usize) -> (Bells, Proof) {
    let (n, long) = (3 + g.n(1 + level.min(2)), 3 + level.min(3)); // no bell twice running, and enough different ones that the tune is worth reading
    best(12, long, || { let mut tune = vec![g.n(n) as u8]; while tune.len() < long { let k = g.n(n) as u8; if k != tune[tune.len() - 1] { tune.push(k); } } Bells { n, tune } }, |b, _| (0..b.n as u8).filter(|k| b.tune.contains(k)).count() as f32)
}

/// Wheels free of one another, each to be set to a number that is shown somewhere about the place.
#[derive(Clone, Debug)]
pub struct Tally { pub m: u8, pub want: Vec<u8>, pub start: Vec<u8> }
impl Works for Tally {
    fn start(&self) -> Vec<u8> { self.start.clone() } fn knobs(&self) -> usize { self.want.len() } fn done(&self, s: &[u8]) -> bool { s == self.want }
    fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>> { let mut s = s.to_vec(); s[i] = (s[i] + 1) % self.m; Some(s) }
}
pub fn tally(g: &mut Rng, level: usize) -> (Tally, Proof) {
    let n = 2 + level.min(3).div_ceil(2); best(6, 3, || Tally { m: 6, want: (0..n).map(|_| 1 + g.n(5) as u8).collect(), start: vec![0; n] }, |t, _| (1..6).filter(|k| t.want.contains(k)).count() as f32)
}

/// Stones to lay in one pan of a balance, or lift out again, until it hangs level against what is in the other.
#[derive(Clone, Debug)]
pub struct Scales { pub w: Vec<u8>, pub other: u8, pub start: Vec<u8> }
impl Works for Scales {
    fn start(&self) -> Vec<u8> { self.start.clone() } fn knobs(&self) -> usize { self.w.len() } fn done(&self, s: &[u8]) -> bool { s.iter().zip(&self.w).map(|(s, w)| s * w).sum::<u8>() == self.other }
    fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>> { let mut s = s.to_vec(); s[i] ^= 1; Some(s) }
}
pub fn scales(g: &mut Rng, level: usize) -> (Scales, Proof) {
    let n = 4 + level.min(3).div_ceil(2);
    let (mut s, _) = best(40, 2, || { let w: Vec<u8> = (0..n).map(|_| 1 + g.n(9) as u8).collect(); let other = (0..n).map(|i| if g.yes(0.5) { w[i] } else { 0 }).sum(); Scales { start: vec![0; n], w, other } }, |s, p| { let ways = (0..1u32 << n).filter(|k| s.done(&(0..n).map(|i| (k >> i & 1) as u8).collect::<Vec<_>>())).count(); p.moves.len() as f32 - ways as f32 * 1.5 + (1..10).filter(|k| s.w.contains(k)).count() as f32 });
    // some of what will not be wanted lies in the pan already
    let good = prove(&s).unwrap().moves; for i in 0..n { if !good.contains(&i) && g.yes(0.5) { s.start[i] = 1; } } if s.done(&s.start) { s.start = vec![0; n]; } let p = prove(&s).unwrap(); (s, p)
}

/// Water let down from gate to gate, each sending it left or right. `ends` says which place along the bottom each last run comes out at.
#[derive(Clone, Debug)]
pub struct Flow { pub deep: usize, pub goal: usize, pub ends: Vec<usize>, pub start: Vec<u8> }
impl Flow { pub fn end(&self, s: &[u8]) -> usize { let (mut g, mut k) = (0, 0); for _ in 0..self.deep { k = k * 2 + s[g] as usize; g = g * 2 + 1 + s[g] as usize; } k } }
impl Works for Flow {
    fn start(&self) -> Vec<u8> { self.start.clone() } fn knobs(&self) -> usize { (1 << self.deep) - 1 } fn done(&self, s: &[u8]) -> bool { self.end(s) == self.goal }
    fn work(&self, s: &[u8], i: usize) -> Option<Vec<u8>> { let mut s = s.to_vec(); s[i] ^= 1; Some(s) }
}
pub fn flow(g: &mut Rng, deep: usize) -> (Flow, Proof) {
    let n = 1usize << deep; best(8, 1, || { let mut ends: Vec<usize> = (0..n).collect(); g.shuffle(&mut ends); Flow { deep, goal: g.n(n), ends, start: (0..n - 1).map(|_| g.n(2) as u8).collect() } }, |_, p| p.moves.len() as f32)
}

/// Where the sun stands at a part of the day from 0 to 0.66, as `light_` in site/game.js has it: along x, up, along z.
pub fn sun(day: f32) -> [f32; 3] { let a = day / 0.66 * std::f32::consts::PI; let v = [a.cos(), 0.9 * a.sin(), 0.45]; let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt(); v.map(|x| x / l) }
/// A pillar so high, and a stone its shadow must touch the middle of.
#[derive(Clone, Debug)]
pub struct Shade { pub tall: f32, pub spot: [f32; 2], pub wide: f32 }
impl Shade {
    /// Where the end of the shadow lies, from the pillar's foot.
    pub fn tip(&self, day: f32) -> [f32; 2] { let s = sun(day); [-s[0] / s[1] * self.tall, -s[2] / s[1] * self.tall] }
    pub fn done(&self, day: f32) -> bool { if !(0.02..0.64).contains(&day) { return false; } let t = self.tip(day); (t[0] - self.spot[0]).hypot(t[1] - self.spot[1]) < self.wide }
    /// How much of a day it is so.
    pub fn open(&self) -> f32 { (0..1000).filter(|k| self.done(*k as f32 / 1000.)).count() as f32 / 1000. }
}
/// `most` is how far from the pillar there is room for the stone.
pub fn shade(g: &mut Rng, tall: f32, most: f32) -> Shade {
    loop { let mut s = Shade { tall, spot: [0.; 2], wide: 0.45 }; s.spot = s.tip(g.r(0.08, 0.58)); if s.spot[0].abs().max(s.spot[1].abs()) < most && s.open() > 0.012 { return s; } }
}
