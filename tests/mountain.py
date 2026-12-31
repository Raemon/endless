"""Climbs a mountain's trail, section by section, by the moves each asks for; and tries the first few without, which must not do.

  python3 mountain.py [seed] [sections, as 0,1,2]"""
from browser import *
seed=int(sys.argv[1]) if len(sys.argv)>1 else 7; only=[int(v) for v in sys.argv[2].split(',')] if len(sys.argv)>2 else None
t=T(seed,320,200,laws='.u1',init=SEEDED+UNPAINTED); t.go(); t.step(3,.02)
t.ev("""window.Bot={
 s:null,log:[],
 /** A spot so far along a section, so far out and up from where its hard part begins; and where they are, the same way. */
 spot(s,d,up){const S=Bot.s;return {x:S.x+S.ax*(s+7.5)+S.ox*d,y:S.y+up,z:S.z+S.az*(s+7.5)+S.oz*d}},
 here(){const S=Bot.s,m=walk.limb.pos,dx=m.x-S.x,dz=m.z-S.z;return {s:dx*S.ax+dz*S.az-7.5,d:dx*S.ox+dz*S.oz,up:m.y-S.y}},
 async begin(k,d=0,s=-7.5){const q=ascent.sections[k],ax=-Math.sin(q.yaw),az=-Math.cos(q.yaw);let ox=-az,oz=ax;if(ox*q.x+oz*q.z<0){ox=-ox;oz=-oz}Bot.s={...q,ax,az,ox,oz};Bot.keys({});walk.limb.stamina=1;const p=Bot.spot(s,d,.1);await H.stay(p.x,p.y,p.z);const near=Bot.spot(-2,0,.1);await H.stay(near.x,near.y,near.z);await H.stay(p.x,p.y,p.z);walk.place(p.x,p.y,p.z);await Bot.run(20)},
 down:{},keys(o){for(const k of ['KeyW','KeyS','KeyA','KeyD','ShiftLeft','Space','KeyC'])if(!!o[k]!==!!Bot.down[k])H.key(k,(Bot.down[k]=!!o[k])?1:0)},
 async run(n,f){for(let i=0;i<n;i++){if(f&&f(i))return i;walk.tick(1/60);if(i%20===19){walk.stream(false);walk.settle(false);await new Promise(r=>setTimeout(r,1))}}return n},
 look(p){const e=walk.limb.eye,dx=p.x-e.x,dy=p.y-e.y,dz=p.z-e.z;walk.me.yaw=Math.atan2(-dx,-dz);walk.me.pitch=Math.atan2(dy,Math.hypot(dx,dz))},
 dead:()=>walk.limb.mode==='dead'||Bot.here().up<-5,
 /** Runs toward a line along the section, jumping where it is told to. */
 async dash(d,to,jumps,o={}){const l=walk.limb,left=[...jumps];let held=0;return await Bot.run(o.most||400,()=>{const q=Bot.here();if(q.s>to&&l.onGround||Bot.dead()||o.until?.())return true;const a=Bot.spot(q.s+3,typeof d==='function'?d(q.s):d,1.2);walk.me.yaw=Math.atan2(-(a.x-l.pos.x),-(a.z-l.pos.z));walk.me.pitch=0;Bot.keys({KeyW:1,ShiftLeft:!o.walk,Space:held>0,KeyC:o.crouch});held--;if(left.length&&q.s>left[0]&&(l.onGround||l.mode==='wallrun')){left.shift();walk.press.jump=true;held=14}})},
 /** Sends a hand to the hold nearest a spot. */
 async reach(h,p){const l=walk.limb;Bot.look(p);Bot.keys({});await Bot.run(3,()=>{Bot.look(p)});const g=l.findGrip(l.hands[h],true,true);if(!g)return false;walk.press.hands[h]=true;await Bot.run(40,()=>{Bot.look(p);return l.hands[h].state==='grip'});return l.hands[h].state==='grip'},
 /** Along the edges of the face beside the trail, one hand after the other, and on to the footing at the end. */
 async along(base=0,up=0,on=true){const l=walk.limb,at0=(at,d)=>Bot.spot(base+at,d,up+1.8),lead=Bot.s.ox*Bot.s.az-Bot.s.oz*Bot.s.ax<0?0:1;Bot.keys({});await Bot.run(25);let at=.1;for(const h of [lead,1-lead])await Bot.reach(h,at0(at,-.82));
  for(let i=0;i<30&&at<5.3&&!Bot.dead()&&l.mode==='hang';i++){at=Math.min(5.4,at+.45);for(const h of [lead,1-lead]){if(l.hands[h].state==='grip')walk.press.hands[h]=true;await Bot.run(4);await Bot.reach(h,at0(at-(h===lead?0:.2),-.88))}}
  Bot.at=Bot.here();if(!on)return;const a=Bot.spot(base+8,.3,1);walk.me.yaw=Math.atan2(-(a.x-l.pos.x),-(a.z-l.pos.z));walk.me.pitch=0;walk.press.letGo=true;Bot.keys({KeyW:1});await Bot.run(50);await Bot.dash(.3,base+6.6,[],{most:120})},
 /** Out into the air to a wall, and takes hold of whatever comes. */
 async fling(d,jumps){const l=walk.limb;await Bot.dash(d,99,jumps,{most:400,until:()=>{const q=Bot.here();return q.s>jumps.at(-1)+.7}});for(let i=0;i<70&&l.mode!=='hang'&&!Bot.dead();i++){for(const h of [0,1])if(l.hands[h].state==='free'&&i%8===0)walk.press.hands[h]=true;await Bot.run(1)}Bot.caught=l.mode;Bot.keys({KeyW:1});await Bot.run(20)},
 /** Up a wall by whatever is above: one hand, then the other. */
 async climb(to,secs=40){const l=walk.limb,m=walk.me,yaw=Bot.s.yaw;let wait=0,stuck=0;const looks=[];for(const p of [1.1,.8,.5,1.35,.2])for(const y of [0,.35,-.35,.75,-.75])looks.push([p,y]);
  const seek=(h,over)=>{let q=null;for(const [p,y] of looks){m.pitch=p;m.yaw=yaw+y;l.look.x=-Math.sin(m.yaw)*Math.cos(p);l.look.y=Math.sin(p);l.look.z=-Math.cos(m.yaw)*Math.cos(p);const g=l.findGrip(h,true,true);if(!g||g.y<=over+.04)continue;const o=l.hands[h===l.hands[0]?1:0].hold,worth=g.y-(o?.45*Math.hypot(g.x-o.x,g.z-o.z):0);if(!q||worth>q.worth)q={...g,p,y,worth}}if(q){m.pitch=q.p;m.yaw=yaw+q.y}else{m.pitch=.6;m.yaw=yaw}return q};
  return await Bot.run(secs*60,i=>{const up=Bot.here().up;if(up>to-.2&&l.onGround||Bot.dead())return true;if(l.mode==='mantle'||i<wait)return;const [a,b]=l.hands,free=[a,b].findIndex(h=>h.state==='free');Bot.keys({KeyW:1});
   if(l.mode!=='hang'){const h=(stuck++)%2,q=l.onGround&&seek(l.hands[h],l.pos.y+.6);if(q){Bot.keys({});walk.press.hands[h]=true}wait=i+25;return}
   if(free>=0){const o=l.hands[1-free],q=seek(l.hands[free],o.hold?o.hold.y-.3:-1e9);if(q){walk.press.hands[free]=true;wait=i+60;stuck=0}else{wait=i+10;if(++stuck>14)return Bot.stuck=true}return}
   const h=Math.abs(a.hold.y-b.hold.y)<.06?(Bot.turn=!Bot.turn)?0:1:a.hold.y<b.hold.y?0:1;if(up>Bot.top+.05){Bot.top=up;Bot.same=0}else if(++Bot.same>3)return Bot.stuck=true;walk.press.hands[h]=true;wait=i+24})},
 /** Lets fly from the wall, straight up, and catches what comes. */
 async leap(){const l=walk.limb;Bot.keys({KeyW:1});for(let k=0;k<2;k++){const f=l.hands.findIndex(h=>h.state==='free');if(f>=0){walk.me.yaw=Bot.s.yaw;walk.me.pitch=.5;walk.press.hands[f]=true;await Bot.run(24)}}await Bot.run(24);const y=l.eye.y;walk.me.yaw=Bot.s.yaw;walk.me.pitch=1.15;Bot.keys({KeyW:1,Space:1});walk.press.jump=true;await Bot.run(45);Bot.keys({KeyW:1});let n=0;await Bot.run(70,i=>{if(i%6===0)for(const h of [0,1])if(l.hands[h].state==='free')walk.press.hands[h]=true;return l.mode==='hang'&&i>12});await Bot.run(20);return l.mode==='hang'&&l.eye.y>y+.7}};""")
