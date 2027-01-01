//! What must hold for every place: whatever is to be found there can be come to, and nothing about a place gives away what it is.
use gen::{kit::{SLAT_SLOPES, SLAT_STEP, SLAT_THIN}, sites, world::*};
use std::collections::{BTreeMap, HashMap, VecDeque};

type V = [f32; 3];
/// The numbers in one of the lists of a place's JSON, a row for each thing in it.
struct Hot { act: String, p: V, r: f32, s: Option<usize>, by: bool }
fn part<'a>(t: &'a str, from: &str, to: &str) -> &'a str { let i = t.find(from).unwrap_or_else(|| panic!("no {from}")) + from.len(); &t[i..i + t[i..].find(to).unwrap()] }
fn rows(s: &str) -> Vec<Vec<f32>> { s.split('[').filter(|r| !r.is_empty()).map(|r| r.trim_end_matches([',', ']']).split(',').filter_map(|v| v.parse().ok()).collect::<Vec<f32>>()).filter(|v| !v.is_empty()).collect() }
fn hots(t: &str) -> Vec<Hot> { part(t, "\"hots\":[", "],\"solids\"").split("{\"act\":\"").skip(1).map(|h| { let p = rows(part(h, "\"p\":", "\"r\"")).remove(0); Hot { act: h.split('"').next().unwrap().into(), p: [p[0], p[1], p[2]], r: part(h, "\"r\":", ",").parse().unwrap(), s: h.contains("\"s\":").then(|| part(h, "\"s\":", "}").parse().unwrap()), by: h.contains("\"by\"") } }).collect() }

