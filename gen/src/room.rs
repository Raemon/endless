//! The ground of a room or a square, and finding places on it for things while leaving every way through it open.
use crate::grow::Space;
use crate::noise::Rng;
use std::collections::VecDeque;

pub type Rect = [f32; 4];
pub type Spot = [f32; 2];
/// Half as wide as somebody walking, and a little over.
const BODY: f32 = 0.35;

pub fn centre(r: &Rect) -> Spot { [(r[0] + r[2]) / 2., (r[1] + r[3]) / 2.] }
/// A rectangle in `a` by `c` equal pieces, each short of the next by `gap`.
pub fn grid(r: &Rect, (a, c): (usize, usize), gap: f32) -> Vec<Rect> { let (w, d) = ((r[2] - r[0]) / a as f32, (r[3] - r[1]) / c as f32); (0..a * c).map(|k| { let (i, j) = ((k % a) as f32, (k / a) as f32); [r[0] + i * w, r[1] + j * d, r[0] + (i + 1.) * w - gap, r[1] + (j + 1.) * d - gap] }).collect() }
pub fn meets(a: &Rect, b: &Rect, gap: f32) -> bool { a[0] < b[2] + gap && a[2] > b[0] - gap && a[1] < b[3] + gap && a[3] > b[1] - gap }
/// What is left of some rectangles when another is cut out.
pub fn cut(all: Vec<Rect>, hole: &Rect) -> Vec<Rect> {
    let mut v = vec![];
    for r in all {
        if !meets(&r, hole, 0.) { v.push(r); continue; }
        let (a, b) = (r[1].max(hole[1]), r[3].min(hole[3]));
        for q in [[r[0], r[1], r[2], a], [r[0], b, r[2], r[3]], [r[0], a, hole[0], b], [hole[2], a, r[2], b]] { if q[2] - q[0] > 0.02 && q[3] - q[1] > 0.02 { v.push(q); } }
    }
    v
}

pub struct Ground { r: Rect, y: f32, front: usize, step: f32, nx: usize, nz: usize, shut: Vec<bool>, pub taken: Vec<Rect>, /** kept open, though nothing stands there */ pub open: Vec<Rect>, /** what must stay within reach of each other */ pub ways: Vec<Spot>, /** windows: where, and how high their sills */ pub sills: Vec<(Rect, f32)> }

