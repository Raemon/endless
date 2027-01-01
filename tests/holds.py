"""Nothing can be held that is not drawn: in a cave, every edge a hand could take lies on rock that is there to be seen, and none is taken through drawn rock in front of it, seen from the eyes or from behind. And a head is kept off all of it, however high up it is."""
from browser import *
t=T(7,320,200,laws='.u1',init=SEEDED+UNPAINTED); t.go(); t.step(3,.02)
t.ev("""/** How far from a spot the nearest corner, edge or face is of what is drawn, up to `r`. */
 window.offRock=(x,y,z,r)=>{let best=r;for(const {p,s,t,I} of Rocks.about(x,y,z,r))for(let i=0;i<I.length;i+=3){const [A,B,C]=[0,1,2].map(k=>new Vector3(p[I[i+k]]+t.x*s,p[I[i+k]+1],p[I[i+k]+2]+t.z*s)),spot=new Vector3(x,y,z);best=Math.min(best,new THREE.Triangle(A,B,C).closestPointToPoint(spot,new Vector3()).distanceTo(spot))}return best};
 window.lookedFrom=()=>limb.aim.on?limb.aim:limb.eye;
 /** Whether a hand still takes a hold, or any, once something wide is drawn between it and where they look from. */
 window.takesThroughScreen=(h,q)=>{const e=lookedFrom(),at=(a,b)=>[(e.x+q.x)/2+q.nz*a,(e.y+q.y)/2+b,(e.z+q.z)/2-q.nx*a],p=[at(-3,-3),at(3,-3),at(3,3),at(-3,3)].flat();screen={p,s:0,t:{x:0,y:0,z:0},I:[0,3,6,0,6,9,6,3,0,9,6,0]},{about}=Rocks;Rocks.about=(...at)=>[...about(...at),screen];Skin.forget();const is=!!limb.findGrip(h,true,true);Rocks.about=about;Skin.forget();return is};
 /** How much of the way from a spot to just off a hold is behind drawn rock, in metres. */
 window.rockBefore=({x,y,z},q)=>{const dx=q.x+q.nx*.03-x,dy=q.y+.03-y,dz=q.z+q.nz*.03-z;return (1-Rocks.along({x,y,z,dx,dy,dz,t:1}))*Math.hypot(dx,dy,dz)};
 /** Whether the parts of a wide cube that narrower ones stand in for are still met, though they are not drawn. */
 window.meetsUndrawn=()=>{const wide=[...Rocks.tiles.values()].find(t=>t.l&&t.o?.visible&&!t.busy),{position:{array:p}}=wide.o.geometry.attributes,a=wide.o.geometry.index.array[0]*3,s=16*4**wide.l,meets=()=>Rocks.about(p[a]+wide.x*s,p[a+1],p[a+2]+wide.z*s,.3).some(q=>q.t===wide),{gone}=wide;
  wide.gone=[];const before=meets();wide.gone=[...Array(64).keys()];const after=meets();wide.gone=gone;return {before,after}};
 /** Of spots just off what is drawn within `r`, in cubes that do not begin at the bottom of the world, how many a head is moved from. */
 window.feltByHead=(x,y,z,r)=>{let felt=0,missed=0;for(const {p,s,t,I} of Rocks.about(x,y,z,r))for(let i=0;t.y&&i<I.length;i+=15){const [a,b,c]=[0,1,2].map(k=>new Vector3().fromArray(p,I[i+k])),n=b.clone().sub(a).cross(c.clone().sub(a)).normalize(),at=a.add(b).add(c).divideScalar(3).addScaledVector(n,.05),q={x:at.x+t.x*s,y:at.y,z:at.z+t.z*s},was={...q};Skin.clear(q,.2);Math.hypot(q.x-was.x,q.y-was.y,q.z-was.z)>1e-3?felt++:missed++}return {felt,missed}};0""")
r=t.run("""const c=(await Gen.ask('caves',-1400,0,400)).find(c=>c.asks.includes('run')),[x,y,z]=c.rooms.find(r=>r[3]>3),off=[],before={eyes:[],behind:[]},screened={};await H.stay(x,y+.1,z);
 const head=feltByHead(x,y+1,z,4),all=ground.ledgesNear(x,z,3,[],y,y+3.5).filter(L=>L.box.sides),some=(a,n)=>a.filter((_,i)=>i%Math.ceil(a.length/n)===0);
 for(const L of some(all,150))for(const k of [.05,.5,.95]){const q=limb.makeHold(L,L.lo+(L.hi-L.lo)*k);off.push(offRock(q.x,q.y,q.z,.16))}
 // stood before one after another, and looked at with eyes that stray
 for(const way of ['eyes','behind']){if(way==='behind')body.view.zoomBy(1);
  for(const L of some(all.filter(L=>L.y<y+2.2&&L.y>y+1),way==='eyes'?8:12)){const q=limb.makeHold(L,(L.lo+L.hi)/2),px=q.x+L.nx*.5,pz=q.z+L.nz*.5,py=ground.topAt(px,pz,y-1,y+.8);if(!(py>y-1)||!limb.fits(px,py+.05,pz,1.72))continue;walk.place(px,py+.05,pz);for(let i=0;i<5;i++)walk.tick(1/60);
   for(let yaw=-1.2;yaw<1.3;yaw+=.3)for(const pitch of [-.2,.3,.8,1.2]){walk.me.yaw=Math.atan2(L.nx,L.nz)+yaw;walk.me.pitch=pitch;walk.tick(1/60);for(const h of limb.hands){const q=limb.findGrip(h,true,true);if(q){before[way].push(rockBefore(lookedFrom(),q));screened[way]??=takesThroughScreen(h,q)}}}}}
 const share=(a,d)=>+(100*a.filter(v=>v>d).length/a.length).toFixed(1);return {spots:off.length,over3:share(off,.03),over6:share(off,.06),over12:share(off,.12),taken:[before.eyes.length,before.behind.length],hidden:[share(before.eyes,.09),share(before.behind,.09)],screened,undrawn:meetsUndrawn(),head}""")
print(r,flush=True); assert r['spots']>200 and r['over6']<3 and r['over12']<.5; assert min(r['taken'])>10 and r['hidden']==[0,0] and r['screened']=={'eyes':False,'behind':False},r; assert r['undrawn']=={'before':True,'after':False},r; assert r['head']['felt']>100 and not r['head']['missed'],r
t.end()
