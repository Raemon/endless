"""Picture sheets of what people build, in the game's own light: many places of many worlds side by side, from above, from the street and indoors.

  python3 looks.py out.png kind worlds [views]     e.g.  looks.py towns.png Town 1,2,3,4 above,street,room
A kind in small letters is a form of place, as standing_ring, or a kind of working, as bells. Views are above, near, low, street, room, and work: what works the first secret.
Nothing of the country is loaded. Each place stands on a plain green floor, high up, where the page would never put anything."""
from browser import *
out,kind=sys.argv[1],sys.argv[2]; worlds=[int(w) for w in sys.argv[3].split(',')]; views=(sys.argv[4] if len(sys.argv)>4 else 'above,street,near').split(',')
KINDS=dict(Landmark=1,Town=2,Farm=3,Mill=4,Quarry=5,Beacon=6,Shrine=7,Graves=8,Sky=9,Vault=10,Ruin=11,Relic=12,Camp=13); W,H=560,350; shot='look%d.png'%os.getpid()
t=S(7,W,H); t.go(); t.bare(); t.step(5,.02)
t.ev("""window.L={async start(){const shape=shaping(),g=(await WebAssembly.instantiate(Uint8Array.from(atob(GENERATOR_WASM),c=>c.charCodeAt(0)))).instance.exports;L.g=g;L.shape=shape},
 text:()=>new TextDecoder().decode(new Uint8Array(L.g.memory.buffer,L.g.tptr(),L.g.tlen())),floats:i=>new Float32Array(L.g.memory.buffer,L.g.fptr(i),L.g.flen(i)).slice(),
at:[0,0],panes:[],
 show(world,kind,skip){const g=L.g;g.init(world,-1,-1,-1,-1,-1,-1,-1,-1);let at=null;const fits=(i,j)=>{if(typeof kind==='number')return g.site_kind(i,j)===kind;if(!g.site_kind(i,j)||g.site_kind(i,j)===2)return false;g.site(i,j);const s=JSON.parse(L.text());return s.form.replaceAll(' ','_')===kind||s.secrets.some(q=>q.how===kind)};for(let r=0;r<20&&!at;r++)for(let i=-r;i<=r&&!at;i++)for(let j=-r;j<=r&&!at;j++)if(Math.max(Math.abs(i),Math.abs(j))===r&&fits(i,j)&&skip--<=0)at=[i,j];g.site(...at);const json=JSON.parse(L.text()),blocks=L.floats(1),mesh=L.floats(0);
  if(L.grp){L.grp.removeFromParent()}const m=walk.me,y=600;L.y=y;L.s=json;L.at=[m.x,m.z];L.panes=L.shape.panes(blocks);const grp=L.grp=new THREE.Group();
  const floor=new Float32Array([0,-.52,0,0,90,.5,90,10,.1,.09,.06,0]);for(const q of L.shape.squares(floor,1e4,[0,0,0]).concat(L.shape.squares(blocks,24,[0,0,0]))){const b=blockMesh(q);b.mesh.geometry=b.geo[0];b.mesh.frustumCulled=false;grp.add(b.mesh)}
  json.parts.forEach(p=>{if(p.n==='late'||p.n==='later'||p.v!==undefined)return;const q=madeGeom(L.shape.creased(mesh.subarray(p.o*7,(p.o+p.c)*7)));const o=new THREE.Mesh(q,WALLED.has(p.n)?M.wall:M.thing);o.position.set(...p.p);o.rotation.y=p.ry;grp.add(o)});
  walk.scene.add(grp);return [json.name,blocks.length/12]},
 /** Looks from one spot of the place to another. Lamps are lit as they are in the game: the nearest six. */
 look(e,a,hour){const m=walk.me,p=L.at;m.x=p[0];m.z=p[1];walk.day=hour;walk.place(p[0]+e[0],L.y+e[1]-1.62,p[1]+e[2]);walk.tick(.0001);walk.body.body.visible=false;const x=p[0]-org.x,z=p[1]-org.z;L.grp.position.set(x,L.y,z);L.grp.updateMatrixWorld(true);
  const near=L.panes.map(q=>[Math.hypot(q[0]-e[0],q[1]-e[1],q[2]-e[2]),q]).sort((a,b)=>a[0]-b[0]);for(let i=0;i<6;i++){const q=near[i]?.[1];U.uLp.value[i].w=0;if(!q||near[i][0]>24)continue;U.uLp.value[i].set(q[0]+x,q[1]+.15+L.y,q[2]+z,8);U.uLc.value[i].setRGB(q[3]*1.5,q[4]*1.5,q[5]*1.5)}
  const c=walk.cam;c.position.set(x+e[0],L.y+e[1],z+e[2]);c.lookAt(x+a[0],L.y+a[1],z+a[2]);c.updateMatrixWorld();lamps.forEach(l=>{l.shadow.needsUpdate=true});walk.draw();walk.draw()}}""")
