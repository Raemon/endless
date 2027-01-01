"""The eye is never in a stone that is drawn, though it stands out of the boxes that stop a body: walking up to one, jumping under one, pulling up past one, and seen from behind. Low roofs still let one by. The climber alone, among boxes, with stones drawn beside them.

  python3 head.py high        instead, whether the page's own rock is felt far up a mountain"""
from browser import *
if sys.argv[1:]==['high']:
    t=T(7,320,200,laws='.u1',init=SEEDED+UNPAINTED); t.go(); t.step(3,.02)
    r=t.run("""const out=[];for(const [x,y,z] of [[607.18,608.05,-72.7]]){await walk.travel(x,z,true);await H.stay(x,y,z);let felt=0,missed=0;
     for(const {p,s,t,I} of Rocks.about(x,y+1,z,6))for(let i=0;i<I.length;i+=9){const [a,b,c]=[0,1,2].map(k=>new Vector3().fromArray(p,I[i+k])),n=b.clone().sub(a).cross(c.clone().sub(a)).normalize(),at=a.add(b).add(c).divideScalar(3).addScaledVector(n,.05),q={x:at.x+t.x*s,y:at.y,z:at.z+t.z*s},was={...q};Skin.clear(q,.2);Math.hypot(q.x-was.x,q.y-was.y,q.z-was.z)>1e-3?felt++:missed++}out.push({y:Math.round(y),felt,missed})}return out""")
    print(r); assert r[0]['y']>500 and all(q['felt']>30 and not q['missed'] for q in r),r
    t.end(); sys.exit()
t=T(7,320,200); t.go(); t.step(3,.02)
t.ev("""window.N={
 /** Has the page draw these stones, and no others. */
 draw(stones){const among=stones.map(([x0,y0,z0,x1,y1,z1])=>{const g=new THREE.BoxGeometry(x1-x0,y1-y0,z1-z0).translate((x0+x1)/2,(y0+y1)/2,(z0+z1)/2);return {p:g.attributes.position.array,s:16,t:{x:0,y:5,z:0},I:[...g.index.array].map(i=>i*3)}});Rocks.about=()=>among;Skin.forget()},
 /** How far a spot is from the nearest of them, or less than nothing if it is inside. */
 off:(p,stones)=>Math.min(...stones.map(([x0,y0,z0,x1,y1,z1])=>{const d=[Math.max(x0-p.x,p.x-x1),Math.max(y0-p.y,p.y-y1),Math.max(z0-p.z,p.z-z1)],most=Math.max(...d);return most<0?most:Math.hypot(...d.map(v=>Math.max(v,0)))})),
 climber(boxes,stones){const w=new Climb.Walk(()=>0,()=>-999);w.ground.addBoxes(new Float64Array(boxes));w.ground.skin=Skin;N.draw(stones);w.put(0,.01,0,0);return w},
 /** Does something for a while, and gives the nearest that the camera came; and how far it was from going smoothly, at most, in one frame. */
 go(w,stones,frames,f){let near=9,jolt=0;const was=[];for(let i=0;i<frames;i++){w.advance(H.ask(f(i,w.climber)),1/60,1.6);const p=w.view.camera.position.clone();near=Math.min(near,N.off(p,stones));was.push(p);if(was.length>3){was.shift();jolt=Math.max(jolt,Math.hypot(...['x','y','z'].map(k=>was[2][k]-2*was[1][k]+was[0][k])))}}return {near:+near.toFixed(3),jolt:+jolt.toFixed(3)}}}""")
