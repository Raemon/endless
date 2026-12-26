//! What must hold for everything people build, whatever the grammar comes to say.
use gen::grammar::{self, Grammar, Habit};
use gen::grow::{Maker, VOCABULARY};
use gen::house::{self, Built, Job, State};
use gen::kit::Block;
use gen::noise::hash;
use gen::people::{Folk, Style};
use gen::town::{lay, overlaps};
use gen::world::{Kind, World};
use std::collections::{BTreeMap, BTreeSet};

/// Building folk from several worlds, with the seed each was found in.
fn folks(worlds: u32) -> Vec<(u32, usize, Folk)> {
    let mut v = vec![];
    for seed in 0..worlds { let mut w = World::new(seed); for i in -1..2 { for j in -1..2 { let d = w.domain(i * 5, j * 5); let s = &d.story; v.push((seed, s.people, Folk { habit: s.founders.habit.clone(), look: s.founders.look.clone() })); } } }
    v
}
fn raise(m: &mut Maker, f: &Folk, rule: &str, size: (f32, f32), seed: u32) -> Built {
    let tags: &[&str] = &[["home", "store", "tavern", "smithy", "books"][seed as usize % 5]];
    house::build(m, &Job { plot: [-size.0 / 2., -size.1 / 2., size.0 / 2., size.1 / 2.], face: seed as usize % 4, rule, tags, low: f, high: f, state: State { lived: true, ..Default::default() }, party: [false; 4], closed: [false; 4], seed, hide: (seed % 3 == 0).then_some(house::Want { level: seed as usize % 5, bench: None }) })
}
fn size(seed: u32) -> (f32, f32) { (7.5 + (hash(seed, 1, 0, 1) % 55) as f32 / 10., 9. + (hash(seed, 2, 0, 1) % 45) as f32 / 10.) }

#[test]
fn the_grammar_reads() { let (rules, ways) = grammar::world().size(); println!("{rules} rules, {ways} ways for them to go"); assert!(rules > 200); }

#[test]
fn a_bad_grammar_says_what_is_wrong() {
    let lines = "level world 1 1\nlevel people 1 1\nlevel town 1 1\nlevel building 1 1\n";
    for (bad, says) in [("a: blok", "line 5, in 'a': I do not know 'blok'. Did you mean 'block'?"), ("a: up { 1 block", "never closed"), ("a: 3 block | ", "nothing between two '|'"), ("a: @wod block", "'wod' is not something to build with"), ("a = 5..2", "runs backwards"), ("a: ?sunny block", "nothing ever sets the tag 'sunny'"), ("a: block\na: block", "already made at line 5"),
        ("a: out block", "expected a number"), ("a: out 1 b\nb = 2", "'b' is a number"), ("a by street: block", "there is no level 'street'"), ("a block", "expected ':' or '='"), ("a: across { block }", "expected a number, found 'block'"), ("  a: block", "there is no rule above it"), ("a: out 1", "needs something to work on"), ("block: a", "already means something"), ("a: up { 1 block; }", "I cannot read ';'")] {
        let text = if bad.starts_with(' ') { bad.to_string() } else { format!("{lines}{bad}") };
        let e = Grammar::parse(&text, &VOCABULARY).err().unwrap_or_else(|| panic!("this should not read: {bad}")); assert!(e.contains(says), "for {bad:?} it said {e:?}, not {says:?}");
    }
}

#[test]
fn no_two_buildings_are_alike() {
    let mut seen = BTreeSet::new(); let all = folks(4); let n = 360;
    for k in 0..n { let (_, _, f) = &all[k as usize % all.len()]; let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); raise(&mut m, f, "house", (9., 11.), k);
        // by shape alone, to the nearest hand, whatever the colours
        let mut b: Vec<String> = m.k.b.iter().filter(|b| b.h[0] * b.h[1] + b.h[1] * b.h[2] > 0.3).map(|b| format!("{:?}", [b.p, b.h].concat().iter().map(|v| (v * 10.).round() as i32).collect::<Vec<_>>())).collect(); b.sort(); assert!(seen.insert(b.join(" ")), "building {k} has been built before"); }
    assert_eq!(seen.len(), n as usize);
}

