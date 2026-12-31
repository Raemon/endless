use gen::{crags::*, world::*};
use std::time::Instant;
fn main() {
    let mut w = World::new(7); w.raise_mountain(); let t = Instant::now(); let h = w.height(10., 20.); println!("height {h} {:?}", t.elapsed());
    let t = Instant::now(); for k in 0..10000 { w.point(150. + (k % 100) as f64, (k / 100) as f64, 3.); } println!("10000 points {:?}", t.elapsed());
    for s in [16f64, 64., 256.] { let (x, z) = ((150. / s).floor() * s, 0.); let t = Instant::now(); let r = Rock::new(&mut w, x, z, s); println!("{s} new {:?} span {:?}", t.elapsed(), r.span); for y in [0f32, 1., 2.] { let t = Instant::now(); let k = r.skin(&mut w, y * s as f32); println!("  skin {y} {:?} {} tris", t.elapsed(), k.idx.len() / 3); } if s == 16. { let t = Instant::now(); println!("  body {} {:?}", r.body(16.).len(), t.elapsed()); } }
}
