"""Nothing can be held that is not drawn: in a cave, every edge a hand could take lies on rock that is there to be seen, and none is taken through rock in front of it."""
from browser import *
t=T(7,320,200,laws='.u1',init=SEEDED+UNPAINTED); t.go(); t.step(3,.02)
t.ev("""/** How far from a spot the nearest corner, edge or face is of what is drawn, up to `r`. */
 window.offRock=(x,y,z,r)=>{let best=r;for(const {p,s,t,I} of Rocks.about(x,y,z,r))for(let i=0;i<I.length;i+=3){const [A,B,C]=[0,1,2].map(k=>new Vector3(p[I[i+k]]+t.x*s,p[I[i+k]+1],p[I[i+k]+2]+t.z*s)),spot=new Vector3(x,y,z);best=Math.min(best,new THREE.Triangle(A,B,C).closestPointToPoint(spot,new Vector3()).distanceTo(spot))}return best};
 window.rockBefore=q=>{const c=[q.x+q.nx*.03,q.y+.03,q.z+q.nz*.03],e=limb.eye,d=[c[0]-e.x,c[1]-e.y,c[2]-e.z],far=Math.hypot(...d);return far-Rocks.along({x:e.x,y:e.y,z:e.z,dx:d[0]/far,dy:d[1]/far,dz:d[2]/far,t:far})};
 /** Whether a hand still takes a hold, or any, once something wide is drawn between it and the eye. */
 window.screen=(h,q)=>{const e=limb.eye,at=(a,b)=>[(e.x+q.x)/2+q.nz*a,(e.y+q.y)/2+b,(e.z+q.z)/2-q.nx*a],p=[at(-2,-2),at(2,-2),at(2,2),at(-2,2)].flat();rockInReach(e).push({p,s:0,t:{x:0,z:0},I:[0,3,6,0,6,9,6,3,0,9,6,0]});const is=!!limb.findGrip(h,true,true);inReach.at=-1;return is};0""")
r=t.run("""const c=(await Gen.ask('caves',-1400,0,400)).find(c=>c.asks.includes('run')),off=[],behind=[];let screened=null;
 {const [x,y,z]=c.rooms.find(r=>r[3]>3);for(let w=0;w<3000&&!(w&&Rocks.ready()&&Rocks.isFirm(x,y+.1,z));w++){walk.place(x,y+.1,z);walk.tick(.004);walk.stream(true);walk.settle(true);await H.wait(20)}
  const all=ground.ledgesNear(x,z,3,[],y,y+3.5).filter(L=>L.box.sides),few=Math.ceil(all.length/150);
  for(const L of all.filter((_,i)=>i%few===0))for(const k of [.05,.5,.95]){const a=L.lo+L.len*k,n=offRock(L.alongZ?L.e:a,L.y,L.alongZ?a:L.e,.16);off.push(n)}
  // stood before one after another, and looked at with eyes that stray
  const low=all.filter(L=>L.y<y+2.2&&L.y>y+1);for(const L of low.filter((_,i)=>i%Math.ceil(low.length/8)===0)){const a=(L.lo+L.hi)/2,px=(L.alongZ?L.e:a)+L.nx*.5,pz=(L.alongZ?a:L.e)+L.nz*.5,py=ground.topAt(px,pz,y-1,y+.8);if(!(py>y-1)||!limb.fits(px,py+.05,pz,1.72))continue;walk.place(px,py+.05,pz);for(let i=0;i<5;i++)walk.tick(1/60);
   for(let yaw=-1.2;yaw<1.3;yaw+=.3)for(const pitch of [-.2,.3,.8,1.2]){walk.me.yaw=Math.atan2(L.nx,L.nz)+yaw;walk.me.pitch=pitch;walk.tick(1/120);for(const h of limb.hands){const q=limb.findGrip(h,true,true);if(q){behind.push(rockBefore(q));screened??=screen(h,q)}}}}}
 const share=(a,d)=>+(100*a.filter(v=>v>d).length/a.length).toFixed(1);return {spots:off.length,over3:share(off,.03),over6:share(off,.06),over12:share(off,.12),taken:behind.length,hidden:share(behind,.09),screened}""")
print(r,flush=True); assert r['spots']>200 and r['over6']<3 and r['over12']<.5 and r['taken']>20 and r['hidden']==0 and r['screened'] is False,r
t.end()