#[test]
fn pieces_do_not_overlap() {
    let all = folks(5); let (mut n, mut bodies) = (0, 0);
    for k in 0..400 { let (_, _, f) = &all[k as usize % all.len()]; let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); let b = raise(&mut m, f, ["house", "house", "hall", "farmhouse", "barn"][k as usize % 5], size(k), k); assert!(!b.bodies.is_empty(), "nothing was built"); assert_eq!(overlaps(&b.bodies), 0, "building {k}"); n += 1; bodies += b.bodies.len(); }
    println!("{:.1} bodies to a building", bodies as f32 / n as f32);
    // and in a town no plot, street or square lies on another
    for (k, (_, _, f)) in all.iter().enumerate() { let mut m = Maker::new(k as u32, f.habit.clone(), f.look.clone()); let pen = m.pen(); let l = lay(&mut m, "town", 43. * 0.92, Some(43.), k % 4, pen); let rects: Vec<_> = l.lots.iter().map(|l| l.r).chain(l.greens.iter().map(|g| g.0)).chain(l.ways.iter().map(|w| w.0)).collect(); assert_eq!(overlaps(&rects), 0); assert!(l.lots.len() >= 8, "only {} plots", l.lots.len()); assert!(l.ways.iter().any(|w| w.2 == "square")); }
}

/// Walks along some spots as a body with only its legs would: a box 0.56 wide and 1.75 high that steps up 0.42. Gives where it was stopped, and by what.
fn walk(blocks: &[Block], names: &[String], way: &[[f32; 3]]) -> Result<(), String> {
    let solid: Vec<_> = blocks.iter().filter(|b| (b.solid == 1 || b.solid == 3) && b.axis == 0).collect(); let mut at = way[0]; let r = 0.28;
    for to in &way[1..] { let n = ((to[0] - at[0]).hypot(to[2] - at[2]) / 0.05).ceil().max(1.) as usize; let from = at;
        for i in 1..=n { let t = i as f32 / n as f32; let (x, z) = (from[0] + (to[0] - from[0]) * t, from[2] + (to[2] - from[2]) * t); let near = |e: f32| solid.iter().filter(move |b| (b.p[0] - x).abs() < b.h[0] + e && (b.p[2] - z).abs() < b.h[2] + e);
            let floor = near(r - 0.02).map(|b| b.p[1] + b.h[1]).filter(|y| *y < at[1] + 0.42).fold(-0.02, f32::max); let y = floor.max(at[1] - 0.25);
            if let Some(b) = near(r - 0.02).find(|b| b.p[1] + b.h[1] > y + 0.43 && b.p[1] - b.h[1] < y + 1.75) { return Err(format!("at {x:.1} {y:.1} {z:.1} by {} {:.2?} {:.2?}", names[b.name()], b.p, b.h)); }
            at = [x, y, z]; } }
    let end = way.last().unwrap(); if (at[1] - end[1]).abs() > 0.3 { return Err(format!("came out at {:.1}, not {:.1}", at[1], end[1])); } Ok(())
}

#[test]
fn every_way_is_clear() {
    let all = folks(6); let (mut n, mut stuck) = (0, vec![]);
    for k in 0..400 { let (_, _, f) = &all[k as usize % all.len()]; let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); let b = raise(&mut m, f, ["house", "barrow", "hall", "farmhouse", "cross_barrow", "beacon", "keep", "precinct", "long_barrow", "banked_house", "tower_and_foot"][k as usize % 11], match k % 11 { 6 => (30., 30.), 5 => (5.6, 5.6), 0 | 2 | 3 => size(k), _ => (16. + (k % 5) as f32, 17.) }, k);
        for w in &b.ways { n += 1; if let Err(e) = walk(&m.k.b, &m.names.list, w) { stuck.push(format!("building {k}, {:.1?} to {:.1?}: {e}", w[0], w.last().unwrap())); } } }
    println!("{} of {n} ways are blocked", stuck.len()); for s in stuck.iter().take(30) { println!("  {s}"); } assert!(stuck.len() * 200 < n);
}

