//! The numbers and lists that the page has to know as well. build.sh writes them into site/generator.js as `SHARED`, so there is one copy of each, here or where it is named.
use crate::{crags, flora, kit, laws, people, sites, tex, tools, world};

/// What each number of a record is, in order. The page gets the place of each by its name, and `n`, how many there are.
pub const BLOCK: [&str; 12] = ["x", "y", "z", "turn", "wide", "high", "deep", "kind", "r", "g", "b", "glow"]; // sites::pack
pub const VERTEX: [&str; 7] = ["x", "y", "z", "r", "g", "b", "glow"]; // mesh::Mesh
pub const PLANT: [&str; 10] = ["x", "y", "z", "turn", "size", "slot", "i", "j", "age", "wind"]; // lib::chunk, buffer 3
pub const LIE: [&str; 7] = ["level", "bank", "fx", "fz", "temp", "woods", "hole"]; // lib::chunk, buffer 4: for each vertex, some of what SPOT says, and whether the ground is open there, over a cave or a cleft
pub const SPOT: [&str; 10] = ["h", "level", "bank", "fx", "fz", "temp", "woods", "slope", "dx", "dz"]; // lib::spot

/// Numbers that are both constants here and, by the same names, in `SHARED.WOOD` on the page.
macro_rules! named { ($module:ident $list:ident $($name:ident $value:expr;)*) => {
    pub mod $module { $(pub const $name: f32 = $value;)* }
    pub const $list: &[(&str, f32)] = &[$((stringify!($name), $value)),*];
} }

named! { wood WOOD
    FIRST 170.; FURTHEST 700.; CREEP_DAYS 12.; // its reach on the first morning, how much more it can grow, how slowly
    BAY 26.; BAY_U 47.; BAY_V 59.; BAY_TURN 1.3; // its edge goes in and out
    RIPPLE 14.; RIPPLE_UV 23.; RIPPLE_TURN 2.1;
    GLADE_FROM 0.7; GLADE_FULL 0.86; GLADE_U 29.; GLADE_V 34.; GLADE_TURN 1.7; // clearings
    HEART_FROM 30.; HEART_FULL 60.; // none so near the heart
    SHADE_FROM 25.; SHADE_FULL 80.; // metres in from the edge at which its crowns close
    BREADTH 1840.; CROWNS 230.; // of the map of where trees can stand: metres, and cells
}

pub fn json() -> String {
    let wood = WOOD.iter().map(|(name, v)| format!("\"{name}\":{v}")).collect::<Vec<_>>().join(",");
    let places = |of: &[&str]| format!("{{{},\"n\":{}}}", of.iter().enumerate().map(|(i, n)| format!("\"{n}\":{i}")).collect::<Vec<_>>().join(","), of.len());
    let kinds = (0u8..).map_while(world::Kind::numbered).map(|(name, k)| format!("\"{name}\":{k}")).collect::<Vec<_>>().join(",");
    format!("{{\"CELL\":{},\"SPAN\":{},\"KIND\":{{{kinds}}},\"MATTER\":{:?},\"PACK\":{:?},\"TOOLS\":{:?},\"WRAPS\":{:?},\"SPECIMENS\":{},\"POOL\":{},\"DEAD\":{},\"DEAD_AGE\":{},\"KINS\":{},\"EACH\":{},\"GREEN\":{},\"NEAR\":{},\"SINK\":{:?},\"EDGE\":{},\"BELOW\":{},\"OVER\":{},\"FINE\":{},\"SPLITS\":{},\"LAYERS\":{},\"GROWTHS\":{},\"WOOD\":{{{wood}}},\"LAWS\":{:?},\"BLOCK\":{},\"VERTEX\":{},\"PLANT\":{},\"LIE\":{},\"SPOT\":{},\"HOLD\":{{\"ROUGH\":{},\"EDGE\":{},\"NONE\":{},\"DEEP\":{},\"TALL\":{},\"SLANT\":{},\"STRAIGHT\":{},\"SLAT\":{},\"SLOPES\":{:?},\"THIN\":{},\"STEP\":{}}}}}",
        world::CELL, people::SPAN, people::MATTER, sites::PACK, tools::TOOLS, tools::WRAPS, tools::SPECIMENS, flora::POOL, flora::DEAD, flora::DEAD_AGE, flora::KINS, flora::EACH, crate::shoot::SIZE, crags::NEAR, crags::SINK, crags::EDGE, crags::BELOW, crags::OVER, crags::FINE, crags::SPLITS, tex::LAYERS, crate::growths::KINDS, laws::NAMES, places(&BLOCK), places(&VERTEX), places(&PLANT), places(&LIE), places(&SPOT), crags::ROUGH, crags::EDGE_TOP, kit::SMOOTH, crags::DEEP, crags::TALL, crags::SLANT, crags::STRAIGHT, crags::SLAT, kit::SLAT_SLOPES, kit::SLAT_THIN, kit::SLAT_STEP)
}
