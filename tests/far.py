"""The line that marks a hold: clear on one that a click takes, half as clear on one looked at that is out of reach, and nowhere else."""
from browser import *
t=T(7,400,260,init=UNPAINTED); t.go(); t.step(10,.02)
t.run("""const l=walk.limb;let x=walk.me.x,z=walk.me.z;for(let k=0;k<400;k++){const px=walk.me.x+k%20*4-40,pz=walk.me.z+Math.floor(k/20)*4-40,q=Gen.now.spot(px,pz);if(q.slope<.12&&q.h>q.level+1&&walk.ground.query(px-3,q.h-1,pz-5,px+3,q.h+6,pz+6,[]).length===0){x=px;z=pz;break}}
 /* a wall with rails at head height and high over it, and open ground before it */
 const y=groundH(x,z);window.W0={x,y,z};walk.ground.addBoxes(new Float64Array([x-3,y-2,z-2,x+3,y+7,z-1,1, x-2,y+1.8,z-1,x+2,y+1.9,z-.86,1, x-2,y+4,z-1,x+2,y+4.1,z-.86,1]));
 /** Stands so far from the wall, looks at a spot that high on it, and tells what is marked: how clear each line is, and how high. */
 window.Far={marks(off,up){walk.place(W0.x,groundH(W0.x,W0.z-1+off)+.02,W0.z-1+off);for(let i=0;i<20;i++)walk.tick(1/60);return Far.look(up)},
 look(up){const e=l.eye;walk.me.yaw=Math.atan2(e.x-W0.x,e.z-W0.z+.86);walk.me.pitch=Math.atan2(W0.y+up-e.y,Math.hypot(e.x-W0.x,e.z-W0.z+.86));walk.tick(1/60);return Far.seen()},
 seen:()=>gripMarks.filter(m=>m.visible).map(m=>[m.material.opacity,+(m.position.y-W0.y).toFixed(1)]),
 click(){walk.press.hands[0]=true;for(let i=0;i<40;i++)walk.tick(1/60);return l.hands.filter(h=>h.state==='grip').length}}""")
def check(name,got,want): print(name.ljust(58),got,flush=True); assert got==want,(name,got,want)
near=t.ev("Far.marks(.45,1.9)"); print('in reach',near); CLEAR=near[0][0]; assert CLEAR>.5 and all(m==[CLEAR,1.9] for m in near)
HALF=CLEAR/2
check('one line, half as clear, on a hold too far off',t.ev("Far.marks(3.5,1.9)"),[[HALF,1.9]]); check('and a click there takes nothing',t.ev("Far.click()"),0)
check('on one too high',t.ev("Far.marks(1.2,4.1)"),[[HALF,4.1]]); check('and a click there takes nothing',t.ev("Far.click()"),0)
check('none on bare wall',t.ev("Far.marks(3.5,3)"),[]); check('nor on what is a long way off',t.ev("Far.marks(9,1.9)"),[])
t.ev("walk.ground.addBoxes(new Float64Array([W0.x-3,W0.y-2,W0.z+.5,W0.x+3,W0.y+3,W0.z+.7,3]))"); check('nor on what is hidden',t.ev("Far.marks(3.5,1.9)"),[])
check('over the top of what hides the rest',t.ev("Far.marks(4.5,4.1)"),[[HALF,4.1]])
check('on foot and in reach again',[t.ev("Far.marks(.45,1.9)")[0][0],t.ev("Far.click()")],[CLEAR,1]); check('hanging, the same',t.ev("Far.look(1.9)"),[[CLEAR,1.9]])
t.ev("walk.limb.findGrip=()=>null"); check('and with nothing in reach, one higher up',t.ev("Far.look(4.1)"),[[HALF,4.1]]); check('but not the one the other hand has, nor what is in reach',t.ev("Far.look(1.9)"),[])
t.end()
