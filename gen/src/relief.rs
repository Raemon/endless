//! A mountain worn down to its shape: land is pushed up while rivers cut into it, over and over, until ridges, spurs, valleys and corries are where water has left them.
//! And how hard beds of rock stand out of a hillside as cliffs, with slopes between them that can be walked.
use crate::noise::*;

/// Heights at the corners of a grid, `n` to a side, `cell` metres apart, about a middle.
pub struct Relief { pub n: usize, pub cell: f32, pub middle: [f32; 2], pub h: Vec<f32> }

const SIDES: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

impl Relief {
    /// An island whose land, `inland` from 0 at its shore to 1, is worn until it is done, and then made so `tall`. Below 0 it is sea bed, `sea_bed` metres deep per unit.
    /// Its highest place is put in the middle.
    pub fn worn(seed: u32, wide: f32, tall: f32, sea_bed: f32, inland: impl Fn(f32, f32) -> f32) -> Relief {
        let coarse = Relief::level(97, wide).fill(|x, z| { let i = inland(x, z); if i > 0. { i * tall * 0.2 + 6. * unit(hash(seed, x as i32, z as i32, 710)) } else { i * sea_bed } });
        let mid = coarse.wear(seed, 60, tall, &inland).finer();
        let mut r = mid.wear(seed, 14, tall, &inland).finer().wear(seed, 5, tall, &inland);
        r.settle();
        let top = r.h.iter().copied().fold(0f32, f32::max);
        for h in &mut r.h { if *h > 0. { *h *= tall / top; } }
        let k = r.h.iter().position(|h| *h == tall).unwrap_or(r.h.len() / 2);
        r.middle = r.place(k);
        r
    }

    fn level(n: usize, wide: f32) -> Relief { Relief { n, cell: wide / (n - 1) as f32, middle: [0.; 2], h: vec![0.; n * n] } }
    fn fill(mut self, f: impl Fn(f32, f32) -> f32) -> Relief { for k in 0..self.h.len() { let [x, z] = self.place(k); self.h[k] = f(x, z); } self }
    /// Where a corner is, before the middle was moved.
    fn place(&self, k: usize) -> [f32; 2] { let half = (self.n - 1) as f32 / 2.; [((k / self.n) as f32 - half) * self.cell, ((k % self.n) as f32 - half) * self.cell] }
    fn beside(&self, k: usize, (a, b): (i32, i32)) -> Option<usize> { let (i, j) = ((k / self.n) as i32 + a, (k % self.n) as i32 + b); let n = self.n as i32; (i >= 0 && j >= 0 && i < n && j < n).then(|| (i * n + j) as usize) }

    /// The same land with a corner more between every two, a little uneven.
    fn finer(&self) -> Relief {
        let mut r = Relief::level(self.n * 2 - 1, self.cell * (self.n - 1) as f32);
        for k in 0..r.h.len() { let [x, z] = r.place(k); r.h[k] = self.at(x, z).0; }
        r
    }

    /// So many ages of land rising and rivers cutting down. Each age every spot drains to its lowest neighbour, and is worn toward it the faster the more land drains through it (Braun and Willett's way, which holds for any length of age).
    fn wear(mut self, seed: u32, ages: usize, tall: f32, inland: &impl Fn(f32, f32) -> f32) -> Relief {
        let all = self.h.len();
        let mut order: Vec<u32> = Vec::with_capacity(all);
        let land: Vec<[f32; 3]> = (0..all).map(|k| {
            let [x, z] = self.place(k); let (i, px, pz) = (inland(x, z), x as f64, z as f64);
            let hard = noise(seed ^ 711, px / 420., pz / 420.) + 0.5 * noise(seed ^ 712, px / 130., pz / 130.);
            let rises = if i > 0. { tall * 0.05 * smooth(0., 0.75, i) * (1. + 0.45 * noise(seed ^ 713, px / 520., pz / 520.)) + 0.15 } else { 0. };
            [rises, 0.05 * (1. - 0.55 * hard).clamp(0.3, 1.8), 0.7 + 0.85 * smooth(-0.05, 0.6, hard)] // how fast it rises, how fast it wears, and how steep it can stand
        }).collect();
        let area = (self.cell * self.cell) as f64;
        for age in 0..ages {
            let to: Vec<u32> = (0..all).map(|k| {
                if land[k][0] == 0. { return k as u32; }
                let (mut best, mut at) = (0., k);
                for (d, side) in SIDES.iter().enumerate() { if let Some(q) = self.beside(k, *side) {
                    let far = if d < 4 { 1. } else { 1.414 }; // no two ages quite agree which way is down, or rivers would keep to the grid
                    let fall = (self.h[k] - self.h[q]) / far * (0.8 + 0.4 * unit(hash(seed, k as i32, (age * 8 + d) as i32, 714)));
                    if fall > best { best = fall; at = q; }
                } }
                at as u32
            }).collect();
            // from the river mouths up: each spot after the one it drains to
            let mut from = vec![0u32; all + 1];
            for (k, t) in to.iter().enumerate() { if *t as usize != k { from[*t as usize + 1] += 1; } }
            for k in 0..all { from[k + 1] += from[k]; }
            let mut givers = vec![0u32; from[all] as usize]; let mut next = from.clone();
            for (k, t) in to.iter().enumerate() { let t = *t as usize; if t != k { givers[next[t] as usize] = k as u32; next[t] += 1; } }
            order.clear(); order.extend((0..all as u32).filter(|k| to[*k as usize] == *k));
            let mut at = 0; while at < order.len() { let k = order[at] as usize; order.extend_from_slice(&givers[from[k] as usize..from[k + 1] as usize]); at += 1; }

            let mut drains = vec![area; all];
            for k in order.iter().rev() { let (k, t) = (*k as usize, to[*k as usize] as usize); if t != k { drains[t] += drains[k]; } }
            for k in &order {
                let k = *k as usize; let t = to[k] as usize; let [rises, wears, stands] = land[k];
                if rises == 0. { continue; }
                self.h[k] += rises;
                if t == k { continue; }
                let far = self.cell * if k.abs_diff(t) == 1 || k.abs_diff(t) == self.n { 1. } else { 1.414 };
                let cut = wears * (drains[k] as f32).sqrt() / far;
                self.h[k] = ((self.h[k] + cut * self.h[t].max(0.)) / (1. + cut)).min(self.h[t].max(0.) + stands * far);
            }
        }
        self
    }

