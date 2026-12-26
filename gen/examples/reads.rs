//! Checks the grammar alone, quickly: cargo run --example reads
fn main() { let text = std::fs::read_to_string("src/world.grammar").unwrap(); match gen::grammar::Grammar::parse(&text, &gen::grow::VOCABULARY) { Ok(g) => println!("{:?} rules and ways", g.size()), Err(e) => println!("{e}") } }
