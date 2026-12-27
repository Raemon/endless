//! What comes up where the ground of a haunted wood has gone bad, each about a metre high; and the fire one starts by.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::TAU;

pub const KINDS: usize = 6;
const PITCH_BLACK: V3 = [0.004; 3];

struct Ground { m: Mesh, g: Rng, seed: u32, black: V3, raw: V3, bone: V3 }

pub fn growth(kind: usize, seed: u32) -> Mesh {
    let g = Rng::new(hash(seed, kind as i32, 0, 1202));
    let mut on = Ground { m: Mesh::new(), g, seed, black: hex(0x17131a), raw: hex(0x4a1816), bone: mul(hex(0xb9ab8c), 0.7) };
    [Ground::thorns, Ground::ribs, Ground::sores, Ground::watchers, Ground::roots, Ground::hung][kind](&mut on);
    on.m
}

impl Ground {
    fn thorns(&mut self) {
        for i in 0..7 {
            let a = i as f32 * 0.9 + self.g.r(-0.3, 0.3);
            let (out, high) = (self.g.r(0.2, 0.9), self.g.r(0.5, 1.5));
            let at = |far: f32, up: f32| [a.sin() * far, up, a.cos() * far];
            self.m.col(self.black).tube(&[at(0.12, -0.15), at(out * 0.8, high * 0.55), at(out, high), at(out * 0.7, high * 1.15)], &[0.1, 0.07, 0.035, 0.004], 6);
        }
    }

    fn ribs(&mut self) {
        for i in 0..12 {
            let (s, z) = (if i % 2 == 0 { 1. } else { -1. }, ((i / 2) as f32 - 2.5) * 0.3);
            let high = 0.75 + 0.45 * (1. - (z * 0.8).powi(2));
            let curve = [[s * 0.42, -0.2, z], [s * 0.62, high * 0.55, z + 0.03], [s * 0.36, high * 0.98, z + 0.06], [s * 0.08, high * 1.06, z + 0.08]];
            self.m.col(mul(self.bone, self.g.r(0.8, 1.1))).tube(&curve, &[0.05, 0.055, 0.04, 0.012], 5);
        }
    }

    fn sores(&mut self) {
        for _ in 0..11 {
            let (a, d, r) = (self.g.r(0., TAU), self.g.r(0., 0.6), self.g.r(0.07, 0.3));
            let y = r * self.g.r(0.2, 0.9);
            self.m.col(lerp(self.raw, hex(0x6a4a30), self.g.f() * 0.6));
            self.m.at(Xf::ID.mv(a.sin() * d, y, a.cos() * d), |m| m.blob(r, r * 1.1, r, 8, 0.1, self.seed));
        }
    }

    /// Stalks that seem to look.
    fn watchers(&mut self) {
        for i in 0..5 {
            let (a, high) = (i as f32 * 1.3, self.g.r(0.7, 1.9));
            let (lx, lz) = (self.g.r(-0.3, 0.3), self.g.r(-0.3, 0.3));
            let sway = |t: f32| [a.sin() * 0.25 + lx * t * t + 0.05 * (t * 9. + a).sin(), high * t - 0.1, a.cos() * 0.25 + lz * t * t + 0.05 * (t * 8.).cos()];
            let stalk: Vec<V3> = (0..=6).map(|k| sway(k as f32 / 6.)).collect();
            self.m.col(lerp(self.black, self.raw, 0.4)).tube(&stalk, &[0.06, 0.05, 0.045, 0.04, 0.032, 0.026, 0.02], 6);
            self.eye(stalk[6]);
        }
    }

    fn eye(&mut self, at: V3) {
        self.m.glow(hex(0xd8d0b8), 0.3).at(Xf::ID.mv(at[0], at[1], at[2]), |m| m.blob(0.085, 0.085, 0.085, 8, 0., 1));
        self.m.col(PITCH_BLACK).at(Xf::ID.mv(at[0], at[1] + 0.02, at[2] + 0.06), |m| m.blob(0.045, 0.05, 0.04, 6, 0., 1));
    }

    fn roots(&mut self) {
        for i in 0..8 {
            let (a, far) = (i as f32 / 8. * TAU + self.g.r(-0.2, 0.2), self.g.r(0.9, 2.));
            let along = |t: f32| { let w = a + 0.5 * (t * 4. + i as f32).sin() * t; [w.sin() * far * t, 0.24 * (1. - t) + 0.07 * (t * 11.).sin() * (1. - t) - 0.05, w.cos() * far * t] };
            let root: Vec<V3> = (0..=6).map(|k| along(k as f32 / 6.)).collect();
            self.m.col(lerp(self.black, self.raw, 0.25 * self.g.f())).tube(&root, &[0.17, 0.13, 0.11, 0.085, 0.06, 0.035, 0.008], 6);
        }
    }

    /// Something in a sac, hung from a crook.
    fn hung(&mut self) {
        let high = self.g.r(1.2, 2.2);
        let hook = [0.85, high * 0.92, 0.];
        self.m.col(self.black).tube(&[[0., -0.2, 0.], [0.12, high * 0.5, 0.05], [0.5, high, 0.], hook], &[0.09, 0.07, 0.045, 0.02], 6);
        self.m.tube(&[hook, [0.85, high * 0.7, 0.]], &[0.012, 0.012], 4);
        self.m.col(lerp(self.raw, hex(0x6c5a48), 0.5)).at(Xf::ID.mv(0.85, high * 0.45, 0.), |m| m.blob(0.17, high * 0.27, 0.17, 10, 0.12, self.seed));
    }
}

/// Its pit and its flame, apart, so that the flame can move.
pub fn hearth() -> (Mesh, Mesh) { (pit(), flame()) }

fn pit() -> Mesh {
    let mut m = Mesh::new();
    for i in 0..9 {
        let a = i as f32 / 9. * TAU;
        m.col(mul(hex(0x6f6a62), 0.8 + 0.05 * (i % 4) as f32)).at(Xf::ID.mv(a.sin() * 0.62, 0.08, a.cos() * 0.62), |m| m.blob(0.17, 0.14, 0.15, 7, 0.16, i));
        if i < 6 { m.col(hex(0x2a1c14)).tube(&[[a.sin() * 0.5, 0.05, a.cos() * 0.5], [-a.sin() * 0.05, 0.42, -a.cos() * 0.05]], &[0.075, 0.05], 6); }
    }
    m
}

/// Tongues, the tallest and brightest in the middle.
fn flame() -> Mesh {
    let mut m = Mesh::new();
    for i in 0..9 {
        let (a, t) = (i as f32 * 2.4, i as f32 / 8.);
        let (out, high) = (0.24 * (1. - t), mix(0.35, 0.95, t));
        let curl = |up: f32| [a.sin() * out + 0.07 * (up * 6. + a).sin(), 0.12 + high * up, a.cos() * out + 0.07 * (up * 5. + a * 2.).cos()];
        m.glow(lerp(hex(0xc8380c), hex(0xffa838), t * t), mix(0.3, 0.6, t)).tube(&[curl(0.), curl(0.3), curl(0.65), curl(1.)], &[0.05, 0.1, 0.055, 0.004], 6);
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn growths_are_sound() {
        for kind in 0..KINDS { let v = growth(kind, 3).v; assert!(!v.is_empty() && v.iter().all(|x| x.is_finite())); }
        assert!(!hearth().1.v.is_empty());
    }
}
