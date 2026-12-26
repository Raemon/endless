"""Makes picture sheets of what grows and lives, to be judged by eye.

  python3 looks_nature.py what [seed] [laws] [out.png]     what: trees close one low rocks beasts people tools birds far woods town

Each picture is one region. `trees` shows two of each of its three kinds, `close` one tree, `one` many of a single kind, `low` its shrubs and herbs, `far` real trees each beside
the picture that stands for it. `woods` is the country itself and `town` its nearest town, and both are slow. The rest is set out on a floor in the sky with the country taken away.
PRESET=Low, before the command, shows it as that preset has it; PART=0 to 2 does a third of the woods."""
from browser import *
what=sys.argv[1]; seed=int(sys.argv[2]) if len(sys.argv)>2 else 7; laws=sys.argv[3] if len(sys.argv)>3 else ''; out=sys.argv[4] if len(sys.argv)>4 else what+'.png'
W,H=(1000,530) if what in ('woods','town') else (800,430)
t=S(seed,W,H,laws='.'+laws.strip('.') if laws else ''); t.go(); t.bare(); t.ev("walk.limb.die=()=>{};walk.choosePreset('%s')"%os.environ.get('PRESET','High'))
REGIONS=[(0,0),(1,2),(3,-1),(-2,3),(4,4),(-4,-2),(6,1),(-1,-6)]
def run(j): return t.g.evaluate("async()=>{"+j+"}")
import io
def keep():
    b=t.g.evaluate("()=>{walk.draw();return cv.toDataURL('image/jpeg',.93).split(',')[1]}"); t.ims=(t.ims or [])+[Image.open(io.BytesIO(base64.b64decode(b))).convert('RGB').resize((W,H))]
if what not in ('woods','town'): t.ev("""window.Studio=(()=>{ let g=null; const HIGH=700,keep=new Set(scene.children);
 epoch++; for(const n of nodes.values()) fell(n); nodes.clear(); for(const v of groves.values()) if(v.im) uproot(v); groves.clear(); for(const s of sites.values()) if(s.grp) killSite(s); sites.clear(); queue.length=0; 
 for(const n of ['stream','siteStream','survey','animals','birds','stones','gatherTrunks','patch']) window[n]=()=>{};
 const start=()=>{ g?.removeFromParent(); walk.place(me.x,HIGH,me.z); g=new THREE.Group();
  const floor=new THREE.Mesh(new THREE.BoxGeometry(900,1,900),M.thing),n=floor.geometry.attributes.position.count,c=new Float32Array(n*3); for(let i=0;i<n;i++)c.set([.1,.105,.06],i*3); floor.geometry.setAttribute('color3',new THREE.BufferAttribute(c,3)); floor.geometry.setAttribute('glow',new THREE.BufferAttribute(new Float32Array(n),1)); floor.position.y=-.5; floor.receiveShadow=true; g.add(floor); g.position.set(me.x-org.x,HIGH,me.z-org.z); scene.add(g); return g };
 const plant=async(i,j,slot,one,x,z,turn=0,size=1,own=[Math.random(),Math.random(),0])=>{ const kin=slot<3?0:one>>1; const r=await Gen.ask('species',i,j,slot,one,leafShare()),geo=leafGeom(r); let layer=-1; if(slot<5){const e=sheets.of(i,j,slot,kin,true); await e.ready; layer=e.layer} const m=new THREE.InstancedMesh(geo,M.leaf,1); geo.setAttribute('own',new THREE.InstancedBufferAttribute(new Float32Array([...own,layer]),4)); m.setMatrixAt(0,new THREE.Matrix4().makeRotationY(turn).scale(new THREE.Vector3(size,size,size)).setPosition(x,0,z)); m.castShadow=m.receiveShadow=true; m.customDepthMaterial=M.leafShadow; m.frustumCulled=false; g.add(m); return {m,geo,r,layer,top:r.hi[1]} };
 const photo=(q,slot,x,z,size=1,own=[.3,.5,0])=>{ const pic=album.take(R,slot,q.geo,q.r.mean,q.layer),f=new THREE.InstancedBufferGeometry(),b=new THREE.InstancedInterleavedBuffer(new Float32Array([x+g.position.x,g.position.y,z+g.position.z,size,...pic.slice(0,4),...own,1]),12); f.setAttribute('position',farQuad.attributes.position); f.setAttribute('normal',farQuad.attributes.normal); ['at','pic','own'].forEach((n,k)=>f.setAttribute(n,new THREE.InterleavedBufferAttribute(b,4,k*4))); f.instanceCount=1; const m=new THREE.Mesh(f,M.far); m.frustumCulled=false; scene.add(m); return m };
 const thing=(geo,x,z,y=0,ry=0,s=1,mat=M.thing)=>{ const m=new THREE.Mesh(geo,mat); m.position.set(x,y,z); m.rotation.y=ry; m.scale.setScalar(s); m.castShadow=m.receiveShadow=true; g.add(m); return m };
 /** Looks from a place at a place, both from the middle of the floor. */
 const look=(x,y,z,tx,ty,tz,fov=40)=>{ walk.place(me.x,HIGH+.1,me.z); walk.day=.13; walk.W.cover=.15; for(let i=0;i<4;i++) walk.tick(.0001); g.position.set(me.x-org.x,HIGH,me.z-org.z); const c=walk.cam,o=g.position; c.fov=fov; c.updateProjectionMatrix(); c.position.set(o.x+x,o.y+y,o.z+z); c.lookAt(o.x+tx,o.y+ty,o.z+tz); c.updateMatrixWorld(); for(const q of grass) q.visible=false; for(const q of [Air.o]) q.visible=false; if(held) held.visible=false; walk.body.body.visible=false; U.uFog.value=1/9000;
  lamps.forEach((l,i)=>{ l.target.position.set(o.x+tx*.5,o.y,o.z+tz*.8); l.position.copy(l.target.position).addScaledVector(U.uLamp.value,i<2?480:900); l.target.updateMatrixWorld(); l.shadow.needsUpdate=true }); };
 return {start,plant,photo,thing,look,get g(){return g}} })()""")
