"""Climbs by hand, comes back down by hand, and falls: on the first tower, and on the nearest cliff."""
from browser import *
t=S(int(sys.argv[1]) if len(sys.argv)>1 else 7,320,200,laws='.c90'); t.go(); t.step(20,.02)
HELP="""window.H={key:(c,d)=>dispatchEvent(new KeyboardEvent(d?'keydown':'keyup',{code:c})),
 run:async(n,f)=>{for(let i=0;i<n;i++){if(f&&f(i))return i;walk.tick(1/60);if(i%40===0)await new Promise(r=>setTimeout(r,1))}return n},
 // up a face as a person would: look about above for a hold higher than the one you have, move one hand to it, pull, repeat; at the foot, stop to take hold, and with nothing to take, step along
 up:async(yaw,secs,top)=>{const l=walk.limb,m=walk.me;let best=m.y,wait=0,stuck=0,tries=0,miss=0;const looks=[];for(const p of [1.1,.8,.5,1.35,.2])for(const y of [0,.35,-.35,.75,-.75])looks.push([p,y]);
  const seek=(h,over)=>{let q=null;for(const [p,y] of looks){m.pitch=p;m.yaw=yaw+y;const v=walk.body.view;v.eye.set(l.eye.x,l.eye.y,l.eye.z);l.look.x=-Math.sin(m.yaw)*Math.cos(p);l.look.y=Math.sin(p);l.look.z=-Math.cos(m.yaw)*Math.cos(p);const g=l.findGrip(h,true,true);if(g&&g.y>over+.04&&(!q||g.y>q.y))q={...g,p,y}}if(q){m.pitch=q.p;m.yaw=yaw+q.y}else{m.pitch=.6;m.yaw=yaw}return q};
  H.key('KeyW',1);const n=await H.run(secs*60,i=>{best=Math.max(best,m.y);if(m.y>top-.3&&l.onGround||l.mode==='dead')return true;if(l.mode==='mantle'||i<wait)return;const [a,b]=l.hands,free=[a,b].findIndex(h=>h.state==='free');
   if(l.mode!=='hang'){if(l.onGround){m.yaw=yaw;m.pitch=.5;let h=tries++%2,q=seek(l.hands[h],l.pos.y+.6);if(!q)q=seek(l.hands[h=1-h],l.pos.y+.6);H.key('KeyA',0);H.key('KeyD',0);if(q){H.key('KeyW',0);walk.press.hands[h]=true;l.hands[h].armed=false;wait=i+30}else{m.yaw=yaw;H.key('KeyW',1);if(++miss>4)H.key(Math.floor(Math.log2(miss/4))%2?'KeyD':'KeyA',1);wait=i+15}}return} H.key('KeyW',1);H.key('KeyA',0);H.key('KeyD',0);miss=0;
   if(free>=0){const o=l.hands[1-free],q=seek(l.hands[free],o.hold?o.hold.y-.35:-1e9);if(q){walk.press.hands[free]=true;wait=i+28;stuck=0}else{wait=i+12;if(++stuck>12){stuck=0;walk.press.jump=true;H.key('Space',1);setTimeout(()=>H.key('Space',0),1);wait=i+40}}return}
   if(a.state==='grip'&&b.state==='grip'){const h=a.hold.y<b.hold.y?0:1;walk.press.hands[h]=true;wait=i+26}});for(const k of 'WAD')H.key('Key'+k,0);return {secs:(n/60).toFixed(1),best,mode:l.mode,grips:l.stats.grips,stamina:l.stamina.toFixed(2)}}}"""
t.ev(HELP)
r=t.g.evaluate("""async()=>{const s=[...walk.sites.values()].find(s=>s.kind==='Beacon'),l=walk.limb,m=walk.me,o={};
 walk.place(s.x+1.9,s.y+.02,s.z+3.4);walk.settle(true);await H.run(20);const y0=m.y;const a=await H.up(0,45,s.y+30);o.tower={climbed:(a.best-y0).toFixed(2),...a};
 // fall thirty metres
 walk.place(s.x,s.y+30,s.z+7);await H.run(30);o.falling=l.mode;await H.run(300,()=>l.mode==='dead');o.fell=l.mode;return o}""")
