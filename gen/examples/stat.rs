// Rock pieces and holds per square metre of steep ground, on nine steep squares of seed 7, relief .8, cliffs .9
use gen::*;
fn main(){ init(7,0.8,0.9,-1.,-1.,-1.,-1.,-1.,-1.);
 for (x,z) in [(11,-9),(35,7),(-42,-27),(-1,32),(-12,27),(-8,36),(-34,22),(37,23),(5,18)] { chunk(x,z,96.,48,0); let n=flen(4)/12; let f=unsafe{std::slice::from_raw_parts(fptr(4),n*12)}.to_vec(); let nor=unsafe{std::slice::from_raw_parts(fptr(1),49*49*3)}; let pos=unsafe{std::slice::from_raw_parts(fptr(0),49*49*3)};
  let area:f32=nor.chunks(3).map(|c| if c[1]<0.75 {4./c[1]} else {0.}).sum::<f32>(); let (lo,hi)=pos.chunks(3).fold((1e9f32,-1e9f32),|a,p|(a.0.min(p[1]),a.1.max(p[1])));
 holds(x,z,96.,48); let hand=flen(4)/12; let n=n+hand; let ha:f32=f.chunks(12).filter(|b| (b[7] as u32>>7)&3==1).map(|b| b[5]*2.).sum::<f32>()/((n-hand).max(1) as f32);
 println!("{x},{z}: body {} hand {hand} steep area {area:.0} height {:.0} mean piece {ha:.2} tall; body per m2 {:.2} hand {:.2}",n-hand,hi-lo,(n-hand) as f32/area,hand as f32/area); } }