def sheet(cells,js,cols=2):
    for c in cells: run(js.replace('REG',','.join(map(str,c)))); keep()
    t.sheet(out,cols)
if what=='trees': sheet(REGIONS,"Studio.start();let x=0,top=6;const q=[];for(let s=0;s<3;s++)for(let o=0;o<2;o++)q.push(await Studio.plant(REG,s,o*3,0,0,o*2,1));for(const p of q){const w=Math.max(p.r.hi[0]-p.r.lo[0],p.r.hi[2]-p.r.lo[2])*.5+1;x+=w;p.x=x;x+=w;top=Math.max(top,p.top)}q.forEach(p=>p.m.setMatrixAt(0,new THREE.Matrix4().makeTranslation(p.x-x/2,0,-60)));const far=Math.max(x/1.86,top*1.25,10);Studio.look(0,2.5,-60+far*1.9,0,top*.45,-60,31)")
elif what=='close': sheet([(i,j,s) for i,j in REGIONS[:4] for s in (0,1)],"Studio.start();const p=await Studio.plant(REG,0,0,-60);Studio.look(0,2,-60+Math.max(p.top*1.3,6),0,p.top*.5,-60,46)")
elif what=='one': sheet([(*r,) for r in REGIONS[:6]],"Studio.start();const slot=Math.abs(REG)%3;let top=5;for(let o=0;o<8;o++){const p=await Studio.plant(REG,slot,o,(o-3.5)*9,-60-(o%2)*8,o,.75+.05*o);top=Math.max(top,p.top)}Studio.look(0,3,5,0,top*.4,-60,46)".replace('Math.abs(REG)','[REG].reduce((a,b)=>Math.abs(a)+Math.abs(b))'))
elif what=='low': sheet(REGIONS,"Studio.start();for(let o=0;o<6;o++)await Studio.plant(REG,3,o,(o-2.5)*2.3,-10,o);for(let o=0;o<6;o++)await Studio.plant(REG,4,o,(o-2.5)*1.35,-6.6,o);Studio.look(0,1.9,0,0,.6,-8,54)")
elif what=='rocks': sheet(REGIONS,"Studio.start();for(let o=0;o<6;o++)await Studio.plant(REG,5,o,(o-2.5)*2.4,-8,o,1);Studio.look(0,1.9,0,0,.4,-8,50)")
elif what=='far': sheet(REGIONS[:6],"window.shots?.forEach(m=>m.removeFromParent());Studio.start();window.shots=[];let top=5;for(let s=0;s<3;s++){const q=await Studio.plant(REG,s,0,-26+s*22,-100,0,1,[.3,.5,0]);shots.push(Studio.photo(q,s,-26+s*22+10,-100));top=Math.max(top,q.top)}Studio.look(0,4,0,0,top*.4,-100,34)")
elif what=='beasts': sheet(REGIONS,"""Studio.start();const o=Studio.g.position;beasts.length=0;herds.length=0;let x=0,tall=1;for(const [role,kin,n] of [[0,0,3],[0,1,2],[0,2,3],[1,0,2]]){const f=await Gen.ask('fauna',REG,role,kin).then(r=>({...r.json,geo:r.parts.map(p=>p&&madeGeom(p))}));
  for(let q=0;q<n;q++){const b=beast(f,{f,all:[],x:0,z:0},0,0,q),gap=f.size*b.own.k*.62+.25;x+=gap;b.at_=x;x+=gap;b.dir=1.25+(q%2)*.3;tall=Math.max(tall,b.H+f.neck[0]*b.k+.3*f.size)}}
  const far=Math.max(x*.98,tall*2)+2;for(const b of beasts){const f=b.f;b.x=me.x+b.at_-x/2;b.z=me.z-far;b.y=o.y;const Y=o.y+b.H;b.g.position.set(b.x-org.x,0,b.z-org.z);b.g.rotation.y=b.dir;b.body.position.set(0,Y,0);b.head.position.set(0,Y+f.neck[0]*b.own.deep*b.k,f.neck[1]*b.own.long*b.k);for(const l of b.legs)legIK(b,l,l.hx,Y,l.hz,l.hx,o.y,l.hz+(l.ph-.4)*.25*b.k)}
  drawHerds();Studio.look(0,1.7,0,0,tall*.42,-far,Math.min(58,2*Math.atan(x*.56/1.86/far)*57.3));for(const b of beasts){b.g.position.set(b.x-org.x,0,b.z-org.z)}drawHerds()""")
