// cargo run --release --example steep -- seed..  : how much of a mountain is gentle, how much steep enough to slide on, and how much wall, by height
use gen::world::*;
fn main() {
    for a in std::env::args().skip(1) { let mut w = World::new(a.parse().unwrap()); w.raise_mountain(); let mut n = [[0u32; 4]; 9];
        for k in 0..90000 { let (x, z) = ((k % 300) as f64 * 14.3 - 2145., (k / 300) as f64 * 14.3 - 2145.); let h = w.height(x, z); if h < 3. { continue; } let s = ((w.height(x + 1., z) - h).hypot(w.height(x, z + 1.) - h)).max(0.); n[(h / 100.) as usize % 9][if s < 0.45 { 0 } else if s < 0.86 { 1 } else if s < 1.8 { 2 } else { 3 }] += 1; }
        println!("world {a}: summit {:.0}. metres up: gentle, steep, scramble, wall (%), and how much land", w.height(0., 0.));
        for (k, r) in n.iter().enumerate() { let t: u32 = r.iter().sum(); if t > 0 { println!("{:4}: {:3} {:3} {:3} {:3}   {t}", k * 100, r[0] * 100 / t, r[1] * 100 / t, r[2] * 100 / t, r[3] * 100 / t); } } }
}
