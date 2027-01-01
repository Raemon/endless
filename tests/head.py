"""The eye is never in a stone that is drawn, though it stands out of the boxes that stop a body: walking up to one, jumping under one, pulling up past one, and seen from behind. The climber alone, among boxes, with stones drawn beside them."""
from browser import *
t=T(7,320,200); t.go(); t.step(3,.02)
t.ev("""window.N={
 push:(o={})=>({forward:0,right:0,run:false,jump:false,crouch:false,...o,pressed:{jump:false,crouch:false,letGo:false,hands:[false,false],...o.pressed}}),
 /** Has the page draw these stones, and no others. */
 draw(stones){const among=stones.map(([x0,y0,z0,x1,y1,z1])=>{const g=new THREE.BoxGeometry(x1-x0,y1-y0,z1-z0).translate((x0+x1)/2,(y0+y1)/2,(z0+z1)/2);return {p:g.attributes.position.array,s:1,t:{x:0,y:0,z:0},I:[...g.index.array].map(i=>i*3)}});Rocks.about=()=>among;Skin.forget()},
 /** How far a spot is from the nearest of them, or less than nothing if it is inside. */
 off:(p,stones)=>Math.min(...stones.map(([x0,y0,z0,x1,y1,z1])=>{const d=[Math.max(x0-p.x,p.x-x1),Math.max(y0-p.y,p.y-y1),Math.max(z0-p.z,p.z-z1)],most=Math.max(...d);return most<0?most:Math.hypot(...d.map(v=>Math.max(v,0)))})),
 climber(boxes,stones){const w=new Climb.Walk(()=>0,()=>-999);w.ground.addBoxes(new Float64Array(boxes));w.ground.skin=Skin;N.draw(stones);w.put(0,.01,0,0);return w},
 /** Does something for a while, and gives the nearest that the camera came; and how far it was from going smoothly, at most, in one frame. */
 go(w,stones,frames,f){let near=9,jolt=0;const was=[];for(let i=0;i<frames;i++){w.advance(N.push(f(i,w.climber)),1/60,1.6);const p=w.view.camera.position.clone();near=Math.min(near,N.off(p,stones));was.push(p);if(was.length>3){was.shift();jolt=Math.max(jolt,Math.hypot(...['x','y','z'].map(k=>was[2][k]-2*was[1][k]+was[0][k])))}}return {near:+near.toFixed(3),jolt:+jolt.toFixed(3)}}}""")
WALL="[-3,-1,-3,3,5,-1.5,4]"
r=t.ev("""(()=>{const wall=%s,out={},flat=()=>({forward:1});
 {const nose=[[-.6,1.3,-1.5,.5,2.1,-1]];let w=N.climber(wall,nose);out.walks=N.go(w,nose,150,flat);const at={...w.climber.pos};out.stands=N.go(w,nose,90,()=>({}));out.stands.drift=+Math.hypot(w.climber.pos.x-at.x,w.climber.pos.z-at.z).toFixed(4);
  w=N.climber(wall,nose);out.slides=N.go(w,nose,200,i=>({forward:1,right:Math.sin(i/30),run:true}));out.slides.past=w.climber.pos.z<-1.1}
 {const low=[[-2,1.95,-1.5,2,2.4,1]];out.jumps=N.go(N.climber(wall,low),low,120,i=>({jump:true,pressed:{jump:i===20}}))}
 {const stone=[[-.5,2.05,-1.5,1.5,2.5,-1.1]],w=N.climber([...wall,-.6,1.81,-1.56,.6,1.9,-1.45,34],stone);w.put(0,.01,-1,0);w.view.pitch=.5;out.pulls=N.go(w,stone,400,(i,l)=>{const free=l.hands.findIndex(h=>h.state==='free'),hands=[false,false];if(free>=0&&i%%25===0)hands[free]=true;return {forward:i>120?1:0,pressed:{hands}}});out.pulls.mode=w.climber.mode;out.pulls.eye=+w.climber.eye.y.toFixed(2)}
 {const behind=[[-2,.9,.9,2,3,1.6]],w=N.climber(wall,behind);w.view.zoomBy(2);out.behind=N.go(w,behind,200,i=>{w.view.yaw=Math.sin(i/40);w.view.pitch=Math.sin(i/25)*.6;return {}})}
 return out})()"""%WALL)
for k,v in r.items(): print('%-7s'%k,v)
NEAR=.1 # the nearest corner of what the page's camera draws is this far off
assert all(v['near']>NEAR for v in r.values()),r
assert r['stands']['drift']<.001 and r['stands']['jolt']<.02 and r['walks']['jolt']<.1 and r['pulls']['mode']=='hang' and r['pulls']['eye']>2.4,r # and it leans out round what is over it
t.end()
