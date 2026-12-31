// cargo run --release --example trail -- seed  : the sections of a mountain's trail, and what is asked for on each
fn main() {
    let seed = std::env::args().nth(1).map_or(7, |s| s.parse().unwrap()); let m = gen::mountain::Mountain::new(seed);
    for s in &m.stretches { println!("{:5.1} m up to {:5.1}, {:3.0} m long, {:3.0} m from the middle: {}", s.low, s.high, s.long, s.from[0].hypot(s.from[1]), s.moves.iter().map(|m| m.name()).collect::<Vec<_>>().join(" + ")); }
}
