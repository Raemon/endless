// cargo run --release --example stops -- [worlds, as 1,2,3]  : how far one walks before coming to the next thing, along the roads and straight across country, in metres
use gen::{people, sites, world::*};
fn main() {
    for seed in std::env::args().nth(1).unwrap_or("1,2,3".into()).split(',').map(|s| s.parse().unwrap()) {
        let mut w = World::new(seed); let mut at: Vec<[f64; 2]> = vec![]; let (mut worst, mut spent) = (0f64, 0f64); const R: i32 = 7;
        for i in -R..=R { for j in -R..=R { let k = w.kind(i, j); if k == Kind::Empty { continue; } let s = w.site(i, j); let (mut v, mut b) = (vec![], vec![]); let t = std::time::Instant::now(); sites::build(&mut w, i, j, &mut v, &mut b); let ms = t.elapsed().as_secs_f64() * 1000.; spent += ms; worst = worst.max(ms); at.push([s.x, s.z]);
            for q in b.chunks(12) { let (x, z) = (s.x + q[0] as f64, s.z + q[2] as f64); if (x - s.x).hypot(z - s.z) > s.r as f64 + 4. && !at.iter().rev().take(40).any(|p| (p[0] - x).hypot(p[1] - z) < 9.) { at.push([x, z]); } } } }
        // the gaps along each road, and along lines across country: something counts as come to within `near` metres
        let gaps = |at: &[[f64; 2]], line: &[[f64; 2]], near: f64| -> Vec<f64> { let mut v = vec![]; let mut since = 0.; for p in line.windows(2) { since += (p[0][0] - p[1][0]).hypot(p[0][1] - p[1][1]); if at.iter().any(|q| (q[0] - p[1][0]).hypot(q[1] - p[1][1]) < near) { if since > 12. { v.push(since); } since = 0.; } } if since > 12. { v.push(since); } v };
        let mut road = vec![]; for i in -5..=5 { for j in -5..=5 { let links: Vec<_> = people::roads(&mut w, i, j).collect(); for l in links { let line: Vec<_> = (0..=40).map(|t| w.along(i, j, l, t as f64 / 40.).0).collect(); if line.iter().any(|p| w.point(p[0], p[1], 30.).h < 1.) { continue; } road.extend(gaps(&at, &line, 9.)); } } }
        let mut open = vec![]; for k in 0..16 { let c = (k as f64 - 7.5) * 110.; for turn in [false, true] { let line: Vec<_> = (0..300).map(|t| { let a = t as f64 * 6. - 900.; if turn { [a, c] } else { [c, a] } }).filter(|p| w.point(p[0], p[1], 30.).h > 1.).collect(); open.extend(gaps(&at, &line, 45.)); } }
        for (name, v) in [("road", &mut road), ("open country", &mut open)] { v.sort_by(f64::total_cmp); if v.is_empty() { continue; } println!("world {seed} {name:12}: {} stretches with nothing, half under {:.0} m, nine in ten under {:.0}, longest {:.0}", v.len(), v[v.len() / 2], v[v.len() * 9 / 10], v[v.len() - 1]); } println!("  {} things; {:.0} ms to build a place at worst, {:.1} s in all", at.len(), worst, spent / 1000.);
    }
}
