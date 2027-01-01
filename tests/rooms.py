"""The eye is not in what people build: at a sill that sticks out of a wall, under a beam, in a corner, beside a wall that is turned, and seen from behind in a small room. None of it stops a body that it did not stop before, and a pane that a body goes through does not throw the eye about."""
from browser import *
t=T(7,320,200,init=SEEDED+UNPAINTED)
t.ev("""const {BLOCK,PACK:[AXIS,SOLID]}=SHARED;
 window.Room={block:([x,y,z,turn,w,h,d],axis=0,solid=1)=>{const b=new Array(BLOCK.n).fill(0);b[0]=x;b[1]=y;b[2]=z;b[BLOCK.turn]=turn;b[BLOCK.wide]=w;b[BLOCK.high]=h;b[BLOCK.deep]=d;b[BLOCK.kind]=axis*AXIS+solid*SOLID;return b},
  /** How far a spot is from the nearest block as the page's own shader turns it, or less than nothing inside. */
  off:(squares,q)=>{let best=9;for(const {a,at} of squares)for(let i=0;i<a.length;i+=BLOCK.n){const {axis,solid,mat}=unpack(a[i+BLOCK.kind]);if(!solid&&(MATTER[mat]==='cloth'||a[i+BLOCK.glow]>0))continue;const p=new Vector3(q.x-at[0]-a[i],q.y-at[1]-a[i+1],q.z-at[2]-a[i+2]).applyAxisAngle(new Vector3(...[[0,1,0],[1,0,0],[0,0,1]][axis]),-a[i+BLOCK.turn]),d=[Math.abs(p.x)-a[i+BLOCK.wide],Math.abs(p.y)-a[i+BLOCK.high],Math.abs(p.z)-a[i+BLOCK.deep]],most=Math.max(...d);best=Math.min(best,most<0?most:Math.hypot(...d.map(v=>Math.max(v,0))))}return best},
  /** Somebody in the middle of these blocks, for so many frames: how near the camera comes to them (once they stand at a sill, for the head goes a little way over that with the body), how far from smoothly it goes (from behind it is pulled in at once), and where they end. */
  go(blocks,frames,f,{behind=false,drawn=true,from=0}={}){const squares=shaping(SHARED).squares(new Float32Array(blocks.flat()),24,[0,0,0]),w=new Climb.Walk(()=>0,()=>-999);if(drawn)H.drawOnly(w.ground,squares);for(const s of squares)w.ground.addBoxes(s.solid);if(behind)w.view.zoomBy(1);w.put(0,.01,0,0);
   let near=9,jolt=0;const was=[];for(let i=0;i<frames;i++){w.advance(H.ask(f(i,w)),1/60,1.6);const p=w.view.camera.position.clone();if(i>=from)near=Math.min(near,Room.off(squares,p));was.push(p);if(was.length>3){was.shift();jolt=Math.max(jolt,Math.hypot(...['x','y','z'].map(k=>was[2][k]-2*was[1][k]+was[0][k])))}}const r=v=>+v.toFixed(3);return {near:r(near),jolt:r(jolt),z:r(w.climber.pos.z),x:r(w.climber.pos.x)}}};0""")
NEAR=.1 # the nearest corner of what the page's camera draws is this far off
def check(name,ok,got): print(name.ljust(44),'ok' if ok else 'NOT OK',got,flush=True); assert ok,name
r=t.ev("""(()=>{const {block,go}=Room,wall=block([0,2,-1.5,0,3,2,.1]),on=()=>({forward:1}),out={};
 const both=(name,blocks,frames,f,o)=>{const a=go(blocks,frames,f,o),b=go(blocks,frames,f,{...o,drawn:false});out[name]={...a,bare:[b.x,b.z],was:b.near,bumps:b.jolt}};
 both('sill',[wall,block([0,1.62,-1.3,0,.6,.05,.1],0,2)],150,on,{from:60});
 both('beam',[block([0,1.9,-1.5,0,3,.2,.15],0,2)],150,on);both('low beam',[block([0,1.84,-1.5,0,3,.2,.15],0,2)],150,on);
 both('doorway',[block([-1.9,1.2,-1.5,0,1.5,1.2,.12]),block([1.9,1.2,-1.5,0,1.5,1.2,.12]),block([0,2.2,-1.5,0,.4,.2,.12]),block([-.36,1,-1.5,0,.04,1,.16],0,2),block([.36,1,-1.5,0,.04,1,.16],0,2),block([0,1.96,-1.5,0,.4,.05,.16],0,2)],150,on);
 both('sill of a turned wall',[block([0,2,-2.6,.3,1.5,2,.1]),block([-.3,1.62,-1.95,.3,.5,.04,.2],0,2)],150,on,{from:80});
 both('pane',[block([0,1,-1.5,0,3,1,.01],0,2)],150,on);
 const room=[block([0,2,-1,0,1,2,.1]),block([0,2,1,0,1,2,.1]),block([-1,2,0,0,.1,2,1]),block([1,2,0,0,.1,2,1]),block([0,2.4,0,0,1,.1,1]),block([.84,1.5,.5,0,.06,.3,.3],0,2)],turns=(i,w)=>{w.view.yaw=i/25;w.view.pitch=Math.sin(i/17)*.9;return {forward:i%200<100?1:0}};
 both('from behind in a small room',room,500,turns,{behind:true});both('in a small room',room,500,turns);
 const roof=[];for(let i=0;i<8;i++)roof.push(block([0,1.2+i*.28,1+i*.35,-.68,2,.03,.26],1));both('from behind under a roof',roof,300,(i,w)=>{w.view.yaw=Math.sin(i/30);w.view.pitch=Math.sin(i/19)*.8;return {}},{behind:true});
 return out})()""")
for k,v in r.items():
    same=abs(v['x']-v['bare'][0])+abs(v['z']-v['bare'][1])<.01
    check(k,same and (k=='pane' and v['z']<-2 or v['near']>NEAR) and ('behind' in k or v['jolt']<.12),v)
assert sum(v['was']<NEAR for v in r.values())>=5,'none of this tries anything'
t.end()
