"""Walks into every room of every lived-in house of a town, or of another kind of place, as somebody with only their legs would: in at the front door,
through each inner doorway, up each stair. What is shut is opened first. The generator says where to walk, from one room into the next, in straight lines.

  python3 indoors.py [seed] [kind]        kinds: Town (unless named) Farm Mill Quarry Landmark Beacon Shrine Sky Vault"""
from browser import *
KINDS=dict(Landmark=1,Town=2,Farm=3,Mill=4,Quarry=5,Beacon=6,Shrine=7,Sky=9,Vault=10)
t=T(int(sys.argv[1]) if len(sys.argv)>1 else 7,320,200); t.go(); t.step(10,.02)
r=t.g.evaluate("""async kind=>{const key=(c,d)=>dispatchEvent(new KeyboardEvent(d?'keydown':'keyup',{code:c})),m=walk.me;let s=null;for(let r=0;r<20&&!s;r++)for(let i=-r;i<=r&&!s;i++)for(let j=-r;j<=r&&!s;j++)if(Math.max(Math.abs(i),Math.abs(j))===r&&Gen.kind(i,j)===kind){const q=(await Gen.ask('site',i,j)).json;if(q.ways.length)s=q}
 await walk.travel(s.x,s.z);for(let i=0;i<200&&!walk.sites.get(s.i+','+s.j)?.grp;i++){walk.tick(.01);await new Promise(r=>setTimeout(r,30))}walk.settle(true);for(const q of walk.sites.get(s.i+','+s.j).secrets)walk.solve(q);walk.settle(true);
 const go=async(p,secs)=>{key('KeyW',1);let n=0;while(n<secs*60&&Math.hypot(m.x-p[0],m.z-p[1])>.2){m.yaw=Math.atan2(m.x-p[0],m.z-p[1]);m.pitch=0;walk.tick(1/60);if(++n%60===0){walk.settle(true);await new Promise(r=>setTimeout(r,1))}}key('KeyW',0);return Math.hypot(m.x-p[0],m.z-p[1])<=.3};
 const out={rooms:0,entered:0,stairs:0,climbed:0,stuck:[]};
 for(const w of s.ways){const p=[];for(let i=0;i<w.length;i+=3)p.push([s.x+w[i],s.y+w[i+1],s.z+w[i+2]]);const last=p[p.length-1],up=last[1]-p[0][1]>1,round=q=>q.map((v,k)=>(v-[s.x,s.y,s.z][k]).toFixed(1)).join(' ');
  walk.place(p[0][0],Math.max(p[0][1],p[0][1]-s.y<.1?Gen.height(p[0][0],p[0][2]):-1e9)+.08,p[0][2]);walk.settle(true);for(let i=0;i<6;i++)walk.tick(1/60);out.rooms++;out.stairs+=up;let at=null;
  for(const q of p.slice(1))if(!await go([q[0],q[2]],3+Math.hypot(q[0]-m.x,q[2]-m.z)/1.2)){at=q;break}
  if(!at&&Math.abs(m.y-last[1])<.45){out.entered++;out.climbed+=up}else out.stuck.push((up?'stairs ':'door ')+round(p[0])+' > '+round(last)+' at '+round([m.x,m.y,m.z]))}return out}""",KINDS[sys.argv[2] if len(sys.argv)>2 else 'Town'])
print(r); assert r['entered']>=r['rooms']*.97 and r['climbed']>=r['stairs']*.95 and not t.errors(),t.errors()[:3]
