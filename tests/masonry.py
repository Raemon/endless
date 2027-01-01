"""What people build is held where it is drawn: a drum that is turned, roofs that slope either way, and every block of a place; never under what lies on it, nor through a wall."""
from browser import *
t=T(7,320,200,init=SEEDED+UNPAINTED)
t.ev("""const {BLOCK,PACK:[AXIS,SOLID]}=SHARED;
 window.Mason={block:([x,y,z,turn,w,h,d],axis=0,solid=1)=>{const b=new Array(BLOCK.n).fill(0);b[0]=x;b[1]=y;b[2]=z;b[BLOCK.turn]=turn;b[BLOCK.wide]=w;b[BLOCK.high]=h;b[BLOCK.deep]=d;b[BLOCK.kind]=axis*AXIS+solid*SOLID;return b},
  build:blocks=>shaping(SHARED).squares(new Float32Array(blocks.flat()),24,[0,0,0]),
  climber:squares=>{const w=new Climb.Walk(()=>-50,()=>-999);for(const s of squares)w.ground.addBoxes(s.solid);return w},
  /** How far a spot is from the nearest face of any block, as the page's own shader turns them. */
  off:(squares,q)=>{let best=9;for(const {a,at} of squares)for(let i=0;i<a.length;i+=BLOCK.n){const axis=[[0,1,0],[1,0,0],[0,0,1]][Math.floor(a[i+BLOCK.kind]%SOLID/AXIS)],p=new Vector3(q.x-at[0]-a[i],q.y-at[1]-a[i+1],q.z-at[2]-a[i+2]).applyAxisAngle(new Vector3(...axis),-a[i+BLOCK.turn]),d=[Math.abs(p.x)-a[i+BLOCK.wide],Math.abs(p.y)-a[i+BLOCK.high],Math.abs(p.z)-a[i+BLOCK.deep]],out=Math.hypot(...d.map(v=>Math.max(v,0)))+Math.min(0,Math.max(...d));best=Math.min(best,Math.abs(out))}return best},
  holds:(w,x,y,z,r)=>w.ground.ledgesNear(x,z,r,[],y-r,y+r).flatMap(L=>[.05,.5,.95].map(k=>w.climber.makeHold(L,L.lo+(L.hi-L.lo)*k))),
  worst:(squares,holds)=>({n:holds.length,off:+Math.max(0,...holds.map(q=>Mason.off(squares,q))).toFixed(3)})};0""")
def check(name,ok,got): print(name,'ok' if ok else 'NOT OK',got,flush=True); assert ok,name
r=t.run("""const made={drum:[[0,2,0,.6,.5,.4,.5]],'roof across':[[0,2,0,.5,.3,.05,1.5],2],'roof along':[[0,2,0,-.6,1.5,.05,.3],1]},out={};
 for(const k in made){const s=Mason.build([Mason.block(...made[k])]);out[k]=Mason.worst(s,Mason.holds(Mason.climber(s),0,2,0,2))}return out""")
for k,v in r.items(): check(k,v['n']>=6 and v['off']<.03,v)
n=t.run("const s=Mason.build([Mason.block([0,2,0,.6,.5,.4,.5]),Mason.block([0,2.8,0,0,1,.4,1])]);return Mason.holds(Mason.climber(s),0,2.4,0,.1).length"); check('nothing under what lies on it',n==0,n)
n=t.run("""const rail=[0,1.5,-1,0,1,.1,.1],wall=[0,1.5,-.5,0,1,1,.05],hides=(...more)=>{const w=Mason.climber(Mason.build([rail,...more].map(b=>Mason.block(b)))),q=Mason.holds(w,0,1.6,-1,.3).find(q=>q.nz>0&&Math.abs(q.x)<.1);return w.ground.isHidden({x:0,y:1.6,z:0},q)};return [hides(),hides(wall)]"""); check('a wall hides what is behind it',n==[False,True],n)
r=t.run("const site=await H.town(),{blocks}=await Gen.ask('site',site.i,site.j),w=Mason.climber(blocks),all=[];for(const b of blocks)for(let k=0;k<b.solid.length;k+=7*9)all.push(...Mason.holds(w,(b.solid[k]+b.solid[k+3])/2,b.solid[k+4],(b.solid[k+2]+b.solid[k+5])/2,.3));const some=all.filter((_,i)=>i%Math.ceil(all.length/600)===0);return Mason.worst(blocks,some)")
check('a whole town',r['n']>300 and r['off']<.03,r)
t.end()
