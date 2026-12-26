"""Pictures of steep places, to judge rock by eye: from far off, from the foot, at hand's reach, from the side and from the top.

  python3 looks_rock.py out.png [seed] [relief] [cliffs] [forms, as 1,6,8] [times of day, as .2,.42] [views, as far,foot,hand,side,top]        SITE=dir looks at another build"""
import subprocess
import browser
from browser import *
a=sys.argv[1:]+['']*7; out,seed,relief,cliffs=a[0],a[1] or '7',a[2] or '-1',a[3] or '-1'; forms=[int(f) for f in a[4].split(',') if f]; days=[float(d) for d in a[5].split(',') if d] or [.2]; views=[v for v in a[6].split(',') if v] or ['far','foot','hand','side','top']
browser.SITE=os.environ.get('SITE',browser.SITE)
found=subprocess.run([ROOT+'/gen/target/release/examples/cliffs',seed,relief,cliffs],capture_output=True,text=True,check=True).stdout.split('\n')
places=[[float(q) for q in l.split()] for l in found if l and (not forms or int(l.split()[0]) in forms)]
if forms: places.sort(key=lambda p:forms.index(int(p[0])))
law=''.join('.%s%d'%(k,round(float(v)*100)) for k,v in (('r',relief),('c',cliffs)) if float(v)>=0)
W,H=int(os.environ.get('W',640)),int(os.environ.get('H',420)); t=S(int(seed),W,H,laws=law); t.go(); t.step(5,.02); t.bare()
# eye and what it looks at, from the foot (x, z), the way up the hill, and the height of the face
LOOK="""async([x,z,ux,uz,tall,view,day])=>{const y=groundH(x,z),b=min(tall,45),near=v=>({far:[-95,14,10,b*.5,0],foot:[-9,1.7,2,min(9,b*.5),2],hand:[0,1.6,3,1.5,.4],side:[-4,b*.3,b*.3,b*.32,-22],top:[0,0,0,0,0]})[v];
 let ex,ey,ez,tx,ty,tz;if(view==='top'){let d=0;while(d<60&&farH(x+ux*(d+2),z+uz*(d+2))-farH(x+ux*d,z+uz*d)>1.6)d+=2;d=min(d+1,60);ex=x+ux*d;ez=z+uz*d;ey=groundH(ex,ez)+2.2;tx=ex-ux*7;tz=ez-uz*7;ty=ey-7}
 else{const [back,up,to,high,aside]=near(view);ex=x+ux*back-uz*aside;ez=z+uz*back+ux*aside;ey=max(farH(ex,ez)+1.7,y+up);tx=x+ux*to;tz=z+uz*to;ty=y+high;
  if(view==='hand'){walk.place(ex,ey,ez);walk.settle(true);for(let q=0;q<14;q+=.2){const px=x+ux*q,pz=z+uz*q,py=groundH(px,pz)+1.5;if(walk.ground.raycast(px,py,pz,ux*1.3,0,uz*1.3)<=1){ex=px;ez=pz;ey=py;tx=px+ux*2;tz=pz+uz*2;ty=py;break}}}}
 walk.day=day;walk.place(ex,ey,ez);walk.tick(.001);walk.settle(true);const c=walk.cam;c.position.set(ex-org.x,ey,ez-org.z);c.rotation.set(atan2(ty-ey,hypot(tx-ex,tz-ez)),atan2(ex-tx,ez-tz),0);c.updateMatrixWorld();document.getElementById('place').textContent='';walk.draw();walk.draw()}"""
for f,x,z,ux,uz,tall in places:
    t.goto(x,z,0,days[0],load=30)
    for day in days:
        for v in views: t.g.evaluate(LOOK,[x,z,ux,uz,tall,v,day]); t.g.screenshot(path=out,timeout=120000); t.ims=(t.ims or [])+[Image.open(out).convert('RGB')]
    ims=t.ims; t.sheet(out,len(views)); t.ims=ims; print(int(f),x,z,tall,flush=True)
print(t.errors()[:4])