/// The same among everything else that stands at a place, for every kind of place with a house in it.
#[test]
fn every_way_is_clear_where_houses_stand() {
    let (mut n, mut stuck, mut towns) = (0, vec![], 0);
    for seed in 0..5 { let mut w = World::new(seed); let far = if seed > 2 { 15 } else { 0 }; for i in far - 7..far + 7 { for j in -7..7 { let kind = w.kind(i, j); if matches!(kind, Kind::Empty | Kind::Table | Kind::Geyser | Kind::Camp) { continue; }
        let (mut v, mut b) = (vec![], vec![]); let t = gen::sites::build(&mut w, i, j, &mut v, &mut b); towns += (kind == Kind::Town) as usize; let part = |a: &str, z: &str| { let k = t.find(a).unwrap() + a.len(); t[k..k + t[k..].find(z).unwrap()].to_string() };
        let names: Vec<String> = part("\"pieces\":[", "]").split(',').map(|s| s.trim_matches('"').to_string()).collect(); let ways = part("\"ways\":[", ",\"pieces\"");
        let blocks: Vec<Block> = b.chunks(12).map(|q| { let k = q[7] as usize; Block { p: [q[0], q[1], q[2]], h: [q[4], q[5], q[6]], mat: k % 32, c: [q[8], q[9], q[10]], glow: q[11], axis: k % 128 / 32, ang: q[3], solid: k % 512 / 128, room: k / 512 } }).collect();
        assert!(names.len() < 4096 && blocks.iter().all(|b| b.name() < names.len()), "a block with no name");
        for way in ways.trim_matches(|c| c == '[' || c == ']').split("],[").filter(|w| !w.is_empty()) { let p: Vec<f32> = way.split(',').map(|v| v.parse().unwrap()).collect(); let p: Vec<[f32; 3]> = p.chunks(3).map(|q| [q[0], q[1], q[2]]).collect(); let near: Vec<Block> = blocks.iter().filter(|b| (b.p[0] - p[0][0]).abs() < 40. + b.h[0] && (b.p[2] - p[0][2]).abs() < 40. + b.h[2]).copied().collect(); n += 1; if let Err(e) = walk(&near, &names, &p) { stuck.push(format!("world {seed} {kind:?} {i},{j}, {:.1?} to {:.1?}: {e}", p[0], p.last().unwrap())); } }
    } } }
    println!("{} of {n} ways are blocked, in {towns} towns and more", stuck.len()); for s in stuck.iter().take(30) { println!("  {s}"); } assert!(n > 1000 && stuck.len() * 200 < n);
}

