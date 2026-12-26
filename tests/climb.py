"""Walks up each kind of climbable landmark."""
from browser import *
t=T(7,320,200); t.go()
r=t.g.evaluate("""async()=>{const out=[];const want=[0,2,3,6,9,9];const tried=new Set();
for(const w of want){let S=null;for(let r=0;r<60&&!S;r++)for(let i=-r;i<=r&&!S;i++)for(let j=-r;j<=r&&!S;j++){if(Math.max(Math.abs(i),Math.abs(j))!==r||Gen.kind(i,j)!==1||tried.has(i+','+j))continue;const s=(await Gen.ask('site',i,j)).json;if(s.sub===w&&(w<9||s.parts.some(p=>p.n==='ledge')))S=s}
 tried.add(S.i+','+S.j);await walk.travel(S.x+30,S.z);const m=walk.me;for(let i=0;i<80&&!(walk.sites.get(S.i+','+S.j)?.sol);i++){walk.tick(.01);await new Promise(r=>setTimeout(r,40))}
 const steps=w===6?S.solids.slice(-16-2).filter(q=>q[0]===1).slice(-16):S.solids.filter(q=>w===9||w===0?q[0]===1:(q[0]===0&&Math.abs(q[7]-q[6]-.3)<.01)).sort((a,b)=>a[7]-b[7]);
 const key=(c,d)=>dispatchEvent(new KeyboardEvent(d?'keydown':'keyup',{code:c}));
 const p0=steps[0];m.x=S.x+p0[1]+(w===6?p0[3]+1.5:0);m.z=S.z+p0[2]+(w===6?0:-1.5);m.y=S.y+.5;m.vx=m.vz=0;for(let i=0;i<10;i++)walk.tick(.03);
 key('KeyW',1);let k=0,n=0;const g=S.hots.filter(h=>h.act==='take')[0];
 const path=[...steps.map(q=>[S.x+q[1]+(w===6?q[3]-.45:0),S.z+q[2],S.y+q[7]]),[S.x+g.p[0],S.z+g.p[2],S.y+g.p[1]-1.4]];
 while(k<path.length&&n<9000){n++;const p=path[k];m.yaw=Math.atan2(m.x-p[0],m.z-p[1]);const d=Math.hypot(m.x-p[0],m.z-p[1]);if(d<(k===path.length-1?2.2:.8)&&m.y>p[2]-.75)k++;if(w===6&&p[2]-m.y>.6&&m.ground)key('Space',1);else key('Space',0);walk.tick(.016);if(n%60===0)await new Promise(r=>setTimeout(r,1))}
 key('KeyW',0);key('Space',0);out.push({w,name:S.name,steps:steps.length,reached:k+'/'+path.length,height:(m.y-S.y).toFixed(1),gift:(g.p[1]-1.4).toFixed(1),secs:(n*.016).toFixed(0)})}
return out}""")
for x in r: print(x)
