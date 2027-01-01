// cargo run --release --example point_time -- [seed] [mountain]  : how long a spot of land takes to work out, a square of 2 metre steps at a time, for several kinds of country
use gen::{noise::*, world::*};
use std::{hint::black_box, time::Instant};
fn main() {
    let a: Vec<u32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let mut w = World::new(a.first().copied().unwrap_or(7)); if a.len() > 1 { w.raise_mountain(); }
    let t = Instant::now(); let mut s = 0.; for k in 0..1_000_000 { s += noise(5, k as f64 * 0.137, k as f64 * 0.071); } black_box(s); println!("noise {:.1} ns", t.elapsed().as_secs_f64() * 1e3);
    for (x0, z0) in [(0., 0.), (900., -1300.), (-5000., 2600.), (12000., 7000.)] {
        let n = 100; w.point(x0, z0, 3.2); w.path(x0, z0); w.point(x0 + 200., z0 + 200., 3.2);
        let mut time = |name: &str, f: &mut dyn FnMut(&mut World, f64, f64)| { let t = Instant::now(); for k in 0..n * n { f(&mut w, x0 + (k / n * 2) as f64, z0 + (k % n * 2) as f64); } print!("{name} {:.2}  ", t.elapsed().as_secs_f64() * 1e6 / (n * n) as f64); };
        time("ground", &mut |w, x, z| { black_box(w.ground(x, z)); }); time("raw", &mut |w, x, z| { black_box(w.height_raw(x, z)); }); time("path", &mut |w, x, z| { black_box(w.path(x, z)); }); time("point", &mut |w, x, z| { black_box(w.point(x, z, 3.2).h); });
        time("surface", &mut |w, x, z| { let p = w.point(x, z, 3.2); black_box(w.surface(x, z, &p, 0.9).turf); }); println!("µs");
    }
}
