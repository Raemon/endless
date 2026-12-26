//! Makes puzzles that are proved solvable. Each is the best of many tries.
//! `site/puzzles.js` acts out the same rules, so change both together.
use crate::noise::Rng;
use std::collections::VecDeque;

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
