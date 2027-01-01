// cargo run --release --example squeeze -- seed n  : what stands in the way of somebody bent low who follows the way through the first n caves with a gallery of a mountain: where, and how high over the floor
use gen::{crags::*, world::*};
fn main() {
    let a: Vec<String> = std::env::args().collect(); let mut w = World::new(a[1].parse().unwrap()); w.raise_mountain();
    let all: Vec<_> = w.caves_near(-1600., -1600., 3200.).into_iter().filter(|c| c.deeds.contains(&"run")).take(a[2].parse().unwrap()).collect();
    for c in all { println!("{:.0} {:.0} {} {}", c.x, c.z, c.deeds.join(" "), if c.is_ruin { "(cut)" } else { "" });
        let mut tiles: std::collections::HashMap<(i32, i32, i32), Vec<f32>> = Default::default();
        for (k, p) in c.line.windows(2).enumerate() { let far = (p[1][0] - p[0][0]).hypot(p[1][2] - p[0][2]); if (p[1][1] - p[0][1]).abs() > 0.5 || far > 8. { break; } let n = (far / 0.1) as i32;
            for s in 0..=n { let t = s as f32 / n.max(1) as f32; let [x, y, z] = [0, 1, 2].map(|q| p[0][q] + (p[1][q] - p[0][q]) * t); let (wx, wz) = (c.x + x as f64, c.z + z as f64);
                let mut floor = f32::MIN; let mut bars: Vec<[f32; 2]> = vec![];
                for (i, j, h) in [(-1, -1), (-1, 1), (1, -1), (1, 1)].iter().flat_map(|(i, j)| [0., 1.].map(|h| (*i, *j, h))).map(|(i, j, h)| (((wx + i as f64 * 0.28) / NEAR).floor() as i32, ((wz + j as f64 * 0.28) / NEAR).floor() as i32, ((y + h) / 16.).floor() as i32)).collect::<std::collections::BTreeSet<_>>() {
                    let b = tiles.entry((i, j, h)).or_insert_with(|| Rock::new(&mut w, i as f64 * NEAR, j as f64 * NEAR, NEAR).body(h as f32 * 16.)); let (ox, oz) = ((wx - i as f64 * NEAR) as f32, (wz - j as f64 * NEAR) as f32);
                    for q in b.chunks(7).filter(|q| q[6] == 4. && q[0] < ox + 0.28 && q[3] > ox - 0.28 && q[2] < oz + 0.28 && q[5] > oz - 0.28) { if q[4] < y + 0.5 { floor = floor.max(q[4]); } else if q[1] < y + 1.6 { bars.push([q[1], q[4]]); } } }
                let low = bars.iter().map(|b| b[0]).fold(f32::MAX, f32::min); if low - floor < 1.05 || floor - y > 0.25 { println!("   stretch {k}, {:.1} of {far:.1} m, at {wx:.1} {y:.1} {wz:.1}: floor {:+.2}, room over it {:.2}, under {:?}", t * far, floor - y, low - floor, bars.iter().map(|b| [(b[0] - y) as f32, b[1] - y]).collect::<Vec<_>>()); } } } }
}
