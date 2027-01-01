"""On a mountain to climb: begins on its shore, crawls into a cave, runs along the wall of a gallery over its pit, climbs out of the pit, and comes back after a fatal fall to the last open ground.

  python3 mountain.py [seed] [parts, as shore,crawl,gallery,fall]        parts can be run side by side"""
from browser import *
seed=int(sys.argv[1]) if len(sys.argv)>1 else 7; parts=sys.argv[2].split(',') if len(sys.argv)>2 else ['shore','crawl','gallery','fall']
t=T(seed,320,200,laws='.u1',init=SEEDED+UNPAINTED); t.go(); t.step(3,.02)
t.ev("""window.Bot={
 down:{},keys(o){for(const k of ['KeyW','ShiftLeft','Space','KeyC'])if(!!o[k]!==!!Bot.down[k])H.key(k,(Bot.down[k]=!!o[k])?1:0)},
 async run(n,f){for(let i=0;i<n;i++){/* the game holds them still until the rock about them has come; time goes faster here than that takes */for(let w=0;w<400&&isUnderground()&&!standsFirm();w++){walk.stream(true);walk.settle(true);await H.wait(20)}if(f&&f(i))return i;walk.tick(1/60);if(i%20===19){walk.stream(false);walk.settle(false);await new Promise(r=>setTimeout(r,1))}}return n},
 face(x,z,pitch=0){walk.me.yaw=Math.atan2(walk.me.x-x,walk.me.z-z);walk.me.pitch=pitch},
 off:(x,z)=>Math.hypot(walk.me.x-x,walk.me.z-z),
 async stand(x,y,z){Bot.keys({});walk.limb.stamina=1;await H.stay(x,y,z);for(let w=0;w<500&&window.caves&&!Rocks.isFirm(x,y,z)&&y<groundH(x,z)+1;w++){walk.place(x,y,z);walk.tick(.004);walk.stream(true);walk.settle(true);await H.wait(20)}walk.place(x,y,z);await Bot.run(30)},
 /** Up whatever is in front of them by whatever is above: one hand, then the other. */
 async climb(to,yaw,secs=40){const l=walk.limb,m=walk.me;let wait=0,turn=0;const looks=[];for(const p of [1.1,.8,.5,1.35,.2])for(const y of [0,.35,-.35,.75,-.75])looks.push([p,y]);
  const seek=(h,over)=>{let q=null;for(const [p,y] of looks){m.pitch=p;m.yaw=yaw+y;l.look.x=-Math.sin(m.yaw)*Math.cos(p);l.look.y=Math.sin(p);l.look.z=-Math.cos(m.yaw)*Math.cos(p);const g=l.findGrip(h,true,true);if(!g||g.y<=over+.04)continue;const o=l.hands[h===l.hands[0]?1:0].hold,worth=g.y-(o?.45*Math.hypot(g.x-o.x,g.z-o.z):0);if(!q||worth>q.worth)q={...g,p,y,worth}}m.pitch=q?q.p:.6;m.yaw=yaw+(q?q.y:0);return q};
  return await Bot.run(secs*60,i=>{if(l.pos.y>to-.3&&l.onGround||l.mode==='dead')return true;if(l.mode==='mantle'||i<wait)return;const [a,b]=l.hands,free=[a,b].findIndex(h=>h.state==='free');Bot.keys({KeyW:1});
   if(l.mode!=='hang'){const h=turn++%2,q=l.onGround&&seek(l.hands[h],l.pos.y+.6);if(q){Bot.keys({});walk.press.hands[h]=true}wait=i+25;return}
   if(free>=0){const o=l.hands[1-free],q=seek(l.hands[free],o.hold?o.hold.y-.3:-1e9);if(q){walk.press.hands[free]=true;wait=i+60}else wait=i+10;return}
   const h=Math.abs(a.hold.y-b.hold.y)<.06?turn++%2:a.hold.y<b.hold.y?0:1;walk.press.hands[h]=true;wait=i+24})}};
 window.caves=null""")
bad=[]
def check(name,ok,got):
    print(name,'ok' if ok else 'NOT OK',got,flush=True)
    if not ok: bad.append(name)
if 'shore' in parts:
    r=t.run("const s=ascent;await Bot.stand(s.x,Gen.now.height(s.x,s.z)+.1,s.z);return {high:me.y,summit:Gen.now.height(0,0),ground:limb.onGround,off:Bot.off(s.x,s.z),said:document.getElementById('label').children[2].textContent}")
    check('begins on the shore',r['ground'] and r['high']<14 and r['summit']>650 and r['off']<3 and r['said']=='',r)
    r=t.run("const x=-2817.9,z=209.1,y=Gen.now.height(x,z);place(x,y+.1,z);const at=[x,y-6,z].map(v=>Math.floor(v/16)),boxes=ground.addBoxes((await Gen.ask('body',...at)).solid);const open=ground.floor(x,z,y-6)<y-7;for(let i=0;i<60;i++)walk.tick(1/60);ground.take(boxes);return {open,down:+(y-limb.pos.y).toFixed(2)}") if seed==7 else None
    if r: check('stands on turf with a cave under it',r['open'] and abs(r['down'])<.1,r)
