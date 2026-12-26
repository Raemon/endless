// cargo run --release --example rock_time -- seed relief cliffs x z  : how long tiles of rock round a place take to make, by size, and how much is in them
use gen::{crags::*, world::*};
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let mut w = World::rolled(a[0] as u32, &[a[1] as f32, a[2] as f32, -1., -1., -1., -1., -1., -1.]); w.height(a[3], a[4]);
    for l in 0..6 { let s = 6. * (1 << l) as f64; let (i, j) = ((a[3] / s).floor(), (a[4] / s).floor()); let (mut n, mut t0, mut t1, mut tri, mut boxes, mut most) = (0, 0f64, 0f64, 0, 0, 0);
        for q in 0..9 { let (x, z) = ((i + (q % 3 - 1) as f64) * s, (j + (q / 3 - 1) as f64) * s); let t = std::time::Instant::now(); let r = Rock::new(&mut w, x, z, s); t0 += t.elapsed().as_secs_f64(); let low = ((w.height(x + s / 2., z + s / 2.) as f64 / s).floor() * s) as f32; let t = std::time::Instant::now(); let k = r.skin(&mut w, low); t1 += t.elapsed().as_secs_f64(); if k.idx.is_empty() { continue; } n += 1; tri += k.idx.len() / 3; boxes += k.boxes.len() / 7; most = most.max(k.boxes.len() / 7); }
        println!("{s:4} m: {n} tiles with rock, {:.1} ms each, {:.1} of it before meshing; {} triangles, {} boxes, at most {most}", t1 / 9. * 1000., t0 / 9. * 1000., tri / n.max(1), boxes / n.max(1)); }
}
