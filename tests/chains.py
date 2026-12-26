"""Sets off natural chains of events (a rolling stone, fire, a hunt, thirst) and reports what followed."""
from browser import *
t=S(7,320,200); t.go()
HERE='h.all.length&&Math.hypot(h.x-walk.me.x,h.z-walk.me.z)<400' # those left behind by goto are about to be dropped
def herd(): # wait for grazers
    for k in range(200):
        if t.ev('walk.away()'): t.g.wait_for_timeout(200); continue # on the way back from a fall
        t.step(40,.05); t.g.wait_for_timeout(60)
        if t.ev(f"walk.herds.some(h=>!h.f.role&&{HERE})"): return True
state="JSON.stringify(walk.herds.map(h=>[h.f.role?'hunter':'grazer',h.mode,h.fright&&h.fright.why]))"
t.ev("window.calm=()=>Object.assign(walk.W,{cover:.3,rain:0})")
print('--- a stone rolls'); t.goto(300,-900,0,.15,0,6); 
for k in range(60):
    t.step(20,.05)
    if t.ev("walk.boulders.length"): break
print('stones found:',t.ev("walk.boulders.length")); herd()
r=t.g.evaluate("""async()=>{const b=walk.boulders[0];if(!b)return 'none';const h=walk.herds.find(h=>!h.f.role);const y0=b.y;const sp=Gen.spot(b.x,b.z);h.mode='graze';h.t=99;h.x=b.x+sp.dx*60;h.z=b.z+sp.dz*60;h.all.forEach((q,i)=>{q.x=b.x+sp.dx/sp.slope*55+i*2;q.z=b.z+sp.dz/sp.slope*55+i});walk.roost.push({x:b.x+sp.dx/sp.slope*30,z:b.z+sp.dz/sp.slope*30,y:b.y});const m=walk.me;const x0=b.x,z0=b.z;m.x=b.x-sp.dx/sp.slope*2;m.z=b.z-sp.dz/sp.slope*2;b.go=true;b.t=0;b.vx=sp.dx/sp.slope*1.7;b.vz=sp.dz/sp.slope*1.7;let top=0,log=[],f0=walk.flocks().length;for(let i=0;i<900&&b.go;i++){walk.tick(.033);top=Math.max(top,Math.hypot(b.vx,b.vz));if(h.mode!==log[log.length-1])log.push(h.mode);if(i%20==0)await new Promise(r=>setTimeout(r,1))}return {fell:(y0-b.y).toFixed(0)+' m',travelled:Math.hypot(b.x-x0,b.z-z0).toFixed(0)+' m',top:top.toFixed(1)+' m/s',grazers:log,why:h.fright&&h.fright.why,birds:walk.flocks().length-f0,sees:walk.doing(h.all[0])}}"""); print(r)
print('--- lightning'); t.goto(-58,-339,1,.2,0,6); herd()
r=t.g.evaluate("""async()=>{const h=walk.herds.find(h=>!h.f.role);h.mode='graze';h.t=99;const x=h.x+30,z=h.z;walk.fire(x,z,Gen.height(x,z));const log=[];let heat=[];for(let i=0;i<300;i++){walk.tick(.033);if(h.mode!==log[log.length-1])log.push(h.mode)}const why=h.fright&&h.fright.why;const a=walk.fires[0].heat;walk.W.rain=1;walk.W.cover=1;for(let i=0;i<300;i++){walk.W.rain=1;walk.tick(.1)}return {fires:walk.fires.length,grazers:log,why,heatDry:a.toFixed(2),heatAfterRain:walk.fires[0]?walk.fires[0].heat.toFixed(2):'out'}}"""); print(r); t.ev("walk.lightning()"); t.step(30,.05); print('strike ok; fires',t.ev("walk.fires.length"))
print('--- hunting'); t.goto(-58,-339,1,.2,0,6)
for k in range(80):
    t.step(40,.05); t.g.wait_for_timeout(40)
    if t.ev(f"walk.herds.some(h=>h.f.role&&{HERE})&&walk.herds.some(h=>!h.f.role&&h.f.size<5&&{HERE})"): break
r=t.g.evaluate("""async()=>{const p=walk.herds.find(h=>!h.f.role&&h.f.size<5),u=walk.herds.find(h=>h.f.role);const m=walk.me;const dx=90;u.all.forEach((b,i)=>{b.x=p.x+dx+i*3;b.z=p.z});u.mode='rest';u.t=0;u.tired=0;p.mode='graze';p.t=60;m.sit=0;m.x=p.x;m.z=p.z+150;const lu=[],lp=[];let says=new Set();for(let i=0;i<5200;i++){walk.tick(.04);if(u.mode!==lu[lu.length-1])lu.push(u.mode);if(p.mode!==lp[lp.length-1])lp.push(p.mode);if(i%300==0)says.add(walk.doing(u.all[0]));if(i%25==0)await new Promise(r=>setTimeout(r,1));if(lu.includes('eat')&&i>600)break}return {hunter:lu.join(' > '),grazers:lp.slice(0,14).join(' > '),killed:p.all.filter(b=>b.dead).length,carrionBirds:walk.dead.length,says:[...says]}}"""); print(r)
print('--- thirst'); herd(); r=t.g.evaluate("""async()=>{const h=walk.herds.find(h=>!h.f.role);walk.herds.filter(q=>q.f.role).forEach(q=>{q.mode='rest';q.t=1e4;q.all.forEach(b=>{b.x+=900})});walk.me.x=h.x;walk.me.z=h.z+110;walk.me.sit=1;h.thirst=2;h.mode='graze';h.t=0;const b0=Gen.spot(h.x,h.z).bank,log=[];let end=b0,say='';for(let i=0;i<6000;i++){walk.day=.12;walk.tick(.04);if(h.mode!==log[log.length-1]){log.push(h.mode);if(h.mode==='water')say=walk.doing(h.all[0])}if(h.mode==='drink'){end=Gen.spot(h.all[0].x,h.all[0].z).bank;if(h.t<3)break}if(i%25==0)await new Promise(r=>setTimeout(r,1))}return {metresToWaterBefore:b0.toFixed(0),after:end.toFixed(0),log:log.join(' > '),say}}"""); print(r)
print([e[:300] for e in t.err if 'GPU' not in e][2:6])
