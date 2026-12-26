//! Pictures of places without a browser: quick, plain light, no textures. A row for each view, a column for each place.
//! A kind in small letters is a form of place, as mound_alone. The kind `Houses` is a street of each people of a world instead.
//! cargo run --release --example look -- out.ppm kind[,kind] worlds each [cut]     e.g.  look towns.ppm Town 1,2,3 2     cut: leave out what is above that many metres
use gen::world::*;
use gen::{grow::Maker, house::{self, Job, State}, noise::hash, sites};

type V = [f32; 3];
fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: V) -> V { let l = dot(a, a).sqrt(); [a[0] / l, a[1] / l, a[2] / l] }

struct Shot { w: usize, h: usize, px: Vec<V>, z: Vec<f32>, eye: V, r: V, u: V, f: V, zoom: f32 }
impl Shot {
    fn new(w: usize, h: usize, eye: V, at: V, zoom: f32) -> Shot { let f = norm(sub(at, eye)); let r = norm(cross(f, [0., 1., 0.])); let u = cross(r, f); Shot { w, h, px: vec![[0.62, 0.72, 0.8]; w * h], z: vec![f32::MAX; w * h], eye, r, u, f, zoom } }
    fn tri(&mut self, p: [V; 3], c: V) {
        let q = p.map(|p| { let d = sub(p, self.eye); let z = dot(d, self.f); (dot(d, self.r) / z * self.zoom * self.w as f32 + self.w as f32 / 2., self.h as f32 / 2. - dot(d, self.u) / z * self.zoom * self.w as f32, z) }); if q.iter().any(|q| q.2 < 0.15) { return; }
        let area = (q[1].0 - q[0].0) * (q[2].1 - q[0].1) - (q[2].0 - q[0].0) * (q[1].1 - q[0].1); if area.abs() < 1e-6 { return; }
        let lim = |f: fn(f32, f32) -> f32, g: fn(&(f32, f32, f32)) -> f32, s: f32| q.iter().map(g).fold(s, f); let (x0, x1) = (lim(f32::min, |q| q.0, f32::MAX).max(0.), lim(f32::max, |q| q.0, f32::MIN).min(self.w as f32 - 1.)); let (y0, y1) = (lim(f32::min, |q| q.1, f32::MAX).max(0.), lim(f32::max, |q| q.1, f32::MIN).min(self.h as f32 - 1.));
        for y in y0 as i32..=y1 as i32 { for x in x0 as i32..=x1 as i32 { let (px, py) = (x as f32 + 0.5, y as f32 + 0.5); let e = |a: usize, b: usize| ((q[b].0 - q[a].0) * (py - q[a].1) - (q[b].1 - q[a].1) * (px - q[a].0)) / area; let (a, b, c_) = (e(1, 2), e(2, 0), e(0, 1)); if a < 0. || b < 0. || c_ < 0. { continue; } let z = 1. / (a / q[0].2 + b / q[1].2 + c_ / q[2].2); let k = y as usize * self.w + x as usize; if z < self.z[k] { self.z[k] = z; let fog = (z / 400.).min(0.6); self.px[k] = [c[0] * (1. - fog) + 0.62 * fog, c[1] * (1. - fog) + 0.72 * fog, c[2] * (1. - fog) + 0.8 * fog]; } } }
    }
    fn block(&mut self, b: &[f32]) {
        let k = b[7] as u32; let (axis, a) = (k % 128 / 32, b[3]); let (s, c) = a.sin_cos(); let light = norm([0.45, 0.8, 0.6]);
        let spin = |p: V| match axis { 0 => [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c], 1 => [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c], _ => [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]] };
        for ax in 0..3 { for sg in [-1f32, 1.] {
            let mut n = [0f32; 3]; n[ax] = sg; let n = spin(n); let v = [(-1f32, -1f32), (1., -1.), (1., 1.), (-1., 1.)].map(|(i, j)| { let mut p = [0f32; 3]; p[ax] = sg * b[4 + ax]; p[(ax + 1) % 3] = i * b[4 + (ax + 1) % 3]; p[(ax + 2) % 3] = j * b[4 + (ax + 2) % 3]; let p = spin(p); [p[0] + b[0], p[1] + b[1], p[2] + b[2]] });
            if dot(n, sub(self.eye, v[0])) <= 0. { continue; } let l = dot(n, light).max(0.) * 1.15 + 0.42 + 0.12 * n[1]; let g = b[11]; let col = [0, 1, 2].map(|i| b[8 + i] * (l + g * 1.5)); self.tri([v[0], v[1], v[2]], col); self.tri([v[0], v[2], v[3]], col);
        } }
    }
}

/// The parts that move, as triangles where they start.
fn parts(json: &str, v: &[f32]) -> Vec<([V; 3], V)> {
    let mut out = vec![]; let num = |s: &str, k: &str| -> f32 { let i = s.find(k).unwrap() + k.len(); s[i..].split(|c| ",]}".contains(c)).next().unwrap().parse().unwrap() };
    for p in json.split("{\"n\":").skip(1) { let p = p.split('}').next().unwrap(); let (o, c, ry) = (num(p, "\"o\":") as usize, num(p, "\"c\":") as usize, num(p, "\"ry\":")); let i = p.find("\"p\":[").unwrap() + 5; let at: Vec<f32> = p[i..].split(']').next().unwrap().split(',').map(|x| x.parse().unwrap()).collect(); let (s, k) = ry.sin_cos();
        for t in (o..o + c).step_by(3) { let q = [0, 1, 2].map(|n| { let e = &v[(t + n) * 7..]; [at[0] + e[0] * k + e[2] * s, at[1] + e[1], at[2] - e[0] * s + e[2] * k] }); let e = &v[t * 7..]; let n = cross(sub(q[1], q[0]), sub(q[2], q[0])); let l = 0.55 + 0.45 * (dot(norm([n[0] + 1e-9, n[1], n[2]]), norm([0.45, 0.8, 0.6]))).abs() + e[6]; out.push((q, [e[3] * l, e[4] * l, e[5] * l])); } }
    out
}

