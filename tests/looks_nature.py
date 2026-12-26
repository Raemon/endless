"""Makes picture sheets of what grows and lives, to be judged by eye.

  python3 looks_nature.py what [seed] [laws] [out.png]     what: trees one low rocks beasts people tools far woods

`trees` has a row for each region and in it two of each of its three kinds; `one` many individuals of single kinds; `low` shrubs and herbs; `far` real trees
beside the pictures that stand for them; `woods` views of the country itself. The rest is set out on a floor in the sky."""
from browser import *
what=sys.argv[1]; seed=int(sys.argv[2]) if len(sys.argv)>2 else 7; laws=sys.argv[3] if len(sys.argv)>3 else ''; out=sys.argv[4] if len(sys.argv)>4 else what+'.png'
t=S(seed,1200,640,laws='.'+laws.strip('.') if laws else ''); t.go(); t.bare(); t.ev("walk.limb.die=()=>{}")
t.ev("""window.Studio=(()=>{ let g=null; const wide=60;
 const start=async(high=600)=>{ if(g){g.removeFromParent()} walk.place(me.x,high,me.z); g=new THREE.Group(); walk.day=.13; walk.W.cover=.2;
  const floor=new THREE.Mesh(new THREE.BoxGeometry(400,1,400),M.thing),n=floor.geometry.attributes.position.count,c=new Float32Array(n*3); for(let i=0;i<n;i++)c.set([.2,.2,.13],i*3); floor.geometry.setAttribute('color3',new THREE.BufferAttribute(c,3)); floor.geometry.setAttribute('glow',new THREE.BufferAttribute(new Float32Array(n),1)); floor.position.y=-.5; floor.receiveShadow=true; g.add(floor); g.position.set(me.x-org.x,high,me.z-org.z); scene.add(g); return g };
 const plant=async(i,j,slot,one,x,z,turn=0,size=1,own=[Math.random(),Math.random(),0])=>{ const kin=slot<3?0:one>>1; const r=await Gen.ask('species',i,j,slot,one),geo=leafGeom(r); let layer=-1; if(slot<5){const e=sheets.of(i,j,slot,kin,true); await e.ready; e.uses++; layer=e.layer} const m=new THREE.InstancedMesh(geo,M.leaf,1); geo.setAttribute('own',new THREE.InstancedBufferAttribute(new Float32Array([...own,layer]),4)); m.setMatrixAt(0,new THREE.Matrix4().makeRotationY(turn).scale(new THREE.Vector3(size,size,size)).setPosition(x,0,z)); m.castShadow=m.receiveShadow=true; m.customDepthMaterial=M.leafShadow; m.frustumCulled=false; g.add(m); return {m,geo,r,layer} };
 const photo=(q,slot,x,z,size=1,own=[.3,.5,0])=>{ const pic=album.take(R,slot,q.geo,q.r.mean,q.layer),f=new THREE.InstancedBufferGeometry(),b=new THREE.InstancedInterleavedBuffer(new Float32Array([x+g.position.x,g.position.y,z+g.position.z,size,...pic.slice(0,4),...own,1]),12); f.setAttribute('position',farQuad.attributes.position); f.setAttribute('normal',farQuad.attributes.normal); ['at','pic','own'].forEach((n,k)=>f.setAttribute(n,new THREE.InterleavedBufferAttribute(b,4,k*4))); f.instanceCount=1; const m=new THREE.Mesh(f,M.far); m.frustumCulled=false; scene.add(m); return m };
 const thing=(geo,x,z,y=0,ry=0,s=1,mat=M.thing)=>{ const m=new THREE.Mesh(geo,mat); m.position.set(x,y,z); m.rotation.y=ry; m.scale.setScalar(s); m.castShadow=m.receiveShadow=true; g.add(m); return m };
 const look=(x,y,z,tx,ty,tz,fov=40)=>{ for(let i=0;i<20;i++){ walk.place(me.x,g.position.y+.1,me.z); walk.day=.13; walk.tick(.0001)} const c=walk.cam,o=g.position; c.fov=fov; c.updateProjectionMatrix(); c.position.set(o.x+x,o.y+y,o.z+z); c.lookAt(o.x+tx,o.y+ty,o.z+tz); c.updateMatrixWorld(); grass.forEach(q=>q.visible=false); walk.body.body.visible=false; lamps.forEach((l,i)=>{ if(i<2){ const r=SPAN[i]; l.target.position.set(o.x+tx*.5,o.y,o.z+tz*.8); l.position.copy(l.target.position).addScaledVector(U.uLamp.value,480); l.target.updateMatrixWorld(); l.shadow.needsUpdate=true } }); walk.draw(); walk.draw(); };
 return {start,plant,photo,thing,look,clear(){g?.removeFromParent();g=null}, get g(){return g}} })()""")
def run(j): return t.g.evaluate("async()=>{"+j+"}")
def keep(w=1200,h=640):
    t.g.screenshot(path='s.png',timeout=120000); t.ims=(t.ims or [])+[Image.open('s.png').convert('RGB').resize((w,h))]
