"""The eye is not in what people build: at a sill that sticks out of a wall, under a beam, in a corner, beside a wall that is turned, and seen from behind in a small room. None of it stops a body that it did not stop before, and the view never leaps for it: not at a pane, nor for somebody who crouches in among shelves, nor from behind through a door that has just been opened."""
from browser import *
t=T(7,320,200,init=SEEDED+UNPAINTED)
t.ev("""const {BLOCK}=SHARED;
 window.Room={/** How far a spot is from the nearest block as the page's own shader turns it, or less than nothing inside. */
  off:(squares,q)=>{let best=9;for(const {a,at} of squares)for(let i=0;i<a.length;i+=BLOCK.n){const {axis,solid,mat}=unpack(a[i+BLOCK.kind]);if(!solid&&(MATTER[mat]==='cloth'||a[i+BLOCK.glow]>0))continue;const p=new Vector3(q.x-at[0]-a[i],q.y-at[1]-a[i+1],q.z-at[2]-a[i+2]).applyAxisAngle(new Vector3(...[[0,1,0],[1,0,0],[0,0,1]][axis]),-a[i+BLOCK.turn]),d=[Math.abs(p.x)-a[i+BLOCK.wide],Math.abs(p.y)-a[i+BLOCK.high],Math.abs(p.z)-a[i+BLOCK.deep]],most=Math.max(...d);best=Math.min(best,most<0?most:Math.hypot(...d.map(v=>Math.max(v,0))))}return best},
  /** Somebody in the middle of these blocks, for so many frames: how near the camera comes to them (once they stand at a sill, for the head goes a little way over that with the body), how far from smoothly it goes (from behind it is pulled in at once), and where they end. */
  go(blocks,frames,f,{behind=false,drawn=true,from=0}={}){const squares=H.build(blocks),w=new Climb.Walk(()=>0,()=>-999);if(drawn)H.drawOnly(w.ground,squares);for(const s of squares)w.ground.addBoxes(s.solid);if(behind)w.view.zoomBy(1);w.put(0,.01,0,0);
   let near=9,jolt=0;const was=[];for(let i=0;i<frames;i++){w.advance(H.ask(f(i,w)),1/60,1.6);const p=w.view.camera.position.clone();if(i>=from)near=Math.min(near,Room.off(squares,p));was.push(p);if(was.length>3){was.shift();jolt=Math.max(jolt,Math.hypot(...['x','y','z'].map(k=>was[2][k]-2*was[1][k]+was[0][k])))}}const r=v=>+v.toFixed(3);return {near:r(near),jolt:r(jolt),z:r(w.climber.pos.z),x:r(w.climber.pos.x)}}};0""")
NEAR=.1 # the nearest corner of what the page's camera draws is this far off
LEAP=.08 # further out of its way than this in one frame, and the view leaps
def check(name,ok,got): print(name.ljust(44),'ok' if ok else 'NOT OK',got,flush=True); assert ok,name
t.go() # in a real place, before the page is told to draw other things
r=t.run("""const s=await H.go(await H.site(-1,-1)),m=s.named.door[0],q=s.secrets[m.userData.p.s],a=m.rotation.y,x=s.x+m.position.x,z=s.z+m.position.z,y=s.y+m.userData.p.p[1];
 const side=[1,-1].find(k=>{const u=x+Math.sin(a)*k*1.5,v=z+Math.cos(a)*k*1.5,top=ground.topAt(u,v,y-1.5,y+1.2);return Number.isFinite(top)&&limb.fits(u,top+.03,v,1.72)}),u=x+Math.sin(a)*side*1.5,v=z+Math.cos(a)*side*1.5;
 await H.stay(u,ground.topAt(u,v,y-1.5,y+1.2)+.03,v);body.view.zoomBy(1);me.yaw=Math.atan2(Math.sin(a)*side,Math.cos(a)*side);me.pitch=0;for(let i=0;i<30;i++)walk.tick(1/60);H.key('KeyW',1);const was=[];let leap=0;
 for(let i=0;i<160;i++){if(i===40)solve(q,true);walk.tick(1/60);was.push(body.view.camera.position.clone());if(was.length>3)was.shift();if(was.length>2)leap=Math.max(leap,Math.hypot(...['x','y','z'].map(k=>was[2][k]-2*was[1][k]+was[0][k])))}H.key('KeyW',0);return {leap:+leap.toFixed(3),went:+Math.hypot(me.x-u,me.z-v).toFixed(1)}""")
