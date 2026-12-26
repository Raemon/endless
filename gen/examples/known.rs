//! What there is to be found, in numbers: cargo run --release --example known -- worlds
use gen::{sites, world::*};
use std::collections::BTreeMap;
fn main() {
    let worlds: u32 = std::env::args().nth(1).map_or(4, |a| a.parse().unwrap()); let mut by: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new(); let mut forms: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new(); let mut n: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();
    for seed in 0..worlds { let mut w = World::new(seed); for i in -9..9 { for j in -9..9 { let k = w.kind(i, j); if k == Kind::Empty { continue; } let (mut v, mut b) = (vec![], vec![]); let (t, known) = sites::build_known(&mut w, i, j, &mut v, &mut b); let form = t.split("\"form\":\"").nth(1).unwrap().split('"').next().unwrap().to_string();
        let e = n.entry(format!("{k:?}")).or_default(); e.0 += 1; e.1 += b.len() / 12; e.2 = e.2.max(b.len() / 12); if !form.is_empty() { *forms.entry(form).or_default().entry(format!("{k:?}")).or_default() += 1; } for (how, gives) in known { *by.entry(how.into()).or_default().entry(gives.into()).or_default() += 1; } } } }
    for (k, (n, sum, most)) in n { println!("{k:9} {n:4}  {:6} blocks, most {most}", sum / n); } for (k, v) in by.iter().chain(&forms) { println!("{k:18} {:?}", v); }
}