WAYS={
 'climb':"await Bot.dash(0,-1.2,[],{walk:1,most:260});await Bot.climb(Bot.s.up);",
 'jump':"await Bot.dash(0,17,[-.35,5.85,12.05]);",
 'crawl':"await Bot.dash(.2,6.6,[],{walk:1,crouch:1,most:600});",
 'run':"await Bot.dash(-.35,8.4,[-.5]);",
 'tips':"await Bot.dash(-.35,-.3,[],{walk:1,most:260});await Bot.along();",
 'climb leap':"await Bot.dash(0,-1.2,[],{walk:1,most:260});await Bot.climb(Bot.s.up);Bot.half=Bot.here().up;Bot.leapt=await Bot.leap();Bot.stuck=false;Bot.same=0;Bot.top=-9;await Bot.climb(Bot.s.up);",
 'jump climb':"await Bot.fling(0,[-.35]);await Bot.climb(Bot.s.up);",
 'run jump':"await Bot.dash(s=>s>6.6?1.9:-.35,16.8,[-.5,6.9,12.1]);",
 'tips climb':"await Bot.dash(-.35,-.3,[],{walk:1,most:260});await Bot.along(0,0,false);await Bot.climb(Bot.s.up);",
 'jump climb leap':"await Bot.fling(0,[-.35]);await Bot.climb(Bot.s.up);Bot.half=Bot.here().up;Bot.leapt=await Bot.leap();Bot.stuck=false;Bot.same=0;await Bot.climb(Bot.s.up);",
 'run jump climb':"await Bot.fling(s=>s>6.6?1.6:-.35,[-.5,6.9,12.1]);await Bot.climb(Bot.s.up);",
 'climb tips run':"await Bot.dash(0,-1.2,[],{walk:1,most:260});await Bot.climb(Bot.s.up);await Bot.dash(-.35,6.5,[],{walk:1,most:400});Bot.keys({});await Bot.run(200);await Bot.along(6.8,Bot.s.up);await Bot.dash(-.35,24.6,[15.4]);",
}
def through(k,js):
    return t.run("await Bot.begin(arg);Bot.stuck=false;Bot.same=0;Bot.top=-9;"+js+"await Bot.run(20);const q=Bot.here();return {s:+q.s.toFixed(1),d:+q.d.toFixed(1),up:+q.up.toFixed(1),mode:walk.limb.mode,foot:walk.limb.onGround,long:Bot.s.long,to:Bot.s.up,half:Bot.half,leapt:Bot.leapt,caught:Bot.caught,stamina:+walk.limb.stamina.toFixed(2)}",k)
