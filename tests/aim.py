"""A hand goes where it is aimed: to the very spot looked at, anywhere along a rail or a row of stones that lie askew; what is marked is what a click takes; and what is out of reach is not had."""
from browser import *
t=T(7,320,200,init=UNPAINTED)
t.ev("""window.A={
 idle:(hands=[false,false])=>({forward:0,right:0,run:false,jump:false,crouch:false,pressed:{jump:false,crouch:false,letGo:false,hands}}),
 run(w,n){for(let i=0;i<n;i++)w.advance(A.idle(),1/60,1.6)},
 click(w,hand){w.advance(A.idle([hand===0,hand===1]),1/60,1.6);A.run(w,50);return w.climber.hands[hand].hold},
 /** Someone in front of a wall at z = -1 that has these on it. */
 before(boxes,off=.45){const w=new Climb.Walk(()=>0,()=>-999);w.ground.addBoxes(new Float64Array([-3,-1,-2,3,6,-1,3,...boxes]));w.put(0,.01,-.86+off,0);A.run(w,20);return w},
 /** What is marked as in reach. */
 clear:w=>w.holds().filter(h=>!h.isOutOfReach),
 look(w,x,y,z){const e=w.climber.eye;w.view.yaw=Math.atan2(e.x-x,e.z-z);w.view.pitch=Math.atan2(y-e.y,Math.hypot(x-e.x,z-e.z));A.run(w,1)},
 /** What is marked for the right hand as they look from one end of a line to the other, a centimetre at a time: the furthest from where they look, the longest jump, and the nearest to the other hand. */
 sweep(w,from,to,spared=()=>false){const long=Math.hypot(to[0]-from[0],to[2]-from[2]),n=Math.round(long*100),other=w.climber.hands[0].hold;let was=null,off=0,jump=0,near=9,none=0;
  for(let i=0;i<=n;i++){const at=from.map((v,q)=>v+(to[q]-v)*i/n);if(spared(at)){was=null;continue}A.look(w,...at);const h=A.clear(w).find(h=>h.hand===1);if(!h){none++;was=null;continue}
   const d=(a,b)=>Math.hypot(a.x-b[0],a.y-b[1],a.z-b[2]);off=Math.max(off,d(h,at));if(was)jump=Math.max(jump,d(h,was));if(other)near=Math.min(near,d(h,[other.x,other.y,other.z]));was=[h.x,h.y,h.z]}
  return {off:+off.toFixed(3),jump:+jump.toFixed(3),near:+near.toFixed(3),none}},
 RAIL:[-2,1.75,-1,2,1.85,-.86,1]};0""")