    /// Takes off what is only the grid's.
    fn settle(&mut self) {
        let was = self.h.clone();
        for k in 0..was.len() { let near: Vec<f32> = SIDES[..4].iter().filter_map(|s| self.beside(k, *s)).map(|q| was[q]).collect(); self.h[k] = 0.5 * was[k] + 0.5 * near.iter().sum::<f32>() / near.len() as f32; }
    }

    /// How high it is at a spot, and how fast it rises along x and along z: smooth through all the corners' neighbourhoods.
    pub fn at(&self, x: f32, z: f32) -> (f32, [f32; 2]) {
        let half = (self.n - 1) as f32 / 2.;
        let q = |v: f32, m: f32| ((v + m) / self.cell + half).clamp(1., self.n as f32 - 2.001);
        let (u, v) = (q(x, self.middle[0]), q(z, self.middle[1]));
        let (i, j) = (u as usize, v as usize);
        let weigh = |t: f32| { let s = 1. - t; ([s * s * s / 6., (3. * t * t * t - 6. * t * t + 4.) / 6., (3. * s * s * s - 6. * s * s + 4.) / 6., t * t * t / 6.], [-s * s / 2., (3. * t * t - 4. * t) / 2., (4. * s - 3. * s * s) / 2., t * t / 2.]) };
        let ((a, da), (b, db)) = (weigh(u.fract()), weigh(v.fract()));
        let (mut h, mut gx, mut gz) = (0., 0., 0.);
        for p in 0..4 { for r in 0..4 { let c = self.h[(i + p - 1) * self.n + j + r - 1]; h += a[p] * b[r] * c; gx += da[p] * b[r] * c; gz += a[p] * db[r] * c; } }
        (h, [gx / self.cell, gz / self.cell])
    }
}

/// How thick beds are, more or less: so much at the level of the sea, and so much more for every metre over it.
#[derive(Clone, Copy)]
pub struct Thick { pub at_sea: f32, pub more: f32 }
impl Thick {
    /// How many beds lie under a height. Beds must be counted up from below: a height over the thickness there would hardly rise at all where they thicken fast, and their walls would be ramps.
    fn beds(self, y: f32) -> f32 { if self.more == 0. { y / self.at_sea } else { (1. + self.more * y / self.at_sea).max(0.05).ln() / self.more } }
    fn height(self, beds: f32) -> f32 { if self.more == 0. { beds * self.at_sea } else { ((beds * self.more).exp() - 1.) * self.at_sea / self.more } }
}
/// Where a height is among beds of rock, no two alike: the bed's number, how far up it from 0 to 1, and how thick it is.
fn bed(seed: u32, y: f32, thick: Thick) -> (i32, f32, f32) {
    let start = |i: i32| i as f32 + 0.55 * unit(hash(seed, i, 0, 715));
    let t = thick.beds(y); let mut number = t.floor() as i32; if t < start(number) { number -= 1; }
    let (a, b) = (thick.height(start(number)), thick.height(start(number + 1)));
    (number, ((y - a) / (b - a)).clamp(0., 1.), b - a)
}

/// How much a wall of rock rises a metre, and one right round a mountain.
const WALL: f32 = 5.;
const GREAT_WALL: f32 = 12.;

