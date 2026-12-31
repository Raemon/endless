// cargo run --release --example vista -- seed out.ppm mode views  : the land as somebody sees it, without a browser and without its stones, in a second or two.
// mode: u for a mountain to climb, - for the world as it is. Each view is b (from the beach), or x,z,metres over the ground,degrees to turn (0 looks along -z),degrees up.
use gen::{mesh::*, noise::*, world::*};
const W: usize = 960; const H: usize = 540;
fn main() {
    let t0 = std::time::Instant::now();
    let a: Vec<String> = std::env::args().collect(); let seed: u32 = a[1].parse().unwrap(); let views = &a[4..];
    let rows: Vec<_> = views.iter().map(|v| {
        let mut w = World::new(seed); if a[3] == "u" { w.raise_mountain(); }
        let mut eye = [0f64; 5];
        if v == "b" { let j = w.mountain.as_ref().unwrap().json(); let q: Vec<f64> = j.split(&[':', ',', '}'][..]).filter_map(|s| s.parse().ok()).collect(); eye = [q[0], q[1], 1.7, q[2].to_degrees(), 12.]; } else { for (e, s) in eye.iter_mut().zip(v.split(',')) { *e = s.parse().unwrap(); } }
        let y = w.height(eye[0], eye[1]).max(0.) + eye[2] as f32;
        (eye, y)
    }).collect();
    eprintln!("made in {:.2?}", t0.elapsed()); let mut img = vec![0u8; W * H * 3 * views.len()];
    for (k, (eye, y0)) in rows.iter().enumerate() {
        let part = &mut img[k * W * H * 3..(k + 1) * W * H * 3]; let t = 4;
        // columns are independent: march out over the land, painting upwards from the bottom
        let cols: Vec<Vec<[u8; 3]>> = std::thread::scope(|s| { let hs: Vec<_> = (0..t).map(|q| { let a = &a; s.spawn(move || { let mut w = World::new(seed); if a[3] == "u" { w.raise_mountain(); }
            (q..W).step_by(t).map(|px| column(&mut w, *eye, *y0, px)).collect::<Vec<_>>() }) }).collect(); let all: Vec<Vec<Vec<[u8; 3]>>> = hs.into_iter().map(|h| h.join().unwrap()).collect(); (0..W).map(|px| all[px % t][px / t].clone()).collect() });
        for (px, c) in cols.iter().enumerate() { for (py, rgb) in c.iter().enumerate() { part[(py * W + px) * 3..][..3].copy_from_slice(rgb); } }
    }
    let mut o = format!("P6 {W} {} 255\n", H * views.len()).into_bytes(); o.extend(img); std::fs::write(&a[2], o).unwrap();
}
fn column(w: &mut World, eye: [f64; 5], y0: f32, px: usize) -> Vec<[u8; 3]> {
    let f = W as f32 / 2. / 0.72; let mid = H as f32 / 2. + (eye[4] as f32).to_radians().tan() * f; // tilted by sliding the picture, which keeps uprights upright
    let turn = eye[3].to_radians() - (((px as f32 + 0.5 - W as f32 / 2.) / f) as f64).atan(); let squeeze = 1. / (1. + ((px as f32 - W as f32 / 2.) / f).powi(2)).sqrt();
    let (dx, dz) = (-turn.sin(), -turn.cos()); let sun = norm([0.55, 0.62, 0.45]);
    let mut out = vec![[0u8; 3]; H]; for (py, c) in out.iter_mut().enumerate() { let k = py as f32 / H as f32; *c = shade(lerp([0.16, 0.32, 0.62], [0.6, 0.72, 0.85], k)); }
    let mut top = H as f32; let mut d = 1f32;
    while d < 7000. && top > 0. {
        let step = (d * 0.0035).max(0.25); d += step; let (x, z) = (eye[0] + dx * d as f64, eye[1] + dz * d as f64); let h = w.point(x, z, step).h.max(0.);
        let py = (mid - (h - y0) / (d * squeeze) * f).max(0.); if py >= top { continue; }
        let e = (step as f64).max(1.); let (hx, hz) = (w.point(x + e, z, step).h.max(0.), w.point(x, z + e, step).h.max(0.)); let n = norm([h - hx, e as f32, h - hz]);
        let mut c = if h <= 0.01 { [0.03, 0.1, 0.14] } else { let mut c = w.cover(x, z, h, n[1]).0; let steep = (1. / (n[1] * n[1]) - 1.).max(0.).sqrt(); let g = noise3(3, x / 2.5, h as f64 / 1.2, z / 2.5); if steep > 0.9 { c = mul(c, 1. + 0.3 * g); } c };
        // whether anything stands between it and the sun
        let mut lit = 1f32; for q in 1..14 { let t = 3. * 1.5f32.powi(q); let s = w.point(x + (sun[0] * t) as f64, z + (sun[2] * t) as f64, 20.).h; if s > h + sun[1] * t { lit = 0.; break; } }
        c = mul(c, 1.25 * lit * dot(n, sun).max(0.) + 0.28 + 0.2 * n[1]); let c = shade(lerp(c, [0.6, 0.72, 0.85], 1. - (-d / 6500.).exp()));
        for q in py as usize..(top.ceil() as usize).min(H) { out[q] = c; } top = py;
    } out
}
fn shade(c: V3) -> [u8; 3] { c.map(|v| (v.clamp(0., 1.).powf(1. / 2.2) * 255.) as u8) }
