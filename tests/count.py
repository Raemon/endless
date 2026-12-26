"""Counts draws, triangles and memory in a town and four places in the country, looking eight ways from each. python3 count.py [preset]"""
from browser import *
t=T(7,480,300,init=UNPAINTED); t.go(); t.ev("walk.limb.die=()=>{}")
if len(sys.argv)>1: t.ev("walk.choosePreset('%s')"%sys.argv[1])
def at(name,dx,dz):
    t.run("const s=await H.town();await walk.travel(s.x+arg[0],s.z+arg[1])",[dx,dz]); t.load(25)
    print(name,t.ev("""(()=>{let c=0,tr=0,n=0;for(let y=0;y<8;y++){walk.me.yaw=y*.785;walk.tick(1/60);walk.lamps.forEach(l=>l.shadow.needsUpdate=true);walk.draw();c+=walk.R.info.render.calls;tr+=walk.R.info.render.triangles;n++}
     let bytes=0;const seen=new Set();walk.scene.traverse(o=>{if(!o.geometry)return;for(const a of [...Object.values(o.geometry.attributes),o.geometry.index])if(a){const d=a.data||a;if(!seen.has(d)){seen.add(d);bytes+=d.array.byteLength}}});
     return {calls:Math.round(c/n),mtris:+(tr/n/1e6).toFixed(2),geoMB:+(bytes/1e6).toFixed(1),geoms:walk.R.info.memory.geometries,tex:walk.R.info.memory.textures,groves:groves.size,kinds:kinds.size}})()"""),flush=True)
at('town',0,40)
for k,(x,z) in enumerate([(700,300),(1500,-900),(-1200,1700),(3000,2500)]): at('country%d'%k,x,z)
t.end()
