"""Running along bare rock that faces any way, and hanging on by the fingertips: the climber alone, on faces made for it."""
from browser import *
t=T(7,320,200); t.go(); t.step(5,.02)
t.ev("""window.C={
 push:(o={})=>({forward:0,right:0,run:false,jump:false,crouch:false,...o,pressed:{jump:false,crouch:false,letGo:false,hands:[false,false],...o.pressed}}),
 /** Rock as crags.rs makes it, in quarter-metre columns, behind a line that starts `off` to the right of them and turns `a` from the way they run; and that line as a face to run along. */
 wall(w,a,off,long,tall){const ax=-Math.sin(a),az=-Math.cos(a),nx=az,nz=-ax,b=[],x0=off,z0=0;for(let i=-40;i<160;i++)for(let j=-160;j<40;j++){const x=i*.25,z=j*.25,u=(x-x0)*ax+(z-z0)*az,v=(x-x0)*nx+(z-z0)*nz;if(u>0&&u<long&&v<0&&v>-1)b.push(x-.125,-1,z-.125,x+.125,tall,z+.125,4)}
  const e=[x0+ax*long,z0+az*long];let p=[x0,z0],q=e;const dx=q[0]-p[0],dz=q[1]-p[1];if(-dz*nx+dx*nz<0)[p,q]=[q,p];b.push(p[0],0,p[1],q[0],tall,q[1],6);w.ground.addBoxes(new Float64Array(b));return {ax,az,nx,nz,x0,z0}}}""")
runs=t.ev("""[-.5,-.2,0,.3,.7].map(turn=>{const w=new Climb.Walk(()=>0,()=>-999);const f=C.wall(w,turn,.75,24,5);w.put(f.x0+f.nx*.75-f.ax*1.5,.01,f.z0+f.nz*.75-f.az*1.5,turn);let on=0,most=0,least=9,start=null,end=null,hand=0;const l=w.climber;
 for(let i=0;i<240;i++){w.view.yaw=turn;w.advance(C.push({forward:1,run:true,pressed:{jump:i===45}}),1/60,1.6);if(l.mode==='wallrun'){on++;start??={...l.pos};end={...l.pos};const gap=(l.pos.x-f.x0)*f.nx+(l.pos.z-f.z0)*f.nz;if(on>10){most=Math.max(most,gap);least=Math.min(least,gap);const h=w.figure.hands.hands[l.wr.side>0?1:0].hand.getWorldPosition(new THREE.Vector3());hand=Math.max(hand,Math.abs((h.x-f.x0)*f.nx+(h.z-f.z0)*f.nz))}}else if(on)break}
 return {turn,secs:+(on/60).toFixed(2),far:start?+Math.hypot(end.x-start.x,end.z-start.z).toFixed(1):0,least:+least.toFixed(2),most:+most.toFixed(2),hand:+hand.toFixed(2)}})""")
for r in runs: print('run along a face turned %5.2f: %.2f s, %4.1f m, %.2f to %.2f m off it, hand within %.2f m of it'%tuple(r.values()))
assert all(r['secs']>.8 and r['far']>6 and .2<r['least'] and r['most']<.8 and r['hand']<.25 for r in runs)
pieces=t.ev("""(()=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber,X=-3000,Z=2500,b=[X+.75,-1,Z-60,X+3,30,Z+4,4];for(let z=0;z<60;z+=2.5)b.push(X+.75,0,Z-z-2.5,X+.75,30,Z-z,6);
 w.ground.addBoxes(new Float64Array(b));const nx=[...w.ground.faces.near(X,Z-5,3)][0].nx;w.put(X,.01,Z+1.5,0);let high=0,runs=0,was='',worst=0;for(let i=0;i<700;i++){w.view.yaw=0;const t=performance.now();w.advance(C.push({forward:1,run:true,jump:i%9<5,pressed:{jump:i>20&&i%9===0}}),1/60,1.6);worst=Math.max(worst,performance.now()-t);if(l.mode==='wallrun'&&was!=='wallrun')runs++;was=l.mode;high=Math.max(high,l.pos.y)}return {nx,high:+high.toFixed(1),runs,worst:Math.round(worst)}})()""")
print('leaping along a wall in pieces, far out:',pieces); assert pieces['nx']<0 and pieces['runs']>=1 and pieces['high']<4 and pieces['worst']<60
hung=t.ev("""[[2,.16],[5,.03]].map(([how,deep])=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber;w.ground.addBoxes(new Float64Array([-3,-1,-2,3,5,-.6,4, -.6,1.9,-.6-(deep-.05),.6,1.99,-.55,how+8*4]));w.put(0,.01,0,0);w.view.pitch=.5;let at=null,secs=0,crimp=null;
 for(let i=0;i<1500;i++){const free=l.hands.findIndex(h=>h.state==='free'),h=[false,false];if(!at&&free>=0&&i%25===0)h[free]=true;w.advance(C.push({pressed:{hands:h},forward:at?0:.0}),1/60,1.6);
  if(!at&&l.hands.every(h=>h.state==='grip')){at=i;crimp=Climb.isCrimp(l.hands[0].hold);w.climber.world.floor=()=>-50}if(at){secs=(i-at)/60;if(l.hands.some(h=>h.state!=='grip'))break}}return {how,held:at!==null,crimp,secs:+secs.toFixed(1),left:+l.stamina.toFixed(2),shown:+l.tire.toFixed(2)}})""")
for r in hung: print(r)
edge,tips=hung
assert edge['held'] and not edge['crimp'] and tips['held'] and tips['crimp'] and 2<tips['secs']<5.5 and edge['secs']>3*tips['secs'] and tips['shown']>.6
t.end()
