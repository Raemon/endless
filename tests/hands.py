"""What clicks and Ctrl do to hands, with a real mouse and keys: a click takes hold, another lets go, one that missed is no bar to the next and is soon forgotten,
the last hand holding on is let go only by Ctrl, and Ctrl lets go of both."""
from browser import *
t=T(7,400,260,init=UNPAINTED); t.go(); t.step(10,.02); g=t.g
# a wall with a rail at head height, and others above it
t.run("""const l=walk.limb;window.W0=H.wall(1.9,2.6,3.3);
 window.at=(pitch,off=.45)=>{walk.place(W0.x,groundH(W0.x,W0.z-1+off)+.02,W0.z-1+off);walk.me.yaw=0;walk.me.pitch=pitch};window.run=n=>{for(let i=0;i<n;i++)walk.tick(1/60)};window.hands=()=>l.hands.map(h=>h.state==='grip'?1:0).join('')+' '+l.mode;at(.2);run(20)""")
g.mouse.move(200,130); locked="Object.defineProperty(document,'pointerLockElement',{configurable:true,get:()=>document.getElementById('view')});document.dispatchEvent(new Event('pointerlockchange'))"; t.ev(locked)
def click(b='left',n=30): g.mouse.down(button=b); g.mouse.up(button=b); t.ev("run(%d)"%n); return t.ev("hands()")
def key(k,n=30): g.keyboard.down(k); t.ev("run(3)"); g.keyboard.up(k); t.ev("run(%d)"%n); return t.ev("hands()")
def check(name,got,want): print(name.ljust(58),got,flush=True); assert got==want,(name,got,want)
check('a click takes hold',click(),'10 hang'); check('the other hand too',click('right'),'11 hang')
check('a click with a hand that holds lets go',click('right'),'10 hang'); check('and takes hold again',click('right'),'11 hang'); check('let go once more',click('right'),'10 hang')
t.ev("walk.me.y+=0;walk.limb.pos.y"); up=t.ev("walk.limb.overGround()")
g.keyboard.down('w'); t.ev("run(70)"); g.keyboard.up('w'); t.ev("walk.me.pitch=.6;walk.press.hands[1]=true;run(40)"); g.keyboard.down('w'); t.ev("run(60)"); g.keyboard.up('w')
if not t.ev("walk.limb.overGround()"):
    was=t.ev("hands()"); one=click(); check('high up, one hand is let go',one,'01 hang'); check('but not the last',click('right'),'01 hang'); check('until Ctrl',key('Control',2)[:2],'00')
else: raise AssertionError('never got off the ground')
t.ev("at(.2);run(60)"); click(); check('both hands on',click('right'),'11 hang'); check('Ctrl lets go of both',key('Control',2)[:2],'00')
t.ev("at(1.4,3);run(60)"); check('a click that finds nothing',click(n=6),'00 loco'); t.ev("walk.me.pitch=.2;walk.place(W0.x,walk.me.y,W0.z-.55);walk.me.yaw=0"); check('is no bar to the next',click(),'10 hang')
key('Control',60); t.ev("at(1.4,3);run(60)"); click(n=60); t.ev("at(.2);run(2);walk.press.jump=true;run(40)"); check('and is soon forgotten: nothing is grabbed unasked',t.ev("hands()")[:2],'00')
up=lambda:t.ev("l=>walk.limb.hands.map(h=>!!h.raised)"); key('Control',60); t.ev("at(1.4,3);run(60)"); click(n=600); tap=up(); key('Control',20); low=up(); g.mouse.down(); t.ev("run(90)"); g.mouse.up(); t.ev("run(600)"); check('a tap and a long press both keep that hand up',[tap,low,up()],[[True,False],[False,False],[True,False]])
key('Control',20); t.ev("run(120);at(.2);run(30)"); g.keyboard.down('Control'); t.ev("run(20)"); low=t.ev("walk.limb.crouched"); z0=t.ev("walk.me.z"); g.keyboard.down('s'); t.ev("run(40)"); g.keyboard.up('s'); g.keyboard.up('Control'); check('on foot Ctrl crouches, and other keys still work',[low,t.ev("walk.me.z")-z0>.3],[True,True])
t.ev("""ACT.touch={verb:()=>'touch',do:()=>{window.touched=true}};
 /** Looks at an edge so high, with something there to use or not, and clicks: whether it was used, and whether the edge is held. */
 window.clickAt=(high,use)=>{const W=H.wall(high),e=walk.limb.eye;walk.place(W.x,groundH(W.x,W.z-.55)+.02,W.z-.55);run(20);walk.me.yaw=0;walk.me.pitch=Math.atan2(W.y+high-e.y,e.z-W.z+.86);run(1);
  window.touched=false;hot=use?{act:'touch'}:null;reachOut(0);hot=null;run(40);const got=[touched,!!walk.limb.hands[0].hold];walk.press.letGo=true;run(40);return got};0""")
check('a click takes a low edge, but uses a thing that has one',t.ev("[clickAt(1,false),clickAt(1,true)]"),[[False,True],[True,False]]); check('and takes a higher edge all the same',t.ev("clickAt(1.7,true)"),[False,True])
t.end()
