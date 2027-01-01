"""Finds a few secrets of every kind and does them by the moves the generator says will do it, standing where a person would, and checks that what was shut is open.
Also carrying, and an errand.      python3 puzzles.py [seed] [kind ...]        kinds: any of those below, `carry` and `errand`; all, and one of each, unless named; two if only one kind is. Several can run side by side."""
from browser import *
ALL=['wheels','figure','bells','tally','scales','mirrors','shade','rings','flow','push','latch','cairn','slab','earth','carry','errand']; kinds=sys.argv[2:] or ALL
EACH=1 if len(kinds)>1 else 2
t=T(int(sys.argv[1]) if len(sys.argv)>1 else 7,320,200); t.go()
t.ev("""window.P={
 /** Goes to the nearest place with such a thing in it that can be stood in front of from where `face` stands: some lie in rooms too small for that. */
 near:async ok=>{for(let k=0;k<6;k++){const s=await H.go(await H.find(0,s=>s.kind!=='Town'&&s.hots.some(ok),k),0,9),h=s.hots.find(ok);for(const d of [1.3,1.9,.9])for(let a=0;a<8;a++)if(H.face(h,d,a*Math.PI/4)===h)return s}},
 press:async(s,h)=>{for(const d of [1.3,1.9,.9])for(let k=0;k<8;k++){const hot=H.face(h,d,k*Math.PI/4),l=[...document.getElementById('label').children].map(e=>e.textContent).join(' / ');if(hot===h){walk.act();walk.tick(.05);return l}}return null},
 run:async n=>{for(let i=0;i<n;i++){walk.tick(.05);if(i%10===0)await H.wait(12)}},
 shut:q=>q.wait.filter(w=>!w.on).map(w=>walk.ground.query(w.b[0]+.05,w.b[1]+.1,w.b[2]+.05,w.b[3]-.05,Math.min(w.b[4]-.1,w.b[1]+1.8),w.b[5]-.05,[]).length>0),
 do:async(how,n)=>{const s0=await H.find(0,s=>s.secrets.some(q=>q.how===how),n),s=await H.go(s0,0,9),q=s.secrets.find(q=>q.how===how),m=walk.me;walk.place(s.x+q.p[0],s.y+q.p[1]+3,s.z+q.p[2]);walk.tick(.01);walk.settle(true);const before=P.shut(q),out=[];
  if(how==='shade'){for(let d=.02;d<.64;d+=.0005){const p=walk.shadeTip(q,d);if(Math.hypot(p[0]-q.spot[0],p[1]-q.spot[1])<q.wide){walk.day=d-.004;break}}m.sit=1;for(let i=0;i<60&&!q.done;i++){m.sit=1;walk.tick(1/60)}}
  else for(const i of q.sol||[0]){const h=s.hots.find(h=>h.act==='work'&&h.s===q.k&&(h.d===i));const l=await P.press(s,h);if(l===null)return `${s.i},${s.j} ${s.kind}: no hand could reach ${how} ${i}`;out.push(l)}
  await H.wait(30);await P.run(how==='flow'?260:60);walk.settle(true);return [s.kind,s.i+','+s.j,(q.sol||[0]).length+' moves',out[0],'gives '+q.gives,'shut '+before,'done',q.done,'open',!(q.n.door||q.n.slab)||!P.shut(q).some(v=>v)].join(', ')}}""")
ev=t.run
bad=[]; VERBS=dict(bells='strike',scales='lift',push='push',latch='lift',cairn='move',slab='push',earth='dig',shade='')
for how in [k for k in kinds if k not in ('carry','errand')]:
    for n in range(EACH):
        r=ev("return P.do('%s',%d)"%(how,n)); print(how.ljust(8),r,flush=True)
        if not r.endswith('done, true, open, true') or 'shut true' not in r and how!='rings': bad.append(how+': '+r)
        v=VERBS.get(how,'turn')
        if v and '/ e %s,'%v not in r: bad.append(how+' does not say '+v)
if 'carry' in kinds:
    r=ev("const b=walk.bag;b.items=[];const s=await P.near(h=>h.act==='wear'&&!h.by&&h.d===2);const o=[];walk.take({act:'take',d:0,temp:{o:new THREE.Object3D()}});o.push('one: '+b.items);walk.take({act:'take',d:3,temp:{o:new THREE.Object3D()}});o.push('two in hand swaps: '+b.items);const h=s.hots.find(h=>h.act==='wear'&&!h.by&&h.d===2);o.push(await P.press(s,h));walk.take({act:'take',d:2,temp:{o:new THREE.Object3D()}});o.push('with it: '+b.items);return o.join(' | ')"); print('carry   ',r)
    if not('one: 0' in r and 'swaps: 3' in r and 'with it: 3,2' in r): bad.append('carry: '+r)
if 'errand' in kinds:
    r=ev("walk.bag.items=[];const s=await H.go(await H.find(SHARED.KIND.Camp,s=>s.hots.some(h=>h.act==='errand')),0,9);const l=await P.press(s,s.hots.find(h=>h.act==='errand'));const j=walk.job;if(!j)return 'no parcel: '+l;await P.run(12);const shown=!document.getElementById('aim').hasAttribute('hidden');const k=await Gen.ask('site',j.i,j.j);await walk.travel(k.json.x+6,k.json.z+6);for(let i=0;i<200&&!walk.person;i++){walk.tick(.05);await H.wait(25)}const h=walk.person?.hot;if(!h)return 'nobody waiting';walk.place(h.x+1.7,h.y-1.2,h.z);for(let i=0;i<4;i++)walk.tick(.02);walk.me.yaw=Math.atan2(1.7,0);walk.me.pitch=-.1;for(let i=0;i<8;i++)walk.tick(.02);const a=document.getElementById('label').textContent,arrow=document.getElementById('aim').hasAttribute('hidden');walk.act();walk.tick(.05);return [l,a,'arrow shown',shown,'gone',arrow,'delivered',!walk.job].join(', ')"); print('errand  ',r)
    if 'arrow shown, true, gone, true, delivered, true' not in r: bad.append('errand: '+r)
print(len(bad),'wrong',bad); assert not bad; t.end()
