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
W,H=int(os.environ.get('W',640)),int(os.environ.get('H',420)); T0=time.time(); t=S(int(seed),W,H,laws=law); print('ready',round(time.time()-T0)); t.go(); t.step(5,.02); t.bare()
# From the foot (x, z), the way up the hill, and the height of the face: where the eye goes, and what it looks at.
LOOK="""([x,z,ux,uz,tall,view,day])=>{const G=walk.ground,y=groundH(x,z),b=min(tall,45),inRock=(a,h,c)=>h<groundH(a,c)+.3||G.blocked(a-.3,h-.3,c-.3,a+.3,h+.3,c+.3);
 let back,up,to,high,aside=0;if(view==='far')[back,up,to,high]=[-95,14,10,b*.5];else if(view==='foot')[back,up,to,high,aside]=[-9,1.7,2,min(9,b*.5),2];else if(view==='side')[back,up,to,high,aside]=[-5,b*.3,b*.3,b*.32,-22];
 else if(view==='hand'){up=1.7;for(back=-3;back<14&&!G.query(x+ux*(back+.9)-.4,y,z+uz*(back+.9)-.4,x+ux*(back+.9)+.4,groundH(x+ux*back,z+uz*back)+2.2,z+uz*(back+.9)+.4,[]).length;back+=.25);up=groundH(x+ux*back,z+uz*back)-y+1.7;to=back+2;high=up+.5}
 else{back=1;up=b*.6;while(back<40&&inRock(x+ux*back,y+up,z+uz*back)===null)back+=.5;while(up<b+60&&inRock(x+ux*back,y+up,z+uz*back))up+=.4;up+=1.4;to=back-5;high=up-7;aside=.01}
 const ex=x+ux*back-uz*aside,ez=z+uz*back+ux*aside,ey=max(farH(ex,ez)+1.5,y+up),tx=x+ux*to,tz=z+uz*to,ty=y+high,c=walk.cam;walk.day=day;walk.place(ex,ey,ez);walk.tick(.001);walk.settle(true);walk.body.body.visible=false;
 c.position.set(ex-org.x,ey,ez-org.z);c.rotation.set(atan2(ty-ey,hypot(tx-ex,tz-ez)),atan2(ex-tx,ez-tz),0);c.updateMatrixWorld();document.getElementById('place').textContent='';walk.draw();walk.draw()}"""
for f,x,z,ux,uz,tall in places:
    t.goto(x,z,0,days[0],load=int(os.environ.get('LOAD',30)))
    print('loaded',round(time.time()-T0),flush=True)
    for day in days:
        for v in views: t.g.evaluate(LOOK,[x,z,ux,uz,tall,v,day]); t.g.screenshot(path=out,timeout=120000); t.ims=(t.ims or [])+[Image.open(out).convert('RGB')]
    ims=t.ims; t.sheet(out,len(views)); t.ims=ims; print(int(f),x,z,tall,round(time.time()-T0),'s',flush=True)
print(t.errors()[:4])
