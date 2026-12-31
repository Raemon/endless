// cargo run --release --example caves -- seed mode metres  : the caves within so many metres of the middle (mode u for a mountain to climb, - for the world as it is): where one enters each, what it asks for, and its rooms
use gen::world::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut w = World::new(a[1].parse().unwrap()); if a[2] == "u" { w.raise_mountain(); } let far: f64 = a[3].parse().unwrap();
    let t = std::time::Instant::now(); let all = w.caves_near(-far, -far, 2. * far); let took = t.elapsed();
    for c in &all { println!("{:.1} {:.1} {:.1} out {:.0} {:.0} {:.0}  {}", c.x, w.height(c.x, c.z), c.z, c.out[0], c.out[1], c.out[2], c.deeds.join(" ") + if c.is_ruin && c.deeds.len() > 1 { " (cut)" } else { "" }); if a.len() > 4 { for (at, size) in c.plan() { println!("    {:.1} {:.1} {:.1}  {:.1} x {:.1} x {:.1}", at[0], at[1], at[2], size[0], size[1], size[2]); } } }
    println!("{} caves in {took:.1?}", all.len());
}
