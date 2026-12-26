"""Finds a few secrets of every kind and does them by the moves the generator says will do it, standing where a person would, and checks that what was shut is open.
Also carrying, and an errand.      python3 puzzles.py [seed] [kind ...]        kinds: any of those below, and `carry`; all, and one of each, unless named; two of each if five or fewer are. Several can run side by side."""
from browser import *
ALL=['wheels','figure','bells','tally','scales','mirrors','shade','rings','flow','push','latch','cairn','slab','earth','carry']; kinds=sys.argv[2:] or ALL
EACH=1 if len(kinds)>5 else 2
t=T(int(sys.argv[1]) if len(sys.argv)>1 else 7,320,200); t.go(); K=dict(Camp=13,Town=2)
t.ev("""window.P={wait:ms=>new Promise(r=>setTimeout(r,ms)),seen:new Map(),
 site:async(i,j)=>{const k=i+','+j;if(!P.seen.has(k))P.seen.set(k,(await Gen.ask('site',i,j)).json);return P.seen.get(k)},
 find:async(k,ok,n=0)=>{for(let r=0;r<40;r++)for(let i=-r;i<=r;i++)for(let j=-r;j<=r;j++){if(Math.max(Math.abs(i),Math.abs(j))!==r||!Gen.kind(i,j)||k&&Gen.kind(i,j)!==k)continue;const s=await P.site(i,j);if(ok(s)&&n--===0)return s}},
 go:async s=>{await walk.travel(s.x,s.z+9);let q;for(let i=0;i<200&&!(q=walk.sites.get(s.i+','+s.j))?.grp;i++){walk.tick(.01);await P.wait(30)}walk.settle(true);return q},
 press:async(s,h)=>{const m=walk.me;let l='';for(const d of [1.3,1.9,.9])for(let k=0;k<8;k++){const a=k*Math.PI/4;walk.place(h.x+Math.sin(a)*d,h.y-1.15,h.z+Math.cos(a)*d);walk.settle(true);for(let i=0;i<8;i++)walk.tick(.02);m.yaw=Math.atan2(m.x-h.x,m.z-h.z);m.pitch=Math.atan2(h.y-(m.y+1.62),Math.hypot(m.x-h.x,m.z-h.z));for(let i=0;i<4;i++)walk.tick(.03);l=[...document.getElementById('label').children].map(e=>e.textContent).join(' / ');if(walk.hot===h){walk.act();walk.tick(.05);return l}}return null},
 run:async n=>{for(let i=0;i<n;i++){walk.tick(.05);if(i%10===0)await P.wait(12)}},
 shut:q=>q.wait.filter(w=>!w.on).map(w=>walk.ground.query(w.b[0]+.05,w.b[1]+.1,w.b[2]+.05,w.b[3]-.05,Math.min(w.b[4]-.1,w.b[1]+1.8),w.b[5]-.05,[]).length>0),
 do:async(how,n)=>{const s0=await P.find(0,s=>s.secrets.some(q=>q.how===how),n),s=await P.go(s0),q=s.secrets.find(q=>q.how===how),m=walk.me;walk.place(s.x+q.p[0],s.y+q.p[1]+3,s.z+q.p[2]);walk.tick(.01);walk.settle(true);const before=P.shut(q),out=[];
  if(how==='shade'){for(let d=.02;d<.64;d+=.0005){const p=walk.shadeTip(q,d);if(Math.hypot(p[0]-q.spot[0],p[1]-q.spot[1])<q.wide){walk.day=d-.004;break}}m.sit=1;for(let i=0;i<60&&!q.done;i++){m.sit=1;walk.tick(1/60)}}
  else for(const i of q.sol||[0]){const h=s.hots.find(h=>h.act==='work'&&h.s===q.k&&(h.d===i));const l=await P.press(s,h);if(l===null)return `${s.i},${s.j} ${s.kind}: no hand could reach ${how} ${i}`;out.push(l)}
  await P.wait(30);await P.run(how==='flow'?260:60);walk.settle(true);return [s.kind,s.i+','+s.j,(q.sol||[0]).length+' moves',out[0],'gives '+q.gives,'shut '+before,'done',q.done,'open',!(q.n.door||q.n.slab)||!P.shut(q).some(v=>v)].join(', ')}}""")
def ev(j): return t.g.evaluate("async()=>{"+j+"}")
bad=[]; VERBS=dict(bells='strike',scales='lift',push='push',latch='lift',cairn='move',slab='push',earth='dig',shade='')
for how in [k for k in kinds if k!='carry']:
    for n in range(EACH):
        r=ev("return P.do('%s',%d)"%(how,n)); print(how.ljust(8),r,flush=True)
        if not r.endswith('done, true, open, true') or 'shut true' not in r and how!='rings': bad.append(how+': '+r)
        v=VERBS.get(how,'turn')
        if v and '/ e %s,'%v not in r: bad.append(how+' does not say '+v)
if 'carry' in kinds:
    r=ev("const b=walk.bag;b.items=[];const s=await P.go(await P.find(0,s=>s.kind!=='Town'&&s.hots.some(h=>h.act==='wear'&&!h.by&&h.d===2)));const o=[];walk.take({act:'take',d:0,temp:{o:new THREE.Object3D()}});o.push('one: '+b.items);walk.take({act:'take',d:3,temp:{o:new THREE.Object3D()}});o.push('two in hand swaps: '+b.items);const h=s.hots.find(h=>h.act==='wear'&&!h.by&&h.d===2);o.push(await P.press(s,h));walk.take({act:'take',d:2,temp:{o:new THREE.Object3D()}});o.push('with it: '+b.items);return o.join(' | ')"); print('carry   ',r)
    if not('one: 0' in r and 'swaps: 3' in r and 'with it: 3,2' in r): bad.append('carry: '+r)
    r=ev("walk.bag.items=[];const s=await P.go(await P.find(%d,s=>s.hots.some(h=>h.act==='errand')));const l=await P.press(s,s.hots.find(h=>h.act==='errand'));const j=walk.job;if(!j)return 'no parcel: '+l;await P.run(12);const shown=!document.getElementById('aim').hasAttribute('hidden');const k=await Gen.ask('site',j.i,j.j);await walk.travel(k.json.x+6,k.json.z+6);for(let i=0;i<200&&!walk.person;i++){walk.tick(.05);await P.wait(25)}const h=walk.person?.hot;if(!h)return 'nobody waiting';walk.place(h.x+1.7,h.y-1.2,h.z);for(let i=0;i<4;i++)walk.tick(.02);walk.me.yaw=Math.atan2(1.7,0);walk.me.pitch=-.1;for(let i=0;i<8;i++)walk.tick(.02);const a=document.getElementById('label').textContent,arrow=document.getElementById('aim').hasAttribute('hidden');walk.act();walk.tick(.05);return [l,a,'arrow shown',shown,'gone',arrow,'delivered',!walk.job].join(', ')"%K['Camp']); print('errand  ',r)
    if 'arrow shown, true, gone, true, delivered, true' not in r: bad.append('errand: '+r)
print(len(bad),'wrong',bad); assert not bad and not t.errors(),t.errors()[:5]
