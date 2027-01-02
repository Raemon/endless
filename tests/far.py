"""The line that marks a hold: clear on one that a click takes, half as clear on one looked at that no hand can have, and nowhere else."""
from browser import *
t=T(7,400,260,init=UNPAINTED); t.go(); t.step(10,.02)
# a wall with a rail at head height and one high over it, and to the right of them a stone that lies askew
t.ev("""{const l=walk.limb,turn=Math.tan(.5);window.W0=H.wall(1.9,4.1);walk.ground.addBoxes(new Float64Array([W0.x+2.3,W0.y+1.8,W0.z-.96,W0.x+2.7,W0.y+1.9,W0.z-.8,2+8*4+128*(32+10)]));
 window.Far={run(n){for(let i=0;i<n;i++)walk.tick(1/60)},
 /** Stands so far from the wall, looks at a spot on it, and tells what is marked: how clear each line is, and how high. */
 from(off,up){walk.place(W0.x,groundH(W0.x,W0.z-1+off)+.02,W0.z-1+off);Far.run(20);return Far.look(up)},
 look(up,right=0,out=.14){const e=l.eye,x=W0.x+right-e.x,z=W0.z-1+out-e.z;walk.me.yaw=Math.atan2(-x,-z);walk.me.pitch=Math.atan2(W0.y+up-e.y,Math.hypot(x,z));Far.run(1);return Far.marks().map(m=>[m.material.opacity,+(m.position.y-W0.y).toFixed(1)])},
 marks:()=>gripMarks.filter(m=>m.visible),
 /** How far the line is from a spot looked at on the edge of the stone that lies askew. */
 askew(along){Far.look(1.9,2.5+along,.2+along*turn);const [m]=Far.marks();return m&&[m.material.opacity,Math.hypot(m.position.x+org.x-W0.x-2.5-along,m.position.z+org.z-W0.z+.8-along*turn)<.02]},
 click(hand=0){walk.press.hands[hand]=true;Far.run(40);return l.hands.map(h=>h.state).join(' ')}}}""")
def check(name,got,want): print(name.ljust(58),got,flush=True); assert got==want,(name,got,want)
near=t.ev("Far.from(.45,1.9)"); print('in reach',near); CLEAR=near[0][0]; assert CLEAR>.5 and all(m==[CLEAR,1.9] for m in near)
HALF=CLEAR/2
check('one line, half as clear, on a hold too far off',t.ev("Far.from(3.5,1.9)"),[[HALF,1.9]]); check('on the very edge of a stone that lies askew',t.ev("[-.12,.12].map(Far.askew)"),[[HALF,True]]*2)
t.ev("Far.look(1.9)"); check('a click there takes nothing',t.ev("Far.click()"),'free free')
check('on one too high',t.ev("Far.from(1.2,4.1)"),[[HALF,4.1]]); check('a click there takes nothing',t.ev("Far.click()"),'free free')
check('none on bare wall',t.ev("Far.from(3.5,2.4)"),[]); check('nor on what is a long way off',t.ev("Far.from(9,1.9)"),[])
check('hanging from the lower rail, the other hand has it too',[t.ev("Far.from(.45,1.9)&&Far.click()"),t.ev("Far.look(1.9,.3)")],['grip free',[[CLEAR,1.9]]])
check('the upper one is too far',t.ev("Far.look(4.1)"),[[HALF,4.1]]); check('a click there takes nothing',t.ev("Far.click(1)"),'grip free')
check('half as clear on what is near enough and cannot be had',t.ev("Far.look(1.9,-1)"),[[HALF,1.9]])
t.ev("walk.press.letGo=true;Far.run(30);walk.ground.addBoxes(new Float64Array([W0.x-3,W0.y-2,W0.z+.5,W0.x+3,W0.y+3,W0.z+.7,3]))"); check('nor on what is hidden',t.ev("Far.from(3.5,1.9)"),[])
check('over the top of what hides the rest',t.ev("Far.from(4.5,4.1)"),[[HALF,4.1]])
t.end()
