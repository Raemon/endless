"""On foot a body goes only where its own legs take it: beside a pit, over its brink and away from it, on turf with a cave under it, past rock it was put down a hair inside, out of rock that comes round it, and off a boulder it has come down on to. And loose ground still carries it down an open hill."""
from browser import *
t=T(7,320,200); t.go(); t.step(5,.02)
t.ev("""window.Foot={
 /** Walks so many frames. Gives how far they got, and by how much any frame took them further over the ground than their speed does. */
 go(w,frames,yaw,o){const l=w.climber,from={...l.pos};let most=0;w.view.yaw=yaw;for(let i=0;i<frames;i++){const b={...l.pos},v=Math.hypot(l.vel.x,l.vel.z);w.advance(H.ask(o),1/60,1.6);const far=Math.hypot(l.pos.x-b.x,l.pos.z-b.z);most=Math.max(most,far-Math.max(v,Math.hypot(l.vel.x,l.vel.z))/60)}
  const r=v=>+v.toFixed(3);return {x:r(l.pos.x-from.x),z:r(l.pos.z-from.z),excess:r(most),buried:l.isBuried()}},
 /** A hill that rises so much along x, with a hole in it from x = 0 to 2 that has ground about it told in boxes, as crags.rs tells it. */
 pit(slope){const h=x=>x*slope,w=new Climb.Walk(h,()=>-999),b=[];for(let i=-4;i<8;i++)for(let j=-6;j<6;j++){const x=i*.5-.125,z=j*.5-.125;b.push(x,-60,z,x+.5,60,z+.5,7);if(i<0||i>3||j<-2||j>1)b.push(x,-20,z,x+.5,h(x+.375),z+.5,4)}w.ground.addBoxes(new Float64Array(b));return w}}""")
bad=[]
def check(name,ok,got):
    print('ok' if ok else 'NOT OK',name,'' if ok else got,flush=True)
    if not ok: bad.append(name)
r=t.ev("[0,.3,.6].flatMap(slope=>[[-2.3,0],[4.2,0],[1,-3.3],[1,3.2]].map(([x,z])=>{const w=Foot.pit(slope);w.put(x,x*slope+.01,z,0);Foot.go(w,5,0);return Foot.go(w,60,0)}))")
check('stands still beside a pit',all(abs(q['x'])+abs(q['z'])<.01 for q in r),r)
r=t.ev("[0,.3,.6].flatMap(slope=>[0,.8,1.57,2.4,3.14].map(a=>{const w=Foot.pit(slope);const x=1+Math.sin(a)*4.5;w.put(x,x*slope+.01,Math.cos(a)*4.5,a);return Foot.go(w,60,a,{forward:1})}))")
check('walks up to a pit and no faster',all(q['excess']<.005 for q in r),r)
r=t.ev("[-.5,0,.3,.6,.8].map(slope=>{const w=Foot.pit(slope);w.put(2.5,2.5*slope+.5,0,-Math.PI/2);Foot.go(w,30,-Math.PI/2);return Foot.go(w,120,-Math.PI/2,{forward:1})})")
check('walks away from a pit',all(q['x']>3 and q['excess']<.01 for q in r),r)
# a wall of rock to one side, and them with their shoulder `deep` in it, walking into it and along it
r=t.ev("[.004,.03,.08].flatMap(deep=>[Math.PI/2,Math.PI/2-.6].map(a=>{const w=new Climb.Walk(()=>0,()=>-999),b=[];for(let j=-8;j<8;j++)b.push(-3,-1,j*.5,-.28+deep,4,j*.5+.5,4);w.ground.addBoxes(new Float64Array(b));w.put(0,.01,0,a);return {deep,...Foot.go(w,120,a,{forward:1})}}))")
check('does not walk into rock it is a hair inside',all(-.01<q['x']-q['deep']<.03 and q['excess']<.04 and not q['buried'] for q in r),r)
r=t.ev("[[.2,0],[.25,.2],[0,.28]].map(([dx,dz])=>{const w=new Climb.Walk(()=>0,()=>-999);w.put(0,.01,0,0);Foot.go(w,5,0);const b=[];if(dx)b.push(-3,-1,-3,-.28+dx,4,3,4);if(dz)b.push(-3,-1,-3,3,4,-.28+dz,4);w.ground.addBoxes(new Float64Array(b));return Foot.go(w,60,0)})")
check('is eased out of rock that comes round it',all(q['excess']<.04 and .15<max(q['x'],q['z'])<.33 and not q['buried'] for q in r),r)
# a cave 4 m high, its floor at 4, all in one cube of rock, under a hill whose turf is in the next; a shaft down through both; and the cube the shaft goes on into, where no rock has come
r=t.ev("""(()=>{const cave=at=>{const w=new Climb.Walk(()=>19,()=>-999),b=[];for(let i=-10;i<10;i++)for(let j=-10;j<10;j++){const x=i*.5-.125,z=j*.5-.125,hole=Math.abs(i)<3&&Math.abs(j)<3;b.push(x,0,z,x+.5,16,z+.5,7);if(hole)b.push(x,16,z,x+.5,32,z+.5,7);else b.push(x,0,z,x+.5,4,z+.5,4,x,8,z,x+.5,16,z+.5,4)}w.ground.addBoxes(new Float64Array(b));w.put(...at,0);Foot.go(w,90,-Math.PI/2,{forward:at[3]||0});return [w.climber.pos.x-at[0],w.climber.pos.y].map(v=>+v.toFixed(2))};
 return {turf:cave([-4,19.01,0]),along:cave([-3,19.01,3,1]),cave:cave([-4,4.01,0]),within:cave([-3,4.01,3,1]),shaft:cave([0,19.01,0])}})()""")