elif what=='people': sheet(REGIONS,"Studio.start();for(let k=0;k<9;k++){const g=await Gen.ask('person',...[REG].map(q=>q*5),1000+k*77).then(r=>madeGeom(r.mesh));Studio.thing(g,(k-4)*1.02,-6.5,0,(k%3-1)*.6)}Studio.look(0,1.5,0,0,.95,-6.5,42)")
elif what=='tools': sheet(REGIONS,"Studio.start();for(let k=0;k<12;k++){const m=await giftMesh(k<8?k:8,[k*13+5,...[REG].map(q=>q*5)]);Studio.g.add(m);m.castShadow=m.receiveShadow=true;m.position.set((k%6-2.5)*1.5,k<6?1.7:.25,-6);m.rotation.set(.25,.5,0)}Studio.look(0,1.7,0,0,1.25,-6,46)")
elif what=='birds': sheet(REGIONS,"Studio.start();for(let k=0;k<2;k++){const g=await Gen.ask('creature',3,k?1:2,REG).then(r=>madeGeom(r.parts[0]));for(let q=0;q<3;q++){const m=Studio.thing(g,(q-1)*2.4+(k-.5)*.5,-5,1+k*1.1,q*.9+.4);m.rotation.x=.5}}Studio.look(0,1.6,0,0,1.5,-5,46)")
elif what=='town':
    x,z,r=run("let s=null;for(let r=0;r<20&&!s;r++)for(let i=-r;i<=r&&!s;i++)for(let j=-r;j<=r&&!s;j++)if(Math.max(Math.abs(i),Math.abs(j))===r&&Gen.kind(i,j)===2){const q=(await Gen.ask('site',i,j)).json;if(q.alive)s=q}return [s.x,s.z,s.r]")
    for dx,dz,yaw in ((0,1.25,0),(.3,.2,.8)): t.goto(x+dx*r,z+dz*r,yaw=yaw,day=.16,pitch=0,load=200); keep()
    t.sheet(out,2)
elif what=='woods':
    spots=run("""const o=[];for(const [i,j] of [[0,0],[1,2],[3,-1],[-2,3],[4,4],[-4,-2]]){let b=null;for(let k=0;k<160;k++){const x=i*1150+(k%13-6)*55,z=j*1150+(Math.floor(k/13)-6)*55,q=Gen.spot(x,z);if(q.h<q.level+1||q.slope>.4)continue;const v=-Math.abs(q.woods-.45);if(!b||v>b.v)b={x,z,v}}if(b)o.push([b.x,b.z])}return o""")
    part=int(os.environ.get('PART','0')); spots=spots[part*2:part*2+2] if 'PART' in os.environ else spots
    for x,z in spots:
        t.goto(x,z,yaw=.6,day=.16,pitch=.05,load=200)
        for yaw in (.6,2.7): run("walk.me.yaw=%f;walk.tick(.001);walk.settle(true);const c=walk.cam;c.position.y+=.3;c.updateMatrixWorld();walk.draw()"%yaw); keep()
    t.sheet(out,2)
print(out,t.errors()[:4]); t.b.close()
