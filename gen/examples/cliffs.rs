// cargo run --release --example cliffs -- seed relief cliffs [how many]  : the tallest steep hillsides of each kind of country, one line each: form, x, z of the foot, way up (x, z), metres tall
use gen::world::*;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let v = |i: usize| a[i].parse::<f32>().unwrap(); let each = a.get(4).map_or(1, |s| s.parse().unwrap());
    let mut w = World::rolled(v(1) as u32, &[v(2), v(3), -1., -1., -1., -1., -1., -1.]); let mut found: Vec<(f32, String)> = vec![];
    for i in -100..100 { for j in -100..100 {
        let (x, z) = (i as f64 * 40., j as f64 * 40.); let p = w.point(x, z, 6.); let (gx, gz) = (w.point(x + 6., z, 6.).h - p.h, w.point(x, z + 6., 6.).h - p.h); let s = gx.hypot(gz);
        if s < 6. * 1.1 || p.edge < 40. { continue; } let (ux, uz) = ((gx / s) as f64, (gz / s) as f64);
        let h: Vec<Point> = (-20..=20).map(|k| w.point(x + ux * k as f64 * 2., z + uz * k as f64 * 2., 3.)).collect(); // a line up the hill, and the longest stretch of it too steep to walk
        let (mut best, mut from, mut k) = (0f32, 0, 0); while k < 40 { let a = k; while k < 40 && h[k + 1].h - h[k].h > 1.9 { k += 1; } if h[k].h - h[a].h > best { best = h[k].h - h[a].h; from = a; } k = k.max(a) + 1; }
        let foot = &h[from]; if best < 7. || foot.h < foot.level + 1. || w.path(x, z) < 12. { continue; } let t = (from as f64 - 20.) * 2.;
        found.push((best, format!("{} {:.0} {:.0} {ux:.2} {uz:.2} {best:.0}", foot.g.w[0].0.form, x + ux * t, z + uz * t)));
    } }
    found.sort_by(|a, b| b.0.total_cmp(&a.0)); let mut seen = [0; FORMS]; for (_, s) in found { let f: usize = s.split(' ').next().unwrap().parse().unwrap(); if seen[f] < each { seen[f] += 1; println!("{s}"); } }
}