check('stands on turf over a cave, and in the cave, and falls down a shaft',r['turf']==[0,19] and r['along'][0]>3.5 and r['along'][1]==19 and r['cave']==[0,4] and r['within'][0]>3.5 and r['within'][1]==4 and r['shaft']==[0,0],r)
r=t.ev("[.1,.2,.3].map(h=>{const w=Foot.pit(0);return +(w.ground.raycast(4.2-3*h,h,0,3,-1,0,{})-h).toFixed(3)})")
check('a ray meets the hill just past the brink of a pit',all(abs(q)<.01 for q in r),r)
# rock that comes late, as the page hands it over: it takes them by the shoulder, or is all about them
r=t.run("""const out=[];for(const [dx,wide,tall] of [[-.26,3,4],[-8,16,7]]){for(let i=0;i<30;i++)walk.tick(.02);const p=limb.pos,{x,y,z}=p,at=[x,y+1,z].map(v=>Math.floor(v/16)),k='late';
  Rocks.tiles.set(k,{l:0,x:at[0],y:at[1],z:at[2],d:0,busy:true,got:true,asked:true,some:[],solid:new Float64Array([x+dx-(wide<9?wide:0),y-9,z-8,x+dx+(wide<9?0:wide),y+tall,z+8,4]),boxes:null});Rocks.settle(true);const still=Math.hypot(p.x-x,p.y-y,p.z-z);let most=0;
  for(let i=0;i<60;i++){const b={...p};walk.tick(1/60);most=Math.max(most,Math.hypot(p.x-b.x,p.y-b.y,p.z-b.z))}out.push({still,most:+most.toFixed(3),x:+(p.x-x).toFixed(2),y:+(p.y-y).toFixed(2),buried:limb.isBuried()});ground.take(Rocks.tiles.get(k).boxes.flat());Rocks.tiles.delete(k);walk.place(x,y,z)}return out""")
