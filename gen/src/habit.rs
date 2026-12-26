//! Tastes, handed down. A world leans some way in everything; a region bends that, a species bends it again, then a stand, then one plant.
//! So what grows or is made together belongs together, and still no two are the same. Everything is asked for by name.
use crate::mesh::{hex, lerp, V3};
use crate::noise::{chance, hash, mix, named};
use crate::world::Region;

/// A struct of plain numbers that can be crossed with another of its kind.
macro_rules! numbers {
    ($(#[$m:meta])* $name:ident { $($f:ident),* $(,)? }) => {
        $(#[$m])* #[derive(Clone, Copy, Debug, Default)] pub struct $name { $(pub $f: f32),* }
        impl $name {
            pub fn cross(&self, o: &Self, t: f32) -> Self { $name { $($f: self.$f + (o.$f - self.$f) * t),* } }
            /// Each number, by its name, changed.
            #[allow(dead_code)] pub fn each(&self, f: impl Fn(&str, f32) -> f32) -> Self { $name { $($f: f(stringify!($f), self.$f)),* } }
            #[allow(dead_code)] pub fn all(&self) -> Vec<f32> { vec![$(self.$f),*] }
        }
    };
}
pub(crate) use numbers;

#[derive(Clone)]
pub struct Habit { levels: Vec<(u32, f32)> }
impl Habit {
    pub fn new(seed: u32) -> Self { Habit { levels: vec![(seed, 1.)] } }
    /// What a region leans to in all that grows and lives there.
    pub fn of(r: &Region) -> Self { Habit::new(r.world).bend(r.seed, 0.85) }
    /// The next level down: `sway` is how far it may stray from the one above, 0 not at all, 1 anywhere.
    pub fn bend(&self, seed: u32, sway: f32) -> Self { let mut levels = self.levels.clone(); levels.push((seed, sway)); Habit { levels } }
    fn unit(seed: u32, k: i32, i: i32) -> f32 { chance(seed, k, i, 901) }
    /// Anywhere from 0 to 1, evenly over all the world's species, narrowly within one.
    pub fn f(&self, knob: &str) -> f32 {
        let k = named(knob) as i32; let mut x = 0.;
        for (s, sway) in &self.levels { x += (Self::unit(*s, k, 0) * 2. - 1.) * sway; x = x.rem_euclid(2.); if x > 1. { x = 2. - x; } }
        x
    }
    pub fn r(&self, knob: &str, a: f32, b: f32) -> f32 { mix(a, b, self.f(knob)) }
    pub fn yes(&self, knob: &str, p: f32) -> bool { self.f(knob) < p }
    /// One of several, each with its weight.
    pub fn pick<T: Copy>(&self, knob: &str, of: &[(f32, T)]) -> T {
        let k = named(knob) as i32;
        let score = |i: usize| of[i].0.max(1e-9).ln() + self.levels.iter().enumerate().map(|(l, (s, sway))| if l == 0 { -0.4 } else { -sway } * (-Self::unit(*s, k, i as i32 + 1).max(1e-6).ln()).max(1e-6).ln()).sum::<f32>();
        of[(0..of.len()).max_by(|a, b| score(*a).total_cmp(&score(*b))).unwrap()].1
    }
    pub fn n(&self, knob: &str, n: usize) -> usize { ((self.f(knob) * n as f32) as usize).min(n - 1) }
    /// Somewhere between two colours, a little lighter or darker.
    pub fn colour(&self, knob: &str, a: u32, b: u32) -> V3 { let c = lerp(hex(a), hex(b), self.f(knob)); let k = 0.85 + 0.3 * self.bend(77, 1.).f(knob); [c[0] * k, c[1] * k, c[2] * k] }
    pub fn seed(&self) -> u32 { self.levels.iter().fold(0, |h, l| hash(h, l.0 as i32, 0, 902)) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn what_is_handed_down_stays_close() {
        let world = Habit::new(5); let (mut near, mut far) = (0f32, 0f32);
        for i in 0..200 { let region = world.bend(i, 0.8); let kin = region.bend(900 + i, 0.1); near += (kin.f("x") - region.f("x")).abs(); far += (world.bend(i + 5000, 0.8).f("x") - region.f("x")).abs(); }
        println!("kin differ by {}, strangers by {}", near / 200., far / 200.); assert!(near * 3. < far);
        let mean = (0..400).map(|i| Habit::new(i).f("y")).sum::<f32>() / 400.; assert!((mean - 0.5).abs() < 0.05);
    }
}
