// cargo run --release --example map -- seed x z metres px out.ppm  : a shaded relief map, for looking at the land from above
use gen::world::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let v = |i: usize| a[i].parse::<f64>().unwrap();
    let (mut w, n) = (World::new(v(1) as u32), v(5) as usize); let (x0, z0, st) = (v(2) - v(4) / 2., v(3) - v(4) / 2., v(4) / v(5));
    let t = std::time::Instant::now(); let pts: Vec<Point> = (0..(n + 1) * (n + 1)).map(|k| w.point(x0 + (k % (n + 1)) as f64 * st, z0 + (k / (n + 1)) as f64 * st, st as f32)).collect();
    eprintln!("{:.2} us a point, {:.0} to {:.0} m", t.elapsed().as_micros() as f64 / pts.len() as f64, pts.iter().map(|p| p.h).fold(9e9, f32::min), pts.iter().map(|p| p.h).fold(-9e9, f32::max));
    let mut o = format!("P6 {n} {n} 255\n").into_bytes();
    for j in 0..n { for i in 0..n { let k = j * (n + 1) + i; let p = &pts[k]; let (dx, dz) = ((pts[k + 1].h - p.h) / st as f32, (pts[k + n + 1].h - p.h) / st as f32); let l = 1. / (1. + dx * dx + dz * dz).sqrt();
        let sh = ((dx * 0.6 + dz * 0.5 + 0.62) * l).max(0.1) * 1.5; let (x, z) = (x0 + i as f64 * st, z0 + j as f64 * st);
        let mut c = w.cover(x, z, p.h, l, &p.g, p.edge).0; if p.h < p.level { c = [0.02, 0.09, 0.12]; } else { for q in &mut c { *q *= sh; } }
        for q in c { o.push((q.clamp(0., 1.).powf(0.4545) * 255.) as u8); } } }
    std::fs::write(&a[6], o).unwrap();
}
