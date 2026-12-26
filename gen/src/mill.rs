//! A water mill. Water runs from a spring through gates. Each gate sends it left or right; one outfall turns a wheel, and the wheel lifts a lid.
use crate::house::{Job, State};
use crate::mesh::*;
use crate::sites::{Place, B};
use std::f32::consts::{PI, TAU};

/// Turned round the middle by quarters.
pub fn turned(p: [f32; 2], n: usize) -> [f32; 2] { match n { 0 => p, 1 => [p[1], -p[0]], 2 => [-p[0], -p[1]], _ => [-p[1], p[0]] } }

pub fn mill(b: &mut B, p: &mut Place) {
    let (st, quarter, face) = (p.st, p.quarter, p.face()); let (rock, pale, trunk, acc) = (p.rock, p.pale, p.trunk, p.acc); let g = &mut p.g;
    let deep = 2 + (g.yes(0.45)) as usize; let leaves = 1usize << deep; let goal = g.n(leaves); let mut order: Vec<usize> = (0..leaves).collect(); g.shuffle(&mut order); // the last runs cross over one another
    let wide = 30f32; let xy = |lv: usize, k: usize| -> V3 { let n = (1usize << lv) as f32; [((k as f32 + 0.5) / n - 0.5) * wide * [0.6, 0.72, 0.86, 1.][lv + 3 - deep], 2.5 - lv as f32 * 0.42, -13. + lv as f32 * 6.6] };
    let turn = |p: V3| [p[0] * face.cos() + p[2] * face.sin(), p[1], -p[0] * face.sin() + p[2] * face.cos()];
    let mut runs: Vec<(V3, V3)> = vec![([0., 2.75, -17.], xy(0, 0))]; // run 0 feeds gate 0; then two runs per gate
    for lv in 0..deep { for k in 0..1usize << lv { for side in 0..2 { let a = xy(lv, k); let last = lv + 1 == deep; let mut e = xy(lv + 1, if last { order[k * 2 + side] } else { k * 2 + side }); if last { e[1] += 0.42 * ((k * 2 + side) % 3) as f32 - 0.3; e[2] += 3.4; } runs.push((a, e)); } } }
    let stone = lerp(rock, pale, 0.5);
    for (a, e) in runs.iter() { let d = sub(*e, *a); let ln = d[0].hypot(d[2]); let yaw = d[0].atan2(d[2]); let tilt = (-d[1]).atan2(ln); let full = len(d);
        b.part("run", turn(*a), face + yaw, |m| m.at(Xf::ID.rx(tilt), |m| { m.col(stone); m.at(Xf::ID.mv(0., -0.28, full / 2.), |m| m.bx(0.95, 0.16, full + 0.5)); for s in [-0.4f32, 0.4] { m.at(Xf::ID.mv(s, -0.12, full / 2.), |m| m.bx(0.15, 0.34, full + 0.5)); } }));
        b.part("legs", turn([0.; 3]), face, |m| { m.col(mul(stone, 0.85)); let k = (full / 4.) as usize + 1; for i in 0..k { let t = (i as f32 + 0.6) / k as f32; let p = lerp(*a, *e, t); m.at(Xf::ID.mv(p[0], -0.6, p[2]).ry(yaw), |m| m.bx(0.5, (p[1] + 0.35).max(0.3), 0.5)); } });
        b.part("stream", turn(*a), face + yaw, |m| m.at(Xf::ID.rx(tilt), |m| { m.glow(hex(0x5fa3b0), 0.12); let k = 10; for i in 0..k { let (u, v) = (i as f32 / k as f32 * full, (i + 1) as f32 / k as f32 * full); m.quad([-0.32, 0.05, u], [0.32, 0.05, u], [0.32, 0.05, v], [-0.32, 0.05, v]); } })); }
    b.part("spring", turn([0., 0., -18.2]), face, |m| { m.col(stone).lathe(&[(1.9, -0.6), (1.7, 2.7), (1.85, 2.95), (1.35, 2.95), (1.35, 2.6)], 14); m.glow(hex(0x5fa3b0), 0.12).at(Xf::ID.mv(0., 2.78, 0.), |m| m.lathe(&[(1.36, 0.), (0., 0.)], 14)); });
    let sp = turn([0., 0., -18.2]); b.cyl(sp[0], sp[2], 1.8, -1., 2.9);
    let mut id = 0; for lv in 0..deep { for k in 0..1usize << lv { let p = xy(lv, k); let q = turn(p);
        b.part("gate", [q[0], q[1] + 0.05, q[2]], face, |m| { m.col(trunk).at(Xf::ID.mv(0., -0.12, 0.3), |m| m.bx(0.08, 0.5, 0.95)); m.beam([0., 0.2, 0.], [0., 0.75, 0.], 0.05, 6); });
        b.part("lever", turn([p[0], 0., p[2] - 1.15]), face, |m| { m.col(hex(0x4a4652)).bx(0.3, 0.7, 0.3); m.at(Xf::ID.mv(0., 0.65, 0.), |m| { m.col(trunk).beam([0., 0., 0.], [0., 0.8, 0.], 0.045, 6); m.col(acc).at(Xf::ID.mv(0., 0.85, 0.), |m| m.blob(0.1, 0.1, 0.1, 9, 0., 1)); }); });
        let hp = turn([p[0], 1.1, p[2] - 1.15]); b.hot("gate", hp, 3.6, "Turn the gate", &id.to_string()); id += 1; } }
    let e = runs[runs.len() - leaves + goal].1; let wp = turn([e[0], 1.15, e[2] + 1.25]);
    b.part("wheel", wp, face, |m| { m.col(trunk); m.at(Xf::ID.ry(PI / 2.), |m| { m.torus(1.25, 0.07, 18, 5, 0., TAU); }); for i in 0..10 { let a = i as f32 / 10. * TAU; m.beam([0.; 3], [0., a.sin() * 1.2, a.cos() * 1.2], 0.045, 4); m.at(Xf::ID.mv(0., a.sin() * 1.22, a.cos() * 1.22).rx(-a), |m| m.bx(0.8, 0.05, 0.3)); } m.beam([-0.8, 0., 0.], [0.8, 0., 0.], 0.08, 6); });
    b.part("frame", [wp[0], 0., wp[2]], face, |m| { m.col(stone); for s in [-0.75f32, 0.75] { m.at(Xf::ID.mv(s, -0.4, 0.), |m| m.bx(0.3, 1.7, 0.6)); } });
    for (k, (_, q)) in runs[runs.len() - leaves..].iter().enumerate() { if k != goal { b.part("drain", turn([q[0], 0., q[2] + 0.9]), face, |m| { m.col(mul(stone, 0.8)).lathe(&[(1., -0.4), (0.95, 0.22), (0.75, 0.22), (0.7, -0.1), (0., -0.1)], 12); }); } }
    let v = turn([e[0], 0., e[2] + 4.2]); b.part("vault", v, face, |m| { m.col(stone); for (x, z, w, d) in [(0., -0.75, 1.9, 0.25), (0., 0.75, 1.9, 0.25), (-0.83, 0., 0.25, 1.5), (0.83, 0., 0.25, 1.5)] { m.at(Xf::ID.mv(x, -0.4, z), |m| m.bx(w, 1.2, d)); } });
    b.part("lid", [v[0], 0.8, v[2]], face, |m| { m.col(mul(stone, 1.08)).bx(2.05, 0.2, 1.9); m.col(acc).at(Xf::ID.mv(0., 0.2, 0.), |m| m.cyl(0.3, 0.3, 0.03, 14)); }); b.cyl(v[0], v[2], 1., -1., 0.9);
    let set: Vec<u32> = (0..id).map(|_| g.n(2) as u32).collect();
    b.say("works", &format!("{{\"deep\":{deep},\"goal\":{goal},\"set\":{set:?},\"vault\":[{},{}]}}", v[0], v[2]));

    // the miller's house stands to one side
    let c = turned([12.6, -11.6], quarter); let half = 4.2; let folk = &st.founders; let state = State { ruin: p.gone, stained: true, lived: p.lived, ..Default::default() };
    b.build(&Job { plot: [c[0] - half, c[1] - half, c[0] + half, c[1] + half], face: quarter, rule: "millhouse", tags: &["store", "milling"], low: folk, high: folk, state, party: [false; 4], closed: [false; 4], seed: p.s.seed ^ 3 });
}
