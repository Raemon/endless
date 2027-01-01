"""On foot a body goes only where its own legs take it: beside a pit, over its brink and away from it, past rock it was put down a hair inside, out of rock that comes round it, and off a boulder it has come down on to. And loose ground still carries it down an open hill."""
from browser import *
t=T(7,320,200); t.go(); t.step(5,.02)
t.ev("""window.Foot={
 push:(o={})=>({forward:0,right:0,run:false,jump:false,crouch:false,pressed:{jump:false,crouch:false,letGo:false,hands:[false,false]},...o}),
 /** Walks so many frames. Gives how far they got, and by how much any frame took them further over the ground than their speed does. */
 go(w,frames,yaw,o){const l=w.climber,from={...l.pos};let most=0,rise=0;w.view.yaw=yaw;for(let i=0;i<frames;i++){const b={...l.pos},v=Math.hypot(l.vel.x,l.vel.z);w.advance(Foot.push(o),1/60,1.6);const far=Math.hypot(l.pos.x-b.x,l.pos.z-b.z);most=Math.max(most,far-Math.max(v,Math.hypot(l.vel.x,l.vel.z))/60);rise=Math.max(rise,l.pos.y-b.y)}
  const r=v=>+v.toFixed(3);return {x:r(l.pos.x-from.x),z:r(l.pos.z-from.z),y:r(l.pos.y-from.y),excess:r(most),rise:r(rise),buried:l.isBuried()}},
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
# a boulder, which they are over the edge of and come down on
r=t.run("""const x=me.x,z=me.z,y=groundH(x,z);walk.place(x,y+1,z);let most=0;for(let i=0;i<90;i++){trunks=[x-.4,z,1,y+.9,y-1];trunkAt=Math.floor(me.x/24)+','+Math.floor(me.z/24);trunkDue=false;const p=limb.pos,b={...p};walk.tick(1/60);most=Math.max(most,Math.hypot(p.x-b.x,p.z-b.z))}return {most:+most.toFixed(3),x:+(limb.pos.x-x).toFixed(2)}""")
check('comes off a boulder no faster than one slides',r['most']<.04 and .85<r['x']<1,r)
r=t.ev("[.5,1.1].map(slope=>{const w=new Climb.Walk(x=>x*slope,()=>-999);w.put(0,.01,0,0);return Foot.go(w,90,0)})")
check('loose ground carries them down an open hill, and firm ground does not',abs(r[0]['x'])<.01 and r[1]['x']<-.5,r)
assert not bad,bad; t.end()