check('from behind through a door just opened',r['leap']<LEAP and r['went']>2.5,r)
r=t.ev("""(()=>{const {block}=H,{go}=Room,wall=block([0,2,-1.5,0,3,2,.1]),on=()=>({forward:1}),out={};
 const both=(name,blocks,frames,f,o)=>{const a=go(blocks,frames,f,o),b=go(blocks,frames,f,{...o,drawn:false});out[name]={...a,bare:[b.x,b.z],was:b.near,bumps:b.jolt}};
 both('sill',[wall,block([0,1.62,-1.3,0,.6,.05,.1],0,2)],150,on,{from:60});
 both('beam',[block([0,1.9,-1.5,0,3,.2,.15],0,2)],150,on);both('low beam',[block([0,1.84,-1.5,0,3,.2,.15],0,2)],150,on);
 both('doorway',[block([-1.9,1.2,-1.5,0,1.5,1.2,.12]),block([1.9,1.2,-1.5,0,1.5,1.2,.12]),block([0,2.2,-1.5,0,.4,.2,.12]),block([-.36,1,-1.5,0,.04,1,.16],0,2),block([.36,1,-1.5,0,.04,1,.16],0,2),block([0,1.96,-1.5,0,.4,.05,.16],0,2)],150,on);
 both('sill of a turned wall',[block([0,2,-2.6,.3,1.5,2,.1]),block([-.3,1.62,-1.95,.3,.5,.04,.2],0,2)],150,on,{from:80});
 both('pane',[block([0,1,-1.5,0,3,1,.01],0,2)],150,on);
 const room=[block([0,2,-1,0,1,2,.1]),block([0,2,1,0,1,2,.1]),block([-1,2,0,0,.1,2,1]),block([1,2,0,0,.1,2,1]),block([0,2.4,0,0,1,.1,1]),block([.84,1.5,.5,0,.06,.3,.3],0,2)],turns=(i,w)=>{w.view.yaw=i/25;w.view.pitch=Math.sin(i/17)*.9;return {forward:i%200<100?1:0}};
 both('from behind in a small room',room,500,turns,{behind:true});both('in a small room',room,500,turns);
 const roof=[];for(let i=0;i<8;i++)roof.push(block([0,1.2+i*.28,1+i*.35,-.68,2,.03,.26],1));both('from behind under a roof',roof,300,(i,w)=>{w.view.yaw=Math.sin(i/30);w.view.pitch=Math.sin(i/19)*.8;return {}},{behind:true});

 // books in a row that hands hold and bodies pass through, a shelf over them and one under: in among them, down, up again, and along
 const books=[];for(let i=-7;i<8;i++)for(const y of [.7,1.1,1.5])books.push(block([i*.09,y,-1,0,.03,.15,.14],0,2));for(const y of [.5,.9,1.3,1.7])books.push(block([0,y,-1,0,.8,.02,.16],0,2));
 for(const [name,stop] of [['before shelves',22],['in shelves',30],['past shelves',38]])both(name,books,400,i=>({forward:i<stop||i>330?1:0,right:i>120&&i<160?1:i>200&&i<260?-1:0,crouch:i>70&&i<110||i>170&&i<300}));
 return out})()""")
for k,v in r.items():
    same=abs(v['x']-v['bare'][0])+abs(v['z']-v['bare'][1])<.01
    behind='behind' in k # a camera there sweeps about: it may be a little late in leaning aside, but leaps no more than if nothing were drawn
    isOff=v['near']>(NEAR/2 if behind else NEAR) or 'shelves' in k or k=='pane' and v['z']<-2
    check(k,same and isOff and v['jolt']<(v['bumps']+.02 if behind else LEAP),v)
assert sum(v['was']<NEAR for v in r.values())>=5,'none of this tries anything'
t.end()