/// Pairs of blocks with faces in the same plane, looking the same way and lying over one another: they would flicker.
fn flickers(m: &Maker) -> Vec<(String, f32)> {
    let mut by: BTreeMap<(usize, bool, i32), Vec<usize>> = BTreeMap::new(); let b = &m.k.b; let mut out = vec![];
    for (i, q) in b.iter().enumerate() { if q.axis != 0 || q.ang != 0. { continue; } for ax in 0..3 { for up in [false, true] { let f = q.p[ax] + if up { q.h[ax] } else { -q.h[ax] }; by.entry((ax, up, (f * 1000.).round() as i32)).or_default().push(i); } } }
    for ((ax, up, f), v) in by { let plane = f as f32 / 1000.; if ax == 1 && !up && plane < 0.06 { continue; } for (k, i) in v.iter().enumerate() { for j in &v[k + 1..] { let (p, q) = (&b[*i], &b[*j]); if p.c == q.c && p.mat == q.mat || p.name() == q.name() && p.mat == q.mat { continue; }
        let o = [1, 2].map(|e| { let a = (ax + e) % 3; let (lo, hi) = ((p.p[a] - p.h[a]).max(q.p[a] - q.h[a]), (p.p[a] + p.h[a]).min(q.p[a] + q.h[a])); (a, lo, hi) }); let area = (o[0].2 - o[0].1).max(0.) * (o[1].2 - o[1].1).max(0.); if area < 0.02 { continue; }
        // hidden, if something covers the middle of where they meet
        let mut c = [0f32; 3]; c[ax] = plane + if up { 0.004 } else { -0.004 }; for (a, lo, hi) in o { c[a] = (lo + hi) / 2.; } if b.iter().any(|z| (0..3).all(|a| (c[a] - z.p[a]).abs() < z.h[a])) { continue; }
        let mut n = [m.names.list[p.name()].as_str(), m.names.list[q.name()].as_str()].map(|n| n.rsplit('/').take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("/")); n.sort(); out.push((n.join(" on "), area)); } } }
    out
}

#[test]
fn nothing_flickers() {
    let all = folks(6); let mut by: BTreeMap<String, (usize, f32)> = BTreeMap::new(); let n = 160;
    for k in 0..n { let (_, _, f) = &all[k as usize % all.len()]; let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); raise(&mut m, f, ["house", "house", "hall", "farmhouse", "barn"][k as usize % 5], size(k), k); for (name, area) in flickers(&m) { let e = by.entry(name).or_default(); e.0 += 1; e.1 += area; } }
    let mut v: Vec<_> = by.into_iter().collect(); v.sort_by(|a, b| b.1 .1.total_cmp(&a.1 .1)); let sum: f32 = v.iter().map(|v| v.1 .1).sum(); println!("{:.2} square metres to a building", sum / n as f32); for (name, (n, a)) in v.iter().take(40) { println!("  {n:4} {a:7.2} {name}"); }
    assert!(sum / (n as f32) < 1.5);
}

#[test]
fn every_room_can_be_walked_to() {
    let all = folks(5); let (mut rooms, mut ways, mut worst, mut storeys) = (0, 0, vec![], 0);
    for k in 0..500 { let (_, _, f) = &all[k as usize % all.len()]; let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); let b = raise(&mut m, f, ["house", "house", "hall", "farmhouse", "millhouse"][k as usize % 5], size(k), k);
        assert!(!b.doors.is_empty(), "building {k} has no way in"); rooms += b.rooms; ways += b.ways.len() - b.more; if b.ways.len() - b.more < b.rooms { worst.push(k); } storeys += b.ways.iter().filter(|w| (w.last().unwrap()[1] - w[0][1]).abs() > 1.).count(); }
    println!("{rooms} rooms, {ways} with a way in, {storeys} stairs; not whole: {worst:?}"); assert!(rooms > 1500 && storeys > 200); assert_eq!(rooms, ways, "rooms with no way in, in {worst:?}");
}

/// How often each way of building is used, as shares.
fn manner(f: &Folk, seed: u32) -> BTreeMap<String, f32> {
    let mut by = BTreeMap::new(); let mut n = 0.;
    for k in 0..24 { let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); let b = raise(&mut m, f, "house", (9.5, 11.), hash(seed, k as i32, 0, 3)); let _ = b;
        // the plan, the roof and the wall are what can be told from afar
        for name in &m.names.list { for word in name.split('/').filter(|w| w.ends_with("house") || w.ends_with("roof")) { *by.entry(word.to_string()).or_insert(0.) += 1.; n += 1.; } } *by.entry(format!("wall {}", m.look.wall)).or_insert(0.) += 2.; *by.entry(format!("roof {}", m.look.roofm)).or_insert(0.) += 2.; n += 4.; }
    for v in by.values_mut() { *v /= n; } by
}
fn apart(a: &BTreeMap<String, f32>, b: &BTreeMap<String, f32>) -> f32 { let keys: BTreeSet<_> = a.keys().chain(b.keys()).collect(); keys.iter().map(|k| (a.get(*k).unwrap_or(&0.) - b.get(*k).unwrap_or(&0.)).abs()).sum::<f32>() / 2. }

