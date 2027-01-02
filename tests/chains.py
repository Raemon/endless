"""Sets off natural chains of events, and checks what followed: a stone rolls and grazers run from it, a fire that the rain puts down, and a hunt.

  python3 chains.py [stone fire hunt]"""
from browser import *
t=T(7,320,200,init=SEEDED+UNPAINTED); t.go(); parts=sys.argv[1:] or ['stone','fire','hunt']
t.ev("""walk.limb.die=()=>{};window.C={
 near:h=>h.all.length&&Math.hypot(h.x-walk.me.x,h.z-walk.me.z)<400,grazers:()=>walk.herds.find(h=>!h.f.role&&C.near(h)),hunters:()=>walk.herds.find(h=>h.f.role&&C.near(h)),
 stand:(x,z)=>walk.place(x,surf(x,z)+.1,z),
 /** Lets time pass until something is so. */
 pass:async(secs,d,f)=>{for(let i=0;i<secs/d;i++){walk.tick(d);const q=f?.(i);if(q)return q;if(i%25===0)await H.wait(1)}},
 go:async(x,z)=>{await walk.travel(x,z);walk.day=.15;C.stand(x,z);await C.pass(6,.05)},
 /** What a herd was up to, one thing after another. */
 diary:h=>{const log=[];return {log,note:()=>{if(h.mode!==log.at(-1))log.push(h.mode)}}}};""")
def part(name,js,ok):
    if name not in parts: return
    r=t.run(js); print(name.ljust(7),r,flush=True); assert ok(r),name
part('stone',"""await C.go(300,-900);const h=await C.pass(400,.05,C.grazers),b=await C.pass(100,.05,()=>walk.boulders[0]);if(!h||!b)return {found:!!b,grazers:!!h};
 const y0=b.y,x0=b.x,z0=b.z,q=Gen.now.spot(x0,z0),dx=q.dx/q.slope,dz=q.dz/q.slope,d=C.diary(h);let top=0,why='';C.stand(x0-dx*2,z0-dz*2);b.go=true;b.t=0;b.vx=dx*1.7;b.vz=dz*1.7;
 const graze=()=>{const v=Math.hypot(b.vx,b.vz),x=b.x+b.vx/v*30,z=b.z+b.vz/v*30;h.mode='graze';h.t=99;h.fright=null;h.all.forEach((a,i)=>{a.x=x+i*2;a.z=z+i});h.x=x;h.z=z};
 await C.pass(30,.033,()=>Math.hypot(b.vx,b.vz)>3.2);graze();// in its way once it is under way: the hill may turn it aside before
 await C.pass(30,.033,()=>{top=Math.max(top,Math.hypot(b.vx,b.vz));d.note();if(!why&&h.mode==='flee')why=h.fright.why;return !b.go});return {fell:y0-b.y,travelled:Math.hypot(b.x-x0,b.z-z0),top,grazers:d.log,why}""",
 lambda r:r.get('fell',0)>5 and r['travelled']>20 and r['top']>3 and 'flee' in r['grazers'] and r['why']=='stone')
part('fire',"""await C.go(-58,-339);const h=await C.pass(400,.05,C.grazers);if(!h)return {};h.mode='graze';h.t=99;const d=C.diary(h);let why='';walk.fire(h.x+30,h.z,surf(h.x+30,h.z));await C.pass(10,.033,()=>{d.note();if(!why&&h.mode==='flee')why=h.fright.why});const f=walk.fires[0],dry=f.heat;
 await C.pass(30,.1,()=>{walk.W.rain=walk.W.cover=1});const wet=f.heat,n=walk.fires.length;walk.lightning();await C.pass(1.5,.05);return {grazers:d.log,why,dry,wet,fires:[n,walk.fires.length]}""",
 lambda r:r and 'flee' in r['grazers'] and r['why']=='fire' and r['dry']>.5 and r['wet']<r['dry']-.2)
part('hunt',"""await C.go(-58,-339);const prey=()=>walk.herds.find(h=>!h.f.role&&h.f.size<5&&C.near(h));if(!await C.pass(400,.05,()=>prey()&&C.hunters()))return {};
 let kept=null;const p=prey(),u=C.hunters(),du=C.diary(u),all=new Map(),notes=()=>{for(const h of walk.herds)if(!h.f.role){if(!all.has(h))all.set(h,C.diary(h));all.get(h).note()}};u.all.forEach((b,i)=>{b.x=p.x+90+i*3;b.z=p.z});u.mode='rest';u.t=0;u.tired=0;p.mode='graze';p.t=60;C.stand(p.x,p.z+150);
 await C.pass(200,.04,()=>{notes();du.note();walk.W.rain=walk.W.cover=0;const q=u.prey??p;if(q!==kept){kept=q;q.mode='graze'}if(q.mode==='graze'&&!du.log.includes('chase')){q.t=9;q.thirst=0}return du.log.includes('eat')});// whichever herd they go for stays where it is, or they follow it for ever
 const [q,d]=[...all].find(([h])=>h.all.some(b=>b.dead))||[p,all.get(p)];return {hunters:du.log,grazers:d.log.slice(0,14),killed:q.all.filter(b=>b.dead).length,over:walk.dead.length}""",
 lambda r:r and 'stalk' in r['hunters'] and 'chase' in r['hunters'] and 'flee' in r['grazers'] and r['killed'] and r['over'])
t.end()