done=lambda r:r['foot'] and abs(r['up']-r['to'])<.7 and r['s']>-.5 and (r['to']>1 or r['s']>r['long']-9.2)
bad=[]
for k,s in enumerate(t.ev('ascent.sections')):
    if only and k not in only: continue
    way=WAYS.get(' '.join(s['moves']))
    if not way: print(k,s['moves'],'no bot'); continue
    for go in range(3): # as a person would, who may miss once
        r=through(k,way)
        if done(r): break
    print(k,' + '.join(s['moves']),'done' if done(r) else 'NOT DONE','at try %d,'%(go+1),r,flush=True)
    if not done(r): bad.append(k)
# without what they ask for
CHEATS={1:"await Bot.dash(0,17,[-.35,5.85,12.05],{walk:1});",2:"await Bot.dash(.2,6.6,[-3,-1.5,-.5],{most:500});",3:"await Bot.dash(1.5,8.4,[-.35]);",4:"await Bot.dash(1.5,6.6,[-.35]);",0:"for(let i=0;i<4;i++)await Bot.dash(i-2,3,[-3,-1.6,-1],{most:200});"}
for k,js in CHEATS.items():
    if only and k not in only: continue
    r=through(k,js); print(k,'without:',r); 
    if done(r): bad.append('cheated %d'%k)
# whoever falls comes back at the foot of the section they fell from, facing up it, and no lower
if not only or 1 in only:
    r=t.run("""const S=ascent.sections;ascent.upTo=-1;await Bot.begin(3);await Bot.run(40);const high=ascent.upTo;await Bot.begin(1);await Bot.run(40);const kept=ascent.upTo;restAt(me.x,me.z);const said=whatIsAsked();walk.limb.die('fall');for(let i=0;i<3000&&(walk.limb.mode==='dead'||walk.away()||i<40);i++){walk.tick(.03);await H.wait(15)}
     await Bot.run(20);const m=walk.me,turn=m.yaw-S[3].yaw;return {high,kept,said,back:+Math.hypot(m.x-S[3].x,m.z-S[3].z).toFixed(1),up:+(m.y-S[3].y).toFixed(1),facing:+Math.cos(turn).toFixed(2)}""")
    print('after a fall:',r); assert r['high']==r['kept']==3 and r['said']=='' and r['back']<2 and abs(r['up'])<1 and r['facing']>.99,r
print(t.errors()[:3]); assert not bad,bad; t.b.close()
