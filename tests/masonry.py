"""What people build is held where it is drawn: a drum, roofs that slope either way, and every block of a place; never under what lies on it, nor through a wall."""
from browser import *
t=T(7,320,200,init=SEEDED+UNPAINTED)
t.ev("""const {BLOCK,PACK:[AXIS,SOLID]}=SHARED;
 window.Mason={block:([x,y,z,turn,w,h,d],axis=0,solid=1)=>{const b=new Array(BLOCK.n).fill(0);b[0]=x;b[1]=y;b[2]=z;b[BLOCK.turn]=turn;b[BLOCK.wide]=w;b[BLOCK.high]=h;b[BLOCK.deep]=d;b[BLOCK.kind]=axis*AXIS+solid*SOLID;return b},
  build:blocks=>shaping(SHARED).squares(new Float32Array(blocks.flat()),24,[0,0,0]),
  climber:squares=>{const w=new Climb.Walk(()=>-50,()=>-999);H.drawOnly(w.ground,squares);for(const s of squares)w.ground.addBoxes(s.solid);return w},
  /** How far a spot is from the nearest face of any block, as the page's own shader turns them, or how deep inside one. */
  off:(squares,q)=>{let best=9,deep=0;const opaque=(a,i)=>{const {mat,solid}=unpack(a[i+BLOCK.kind]);return solid||mat!==SHARED.MATTER.indexOf('cloth')&&!(a[i+BLOCK.glow]>0)};for(const {a,at} of squares)for(let i=0;i<a.length;i+=BLOCK.n){const axis=[[0,1,0],[1,0,0],[0,0,1]][Math.floor(a[i+BLOCK.kind]%SOLID/AXIS)],p=new Vector3(q.x-at[0]-a[i],q.y-at[1]-a[i+1],q.z-at[2]-a[i+2]).applyAxisAngle(new Vector3(...axis),-a[i+BLOCK.turn]),d=[Math.abs(p.x)-a[i+BLOCK.wide],Math.abs(p.y)-a[i+BLOCK.high],Math.abs(p.z)-a[i+BLOCK.deep]],out=Math.hypot(...d.map(v=>Math.max(v,0)))+Math.min(0,Math.max(...d));if(out<0&&opaque(a,i))deep=Math.max(deep,-out);best=Math.min(best,Math.abs(out))}return Math.max(best,deep)},
  holds:(w,x,y,z,r)=>w.ground.ledgesNear(x,z,r,[],y-r,y+r).flatMap(L=>[.05,.5,.95].map(k=>w.climber.makeHold(L,L.lo+(L.hi-L.lo)*k))),
  worst:(squares,holds)=>({n:holds.length,off:+Math.max(0,...holds.map(q=>Mason.off(squares,q))).toFixed(3)})};0""")
def check(name,ok,got): print(name,'ok' if ok else 'NOT OK',got,flush=True); assert ok,name
r=t.run("""const made={'roof across':[[0,2,0,.5,.3,.05,1.5],2],'roof along':[[0,2,0,-.6,1.5,.05,.3],1]},out={};
 for(const k in made){const s=Mason.build([Mason.block(...made[k])]);out[k]=Mason.worst(s,Mason.holds(Mason.climber(s),0,2,0,2))}return out""")
for k,v in r.items(): check(k,v['n']>=6 and v['off']<.03,v)
n=t.run("const s=Mason.build([Mason.block([0,2,0,.6,.5,.4,.5]),Mason.block([0,2.8,0,0,1,.4,1])]);return Mason.holds(Mason.climber(s),0,2.4,0,.1).length"); check('nothing under what lies on it',n==0,n)
# as grow.rs draws it: three squares in one another, of which only the first is solid
r=t.run("""const out=[];for(const r of [.4,1.2])for(const a of [0,.3]){const q=r*.866,s=Mason.build([0,1,2].map(i=>Mason.block([0,2,0,a+i*Math.PI/6,q,.4,q],0,i?0:1))),w=Mason.climber(s),all=w.ground.ledgesNear(0,0,3,[],2,3).flatMap(L=>[...Array(11).keys()].map(k=>w.climber.makeHold(L,L.lo+(L.hi-L.lo)*k/10)));
 // all round it, from outside in to where it begins
 let held=0;for(let k=0;k<120;k++){const x=Math.cos(k*Math.PI/60),z=Math.sin(k*Math.PI/60);let d=r*1.3;while(d>0&&[0,1,2].every(i=>{const c=Math.cos(a+i*Math.PI/6),n=Math.sin(a+i*Math.PI/6);return Math.max(Math.abs(c*x-n*z),Math.abs(n*x+c*z))*d>q}))d-=.005;if(all.some(h=>Math.hypot(h.x-x*d,h.z-z*d)<.07))held++}
 const {off}=Mason.worst(s,all),{lo,hi}=s[0];out.push({off,held:held/120,bounds:Math.min(-lo[0],hi[0],-lo[2],hi[2])>=q*(a?1.2:1.3)})}return out"""); check('a real drum is held all round',all(d['off']<.04 and d['held']>.97 and d['bounds'] for d in r),r)
n=t.run("""const rail=[0,1.5,-1,0,1,.1,.1],wall=[0,1.5,-.5,0,1,1,.05],hides=(more=[],x=0,z=0)=>{const w=Mason.climber(Mason.build([Mason.block(rail),...more])),q=Mason.holds(w,0,1.6,-1,.3).find(q=>q.nz>0&&Math.abs(q.x)<.1);return w.ground.isHidden({x,y:1.6,z},q)};return [hides(),hides([Mason.block(wall)]),hides([Mason.block([-.3,1.6,-.5,.6,.5,.3,.05],0,3)],-1,-.6),hides([Mason.block([0,1.6,-.5,.6,.5,.3,.05],0,3)])]"""); check('a wall hides what is behind it, and so does a turned one, but not where it only roughly is',n==[False,True,False,True],n)
r=t.run("const site=await H.town(),{blocks}=await Gen.ask('site',site.i,site.j),w=Mason.climber(blocks),all=[];for(const b of blocks)for(let k=0;k<b.solid.length;k+=7*9)all.push(...Mason.holds(w,(b.solid[k]+b.solid[k+3])/2,b.solid[k+4],(b.solid[k+2]+b.solid[k+5])/2,.3));const some=all.filter((_,i)=>i%Math.ceil(all.length/600)===0);return Mason.worst(blocks,some)")
check('a whole town',r['n']>300 and r['off']<.04,r) # panels of a wall lap over one another by some of that
t.end()
