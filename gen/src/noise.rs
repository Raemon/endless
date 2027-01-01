//! Hashing, a tiny random generator and gradient noise. All generation is a pure function of the seed.

pub fn hash(seed: u32, x: i32, y: i32, salt: u32) -> u32 {
    let mut h = seed ^ salt.wrapping_mul(0x9E37_79B9);
    for v in [x as u32, y as u32] {
        h ^= v.wrapping_mul(0xCC9E_2D51).rotate_left(15).wrapping_mul(0x1B87_3593);
        h = h.rotate_left(13).wrapping_mul(5).wrapping_add(0xE654_6B64);
    }
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    h = h.wrapping_mul(0xC2B2_AE35);
    h ^ (h >> 16)
}

/// 0..1, the same every time for the same seed, place and salt.
pub fn chance(seed: u32, x: i32, y: i32, salt: u32) -> f32 { unit(hash(seed, x, y, salt)) }
/// A hash as a number from 0 up to 1.
pub fn unit(h: u32) -> f32 { (h >> 8) as f32 / 16_777_216. }
/// A number for a name, to seed what is asked for by name.
pub fn named(s: &str) -> u32 { s.bytes().fold(0x811C_9DC5, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193)) }

/// A map by places on a grid. Its hashing is quick, which matters, since the land is asked for a million times over, and needs no more than to spread them.
pub type Map<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<Quick>>;
#[derive(Default)]
pub struct Quick(u64);
impl std::hash::Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) { for b in bytes { self.write_u64(*b as u64); } }
    fn write_i32(&mut self, v: i32) { self.write_u64(v as u32 as u64); }
    fn write_u64(&mut self, v: u64) { self.0 = (self.0.rotate_left(5) ^ v).wrapping_mul(0x517C_C1B7_2722_0A95); }
    fn finish(&self) -> u64 { self.0 ^ self.0 >> 32 }
}

/// How long the long side of a right-angled triangle is. For such numbers as there are here it is as good as `f64::hypot`, which WebAssembly has to work out with multiplications of 128 bits.
pub fn apart(a: f64, b: f64) -> f64 { (a * a + b * b).sqrt() }
/// The sine and the cosine of an angle of a few turns, both at once.
pub fn sin_cos(a: f32) -> (f32, f32) {
    let a = a as f64; let turns = (a * std::f64::consts::FRAC_2_PI).round_ties_even(); let r = a - turns * std::f64::consts::FRAC_PI_2; let q = r * r;
    let s = (r + r * q * (-0.16666666641626524 + q * (0.008333329385889463 + q * (-0.00019839334836096632 + q * 0.0000027183114939898219)))) as f32;
    let c = (1. + q * (-0.499999997251031 + q * (0.04166662332373906 + q * (-0.001388676377460993 + q * 0.00002439044879627741)))) as f32;
    match turns as i32 & 3 { 0 => (s, c), 1 => (c, -s), 2 => (-s, -c), _ => (-c, s) }
}

#[derive(Clone, Default)]
pub struct Rng(u64);
impl Rng {
    pub fn new(s: u32) -> Self { Rng((s as u64) << 17 ^ 0x9E37_79B9_7F4A_7C15) }
    pub fn u(&mut self) -> u32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) as u32
    }
    /// 0..1
    pub fn f(&mut self) -> f32 { unit(self.u()) }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn n(&mut self, n: usize) -> usize { (self.u() as u64 * n as u64 >> 32) as usize }
    pub fn yes(&mut self, p: f32) -> bool { self.f() < p }
    pub fn pick<'a, T>(&mut self, a: &'a [T]) -> &'a T { &a[self.n(a.len())] }
    pub fn shuffle<T>(&mut self, a: &mut [T]) { for i in (1..a.len()).rev() { a.swap(i, self.n(i + 1)); } }
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

/// Gradient noise, roughly -1..1.
pub fn noise(seed: u32, x: f64, y: f64) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i64 as i32, fy as i64 as i32);
    let (u, v) = ((x - fx) as f32, (y - fy) as f32);
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    // one of eight ways to slope, looked up and not chosen: no processor can guess which it will be
    const WAYS: [[f32; 3]; 8] = [[1., 0., 1.], [-1., 0., 1.], [0., 1., 1.], [0., -1., 1.], [1., 1., 0.707], [1., -1., 0.707], [-1., 1., 0.707], [-1., -1., 0.707]];
    let g = |i: i32, j: i32, du: f32, dv: f32| -> f32 { let [a, b, k] = WAYS[(hash(seed, ix.wrapping_add(i), iy.wrapping_add(j), 7) & 7) as usize]; k * (a * du + b * dv) };
    let (su, sv) = (s(u), s(v));
    mix(mix(g(0, 0, u, v), g(1, 0, u - 1.0, v), su), mix(g(0, 1, u, v - 1.0), g(1, 1, u - 1.0, v - 1.0), su), sv) * 1.5
}
/// The same in three dimensions, quicker and a little coarser in its choice of directions.
pub fn noise3(seed: u32, x: f64, y: f64, z: f64) -> f32 {
    let (fx, fy, fz) = (x.floor(), y.floor(), z.floor()); let (u, v, w) = ((x - fx) as f32, (y - fy) as f32, (z - fz) as f32);
    let i = [fx as i64 as u32, fy as i64 as u32, fz as i64 as u32]; let s = |t: f32| t * t * (3. - 2. * t); let (su, sv, sw) = (s(u), s(v), s(w));
    let g = |a: u32, b: u32, c: u32| { let mut h = seed ^ i[0].wrapping_add(a).wrapping_mul(0x8DA6_B343) ^ i[1].wrapping_add(b).wrapping_mul(0xD816_3841) ^ i[2].wrapping_add(c).wrapping_mul(0xCB1A_B31F); h = (h ^ (h >> 15)).wrapping_mul(0x85EB_CA6B); h ^= h >> 13; h = h.wrapping_mul(0xC2B2_AE35);
        let (p, q, r) = (u - a as f32, v - b as f32, w - c as f32); let k = |n: u32| (h >> n & 1023) as f32 / 511.5 - 1.; k(0) * p + k(10) * q + k(20) * r };
    let l = |b: u32, c: u32| mix(g(0, b, c), g(1, b, c), su); mix(mix(l(0, 0), l(1, 0), sv), mix(l(0, 1), l(1, 1), sv), sw) * 1.6
}
pub fn fbm(seed: u32, x: f64, y: f64, oct: u32) -> f32 {
    let (mut a, mut f, mut s) = (0.5, 1.0, 0.0);
    for i in 0..oct {
        s += a * noise(seed.wrapping_add(i * 131), x * f, y * f);
        a *= 0.5;
        f *= 2.03;
    }
    s
}
