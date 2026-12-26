//! Water let down through gates. Each gate sends it left or right; one outfall turns a wheel, and whatever the wheel is geared to moves.
use crate::grow::{Pen, Space};
use crate::mesh::*;
use crate::puzzle::Flow;
use crate::sites::B;
use std::f32::consts::{PI, TAU};

/// Lays the channels out over a space, from a spring at its back to the outfalls at its front.
pub fn channels(b: &mut B, f: &Flow, sid: usize, s: &Space, pen: Pen) -> String {
    let look = b.m.look.clone(); let n = |b: &mut B, k: &str| b.m.number(k, pen); let (broad, big, drop) = (n(b, "channel_wide"), n(b, "wheel_big"), n(b, "channel_drop")); let ry = s.q as f32 * PI / 2.;
    let deep = f.deep; let leaves = 1usize << deep; let wide = s.w * 0.92; let long = (s.d - 7.6) / deep as f32; let top = 1.15 + drop * deep as f32 + 0.3; let stone = mul(look.stone, 0.85); let water = [0.12, 0.36, 0.43];
    // where a gate stands, or an outfall: across, up, forward
    let xy = |lv: usize, k: usize| -> V3 { let n = (1usize << lv) as f32; [((k as f32 + 0.5) / n - 0.5) * wide * [0.6, 0.72, 0.86, 1.][lv + 3 - deep] + s.w / 2., top - lv as f32 * drop, 3.4 + lv as f32 * long] };
    let mut runs: Vec<(V3, V3)> = vec![([s.w / 2., top + 0.25, 1.4], xy(0, 0))]; // run 0 feeds gate 0; then two runs to a gate
    for lv in 0..deep { for k in 0..1usize << lv { for side in 0..2 { let a = xy(lv, k); let last = lv + 1 == deep; let mut e = xy(lv + 1, if last { f.ends[k * 2 + side] } else { k * 2 + side }); if last { e[1] += 0.4 * ((k * 2 + side) % 3) as f32 - 0.25; e[2] += 0.5; } runs.push((a, e)); } } }
    let w = |p: V3| s.at(p[0], p[1], p[2]);
    for (i, (a, e)) in runs.iter().enumerate() {
        let d = sub(*e, *a); let flat = d[0].hypot(d[2]); let yaw = ry + d[0].atan2(d[2]); let tilt = (-d[1]).atan2(flat); let full = len(d);
        b.part_of(sid, "run", w(*a), yaw, |m| m.at(Xf::ID.rx(tilt), |m| { m.col(if i % 2 == 0 { stone } else { mul(stone, 1.1) }); m.at(Xf::ID.mv(0., -0.28, full / 2.), |m| m.bx(broad, 0.16, full + 0.3)); for s in [-0.5f32, 0.5] { m.at(Xf::ID.mv(s * (broad - 0.14), -0.12, full / 2.), |m| m.bx(0.14, 0.32, full + 0.3)); } }));
        b.part_of(sid, "stream", w(*a), yaw, |m| m.at(Xf::ID.rx(tilt), |m| { m.glow(water, 0.12); let k = 10; let q = broad / 2. - 0.13; for i in 0..k { let (u, v) = (i as f32 / k as f32 * full, (i + 1) as f32 / k as f32 * full); m.quad([-q, 0.05, u], [q, 0.05, u], [q, 0.05, v], [-q, 0.05, v]); } }));
        let legs = (full / 4.) as usize + 1; for k in 0..legs { let p = lerp(*a, *e, (k as f32 + 0.6) / legs as f32); let high = p[1] - 0.36; if high > 0.4 { b.grow("trestle", s.part(p[0] - 0.3, 0., p[2] - 0.3, 0.6, high, 0.6), pen); } }
    }
    let r = 1.3; b.grow("spring_head", s.part(s.w / 2. - r, 0., 1.5 - 2. * r + 0.2, 2. * r, top + 0.35, 2. * r), pen);
    let mut id = 0; for lv in 0..deep { for k in 0..1usize << lv { let p = xy(lv, k); let q = w(p);
        b.part_of(sid, "gate", [q[0], q[1] + 0.05, q[2]], ry, |m| { m.col(look.wood).at(Xf::ID.mv(0., -0.12, 0.3), |m| m.bx(0.08, 0.5, broad)); m.beam([0., 0.2, 0.], [0., 0.75, 0.], 0.05, 6); });
        b.grow("works_post", s.part(p[0] - 0.16, 0., p[2] - 1.5, 0.32, 0.72, 0.32), pen); b.part_of(sid, "lever", s.at(p[0], 0.7, p[2] - 1.34), ry, |m| { m.col(look.wood).beam([0., 0., 0.], [0., 0.8, 0.], 0.045, 6); m.col(look.paint).at(Xf::ID.mv(0., 0.85, 0.), |m| m.blob(0.1, 0.1, 0.1, 9, 0., 1)); });
        b.work(sid, id, s.at(p[0], 1.2, p[2] - 1.34)); id += 1; } }
    for (k, (_, q)) in runs[runs.len() - leaves..].iter().enumerate() {
        if k != f.goal { b.grow("little_basin", s.part(q[0] - 0.8, 0., q[2] + 0.2, 1.6, 0.6, 1.5), pen); continue; }
        // the one that does something
        let c = [q[0], big, q[2] + big]; let paddles = 7 + (broad * 5.) as usize;
        b.part_of(sid, "wheel", w(c), ry, |m| { m.col(look.wood); m.at(Xf::ID.ry(PI / 2.), |m| { m.torus(big, 0.07, 18, 5, 0., TAU); }); for i in 0..paddles { let a = i as f32 / paddles as f32 * TAU; m.beam([0.; 3], [0., a.sin() * big * 0.97, a.cos() * big * 0.97], 0.045, 4); m.at(Xf::ID.mv(0., a.sin() * big * 0.97, a.cos() * big * 0.97).rx(-a), |m| m.bx(0.8, 0.05, 0.3)); } m.beam([-0.8, 0., 0.], [0.8, 0., 0.], 0.08, 6); });
        for x in [-0.95, 0.65] { b.grow("works_post", s.part(c[0] + x, 0., c[2] - 0.3, 0.3, big + 0.15, 0.6), pen); }
    }
    String::new()
}
