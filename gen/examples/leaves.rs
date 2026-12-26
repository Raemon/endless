//! The leaf sheets of a world's plants, side by side: seed, output, and how strange, 0 to 100. Columns are regions; rows are the three trees, then shrubs, then herbs.
use gen::{flora, spray, world::World};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let seed = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(7); let strange = a.get(3).and_then(|s| s.parse::<f32>().ok()).map_or(-1., |x| x / 100.);
    let mut w = World::rolled(seed, &[-1., -1., -1., -1., -1., -1., -1., strange]); let (n, cols, rows) = (256, 7, 7); let mut o = vec![0u8; n * cols * n * rows * 3];
    for c in 0..cols { let r = w.region(c as i32 * 2 - 6, c as i32 - 3); for q in 0..rows { let (slot, kin) = [(0, 0), (1, 0), (2, 0), (3, 0), (3, 1), (4, 0), (4, 1)][q]; let s = flora::species(&r, slot, kin); print!("{:?} ", s.stock); let px = spray::bake(&s.drawing, 512, 1);
        for y in 0..n { for x in 0..n { let k = (y * n + x) * 2; let v = px[k] as u32 | (px[k + 1] as u32) << 8; let (g, l, a) = ((v >> 11) as f32 / 31., (v >> 5 & 63) as f32 / 63., (v & 31) as f32 / 31.); let i = (((q + 1) * n - 1 - y) * n * cols + c * n + x) * 3;
            for e in 0..3 { let ink = (s.dress.flower[e] + (s.dress.leaf[e] - s.dress.flower[e]) * g) * l * 1.7; o[i + e] = ((0.75 + (ink.max(0.).sqrt() - 0.75) * a).clamp(0., 1.) * 255.) as u8; } } } } println!(); }
    let mut f = format!("P6 {} {} 255\n", n * cols, n * rows).into_bytes(); f.extend(o); std::fs::write(a.get(2).map_or("leaves.ppm", |s| s), f).unwrap();
}
