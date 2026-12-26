"""How places look to somebody walking up to them, in the real country: from 100 m, at the edge, and near by. A row for each place, seen from the side that is clear of trees and hills.

  python3 approach.py out.png seed i,j [i,j ...]"""
from browser import *
out,seed=sys.argv[1],int(sys.argv[2]); f='a%d.png'%os.getpid(); t=S(seed,640,360); t.go(); t.bare(); t.ev("walk.choosePreset?.('low')"); t.step(5,.02)
for q in sys.argv[3:]:
    i,j=map(int,q.split(',')); s=t.g.evaluate("async([i,j])=>{const s=(await Gen.ask('site',i,j)).json;await walk.travel(s.x,s.z+s.r+20);for(let k=0;k<400&&!walk.sites.get(i+','+j)?.grp;k++){walk.tick(.01);await new Promise(r=>setTimeout(r,20))}return {x:s.x,z:s.z,y:s.y,r:s.r,form:s.form,kind:s.kind,tall:s.tall}}",[i,j]); print(q,s,flush=True); t.load(5)
    for far in (100,s['r']+6,s['r']*.62):
        t.g.evaluate("""([s,far])=>{const m=walk.me;let best=[1e9,0];for(let k=0;k<16;k++){const a=k*Math.PI/8,y=Gen.height(s.x+Math.sin(a)*far,s.z+Math.cos(a)*far);let bad=0;for(let t=.1;t<.9;t+=.1){const h=Gen.height(s.x+Math.sin(a)*far*(1-t),s.z+Math.cos(a)*far*(1-t));bad+=Math.max(0,h-(y+1.6+(s.y+2-y)*t))}if(Gen.water(s.x+Math.sin(a)*far,s.z+Math.cos(a)*far)>y)bad+=50;if(far<30&&walk.ground.query(s.x+Math.sin(a)*far-1,y+.3,s.z+Math.cos(a)*far-1,s.x+Math.sin(a)*far+1,y+2,s.z+Math.cos(a)*far+1,[]).length)bad+=20;bad+=Math.abs(k-3)*.01;if(bad<best[0])best=[bad,a,y]}
          const a=best[1];walk.day=.2;walk.place(s.x+Math.sin(a)*far,best[2]+.2,s.z+Math.cos(a)*far);m.yaw=a;m.pitch=Math.atan2(s.y+Math.min(4,s.tall*.3)-best[2]-1.6,far);for(let i=0;i<4;i++)walk.tick(.02)}""",[s,far]); t.snap(f,w=640,h=360)
    ims=list(t.ims); t.sheet(out,3); t.ims=ims
os.remove(f); print(t.errors()[:3])
