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
    pub fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16_777_216.0 }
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
    let g = |i: i32, j: i32, du: f32, dv: f32| -> f32 {
        let h = hash(seed, ix.wrapping_add(i), iy.wrapping_add(j), 7);
        const D: f32 = 0.707;
        match h & 7 {
            0 => du, 1 => -du, 2 => dv, 3 => -dv,
            4 => D * (du + dv), 5 => D * (du - dv), 6 => D * (dv - du), _ => -D * (du + dv),
        }
    };
    let s = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (su, sv) = (s(u), s(v));
    let a = mix(g(0, 0, u, v), g(1, 0, u - 1.0, v), su);
    let b = mix(g(0, 1, u, v - 1.0), g(1, 1, u - 1.0, v - 1.0), su);
    mix(a, b, sv) * 1.5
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