check('rock that comes late eases them aside, and lets them out if it is all about them',r[0]['still']==0 and r[0]['most']<.08 and abs(r[0]['y'])<.3 and not r[0]['buried'] and not r[1]['buried'],r)
# walking on into it all the while; and as they fall past it
r=t.ev("[.1,.3].flatMap(deep=>[0,3].map(up=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber,turn=Math.PI/2;w.put(0,.01+up,0,turn);Foot.go(w,20,turn);const x=l.pos.x,y=l.pos.y;w.ground.addBoxes(new Float64Array([-9,-1,-9,-.28+deep,9,9,4]));const q=Foot.go(w,30,turn,{forward:1});return {deep,up,...q,fell:+(y-l.pos.y).toFixed(2)}}))")
check('is eased out of rock though it walks into it, and falls no slower for it',all(abs(q['x']-q['deep'])<.02 and q['excess']<.04 and (not q['up'] or q['fell']>1.5) for q in r),r)
r=t.ev("[.004,.008].map(deep=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber,a=Math.PI/2;w.put(0,.01,0,a);w.ground.addBoxes(new Float64Array([-9,-1,-9,-.28+deep,9,9,4]));Foot.go(w,60,0,{forward:1});Foot.go(w,30,0,{crouch:true});Foot.go(w,40,0);return {deep,ducked:l.crouched,...Foot.go(w,5,0)}})")
check('stands up again beside a wall it is a hair inside',not any(q['ducked'] for q in r),r)
# come back to in a tunnel too low to stand in, or to crouch in, 10 m under the hill; and rock that comes through somebody who hangs by a hand: to one side of them, or all about
r=t.ev("[1.2,.8].map(high=>{const w=new Climb.Walk(()=>19,()=>-999),l=w.climber,b=[];for(let i=-20;i<20;i++)for(let j=-20;j<20;j++){const x=i*.5-.125,z=j*.5-.125;b.push(x,0,z,x+.5,16,z+.5,7)}b.push(-10,0,-10,10,9,10,4,-10,9+high,-10,10,16,10,4);w.ground.addBoxes(new Float64Array(b));w.put(0,9.01,0,0);Foot.go(w,40,0);return {high,y:+l.pos.y.toFixed(2),x:l.pos.x,ducked:l.crouched,height:l.height,eye:+(l.eye.y-l.pos.y).toFixed(2)}})")
check('ducks where it is put down in a low tunnel',all(q['y']==9 and q['x']==0 and q['ducked'] and q['eye']<q['height']<q['high'] for q in r),r)
r=t.ev("""[0,1,2].map(how=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber;w.ground.addBoxes(new Float64Array([-3,-1,-2,3,5,-.6,4,-.6,1.9,-.71,.6,1.99,-.55,2+8*4]));w.put(0,.01,0,0);w.view.pitch=.5;for(let i=0;i<200&&l.mode!=='hang';i++)w.advance(H.ask({pressed:{hands:[i%25===0,false]}}),1/60,1.6);for(let i=0;i<60;i++)w.advance(H.ask(),1/60,1.6);
 const hung=l.mode,{x,y,z}=l.pos;if(how)w.ground.addBoxes(new Float64Array(how===1?[-4,-1,-.55,x-.05,6,3,4]:[-4,-1,-.55,4,3,3,4]));let most=0;for(let i=0;i<60;i++){const b={...l.pos};w.advance(H.ask(),1/60,1.6);most=Math.max(most,Math.hypot(l.pos.x-b.x,l.pos.y-b.y,l.pos.z-b.z))}return {hung,mode:l.mode,x:+(l.pos.x-x).toFixed(2),y:+(l.pos.y-y).toFixed(2),most:+most.toFixed(3),buried:l.isBuried()}})""")
check('rock that comes through somebody hanging moves them out of it, and hanging by it does not',all(q['hung']=='hang' and not q['buried'] for q in r) and r[0]['mode']=='hang' and r[0]['most']<.01 and r[1]['mode']=='hang' and .15<r[1]['x']<.3 and r[1]['most']<.06 and r[2]['mode']!='hang',r)
# a boulder, which they are over the edge of and come down on
r=t.run("""const x=me.x,z=me.z,y=groundH(x,z);walk.place(x,y+1,z);let most=0;for(let i=0;i<90;i++){trunks=[x-.4,z,1,y+.9,y-1];trunkAt=Math.floor(me.x/24)+','+Math.floor(me.z/24);trunkDue=false;const p=limb.pos,b={...p};walk.tick(1/60);most=Math.max(most,Math.hypot(p.x-b.x,p.z-b.z))}return {most:+most.toFixed(3),x:+(limb.pos.x-x).toFixed(2)}""")
check('comes off a boulder no faster than one slides',r['most']<.04 and .85<r['x']<1,r)
r=t.ev("[.5,1.1].map(slope=>{const w=new Climb.Walk(x=>x*slope,()=>-999);w.put(0,.01,0,0);return Foot.go(w,90,0)})")
check('loose ground carries them down an open hill, and firm ground does not',abs(r[0]['x'])<.01 and r[1]['x']<-.5,r)
assert not bad,bad; t.end()