/// Parts a hillside that rises `steep` a metre into beds: each a slope that rises no more than `easy`, and then a wall. Beds are more or less `hard`, and a soft one makes little of a wall or none.
/// How much higher or lower a spot ends, and how much of a wall it is in, 0 to 1.
fn part(seed: u32, y: f32, thick: Thick, steep: f32, easy: f32, wall: f32, hard: impl Fn(i32) -> f32) -> (f32, f32) {
    let (number, up, thick) = bed(seed, y, thick);
    let steep = steep.max(0.05);
    let (ease, wall) = ((easy / steep).min(0.7), (wall / steep).max(1.3));
    let slope = (wall - 1.) / (wall - ease);
    let stands = if up < slope { up * ease } else { slope * ease + (up - slope) * wall };
    let hard = hard(number).clamp(0., 1.);
    ((stands - up) * thick * hard, smooth(slope - 0.12, slope, up).max(smooth(0.06, 0., up)) * hard)
}

/// What a hillside is made of. Lengths in metres.
#[derive(Clone, Copy)]
pub struct Build { /** of the beds that make cliffs */ pub cliff: Thick, /** how readily it breaks at all, 0 to 1 */ pub rocky: f32,
    /** One bed in so many is harder than all the rest, and makes a cliff right round a mountain; none if 0. */ pub great: i32 }

/// A hillside as weather leaves it, where it was `h` high and rose so much a metre along x and z. Here a few hard beds stand out as long cliffs, with slopes between them that can be walked;
/// there it is broken into crags, to be scrambled over or walked between; and elsewhere it is a plain slope, as steep as it was.
pub fn weathered(seed: u32, x: f64, z: f64, h: f32, [gx, gz]: [f32; 2], b: Build) -> f32 {
    if b.rocky <= 0. { return h; }
    let steep = gx.hypot(gz);
    if b.great == 0 && steep <= 0.25 { return h; } // too gentle for any bed to show
    let n = |salt: u32, far: f64| noise(seed ^ salt, x / far, z / far);

    // beds tilt, and rise and dip along the hill; and their edge goes in and out
    let askew = |x: f64, z: f64| {
        let n = |salt: u32, far: f64| noise(seed ^ salt, x / far, z / far);
        let ridge = |salt: u32, far: f64| 1. - 2. * n(salt, far).abs(); // sharp on one side, round on the other: buttresses, and the bays between them
        34. * n(716, 700.) + 8. * n(717, 190.) + steep.min(1.2) * (7. * ridge(718, 85.) + 3. * ridge(728, 31.))
    };
    let aside = askew(x, z); let y = h + aside;
    const E: f64 = 1.5; let (now, ..) = bed(seed ^ 722, y, b.cliff);
    let is_great = |bed: i32| b.great > 0 && bed.rem_euclid(b.great) == 0;
    let cliffs = if is_great(now) { 1. } else { smooth(0.25, 0.45, steep) } * b.rocky; if cliffs == 0. { return h; }
    let across = (gx + (askew(x + E, z) - aside) / E as f32).hypot(gz + (askew(x, z + E) - aside) / E as f32); // how fast one goes from bed to bed
    let kind = n(719, 330.) + 0.4 * n(720, 110.);
    let easy = 0.5 + 0.16 * n(721, 85.);
    // a bed is hard for some way along the hill, and then gives out; and more of them are where a hill is steep
    let hard = |bed: i32| {
        if is_great(bed) { return 1.; }
        let along = noise(seed ^ 729, x / 270. + bed as f64 * 17.3, z / 270. - bed as f64 * 9.1);
        smooth(-0.1, 0.16, along + 0.5 * kind + 0.55 * (steep - 0.75).clamp(-0.4, 0.6) + 0.28 * (unit(hash(seed, bed, 0, 730)) - 0.5))
    };
    let (cliff, in_wall) = part(seed ^ 722, y, b.cliff, across, easy, if is_great(now) { GREAT_WALL } else { WALL }, hard);

    let left = mix(steep, steep.min(easy), in_wall.max(0.4) * cliffs);
    let bare = smooth(0.34, 0.6, left) * (1. - in_wall * cliffs); if bare == 0. { return h + cliff * cliffs; }
    // crags come in crowds, each with ground about it
    let crowd = smooth(0.05, -0.25, kind + 0.3 * n(723, 60.)).max(smooth(0.8, 1.1, steep));
    let crag = smooth(-0.12, 0.2, n(724, 26.) + 0.5 * n(731, 11.) + 0.25 * (crowd - 0.5));
    let steps = crowd * crag * smooth(0.34, 0.6, left) * (1. - in_wall * cliffs) * b.rocky; if steps == 0. { return h + cliff * cliffs; }
    let (step, _) = part(seed ^ 725, y + 5. * n(726, 23.) + 2. * n(732, 9.), Thick { at_sea: 7.5, more: 0. }, left, 0.3, WALL, |bed| 0.5 + unit(hash(seed, bed, 0, 733)));
    h + cliff * cliffs + step * steps
}