/// Two rows of houses by one people, the first at the front.
fn street(world: &mut World, people: usize) -> Vec<f32> {
    let d = (0..400).map(|k| (k % 20 - 10, k / 20 - 10)).map(|(i, j)| world.domain(i * 5, j * 5)).find(|d| d.story.people == people).unwrap(); let f = &d.story.founders; let mut m = Maker::new(1, f.habit.clone(), f.look.clone());
    for k in 0..10 { let (c, r) = ((k % 5) as f32 * 13.5 - 27., (k / 5) as f32 * -17. + 4.); let rule = if k == 7 { "hall" } else { "house" }; let state = State { lived: true, burnt: k == 3, raised: k == 8, ..Default::default() }; house::build(&mut m, &Job { plot: [c - 5., r - 6., c + 5., r + 6.], face: 0, rule, tags: &["home"], low: f, high: f, state, party: [false; 4], closed: [false; 4], seed: hash(9, k, people as i32, 1), hide: None }); }
    let mut v = vec![]; sites::pack(&mut m.k.b, &mut v); v
}

fn main() {
    let a: Vec<String> = std::env::args().collect(); let cut: f32 = a.get(5).map_or(1e9, |c| c.parse().unwrap()); let each: usize = a[4].parse().unwrap(); let (w, h) = (640, 400); let mut shots: Vec<Vec<Shot>> = vec![];
    for seed in a[3].split(',') { for kind in a[2].split(',') {
        let mut world = World::new(seed.parse().unwrap()); let mut n = 0;
        if kind == "Houses" { for p in 0..gen::people::PEOPLES { let b = street(&mut world, p); let views: [(V, V, f32); 2] = [([-16., 15., 42.], [0., 1., -2.], 0.85), ([14., 1.8, 19.], [-6., 4., 4.], 0.7)]; shots.push(views.iter().map(|(e, t, z)| { let mut s = Shot::new(w, h, *e, *t, *z); s.block(&[0., -0.51, 0., 0., 60., 0.5, 60., 0., 0.2, 0.22, 0.12, 0.]); for q in b.chunks(12) { s.block(q); } s }).collect()); } continue; }
        'find: for r in 0i32..40 { for i in -r..=r { for j in -r..=r { if i.abs().max(j.abs()) != r || world.kind(i, j) == Kind::Empty || kind.starts_with(char::is_uppercase) && format!("{:?}", world.kind(i, j)) != kind { continue; }
            let (mut v, mut b) = (vec![], vec![]); let json = sites::build(&mut world, i, j, &mut v, &mut b); let form = json.split("\"form\":\"").nth(1).unwrap().split('"').next().unwrap().to_string(); if kind.starts_with(char::is_lowercase) && form.replace(' ', "_") != kind { continue; } let more = parts(&json, &v); println!("{seed} {kind} {i},{j}: {} blocks, {form}, {}", b.len() / 12, &json[json.find("\"name\"").unwrap()..].chars().take(40).collect::<String>());
            let rad = world.site(i, j).r; let turn = hash(3, i, j, 1) as f32 / 1e9; let eyes: Vec<(V, V, f32)> = if a.len() > 5 { vec![([0.01, rad * 1.5, 0.], [0., 0., 0.], 0.75)] } else { vec![([turn.cos() * rad * 1.35, rad * 0.85, turn.sin() * rad * 1.35], [0., 1., 0.], 0.75), ([turn.cos() * rad * 0.52, 1.7, turn.sin() * rad * 0.52], [0., 3.5, 0.], 0.5), ([-turn.cos() * rad * 0.95, 6., -turn.sin() * rad * 0.95], [0., 3., 0.], 0.8)] };
            shots.push(eyes.iter().map(|(e, t, z)| { let mut s = Shot::new(w, h, *e, *t, *z); s.block(&[0., -0.51, 0., 0., rad * 1.3, 0.5, rad * 1.3, 0., 0.2, 0.22, 0.12, 0.]); for q in b.chunks(12) { if q[1] - q[5] < cut { let mut q = q.to_vec(); if q[1] + q[5] > cut { let lo = q[1] - q[5]; q[5] = (cut - lo) / 2.; q[1] = (cut + lo) / 2.; } s.block(&q); } } for (t, c) in &more { if t[0][1] < cut { s.tri(*t, *c); } } s }).collect());
            n += 1; if n >= each { break 'find; }
        } } }
    } }
    let rows = shots[0].len(); let mut o = format!("P6 {} {} 255\n", w * shots.len(), h * rows).into_bytes();
    for r in 0..rows { for y in 0..h { for s in &shots { for x in 0..w { for c in s[r].px[y * w + x] { o.push((c.clamp(0., 1.).powf(0.4545) * 255.) as u8); } } } } }
    std::fs::write(&a[1], o).unwrap();
}
