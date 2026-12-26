//! What must hold for everything people build, whatever the grammar comes to say.
use gen::grammar::{self, Grammar, Habit};
use gen::grow::{Maker, VOCABULARY};
use gen::house::{self, Built, Job, State};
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
    house::build(m, &Job { plot: [-size.0 / 2., -size.1 / 2., size.0 / 2., size.1 / 2.], face: seed as usize % 4, rule, tags, low: f, high: f, state: State { lived: true, ..Default::default() }, party: [false; 4], seed })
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
    for (k, (_, _, f)) in all.iter().enumerate() { let mut m = Maker::new(k as u32, f.habit.clone(), f.look.clone()); let pen = m.pen(); let l = lay(&mut m, "town", 43., k % 4, pen); let rects: Vec<_> = l.lots.iter().map(|l| l.r).chain(l.greens.iter().map(|g| g.0)).chain(l.ways.iter().map(|w| w.0)).collect(); assert_eq!(overlaps(&rects), 0); assert!(l.lots.len() >= 8, "only {} plots", l.lots.len()); assert!(l.ways.iter().any(|w| w.2 == "square")); }
}

#[test]
fn every_room_can_be_walked_to() {
    let all = folks(5); let (mut rooms, mut ways, mut worst, mut storeys) = (0, 0, vec![], 0);
    for k in 0..500 { let (_, _, f) = &all[k as usize % all.len()]; let mut m = Maker::new(k, f.habit.clone(), f.look.clone()); let b = raise(&mut m, f, ["house", "house", "hall", "farmhouse", "millhouse"][k as usize % 5], size(k), k);
        assert!(b.door.is_some(), "building {k} has no way in"); rooms += b.rooms; ways += b.ways.len(); if b.ways.len() < b.rooms { worst.push(k); } storeys += b.ways.iter().filter(|w| (w.last().unwrap()[1] - w[0][1]).abs() > 1.).count(); }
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
