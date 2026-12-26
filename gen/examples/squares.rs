// cargo run --release --example squares -- [seed relief cliffs]  : how many rock blocks the squares round the steepest places hold, and how long a square takes
use gen::*;
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let v = |i: usize, d| a.get(i).copied().unwrap_or(d);
    for (lod, span) in [(0u32, 9), (1, 5)] {
        init(v(0, 7.) as u32, v(1, 0.8), v(2, 0.9), -1., -1., -1., -1., -1., -1.); let size = 96. * (1 << lod) as f64; let (mut all, mut most, mut some, mut n) = (0, 0, 0, 0);
        for x in -span..span { for z in -span..span { height(x as f64 * size, z as f64 * size); } }
        let t = std::time::Instant::now(); for x in -span..span { for z in -span..span { chunk(x, z, size, 48, lod); let k = flen(4) / 12; all += k; most = most.max(k); some += (k > 0) as usize; n += 1; } }
        println!("lod {lod}: {n} squares, {some} with rock, {} blocks to each of those, most {most}; {:.2} ms a square", all / some.max(1), t.elapsed().as_secs_f64() * 1e3 / n as f64);
    }
}