def check(name,got,ok): print(name.ljust(48),got,flush=True); assert ok,name
r=t.ev("A.sweep(A.before(A.RAIL),[-.4,1.85,-.86],[.4,1.85,-.86])"); check('along a rail, no hand on it',r,r['off']<.02 and r['jump']<.03 and not r['none'])
r=t.ev("A.sweep(A.before([0,1,2,3,4,5,6,7].flatMap(k=>[k/2-2,1.5,-1,k/2-1.5,1.85,-.86,1])),[-.4,1.85,-.86],[.4,1.85,-.86])"); check('along a row of blocks',r,r['off']<.02 and r['jump']<.03 and not r['none'])
r=t.ev("(()=>{const w=A.before(A.RAIL);A.look(w,0,1.85,-.86);const o=A.click(w,0);return A.sweep(w,[-.3,1.85,-.86],[.5,1.85,-.86],at=>Math.abs(at[0]-o.x)<.13)})()"); check('along it, the other hand on',r,r['off']<.02 and r['jump']<.03 and r['near']>.1 and not r['none'])
r=t.ev("""[0,.3,.5].map(under=>{const w=A.before([-2,0,-1,2,1.85,-.86,1]);A.look(w,.15,1.85-under,-.86);const h=A.clear(w).find(h=>h.hand===1);return [under,h&&+h.x.toFixed(2),h&&h.y]})"""); check('at the face of a tall block, well under its edge',r,all(q[1] and abs(q[1]-.15)<.02 and q[2]==1.85 for q in r))
r=t.ev("""(()=>{const w=A.before(A.RAIL),l=w.climber;l.world.floor=()=>-50;w.put(0,.5,-.4,0);A.run(w,2);const fling=(x,...h)=>{A.look(w,x,1.85,-.86);w.advance(A.idle(h),1/60,1.6)};fling(.1,true,false);fling(-.32,false,true);const [a,b]=l.hands.map(h=>h.hold&&+h.hold.x.toFixed(2));return [a,b,l.mode]})()"""); check('flung out in the air, hands cross only so far',r,r[0] is not None and r[1] is not None and .2<r[0]-r[1]<.27)
# a row of stones as crags.rs makes it, along a line turned from the wall by half a radian: each box has its edge on the line at its own middle
r=t.ev("(()=>{const k=Math.tan(.5),b=[];for(let i=-4;i<5;i++){const x=i*.13,z=-.8+x*k;b.push(x-.065,1.76,z-.16,x+.065,1.85,z,2+8*4+128*(32+10))}window.ASKEW=b;return A.sweep(A.before(b,.6),[-.2,1.85,-.8-.2*k],[.25,1.85,-.8+.25*k])})()"); check('along stones that lie askew',r,r['off']<.02 and r['jump']<.03 and not r['none'])
r=t.ev("""(()=>{const w=A.before(ASKEW,.6),l=w.climber,x=.18;A.look(w,x,1.85,-.8+x*Math.tan(.5));const h=A.click(w,0),written=JSON.parse(JSON.stringify(l.snapshot())),e=h.L.e;
 const v=A.before(ASKEW,.6);v.climber.restore(written);const g=v.climber.hands[0].hold;A.run(v,30);return [+Math.abs(h.z-e).toFixed(3),g&&+Math.hypot(g.x-h.x,g.y-h.y,g.z-h.z).toFixed(4),v.climber.mode,v.climber.hands[0].state]})()""")
check('and hangs there still when gone back to',r,r[0]>.01 and r[1]==0 and r[2:]==['hang','grip'])
r=t.ev("""(()=>{const w=A.before(A.RAIL),l=w.climber;A.look(w,-.2,1.85,-.86);A.click(w,0);const all=[];for(const x of [.1,.15,.2,.1]){A.look(w,x,1.85,-.86);const m=A.clear(w).find(h=>h.hand===1),h=A.click(w,1);all.push([x,+m.x.toFixed(3),h&&+h.x.toFixed(3)]);w.advance(A.idle([false,true]),1/60,1.6);A.run(w,20)}return all})()""")
check('let go, and put a little to one side',r,all(abs(x-m)<.02 and h is not None and abs(m-h)<.01 for x,m,h in r))
r=t.ev("""[1.95,2.7,3.3,4.1].map(y=>{const w=A.before([...A.RAIL,-2,y-.1,-1,2,y,-.86,1]),l=w.climber;A.look(w,0,1.85,-.86);A.click(w,0);l.world.floor=()=>-50;A.look(w,.1,y,-.86);const marked=A.clear(w).length,h=A.click(w,1);return [y,marked,h&&+h.y.toFixed(2)]})""")
check('an edge within reach is had, one above it is not',r,r==[[1.95,1,1.95],[2.7,1,2.7],[3.3,0,None],[4.1,0,None]])
r=t.ev("""[1.5,1.2,.95,.7].map(y=>{const w=A.before([-2,0,-1,2,y,-.86,1]);A.look(w,0,y,-.86);const marked=A.clear(w).length>0,h=A.click(w,0);return [y,marked,h&&+h.y.toFixed(2),w.climber.mode]})""")
check('stood before a ledge as high as the chest, or the hips',r,r==[[1.5,True,1.5,'hang'],[1.2,True,1.2,'hang'],[.95,True,.95,'hang'],[.7,False,None,'loco']])
r=t.ev("""[.93,.97].map(far=>{const w=A.before([]),l=w.climber,s=l.shoulder(l.hands[0],{x:0,y:0,z:0}),y=s.y+Math.sqrt(far*far-(s.z+.86)**2);w.ground.addBoxes(new Float64Array([-2,y-.1,-1,2,y,-.86,1]));A.look(w,s.x,y,-.86);return [A.clear(w).some(h=>h.hand===0),!!A.click(w,0)]})""")
check('stood on their toes for one, and one higher still',r,r==[[True,True],[False,False]])
r=t.ev("""[.04,.12].map(over=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber;w.put(0,.01,-.4,0);A.run(w,20);const e=l.eye,rise=(1.85+over-e.y)/(e.z+1),far=e.y+rise*(e.z+3.36);
 w.ground.addBoxes(new Float64Array([-2,0,-1.2,2,1.85,-1,1,-3,-1,-4,3,6,-3.5,3,-2,far-.1,-3.5,2,far,-3.36,1]));A.look(w,0,far,-3.36);const all=w.holds();return [all.length>0,all.every(h=>h.isOutOfReach),all.every(h=>Math.abs(h.y-(all[0].isOutOfReach?far:1.85))<.001),!!A.click(w,1)]})""")