t.g.evaluate("()=>L.start()")
def eyes(view,r,s,n):
    a=.7+n*1.3
    if view=='above': return [math.cos(a)*r*1.25,r*.8,math.sin(a)*r*1.25],[0,1,0]
    if view=='near': return [math.cos(a)*r*.98,7,math.sin(a)*r*.98],[0,3.5,0]
    if view=='low': return [math.cos(a)*r*1.5,2,math.sin(a)*r*1.5],[0,5,0]
    if view=='work':
        ps=[p for p in s['parts'] if p.get('s') is not None and p['n'] not in('late','later','early','earlier','run','stream') and (kind in KINDS or s['secrets'][p['s']]['how']==kind)] or s['parts'] or [dict(ry=0,p=[0,1,0])]; p=ps[len(ps)//2]; dx,dz=math.sin(p['ry']),math.cos(p['ry']); q=p['p']; far=5.5 if s['secrets'] and s['secrets'][p.get('s') or 0]['how'] in('mirrors','rings','flow','shade') else 2.5; return [q[0]+dx*far+.4,max(q[1],1.3)+far*.12,q[2]+dz*far],[q[0],q[1],q[2]]
    ways=[w for w in s['ways'] if len(w)>=6]
    if view=='street': # out of doors, before somebody's front door, looking across the street or along it
        firsts=[w for w in ways if w[1]<.05 and len(w)==6] or [[0,0,0,1,0,0]]; w=firsts[len(firsts)*(n+1)//4%len(firsts)]; dx,dz=w[0]-w[3],w[2]-w[5]; l=math.hypot(dx,dz) or 1
        x,z=w[0]+dx/l*.6,w[2]+dz/l*.6; return [x,1.65,z],[x+dx/l*1.5+dz/l*8,3.2,z+dz/l*1.5-dx/l*8]
    def across(w): return math.hypot(w[3]-w[0],w[5]-w[2])
    rooms=sorted((w for w in ways if w[1]>.05 and abs(w[4]-w[1])<.1),key=across)[-12:] or ways; w=rooms[(n*5+3)%len(rooms)]; x,y,z=w[:3] # from the longest walks across a room, looking along one
    return [x,y+1.6,z],[w[3],y+1.1,w[5]]
sheet=Image.new('RGB',(W*len(worlds),H*len(views)))
for n,w in enumerate(worlds):
    name,blocks=t.g.evaluate("([w,k])=>L.show(w,k,0)",[w,KINDS.get(kind,kind)]); s=t.ev("L.s"); print(w,name,int(blocks),'blocks',flush=True)
    for i,view in enumerate(views):
        e,a=eyes(view,s['r'],s,n); t.g.evaluate("([e,a,h])=>L.look(e,a,h)",[e,a,.17]); t.g.screenshot(path=shot,timeout=120000); sheet.paste(Image.open(shot).convert('RGB'),(n*W,i*H)); sheet.save(shot+'.part.png'); os.replace(shot+'.part.png',out)
os.remove(shot); print([e for e in t.errors() if 'pointer' not in e][:3])
