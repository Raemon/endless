//! Tileable close-up materials: normal in r and g, height in b, brightness in a. One 512 square per layer.
use crate::noise::hash;
pub const N: usize = 512;
/// ground, soil and pebbles, rock, sand, snow, bark, leaf litter, masonry, the grain of a rock face
pub const LAYERS: usize = 9;

thread_local! { /** Which way each of the 1024 slopes goes that a corner can have: worked out once, since every texel asks for dozens. */ static SLOPES: Box<[[f32; 2]; 1024]> = Box::new(std::array::from_fn(|h| { let t = h as f32 * 0.006136; [t.cos(), t.sin()] })); }
fn pn(s: u32, x: f32, y: f32, p: i32) -> f32 { SLOPES.with(|slopes| sloping(slopes, s, x, y, p)) }
fn sloping(slopes: &[[f32; 2]; 1024], s: u32, x: f32, y: f32, p: i32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor()); let (u, v) = (x - fx, y - fy); let (ix, iy) = (fx as i32, fy as i32);
    let (across, up) = ([ix.rem_euclid(p), (ix + 1).rem_euclid(p)], [iy.rem_euclid(p), (iy + 1).rem_euclid(p)]);
    let g = |i: usize, j: usize, a: f32, b: f32| { let [c, d] = slopes[(hash(s, across[i], up[j], 9) & 1023) as usize]; c * a + d * b };
    let q = |t: f32| t * t * t * (t * (t * 6. - 15.) + 10.); let (a, b) = (q(u), q(v));
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    l(l(g(0, 0, u, v), g(1, 0, u - 1., v), a), l(g(0, 1, u, v - 1.), g(1, 1, u - 1., v - 1.), a), b) * 1.5
}
fn fb(s: u32, x: f32, y: f32, p: i32, o: u32) -> f32 { let (mut a, mut r, mut f) = (0.5, 0., 1); for i in 0..o { r += a * pn(s + i, x * f as f32, y * f as f32, p * f); a *= 0.55; f *= 2; } r }
/// Nearest and second nearest cell points, and which cell.
fn cells(s: u32, x: f32, y: f32, p: i32) -> (f32, f32, f32) {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32); let (mut a, mut b, mut id) = (81f64, 81f64, 0f32); // squared, until the end
    for i in -1..=1 { for j in -1..=1 { let h = hash(s, (ix + i).rem_euclid(p), (iy + j).rem_euclid(p), 4); let (px, py) = ((ix + i) as f32 + (h & 255) as f32 / 255., (iy + j) as f32 + (h >> 8 & 255) as f32 / 255.); let (dx, dy) = ((px - x) as f64, (py - y) as f64); let d = dx * dx + dy * dy; if d < a { b = a; a = d; id = (h >> 16 & 255) as f32 / 255.; } else if d < b { b = d; } } }
    (a.sqrt() as f32, b.sqrt() as f32, id)
}
/// Height and brightness at a texel; u and v run 0 to 1.
fn at(layer: usize, u: f32, v: f32) -> (f32, f32) {
    let sm = |a: f32, b: f32, x: f32| crate::noise::smooth(a, b, x);
    match layer {
        0 => { let n = fb(1, u * 8., v * 8., 8, 5); let t = pn(5, u * 90. + n * 2., v * 34., 0x7fff.min(90 * 34)).abs(); let h = 0.5 + 0.5 * n - 0.25 * t; (h, 0.72 + 0.7 * n + 0.22 * (h - 0.5)) }
        1 => { let n = fb(11, u * 6., v * 6., 6, 6); let (a, _, i) = cells(12, u * 26., v * 26., 26); let (c, _, k) = cells(13, u * 61., v * 61., 61); let p = if i > 0.55 { sm(0.42 * i, 0.08, a) } else { 0. }; let q = if k > 0.4 { sm(0.45 * k, 0.1, c) * 0.5 } else { 0. }; let h = 0.35 + 0.35 * n + 0.45 * p.max(q); (h, 0.74 + 0.5 * n + p * (i - 0.7) * 0.9 + q * (k - 0.6) * 0.8) }
        2 => { let w = fb(21, u * 4., v * 4., 4, 3); let n = fb(22, u * 7. + w, v * 7. + w, 7, 6); let r = 1. - fb(26, u * 5., v * 5. + w * 0.8, 5, 5).abs() * 2.6; let (a, b, i) = cells(24, u * 5. + 0.5 * w, v * 5. + 0.5 * w, 5); let crack = sm(0.0, 0.07, b - a); let (c, d, k) = cells(27, u * 15. + 0.7 * w, v * 15. + 0.7 * w, 15); let chip = sm(0.0, 0.12, d - c); let h = 0.26 + 0.42 * n + 0.06 * r + 0.16 * i + 0.1 * k + 0.1 * crack + 0.05 * chip; (h, 0.6 + 0.62 * n + 0.18 * (i - 0.5) + 0.16 * (k - 0.5) + 0.1 * crack + 0.08 * chip) }
        3 => { let w = fb(31, u * 4., v * 4., 4, 3); let r = ((v * 22. + w * 2.6) * std::f32::consts::TAU).sin(); let n = fb(32, u * 60., v * 60., 60, 3); let h = 0.5 + 0.2 * r * (0.65 + w) + 0.1 * n; (h, 0.95 + 0.07 * r * (0.6 + w) + 0.16 * n + 0.1 * w) }
        4 => { let n = fb(41, u * 5., v * 5., 5, 5); let g = fb(42, u * 70., v * 70., 70, 2); (0.5 + 0.4 * n + 0.07 * g, 0.98 + 0.05 * n + 0.05 * g) }
        5 => { let w = fb(51, u * 6., v * 3., 6, 3); let r = 1. - pn(52, u * 26. + w * 2.4, v * 5., 26 * 5).abs() * 1.9; let q = 1. - pn(53, u * 52. + w * 3., v * 12., 52 * 12).abs() * 1.9; let h = 0.15 + 0.55 * r.max(0.) + 0.25 * q.max(0.); (h, 0.45 + 0.55 * h + 0.3 * w) }
        6 => { let mut h = 0.3 + 0.3 * fb(61, u * 6., v * 6., 6, 4); let mut c = 0.55 + 0.5 * fb(62, u * 5., v * 5., 5, 3); for k in 0..3 { let f = [17, 29, 43][k]; let (a, _, i) = cells(63 + k as u32, u * f as f32 + 0.25 * pn(66, u * 30., v * 30., 30), v * f as f32, f); if i > 0.35 { let q = sm(0.42, 0.3, a); h = h.max(q * (0.4 + 0.35 * i)); c = c * (1. - q * 0.75) + q * 0.75 * (0.35 + 0.95 * i); } } (h, c) }
        7 => { let row = (v * 12.).floor(); let x = u * 6. + if row as i32 % 2 == 0 { 0.5 } else { 0. }; let (a, b) = (x - x.floor(), v * 12. - row); let e = a.min(1. - a).min((b.min(1. - b)) * 0.5); let i = (hash(71, (x.floor() as i32).rem_euclid(6), row as i32, 2) & 255) as f32 / 255.; let n = fb(72, u * 9., v * 9., 9, 5); let k = sm(0.008, 0.045, e + 0.018 * n); (0.2 + 0.5 * k + 0.22 * n + 0.1 * i, 0.5 + 0.3 * k + 0.4 * n + 0.28 * (i - 0.5)) }
        // broken planes at two sizes, pits, and crystals; nothing that closes into a net
        _ => { let w = fb(81, u * 3., v * 3., 3, 3); let n = fb(82, u * 9., v * 9., 9, 5); let chip = |f: i32, k: u32| { let q = pn(k, u * f as f32 + w, v * f as f32 - w, f); let r = pn(k + 1, u * f as f32 * 2., v * f as f32, f * 2); (q + 0.6 * r).max(-0.12).min(0.3) }; let c = chip(7, 83) + 0.55 * chip(17, 86) + 0.3 * chip(37, 89); let grit = pn(92, u * 128., v * 128., 128); let pit = sm(0.5, 0.75, pn(93, u * 46., v * 46., 46)); (0.45 + 0.75 * c + 0.22 * n + 0.05 * grit - 0.12 * pit, 0.8 + 0.22 * n + 0.2 * c + 0.1 * grit - 0.12 * pit) }
    }
}
pub fn bake(layer: usize) -> Vec<u8> {
    let g: Vec<(f32, f32)> = (0..N * N).map(|k| at(layer, (k % N) as f32 / N as f32, (k / N) as f32 / N as f32)).collect();
    let q = |x: usize, y: usize| g[(y % N) * N + x % N];
    let s = [7., 7., 11., 5., 4., 9., 7., 9., 5.5][layer];
    let mut o = Vec::with_capacity(N * N * 4);
    for y in 0..N { for x in 0..N { let (dx, dy) = ((q(x + N - 1, y).0 - q(x + 1, y).0) * s, (q(x, y + N - 1).0 - q(x, y + 1).0) * s); let l = 1. / (1. + dx * dx + dy * dy).sqrt(); let c = q(x, y); let b = |v: f32| (v.clamp(0., 1.) * 255.) as u8; o.extend_from_slice(&[b(dx * l * 0.5 + 0.5), b(dy * l * 0.5 + 0.5), b(c.0), b(c.1 * 0.6)]); } }
    o
}
