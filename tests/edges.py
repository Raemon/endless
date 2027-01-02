"""The whole of a long, clean edge of rock can be held, as it was not once: where somebody hung by a hand before one and could hold but the last five centimetres of it."""
from browser import *
t=T(1561482829,320,200,laws='.u1',init=SEEDED+UNPAINTED)
r=t.run("""const at=[487.35,35.2,1209.66],top=37.63,from=1209.3,to=1209.78;walk.place(...at);await H.stay(...at);
 // along the edge as it is drawn, every two centimetres: looked for from above, a little behind where it is known to run
 const drawn=[],held=[],l=limb;for(let z=from;z<to;z+=.02){const x=486.78-(z-1209.3)*.157,down=(x,z)=>38.2-Rocks.along({x,y:38.2,z,dx:0,dy:-1,dz:0,t:1.5});if(Math.abs(down(x-.05,z)-top)<.03&&down(x+.06,z)<top-.1)drawn.push([x,z])}
 const holds=ground.ledgesNear(486.75,1209.55,1,[],top-.05,top+.05).filter(L=>L.nx>0).flatMap(L=>{const o=[];for(let t=L.lo;t<=L.hi+.001;t+=.01)o.push(l.makeHold(L,t));return o});
 for(const [x,z] of drawn)held.push(holds.some(h=>Math.hypot(h.x-x,h.z-z)<.05));
 return {drawn:drawn.length,held:held.filter(Boolean).length}""")
print(r,flush=True); assert r['drawn']>18 and r['held']>=r['drawn']*.95,r
t.end()