check('past a near edge: just over it, and well over it',r,r==[[True,False,True,True],[True,True,True,False]])
r=t.ev("""[[0,0],[.5,0],[-.9,.6],[.3,1.3],[1.5,0],[-1.7,-.3],[2.2,0],[3.1,0],[3.1,.8],[-2.6,-.9]].map(([yaw,pitch])=>{const w=A.before([...A.RAIL,-2,2.2,-1,2,2.3,-.86,1]),l=w.climber;A.look(w,0,1.85,-.86);A.click(w,0);l.world.floor=()=>-50;w.view.yaw=yaw;w.view.pitch=pitch;A.run(w,1);
 const m=A.clear(w).find(h=>h.hand===1),h=A.click(w,1);return [yaw,m?+m.x.toFixed(2)+'/'+m.y:null,h?+h.x.toFixed(2)+'/'+h.y:null,m&&h?Math.hypot(m.x-h.x,m.y-h.y,m.z-h.z)<.02:!m&&!h]})""")
check('whatever a click takes was marked',[q[:3] for q in r],all(q[3] for q in r) and any(q[1] for q in r)); check('looking out from the wall it takes nothing',[q[2] for q in r[6:]],not any(q[2] for q in r[6:]))
r=t.ev("""(()=>{const w=A.before([...A.RAIL]),l=w.climber;A.look(w,0,1.85,-.86);A.click(w,0);l.world.floor=()=>-50;w.view.pitch=1.3;A.run(w,1);w.advance(A.idle([false,true]),1/60,1.6);A.run(w,5);A.look(w,.2,1.85,-.86);const marked=A.clear(w).length;A.run(w,50);return [marked,l.hands[1].state]})()""")
check('a click that missed takes nothing looked at later',r,r==[1,'free'])
r=t.ev("""(()=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber;w.ground.addBoxes(new Float64Array([-3,-1,-1,3,5,3,1]));w.put(0,5.01,-.75,0);w.view.pitch=-.6;const down=(n,hands)=>{for(let i=0;i<n;i++)w.advance({...A.idle(i?undefined:hands),crouch:true},1/60,1.6)};
 down(20);down(60,[true,false]);A.run(w,20);const h=A.click(w,1);return {mode:l.mode,hands:l.hands.map(h=>h.state),apart:h&&+Math.abs(h.x-l.hands[0].hold.x).toFixed(2)}})()""")
check('let down over a lip, the other hand goes beside',r,r['mode']=='hang' and r['hands']==['grip','grip'] and .1<r['apart']<.3)
t.end()