impl Ground {
    pub fn new(r: Rect, y: f32, front: usize, step: f32) -> Ground {
        let (nx, nz) = (((r[2] - r[0]) / step).ceil().max(1.) as usize, ((r[3] - r[1]) / step).ceil().max(1.) as usize);
        let mut g = Ground { r, y, front, step, nx, nz, shut: vec![false; nx * nz], taken: vec![], open: vec![], ways: vec![], sills: vec![] };
        for k in 0..nx * nz { let p = g.spot(k); g.shut[k] = p[0] < r[0] + BODY || p[0] > r[2] - BODY || p[1] < r[1] + BODY || p[1] > r[3] - BODY; }
        g
    }
    pub fn holds(&self, r: &Rect) -> bool { r[0] > self.r[0] - 0.01 && r[1] > self.r[1] - 0.01 && r[2] < self.r[2] + 0.01 && r[3] < self.r[3] + 0.01 }
    fn spot(&self, k: usize) -> Spot { [self.r[0] + (k % self.nx) as f32 * self.step + self.step / 2., self.r[1] + (k / self.nx) as f32 * self.step + self.step / 2.] }
    fn cell(&self, p: Spot) -> usize { let f = |v: f32, n: usize| (v / self.step).clamp(0., n as f32 - 0.5) as usize; f(p[1] - self.r[1], self.nz) * self.nx + f(p[0] - self.r[0], self.nx) }
    /// Stands something here.
    pub fn take(&mut self, r: Rect) {
        let cells = |lo: f32, hi: f32, from: f32, n: usize| { let f = |v: f32| ((v - from) / self.step).clamp(0., n as f32) as usize; f(lo - BODY)..(f(hi + BODY) + 1).min(n) };
        let (xs, zs) = (cells(r[0], r[2], self.r[0], self.nx), cells(r[1], r[3], self.r[1], self.nz)); self.taken.push(r);
        for z in zs { for x in xs.clone() { let k = z * self.nx + x; let p = self.spot(k); if p[0] > r[0] - BODY && p[0] < r[2] + BODY && p[1] > r[1] - BODY && p[1] < r[3] + BODY { self.shut[k] = true; } } }
    }
    /// The nearest open cell.
    fn near(&self, p: Spot) -> Option<usize> { let c = self.cell(p); if !self.shut[c] { return Some(c); } (0..self.shut.len()).filter(|k| !self.shut[*k]).map(|k| { let q = self.spot(k); ((q[0] - p[0]).hypot(q[1] - p[1]), k) }).filter(|q| q.0 < 0.75).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1) }
    fn flood(&self, from: usize) -> Vec<u32> {
        let mut back = vec![u32::MAX; self.shut.len()]; back[from] = from as u32; let mut q = VecDeque::from([from]);
        while let Some(k) = q.pop_front() { let (x, z) = (k % self.nx, k / self.nx); for (ok, n) in [(x > 0, k.wrapping_sub(1)), (x + 1 < self.nx, k + 1), (z > 0, k.wrapping_sub(self.nx)), (z + 1 < self.nz, k + self.nx)] { if ok && !self.shut[n] && back[n] == u32::MAX { back[n] = k as u32; q.push_back(n); } } }
        back
    }
    pub fn is_open(&self) -> bool {
        let Some(first) = self.ways.first() else { return true }; let Some(a) = self.near(*first) else { return false }; let back = self.flood(a);
        self.ways.iter().all(|w| self.near(*w).map_or(false, |k| back[k] != u32::MAX))
    }
    /// The way from one spot to another round what stands between, as few straight lines as will do.
    pub fn path(&self, a: Spot, b: Spot) -> Option<Vec<Spot>> {
        let (i, j) = (self.near(a)?, self.near(b)?); let back = self.flood(j); if back[i] == u32::MAX { return None; }
        let mut all = vec![i]; while *all.last().unwrap() != j { all.push(back[*all.last().unwrap()] as usize); }
        let mut all: Vec<Spot> = all.into_iter().map(|k| self.spot(k)).collect(); all.insert(0, a); all.push(b);
        let mut v = vec![a]; let mut at = 0;
        while at < all.len() - 1 { let mut to = all.len() - 1; while to > at + 1 && !self.straight(all[at], all[to]) { to -= 1; } v.push(all[to]); at = to; }
        Some(v)
    }
    /// Whether a body can go from one spot straight to another.
    fn straight(&self, p: Spot, q: Spot) -> bool {
        let far = |s: Spot, t: &Rect| (t[0] - s[0]).max(s[0] - t[2]).max(t[1] - s[1]).max(s[1] - t[3]);
        let n = ((p[0] - q[0]).hypot(p[1] - q[1]) / 0.06).ceil().max(1.) as usize; let way = |i: usize| { let t = i as f32 / n as f32; [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t] };
        // it keeps clear of things, but never by more than it does where it starts and stops
        self.taken.iter().all(|t| { let least = far(p, t).min(far(q, t)).min(0.31) - 0.01; (0..=n).all(|i| far(way(i), t) >= least) })
    }

    /// A place for something so wide, high and deep, and takes it.
    pub fn find(&mut self, how: &str, [w, h, d]: [f32; 3], g: &mut Rng) -> Option<Space> {
        let whole = Space::over(self.r, self.y, h, self.front);
        for _ in 0..if how == "anywhere" { 14 } else { 10 } {
            let s = match how {
                // its back to a wall, looking into the room
                "by_wall" | "in_corner" => { let k = g.n(4); let q = (self.front + k) % 4; let s = Space::over(self.r, self.y, h, q); if s.w < w + 0.02 || s.d < d { continue; } let x = if how == "in_corner" { if g.yes(0.5) { 0.01 } else { s.w - w - 0.01 } } else { g.r(0., s.w - w) }; s.part(x, 0., 0.01, w, h, d) }
                "in_middle" => { if whole.w < w || whole.d < d { return None; } let j = g.r(-0.15, 0.15); whole.part((whole.w - w) / 2. + j * (whole.w - w), 0., (whole.d - d) / 2. - j * (whole.d - d), w, h, d) }
                _ => { let s = Space::over(self.r, self.y, h, g.n(4)); if s.w < w || s.d < d { continue; } s.part(g.r(0., s.w - w), 0., g.r(0., s.d - d), w, h, d) }
            };
            let r = s.rect();
            if self.taken.iter().any(|t| meets(&r, t, -0.01)) || self.open.iter().any(|t| meets(&r, t, -0.01)) || self.sills.iter().any(|(t, y)| h > *y && meets(&r, t, 0.)) { continue; }
            let before = self.shut.clone(); self.take(r);
            if self.is_open() { return Some(s); }
            self.shut = before; self.taken.pop();
        }
        None
    }
}
