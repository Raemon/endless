// cargo run --release --example ways_up -- seed..  : how far up a mountain one gets from the beach on foot alone, and how much must be climbed on the way that asks for least of it
use gen::world::*;
fn main() {
    let all: Vec<_> = std::env::args().skip(1).map(|a| std::thread::spawn(move || {
        const STEP: f64 = 2.; const N: i32 = 2200; let mut w = World::new(a.parse().unwrap()); w.raise_mountain(); let m = w.mountain.clone().unwrap();
        let h: Vec<f32> = (0..N * N).map(|k| m.land(((k / N - N / 2) as f64) * STEP, ((k % N - N / 2) as f64) * STEP).h).collect();
        let j = m.json(); let q: Vec<f64> = j.split(&[':', ',', '}'][..]).filter_map(|s| s.parse().ok()).collect(); let from = ((q[0] / STEP) as i32 + N / 2) * N + (q[1] / STEP) as i32 + N / 2; let top = N / 2 * N + N / 2;
        // the least that has to be climbed to get to each spot: walking is free, up to where feet slide
        let mut cost = vec![f32::MAX; h.len()]; let mut far = vec![0f32; h.len()]; cost[from as usize] = 0.; let mut heap = std::collections::BinaryHeap::from([(std::cmp::Reverse(0u64), from)]);
        while let Some((std::cmp::Reverse(d), k)) = heap.pop() { let c = cost[k as usize]; if d > ((c * 1000. + far[k as usize]) as u64) + 1 { continue; } for (i, j) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (a, b) = (k / N + i, k % N + j); if a < 0 || b < 0 || a >= N || b >= N { continue; } let n = a * N + b; if h[n as usize] < 0.3 { continue; }
            let run = STEP as f32 * if i != 0 && j != 0 { 1.414 } else { 1. }; let up = h[n as usize] - h[k as usize]; let climb = if up / run > 0.86 { up } else { 0. }; let (nc, nf) = (c + climb, far[k as usize] + run); if nc * 1000. + nf < cost[n as usize].min(1e9) * 1000. + far[n as usize] { cost[n as usize] = nc; far[n as usize] = nf; heap.push((std::cmp::Reverse((nc * 1000. + nf) as u64), n)); } } }
        let foot = (0..h.len()).filter(|k| cost[*k] == 0.).map(|k| h[k]).fold(0f32, f32::max);
        // and what somebody would climb who made straight for the summit
        let line = |t: f64| m.land(q[0] * (1. - t), q[1] * (1. - t)).h; let far_ = q[0].hypot(q[1]); let n = (far_ / 1.) as i32; let straight: f32 = (0..n).map(|k| (line((k + 1) as f64 / n as f64) - line(k as f64 / n as f64)).max(0.)).filter(|up| *up > 0.86).sum();
        format!("world {a}: summit {:.0} m; on foot alone one gets to {foot:.0} m; at least {:.0} m to climb, over a way of {:.0} m; straight up, {straight:.0} m", h[top as usize], cost[top as usize], far[top as usize])
    })).collect();
    for t in all { println!("{}", t.join().unwrap()); }
}