const CELL: f32 = 0.25; const BODY: f32 = 0.25;
/// Where a body can stand about a place, found by walking in from its edge; and with hands, by climbing.
struct Walk { n: i32, at: HashMap<(i32, i32), Vec<(f32, bool)>>, solid: Vec<(V, V)> }
impl Walk {
    fn new(r: f32, blocks: &[f32], waits: &[Vec<f32>], open: bool, climb: bool) -> Walk {
        let n = (r / CELL).ceil() as i32; let w = (2 * n + 1) as usize; let mut cols: Vec<Vec<(f32, f32)>> = vec![vec![]; w * w]; let mut grips: Vec<Vec<f32>> = vec![vec![]; if climb { w * w } else { 0 }]; let mut solid = vec![];
        let mut put = |lo: V, hi: V, hand: bool, grip: bool| {
            let span = |a: f32, b: f32, e: f32| ((((a - e) / CELL).ceil() as i32).max(-n), (((b + e) / CELL).floor() as i32).min(n));
            if !hand { solid.push((lo, hi)); let ((a, b), (c, d)) = (span(lo[0], hi[0], BODY), span(lo[2], hi[2], BODY)); for x in a..=b { for z in c..=d { cols[((x + n) as usize) * w + (z + n) as usize].push((lo[1], hi[1])); } } }
            if climb && grip { let ((a, b), (c, d)) = (span(lo[0], hi[0], 0.7), span(lo[2], hi[2], 0.7)); for x in a..=b { for z in c..=d { grips[((x + n) as usize) * w + (z + n) as usize].push(hi[1]); } } } };
        for q in blocks.chunks(12) { let k = q[7] as u32; let (how, ax) = (k % 512 / 128, k % 128 / 32); if how == 0 { continue; } let (mut x, mut y, mut z) = (q[4], q[5], q[6]); let t = q[3].abs(); // as `standIns` in site/shape.js; where a turned one can be held is told there, and not counted on here
            let (rise, long) = (q[3].sin().abs(), if ax == 1 { z } else { x }); let slopes = ax > 0 && (SLAT_SLOPES[0]..=SLAT_SLOPES[1]).contains(&rise) && y <= SLAT_THIN; let many = if slopes { (2. * long * rise / SLAT_STEP).ceil() } else { 1. };
            if slopes { let half = long / many; y = half * rise + y / 2.; *(if ax == 1 { &mut z } else { &mut x }) = half * q[3].cos().abs(); } else if t > 0.5 && ax == 0 { let (c, s) = (q[3].cos().abs(), q[3].sin().abs()); (x, z) = ((x * c + z * s) * 0.86, (x * s + z * c) * 0.86); } else if ax > 0 && t > 0.3 { y = y.max(x.min(z).min(0.42) * t.sin() * 0.9); }
            for n in 0..many as usize { let d = (2. * n as f32 + 1. - many) * long / many; let c = match ax { _ if !slopes => [q[0], q[1], q[2]], 1 => [q[0], q[1] - q[3].sin() * d, q[2] + q[3].cos() * d], _ => [q[0] + q[3].cos() * d, q[1] + q[3].sin() * d, q[2]] }; put([c[0] - x, c[1] - y, c[2] - z], [c[0] + x, c[1] + y, c[2] + z], how == 2, t < 0.02); } }
        for b in waits { if (b[1] == 1.) == open { put([b[2], b[3], b[4]], [b[5], b[6], b[7]], false, true); } }
        for c in &mut cols { c.sort_by(|a, b| a.0.total_cmp(&b.0)); } for g in &mut grips { g.sort_by(|a, b| a.total_cmp(b)); g.dedup(); }
        let col = |x: i32, z: i32| ((x + n) as usize) * w + (z + n) as usize; // the ground lies at 0
        let floors = |x: i32, z: i32| -> Vec<f32> { let c = &cols[col(x, z)]; let clear = |y: f32| !c.iter().any(|s| s.1 > y + 0.43 && s.0 < y + 1.7); let mut v: Vec<f32> = std::iter::once(0.).chain(c.iter().map(|s| s.1).filter(|y| *y > 0.)).filter(|y| clear(*y)).collect(); v.sort_by(|a, b| b.total_cmp(a)); v.dedup_by(|a, b| (*a - *b).abs() < 0.02); v };
        let mut at: HashMap<(i32, i32), Vec<(f32, bool)>> = HashMap::new(); let mut q = VecDeque::new(); let mut memo: HashMap<(i32, i32), Vec<f32>> = HashMap::new();
        for k in -n..=n { for e in [(-n, k), (n, k), (k, -n), (k, n)] { if floors(e.0, e.1).contains(&0.) { q.push_back((e.0, e.1, 0f32, false)); at.entry(e).or_default().push((0., false)); } } }
        while let Some((x, z, y, hands)) = q.pop_front() { for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] { let (u, v) = (x + dx, z + dz); if u.abs() > n || v.abs() > n { continue; }
            for f in memo.entry((u, v)).or_insert_with(|| floors(u, v)).clone() {
                let up = f - y; let walks = up < 0.43; let mut h = hands; if !walks { if !climb { continue; } // something to hold every arm's reach of the way up
                    let mut k = y + 0.9; let mut ok = true; for g in &grips[col(u, v)] { if *g > f + 0.05 { break; } if *g > k + 1.35 { ok = false; break; } k = k.max(*g); } if !ok || f > k + 0.5 { continue; } h = true; }
                if up < -14. || (up < -3.4 && !climb) { continue; } let l = at.entry((u, v)).or_default(); if l.iter().any(|o| (o.0 - f).abs() < 0.03 && (!o.1 || h)) { continue; } l.push((f, h)); q.push_back((u, v, f, h)); } } }
        Walk { n, at, solid }
    }
    /// Whether something can be used from anywhere one can stand, and whether hands were needed to get there.
    fn gets(&self, h: &Hot) -> Option<bool> {
        let (cx, cz) = ((h.p[0] / CELL) as i32, (h.p[2] / CELL) as i32); let mut best = None;
        for x in cx - 9..=cx + 9 { for z in cz - 9..=cz + 9 { if x.abs() > self.n || z.abs() > self.n { continue; } for (y, hands) in self.at.get(&(x, z)).into_iter().flatten() {
            if best == Some(false) || best == Some(*hands) { continue; } let e = [x as f32 * CELL, y + 1.62, z as f32 * CELL]; let d = [h.p[0] - e[0], h.p[1] - e[1], h.p[2] - e[2]]; let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(); if l > h.r + 0.2 { continue; }
            // in sight, but for the last hand's breadth
            let n = (l / 0.1) as usize; if (0..n.saturating_sub(5)).any(|k| { let t = k as f32 / n as f32; let p = [e[0] + d[0] * t, e[1] + d[1] * t, e[2] + d[2] * t]; self.solid.iter().any(|(a, b)| (0..3).all(|i| p[i] > a[i] && p[i] < b[i])) }) { continue; } best = Some(*hands); } } }
        best
    }
}

