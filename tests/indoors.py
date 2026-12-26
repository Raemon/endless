"""Walks in at the front door of every house in a town, and up its first stairs, as somebody with only their legs would. It goes in straight lines, so a table in the way can beat it now and then."""
from browser import *
t=T(int(sys.argv[1]) if len(sys.argv)>1 else 7,320,200); t.go(); t.step(10,.02)
r=t.g.evaluate("""async()=>{const key=(c,d)=>dispatchEvent(new KeyboardEvent(d?'keydown':'keyup',{code:c})),m=walk.me,l=walk.limb;let s=null;for(let r=0;r<20&&!s;r++)for(let i=-r;i<=r&&!s;i++)for(let j=-r;j<=r&&!s;j++)if(Math.max(Math.abs(i),Math.abs(j))===r&&Gen.kind(i,j)===2){const q=(await Gen.ask('site',i,j)).json;if(q.alive)s=q}
 await walk.travel(s.x,s.z);for(let i=0;i<200&&!walk.sites.get(s.i+','+s.j)?.grp;i++){walk.tick(.01);await new Promise(r=>setTimeout(r,30))}walk.settle(true);
 const go=async(p,secs)=>{key('KeyW',1);let n=0;while(n<secs*60&&Math.hypot(m.x-p[0],m.z-p[1])>.25){m.yaw=Math.atan2(m.x-p[0],m.z-p[1]);m.pitch=0;walk.tick(1/60);if(++n%60===0){walk.settle(true);await new Promise(r=>setTimeout(r,1))}}key('KeyW',0);return Math.hypot(m.x-p[0],m.z-p[1])<=.3};
 const out={doors:0,entered:0,stairs:0,climbed:0,stuck:[]};
 for(const [dx,dz,ix,iz,fx,fz,ux,uz,rise] of s.ways){const x=s.x+dx,z=s.z+dz;walk.place(x,Gen.height(x,z)+.15,z);walk.settle(true);out.doors++;const y0=m.y;if(await go([s.x+ix,s.z+iz],5))out.entered++;else{out.stuck.push('door '+[dx,dz].map(v=>v.toFixed(1)));continue}
  if(rise){out.stairs++;await go([s.x+fx,s.z+fz],5);await go([s.x+ux,s.z+uz],8);if(m.y-y0>rise-.4)out.climbed++;else out.stuck.push('stairs '+[fx,fz,(m.y-y0)].map(v=>v.toFixed(1)))}}return out}""")
print(r); assert r['entered']>=r['doors']*.95 and r['climbed']>=r['stairs']*.7 and not t.errors(),t.errors()[:3]