# natural caves near the start that have a gallery to run through
n=t.run("const all=await Gen.ask('caves',-1600,-1600,3200);window.caves=all.filter(c=>c.asks.includes('run'));return caves.length"); print(n,'caves with a gallery')
CRAWL="""const c=caves[arg],[x,y,z]=c.line[0];let last=0;while(c.line[last+1]&&Math.abs(c.line[last+1][1]-y)<.3&&Math.hypot(c.line[last+1][0]-c.line[last][0],c.line[last+1][2]-c.line[last][2])<8)last++;await Bot.stand(x,y+.1,z);const from=limb.pos.y;
 let k=1;Bot.keys({KeyW:1,KeyC:1});await Bot.run(2200,()=>{if(k>last)return true;const [u,,v]=c.line[k];Bot.face(u,v);if(Bot.off(u,v)<.35)k++});Bot.keys({});
 return {k,last,crouched:limb.crouched,under:isUnderground(),mode:limb.mode,fell:+(from-limb.pos.y).toFixed(1)}"""
if 'crawl' in parts:
    r=[t.run(CRAWL,k) for k in range(min(3,n))]
    check('crawls in',all(q['k']>q['last']>1 and q['under'] for q in r),r)
# a gallery is the room before its pit: along it from end to end, close by one wall and then, if that was the wrong one, by the other
GALLERY="""const c=caves[arg],i=c.rooms.findIndex((r,k)=>k&&c.rooms[k+1]&&c.rooms[k+1][1]<r[1]-3&&r[3]>4),[x,y,z]=c.rooms[i],pit=c.rooms[i+1],from=c.rooms[i-1],l=Math.hypot(x-from[0],z-from[2]),ways=[[c.way[0],c.way[1]],[-c.way[1],c.way[0]],[-c.way[0],-c.way[1]],[c.way[1],-c.way[0]]];
 const [ax,az]=ways.sort((a,b)=>b[0]*(x-from[0])+b[1]*(z-from[2])-a[0]*(x-from[0])-a[1]*(z-from[2]))[0],out={tries:[]};const at=()=>(limb.pos.x-x)*ax+(limb.pos.z-z)*az,pitAt=(pit[0]-x)*ax+(pit[2]-z)*az;
 for(const side of [1,-1]){const ox=-az*side,oz=ax*side;let start=null;for(let d=.2;d<9&&!start;d+=.4){const s=pitAt-d-2.4;if(ground.topAt(x+ax*s+ox*.6,z+az*s+oz*.6,y-1,y+.6)>y-.4)start=s}
  start-=3.6;let ran=false,edge=null;await Bot.stand(x+ax*start+ox*.7,y+.15,z+az*start+oz*.7);Bot.keys({KeyW:1,ShiftLeft:1});let held=0;
  await Bot.run(420,()=>{const s=at();walk.me.yaw=Math.atan2(-(ax+ox*.22),-(az+oz*.22));walk.me.pitch=0;if(limb.mode==='wallrun')ran=true;if(limb.onGround&&edge===null&&s>start+2.2){const f=.55;if(ground.topAt(limb.pos.x+ax*f,limb.pos.z+az*f,y-1,y+.6)<y-.6){edge=s;walk.press.jump=true;held=16}}Bot.keys({KeyW:1,ShiftLeft:1,Space:held-->0});return edge!==null&&s>edge+1.5&&limb.onGround||limb.pos.y<y-2.5&&limb.onGround});
  Bot.keys({});await Bot.run(20);out.tries.push({ran,start:+start.toFixed(1),edge:edge&&+edge.toFixed(1),far:edge===null?null:+(at()-edge).toFixed(1),up:+(limb.pos.y-y).toFixed(1),mode:limb.mode});}
 out.across=out.tries.some(q=>q.ran&&q.far>4.5&&Math.abs(q.up)<.6);
 // and out of the pit, up the end that they came from or the other
 for(const s of [1,-1]){await Bot.stand(pit[0],pit[1]+.2,pit[2]);const yaw=Math.atan2(-ax*s,-az*s);Bot.keys({KeyW:1});await Bot.run(160,()=>{walk.me.yaw=yaw});await Bot.climb(y,yaw);Bot.keys({});out.pit=+(limb.pos.y-y).toFixed(1);if(out.pit>-.5)break}
 return out"""
if 'gallery' in parts:
    r=[t.run(GALLERY,k) for k in range(min(2,n))]
    check('runs along a wall over a pit',sum(q['across'] for q in r)*2>=len(r),r)
    check('climbs out of the pit',sum(q['pit']>-.5 for q in r)*2>=len(r),[q['pit'] for q in r])
# after a fatal fall they are back where they last stood on open ground, and nowhere else
if 'fall' in parts:
    r=t.run("""const s=ascent;await Bot.stand(s.x,Gen.now.height(s.x,s.z)+.1,s.z);await Bot.run(400);const kept=[rest.x,rest.z];const c=caves[0].rooms[4];await Bot.stand(c[0],c[1]+.1,c[2]);await Bot.run(300);const same=rest.x===kept[0]&&rest.z===kept[1];
 limb.die('fall');for(let i=0;i<3000&&(limb.mode==='dead'||walk.away()||i<40);i++){walk.tick(.03);await H.wait(15)}await Bot.run(20);return {same,off:+Bot.off(s.x,s.z).toFixed(1),ground:limb.onGround,under:isUnderground()}""")
    check('comes back to open ground',r['same'] and r['off']<4 and r['ground'] and not r['under'],r)
print(t.errors()[:3]); assert not bad and not t.errors(),bad; t.b.close()