#[test]
fn everything_can_be_come_to() {
    let mut lost = vec![]; let (mut n, mut climbs) = (0, 0); let mut by: BTreeMap<String, [usize; 2]> = BTreeMap::new();
    let found: Vec<_> = std::thread::scope(|s| (0..4u32).map(|seed| s.spawn(move || { let far = if seed % 2 == 1 { 14 } else { 0 }; /* further out, where patterns are broken */ let (mut lost, mut n, mut climbs, mut by) = (vec![], 0, 0, BTreeMap::<String, [usize; 2]>::new()); let mut w = World::new(seed); let mut towns = 0; for i in far - 6..far + 6 { for j in -6..6 { let k = w.kind(i, j); if matches!(k, Kind::Empty | Kind::Table | Kind::Geyser) { continue; } if k == Kind::Town { towns += 1; if towns > 2 { continue; } }
        let (mut v, mut b) = (vec![], vec![]); let t = sites::build(&mut w, i, j, &mut v, &mut b); let form = part(&t, "\"form\":\"", "\"").to_string(); let r = w.site(i, j).r + 6.; let waits = rows(part(&t, "\"waits\":[", "],\"parts\"")); let mut all = hots(&t); let far = |h: &Hot| h.p[0].abs().max(h.p[2].abs()) > r - 1.; all.retain(|h| !far(h));
        // what works a secret must be in reach while everything is still shut, unless it is a latch
        let latches: Vec<usize> = t.split("{\"how\":\"").skip(1).enumerate().filter(|(_, s)| s.starts_with("latch")).map(|q| q.0).collect();
        for (open, hands) in [(false, false), (true, false), (false, true), (true, true)] {
            let want = |h: &Hot| (h.s.map_or(false, |s| !latches.contains(&s)) && !open) || (open && h.s.is_none_or(|s| latches.contains(&s))); if !all.iter().any(want) { continue; } let g = Walk::new(r, &b, &waits, open, hands);
            all.retain(|h| { if !want(h) { return true; } let e = by.entry(form.clone()).or_default(); match g.gets(h) { Some(_) => { n += 1; e[0] += 1; if hands { climbs += 1; e[1] += 1; } false } None => { if hands { lost.push(format!("world {seed} {k:?} {i},{j} ({form}): {} at {:.1?}{}", h.act, h.p, if h.by { " behind a door" } else { "" })); } true } } });
        } } } (lost, n, climbs, by) })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
    for (l, a, c, b) in found { lost.extend(l); n += a; climbs += c; for (k, v) in b { let e = by.entry(k).or_default(); e[0] += v[0]; e[1] += v[1]; } }
    println!("{n} things in reach, {climbs} of them by climbing; {} out of reach", lost.len()); for l in lost.iter().take(60) { println!("  {l}"); } println!("{by:?}");
    assert!(n > 500 && lost.len() * 300 < n);
}

/// How well the likeliest guess does, when all one knows is the row.
fn guess(t: &BTreeMap<String, BTreeMap<String, usize>>) -> f32 { let (mut hit, mut all) = (0, 0); for r in t.values() { hit += r.values().max().unwrap(); all += r.values().sum::<usize>(); } hit as f32 / all as f32 }
fn show(name: &str, t: &BTreeMap<String, BTreeMap<String, usize>>) { println!("{name}"); for (k, r) in t { println!("  {k:18} {:3} {}", r.values().sum::<usize>(), r.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")); } }
fn turned(t: &BTreeMap<String, BTreeMap<String, usize>>) -> BTreeMap<String, BTreeMap<String, usize>> { let mut o: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new(); for (a, r) in t { for (b, n) in r { *o.entry(b.clone()).or_default().entry(a.clone()).or_default() += n; } } o }

/// The article these places follow asks that no curiosity give away what comes of it, that no form give away what a place is, and that inside and outside be joined in more ways than one.
#[test]
fn nothing_gives_itself_away() {
    let (mut gives, mut forms): (BTreeMap<String, BTreeMap<String, usize>>, BTreeMap<String, BTreeMap<String, usize>>) = Default::default(); let mut ways = [0usize; 2]; let mut uses = [0usize; 2];
    for seed in 0..8 { let mut w = World::new(seed); for i in -8..8 { for j in -8..8 { let k = w.kind(i, j); if matches!(k, Kind::Empty | Kind::Geyser) { continue; } let (mut v, mut b) = (vec![], vec![]); let (t, known) = sites::build_known(&mut w, i, j, &mut v, &mut b);
        for (how, what) in &known { if *how != "latch" { *gives.entry(how.to_string()).or_default().entry(what.to_string()).or_default() += 1; } }
        let form = part(&t, "\"form\":\"", "\""); if ["Vault", "Sky", "Shrine", "Landmark", "Relic"].contains(&format!("{k:?}").as_str()) { *forms.entry(form.into()).or_default().entry(format!("{k:?}")).or_default() += 1; }
        if k != Kind::Town && k != Kind::Table { // doors that open on the outside, and things to do that are not all of one sort
            let doors = known.iter().filter(|q| q.0 == "latch").count(); if known.iter().any(|q| !["open", "cairn", "slab", "earth"].contains(&q.0)) { ways[1] += 1; ways[0] += (doors > 0) as usize; }
            let acts: std::collections::BTreeSet<String> = hots(&t).into_iter().map(|h| h.act).collect(); uses[1] += 1; uses[0] += (acts.len() + !part(&t, "\"folk\":[", "],\"smokes\"").is_empty() as usize > 1) as usize; }
    } } }
    show("what one does, and what comes of it", &gives); show("how a place looks, and what it is", &forms); let back = turned(&gives); let (a, c, d) = (guess(&gives), guess(&back), guess(&forms));
    let least = |t: &BTreeMap<String, BTreeMap<String, usize>>| t.values().map(|r| r.len()).min().unwrap(); let few = turned(&forms);
    println!("each curiosity leads to {} outcomes or more, each outcome comes of {} curiosities or more; the best guess at what comes of one is right {:.0}%, and the other way {:.0}%", least(&gives), least(&back), a * 100., c * 100.); println!("a kind can be guessed from its form {:.0}% of the time, against {:.0}% knowing nothing", d * 100., few.values().map(|r| r.values().sum::<usize>()).max().unwrap() as f32 * 100. / few.values().flat_map(|r| r.values()).sum::<usize>() as f32);
    println!("{} of {} places with something shut have another way in; {} of {} have more than one sort of thing to do", ways[0], ways[1], uses[0], uses[1]);
    assert!(least(&gives) >= 7 && least(&back) >= 6 && a < 0.3 && c < 0.3 && d < 0.5); assert!(ways[0] * 5 > ways[1]);
}

/// Things that make towns and farms the same as they were yesterday: a place asked for twice, after going elsewhere, is the same to the last block.
#[test]
fn places_repeat_exactly() { for seed in [2, 5] { let once = |far: bool| { let mut w = World::new(seed); if far { let _ = w.height(9000., -4000.); } let mut all = vec![]; for i in -4..4 { for j in -4..4 { let (mut v, mut b) = (vec![], vec![]); let t = sites::build(&mut w, i, j, &mut v, &mut b); all.push((t, v, b)); } } all }; assert!(once(false) == once(true)); } }

/// A rule given no height grows as high as the sky. Whatever is thin and tall must be something that is meant to be: a mast, a rope, a chimney.
#[test]
fn nothing_runs_up_into_the_sky() {
    let mut odd = vec![]; let mut n = 0;
    for seed in [1, 2, 7, 21] { let mut w = World::new(seed); for i in -7..7 { for j in -7..7 { let k = w.kind(i, j); if matches!(k, Kind::Empty | Kind::Town) { continue; } n += 1; let (mut v, mut b) = (vec![], vec![]); let t = sites::build(&mut w, i, j, &mut v, &mut b); let names: Vec<&str> = part(&t, "\"pieces\":[", "]").split(',').collect();
        for q in b.chunks(12) { let name = names[q[7] as usize / 2048]; let upright = q[7] as u32 % 128 / 32 == 0 || q[3].abs() > 1.2; let mut h = [q[4], q[5], q[6]]; let tall = h[1] * 2.; h.sort_by(|a, b| a.total_cmp(b)); if upright && tall > 5. && h[1] < 0.4 && !["mark afar", "deck house", "mast", "stage", "derrick", "limb", "needle", "chimney", "shaft", "wall", "corner", "dress"].iter().any(|w| name.contains(w)) { odd.push(format!("world {seed} {k:?} {i},{j}: {name} {tall:.0} m")); } }
    } } }
    odd.sort(); odd.dedup(); for o in odd.iter().take(20) { println!("  {o}"); } println!("{} in {n} places", odd.len()); assert!(odd.is_empty());
}