#[test]
fn peoples_differ_more_than_their_towns_do() {
    // the same ground, so that only the people differ
    let base = folks(1).remove(0).2; let g = grammar::world(); let folk = |world: u32, people: u32, town: u32| { let mut h = Habit::new(g).bent(hash(world, 0, 7, 504)).bent(hash(world, people as i32, 7, 504)).bent(town); h.tags = base.habit.tags; let look = Style { ..base.look.clone() }; Folk { habit: h, look } };
    let (mut same, mut other, mut world) = (0., 0., 0.); let n = 14;
    for k in 0..n { let a = manner(&folk(k, 1, 11), 1); same += apart(&a, &manner(&folk(k, 1, 12), 2)) / n as f32; other += apart(&a, &manner(&folk(k, 2, 13), 3)) / n as f32; world += apart(&a, &manner(&folk(k + 50, 1, 14), 4)) / n as f32; }
    println!("apart: two towns of one people {same:.2}, two peoples {other:.2}, two worlds {world:.2}"); assert!(other > same * 1.35 && world > same * 1.35);
}

#[test]
fn the_same_seed_builds_the_same_town() {
    for seed in [1, 7] { let once = |far: bool| { let mut w = World::new(seed); if far { let _ = w.height(9000., -4000.); let _ = w.domain(30, 30); } let at = (-12..12).flat_map(|i| (-12..12).map(move |j| (i, j))).find(|p| w.kind(p.0, p.1) == Kind::Town).unwrap(); let (mut v, mut b) = (vec![], vec![]); let t = gen::sites::build(&mut w, at.0, at.1, &mut v, &mut b); (t, v, b) }; let (a, b) = (once(false), once(true)); assert!(a.0 == b.0 && a.1 == b.1 && a.2 == b.2); }
}

/// Pieces of a roof that touch nothing else. A few are let off: a merlon left on a broken parapet.
#[test]
fn nothing_hangs_in_the_air() {
    let (mut towns, mut loose) = (0, vec![]);
    for seed in [1, 2, 7, 8] { let mut w = World::new(seed); for i in -7..7 { for j in -7..7 { if w.kind(i, j) != Kind::Town { continue; } towns += 1;
        let (mut v, mut b) = (vec![], vec![]); let t = gen::sites::build(&mut w, i, j, &mut v, &mut b); let k = t.find("\"pieces\":[").unwrap() + 10; let names: Vec<&str> = t[k..k + t[k..].find(']').unwrap()].split(',').collect(); let q: Vec<&[f32]> = b.chunks(12).collect();
        let reach: Vec<_> = q.iter().map(|q| { let (s, c) = (q[3].sin().abs(), q[3].cos().abs()); let (x, y, z) = (q[4], q[5], q[6]); let h = match q[7] as u32 % 128 / 32 { 0 => [x * c + z * s, y, z * c + x * s], 1 => [x, y * c + z * s, z * c + y * s], _ => [x * c + y * s, y * c + x * s, z] }; [0, 1, 2].map(|k| (q[k] - h[k] - 0.02, q[k] + h[k] + 0.02)) }).collect();
        for (n, a) in reach.iter().enumerate() { let name = names[q[n][7] as usize / 2048]; if name.contains("roof") && a[1].1 > 3. && !reach.iter().enumerate().any(|(m, o)| m != n && (0..3).all(|k| a[k].0 < o[k].1 && a[k].1 > o[k].0)) { loose.push(format!("world {seed}, town {i},{j}: {name} at {:.1?}", &q[n][..3])); } }
    } } }
    println!("{} loose pieces in {towns} towns", loose.len()); for l in loose.iter().take(20) { println!("  {l}"); } assert!(loose.len() < towns);
}