WALL="[-3,-1,-3,3,5,-1.5,4]"
r=t.ev("""(()=>{const wall=%s,out={},flat=()=>({forward:1});
 {const nose=[[-.6,1.3,-1.5,.5,2.1,-1]];let w=N.climber(wall,nose);out.walks=N.go(w,nose,150,flat);const at={...w.climber.pos};out.stands=N.go(w,nose,90,()=>({}));out.stands.drift=+Math.hypot(w.climber.pos.x-at.x,w.climber.pos.z-at.z).toFixed(4);
  w=N.climber(wall,nose);out.slides=N.go(w,nose,200,i=>({forward:1,right:Math.sin(i/30),run:true}));out.slides.past=w.climber.pos.z<-1.1}
 {const low=[[-2,1.95,-1.5,2,2.4,1]];out.jumps=N.go(N.climber(wall,low),low,120,i=>({jump:true,pressed:{jump:i===20}}))}
 {const stone=[[-.5,2.05,-1.5,1.5,2.5,-1.1]],w=N.climber([...wall,-.6,1.81,-1.56,.6,1.9,-1.45,34],stone);w.put(0,.01,-1,0);w.view.pitch=.5;out.pulls=N.go(w,stone,400,(i,l)=>{const free=l.hands.findIndex(h=>h.state==='free'),hands=[false,false];if(free>=0&&i%%25===0)hands[free]=true;return {forward:i>120?1:0,pressed:{hands}}});out.pulls.mode=w.climber.mode;out.pulls.eye=+w.climber.eye.y.toFixed(2)}
 {const behind=[[-2,.9,.9,2,3,1.6]],w=N.climber(wall,behind);w.view.zoomBy(2);out.behind=N.go(w,behind,200,i=>{w.view.yaw=Math.sin(i/40);w.view.pitch=Math.sin(i/25)*.6;return {}})}
 // as they lean out, a click takes what was marked: edges one after another, up to where a hand no longer gets
 {const all=[];for(let y=2.9;y<3.9;y+=.02){const w=N.climber([...wall,-.6,1.81,-1.56,.6,1.9,-1.45,34,-.6,y-.09,-1.56,.6,y,-1.45,34],[[5,0,0,6,1,1]]),l=w.climber,aim=y=>{w.view.yaw=Math.atan2(l.eye.x-.1,l.eye.z+1.45);w.view.pitch=Math.atan2(y-l.eye.y,Math.hypot(l.eye.x-.1,l.eye.z+1.45))},go=(n,...hands)=>{for(let i=0;i<n;i++)w.advance(H.ask({pressed:{hands:i?[false,false]:hands}}),1/60,1.6)};
   w.put(0,.01,-1,0);aim(1.9);go(40,true,false);l.world.floor=()=>-50;l.outward=.35;aim(y);go(1,false,false);const marked=w.holds().some(h=>h.hand===1&&!h.isTooFar);go(1,false,true);all.push([marked,l.hands[1].state==='reach'])}
  out.marks={near:9,jolt:0,wrong:all.filter(([a,b])=>a!==b).length,had:all.filter(([a])=>a).length,of:all.length}}
 {const nose=[[.2,1.3,-1,1,2.1,1]],w=N.climber([.33,-1,-1,2,5,1,4],nose);out.pressed=N.go(w,nose,200,i=>{w.push(Math.min(.02,Math.max(0,.15-w.climber.pos.x)),0);return {}});const xs=[];for(let i=0;i<60;i++){w.push(Math.min(.02,Math.max(0,.15-w.climber.pos.x)),0);w.advance(H.ask(),i%%2?1/50:1/75,1.6);xs.push(w.view.camera.position.x)}out.pressed.tremble=+(Math.max(...xs)-Math.min(...xs)).toFixed(4)}
 // how far under a roof so high they get, drawn a little lower than it stops them, beside how far with nothing drawn; and that it is the head that gives way
 {const under=(crouch,high,lower,skin)=>{const roof=[[-1,high-lower,-4,1,high+1,-.5]],w=N.climber([-1,high,-4,1,high+1,-.5,4],roof);if(!skin)w.ground.skin={clear:()=>true,along:()=>1};const {near}=N.go(w,roof,240,()=>({forward:1,crouch}));return {far:-w.climber.pos.z,near}};
  out.roofs=[[true,[.95,1,1.02,1.08,1.15]],[false,[1.7,1.76,1.8,1.9]]].flatMap(([crouch,all])=>all.flatMap(high=>[0,.05].map(lower=>{const a=under(crouch,high,lower,true),b=under(crouch,high,lower,false);return [high,lower,+a.far.toFixed(2),+b.far.toFixed(2),a.near]})))}
 return out})()"""%WALL)
roofs=r.pop('roofs')
for k,v in r.items(): print('%-7s'%k,v)
NEAR=.1 # the nearest corner of what the page's camera draws is this far off
for v in roofs: print('roof at %.2f, drawn %.2f lower: %5.2f m in, %5.2f with nothing drawn, %.2f off it'%tuple(v))
assert all(abs(a-b)<.1 and near>NEAR for _,_,a,b,near in roofs),roofs
assert r['slides']['past'] and r['marks']['wrong']==0 and 0<r['marks']['had']<r['marks']['of'] and r['pressed']['tremble']<.002,r
assert all(v['near']>NEAR for v in r.values()),r
assert r['stands']['drift']<.001 and r['stands']['jolt']<.02 and r['walks']['jolt']<.1 and r['pulls']['mode']=='hang' and r['pulls']['eye']>2.4,r # and it leans out round what is over it
t.end()