REGIONS=[(0,0),(1,2),(3,-1),(-2,3),(4,4),(-4,-2),(6,1),(-1,-6)]
if what=='trees':
    for i,j in REGIONS:
        run("await Studio.start();let x=-41;for(let s=0;s<3;s++)for(let o=0;o<2;o++){await Studio.plant(%d,%d,s,o*3,x,-60-(o?0:0),o*2,1);x+=16.4}Studio.look(0,8,14,0,7.5,-60,29)"%(i,j)); keep(1000,530)
    t.sheet(out,2)
elif what=='one':
    for (i,j),s in zip(REGIONS[:6],[0,1,2,0,1,2]):
        run("await Studio.start();for(let o=0;o<8;o++)await Studio.plant(%d,%d,%d,o%%3,(o-3.5)*12,-60-(o%%2)*8,o,.8+.3*Math.random());Studio.look(0,8,14,0,7.5,-60,30)"%(i,j,s)); keep(1000,530)
    t.sheet(out,2)
elif what=='low':
    for i,j in REGIONS:
        run("await Studio.start();for(let o=0;o<6;o++)await Studio.plant(%d,%d,3,o,(o-2.5)*2.7,-9.5,o);for(let o=0;o<6;o++)await Studio.plant(%d,%d,4,o,(o-2.5)*1.5,-5.5,o);Studio.look(0,2.2,2,0,.7,-8,48)"%(i,j,i,j)); keep(1000,530)
    t.sheet(out,2)
elif what=='rocks':
    for i,j in REGIONS:
        run("await Studio.start();for(let o=0;o<6;o++)await Studio.plant(%d,%d,5,o,(o-2.5)*2.7,-8,o,1);Studio.look(0,2.6,2,0,.3,-8,46)"%(i,j)); keep(1000,530)
    t.sheet(out,2)
elif what=='far':
    for i,j in REGIONS[:4]:
        run("await Studio.start();window.shots=[];for(let s=0;s<3;s++){const q=await Studio.plant(%d,%d,s,0,-44+s*32,-90,0,1,[.3,.5,0]);shots.push(Studio.photo(q,s,-44+s*32+15,-90))}Studio.look(0,9,14,0,9,-60,30)"%(i,j)); keep(1000,530); run("shots.forEach(m=>m.removeFromParent())")
    t.sheet(out,2)
elif what=='beasts':
    for i,j in REGIONS:
        run('''await Studio.start();const o=Studio.g.position;beasts.length=0;herds.length=0;let x=-9;for(const [role,kin,n] of [[0,0,3],[0,1,2],[0,2,3],[1,0,2]]){const f=await Gen.ask('fauna',%d,%d,role,kin).then(r=>({...r.json,geo:r.parts.map(p=>p&&madeGeom(p))}));
          for(let q=0;q<n;q++){const gap=.6+f.size*.62;x+=gap;const b=beast(f,{f,all:[],x:0,z:0},me.x+x,me.z-(16+(q%%2)*1.5+f.size),q);x+=gap*.8;b.dir=1.2+(q%%2)*.5;b.H*=1;b.y=o.y;const Y=o.y+b.H;b.g.position.set(b.x-org.x,0,b.z-org.z);b.g.rotation.y=b.dir;b.body.position.set(0,Y,0);b.head.position.set(0,Y+f.neck[0]*b.own.deep*b.k,f.neck[1]*b.own.long*b.k);
            for(const l of b.legs){const z=l.hz+(l.ph-.4)*.25*b.k,wx=b.x+Math.cos(b.dir)*l.hx+Math.sin(b.dir)*z;legIK(b,l,l.hx,Y,l.hz,l.hx,o.y,z)}} }
          const w=x+9;beasts.forEach(b=>{b.g.position.x-=w/2-9});window.wide=w;const was=drawHerds;for(let k=0;k<20;k++){walk.place(me.x,o.y+.1,me.z);walk.W.cover=.2}Studio.look(0,2.6,2,0,1.5,-17,20+w*1.45);drawHerds();walk.draw();walk.draw()'''%(i,j)); keep(1000,530); run("beasts.length=0;drawHerds()")
    t.sheet(out,2)
elif what=='woods':
    spots=run("""const o=[];for(const [i,j] of [[0,0],[1,2],[3,-1],[-2,3],[4,4],[-4,-2],[6,1],[-1,-6]]){let b=null;for(let k=0;k<160;k++){const x=i*1150+(k%13-6)*55,z=j*1150+(Math.floor(k/13)-6)*55,q=Gen.spot(x,z);if(q.h<q.level+1||q.slope>.4)continue;const v=-Math.abs(q.woods-.45);if(!b||v>b.v)b={x,z,v}}if(b)o.push([b.x,b.z])}return o""")
    for x,z in spots: t.goto(x,z,yaw=.6,day=.16,pitch=.05); t.snap(up=.3,w=1000,h=530)
    t.sheet(out,2)
print(out,t.errors()[:4]); t.b.close()