print(r); assert float(r['tower']['climbed'])>1.5 and r['fell']=='dead'
t.g.evaluate("async()=>{for(let i=0;i<900&&(walk.limb.mode==='dead'||walk.away()||i<30);i++){walk.tick(.03);await new Promise(r=>setTimeout(r,20))}}"); print('after the fall:',t.ev("walk.limb.mode"))
r=t.g.evaluate("""async()=>{ // real faces with firm ground at their feet, in steep places well apart: found by feeling for them
 const l=walk.limb,m=walk.me,G=walk.ground,tried=[],out=[];const x0=m.x,z0=m.z;
 for(let d=40;d<2400&&out.length<3&&tried.length<12;d+=8)for(let a=0;a<6.28&&out.length<3&&tried.length<12;a+=.4){const x=x0+Math.cos(a)*d,z=z0+Math.sin(a)*d,q=Gen.spot(x,z);if(!(q.slope>1.6&&q.h>q.level+6)||tried.some(p=>Math.hypot(p[0]-x,p[1]-z)<150))continue;tried.push([x,z]);let f=null;
  await walk.travel(x,z);for(let i=0,k=0;i<300&&k<6;i++){walk.place(x,Gen.height(x,z)+3,z);walk.tick(.004);walk.stream(true);k=walk.rocks.ready()?k+1:0;await new Promise(r=>setTimeout(r,15))}walk.settle(true);
  for(let i=-12;i<=12&&!f;i+=1)for(let j=-12;j<=12&&!f;j+=1){const px=x+i,pz=z+j,q=Gen.spot(px,pz),y=walk.body.climber.hills.floor(px,pz,0);if(q.slope>.55||q.h<q.level+.5||!l.fits(px,y+.03,pz,1.75))continue;for(const [nx,nz] of [[1,0],[-1,0],[0,1],[0,-1]]){let h=0;while(h<12&&G.raycast(px,y+h+.3,pz,-nx*(1.4+h*.25),0,-nz*(1.4+h*.25))<=1)h+=.5;const n=G.ledgesNear(px-nx*.8,pz-nz*.8,1,[],y+.8,y+h).length;if(h>=4&&h<11.5&&n>=8){f={x:px,y,z:pz,nx,nz,h,n};break}}}
  if(!f)continue;walk.place(f.x,f.y+.05,f.z);await H.run(10);const y0=m.y;const u=await H.up(Math.atan2(f.nx,f.nz),45,y0+f.h);out.push({face:f.h,holds:f.n,gained:+(u.best-y0).toFixed(1),...u})}
 return out}""")
for f in r: print('cliff:',f)
assert r and max(f['gained']/f['face'] for f in r)>.75,'no cliff could be climbed'
t.goto(*t.ev('(()=>{const s=[...walk.sites.values()].find(s=>s.kind==="Beacon")||walk.rest;return [s.x+14,s.z]})()'),load=4) # open ground, not the foot of a cliff
r=t.g.evaluate("""async()=>{ // down over an edge: stand on a block six metres high, crouch at its lip, take hold, lower yourself
 const l=walk.limb,m=walk.me,x=m.x,z=m.z,y=Gen.height(x,z),top=y+6;walk.ground.addBoxes(new Float64Array([x-2,y-3,z-2,x+2,top,z+2,1]));walk.place(x,top+.01,z-1.75);m.yaw=0;m.pitch=-.4;H.key('KeyC',1);await H.run(30);walk.press.hands[1]=true;await H.run(40);walk.press.hands[0]=true;await H.run(40);const hung=l.mode;H.key('KeyC',0);H.key('KeyS',1);await H.run(60);H.key('KeyS',0);const below=(top-m.y).toFixed(2),grips=l.hands.filter(h=>h.state==='grip').length;walk.press.letGo=true;await H.run(120);return {hung,below,grips,landed:l.mode,fellTo:(m.y-Gen.height(m.x,m.z)).toFixed(2)}}""")
print('over the edge:',r); assert r['hung']=='hang' and float(r['below'])>1; assert not t.errors(),t.errors()[:5]
