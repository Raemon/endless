//! The numbers and lists that the page has to know as well. build.sh writes them into site/generator.js as `SHARED`, so there is one copy of each, here or where it is named.
use crate::{crags, flora, laws, people, sites, tex, tools, world};

/// What each number of a record is, in order. The page gets the place of each by its name, and `n`, how many there are.
pub const BLOCK: [&str; 12] = ["x", "y", "z", "turn", "wide", "high", "deep", "kind", "r", "g", "b", "glow"]; // sites::pack
pub const VERTEX: [&str; 7] = ["x", "y", "z", "r", "g", "b", "glow"]; // mesh::Mesh
pub const PLANT: [&str; 10] = ["x", "y", "z", "turn", "size", "slot", "i", "j", "age", "wind"]; // lib::chunk, buffer 3
pub const LIE: [&str; 6] = ["level", "bank", "fx", "fz", "temp", "woods"]; // lib::chunk, buffer 4: for each vertex, some of what SPOT says
pub const SPOT: [&str; 10] = ["h", "level", "bank", "fx", "fz", "temp", "woods", "slope", "dx", "dz"]; // lib::spot

pub fn json() -> String {
    let places = |of: &[&str]| format!("{{{},\"n\":{}}}", of.iter().enumerate().map(|(i, n)| format!("\"{n}\":{i}")).collect::<Vec<_>>().join(","), of.len());
    let kinds = (0u8..).map_while(world::Kind::numbered).map(|(name, k)| format!("\"{name}\":{k}")).collect::<Vec<_>>().join(",");
    format!("{{\"CELL\":{},\"SPAN\":{},\"KIND\":{{{kinds}}},\"MATTER\":{:?},\"PACK\":{:?},\"TOOLS\":{:?},\"WRAPS\":{:?},\"SPECIMENS\":{},\"POOL\":{},\"DEAD\":{},\"KINS\":{},\"EACH\":{},\"GREEN\":{},\"NEAR\":{},\"SINK\":{:?},\"EDGE\":{},\"FINE\":{},\"SPLITS\":{},\"LAYERS\":{},\"GROWTHS\":{},\"LAWS\":{:?},\"BLOCK\":{},\"VERTEX\":{},\"PLANT\":{},\"LIE\":{},\"SPOT\":{}}}",
        world::CELL, people::SPAN, people::MATTER, sites::PACK, tools::TOOLS, tools::WRAPS, tools::SPECIMENS, flora::POOL, flora::DEAD, flora::KINS, flora::EACH, crate::shoot::SIZE, crags::NEAR, crags::SINK, crags::EDGE, crags::FINE, crags::SPLITS, tex::LAYERS, crate::horrors::GROWTHS, laws::NAMES, places(&BLOCK), places(&VERTEX), places(&PLANT), places(&LIE), places(&SPOT))
}
