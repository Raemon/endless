"""Pictures of steep places, to judge rock by eye: from far off, from the foot, at hand's reach, from the side, from the top, and from behind, on the ground past the crest (`crest`) and close up to its edge (`brink`).

  python3 looks_rock.py out.png [seed] [relief] [cliffs] [forms, as 1,6,8] [times of day, as .2,.42] [views, as far,foot,hand,side,top,crest,brink]        SITE=dir looks at another build"""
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
LOOK="""async([x,z,ux,uz,tall,view,day,secs])=>{const hold=async(x,y,z,n)=>{const t0=performance.now();let q=0;while(performance.now()-t0<n*1000&&q<8){walk.place(x,y,z);walk.tick(.004);walk.stream(true);q=walk.want()?0:q+1;await new Promise(r=>setTimeout(r,25))}for(let i=0;i<14;i++){walk.place(x,y,z);walk.tick(.08);await new Promise(r=>setTimeout(r,8))}walk.settle(true)};if(hypot(walk.me.x-x,walk.me.z-z)>4)await hold(x,groundH(x,z)+.2,z,secs);const G=walk.ground,y=groundH(x,z),b=min(tall,45),inRock=(a,h,c)=>h<groundH(a,c)+.3||G.blocked(a-.3,h-.3,c-.3,a+.3,h+.3,c+.3);
 let back,up,to,high,aside=0;if(view==='far')[back,up,to,high]=[-95,14,10,b*.5];else if(view==='foot')[back,up,to,high,aside]=[-9,1.7,2,min(9,b*.5),2];else if(view==='side')[back,up,to,high,aside]=[-5,b*.3,b*.3,b*.32,-22];
 else if(view==='hand'){let k=2;for(back=-12;back<14&&k>1;back+=.5){up=groundH(x+ux*back,z+uz*back)-y+1.62;k=G.raycast(x+ux*back,y+up,z+uz*back,ux*1.4,0,uz*1.4)}back+=k<=1?k*1.4-1.3:0;to=back+2;high=up+.8}
 else if(view==='crest'||view==='brink'){const h=k=>groundH(x+ux*k,z+uz*k);let k=b*.3;while(k<160&&(h(k+2)-h(k)>.9||h(k+4)-h(k+2)>.9))k+=1;const near=view==='brink';back=k+(near?3.5:11);up=h(back)-y+1.7;to=k-2;high=h(k)-y+(near?.2:1);aside=near?0:3}
 else{back=min(b*.6,24);up=farH(x+ux*back,z+uz*back)-y+9;to=back-12;high=up-14;aside=2}
 const ex=x+ux*back-uz*aside,ez=z+uz*back+ux*aside;let ey=max(farH(ex,ez)+1.5,y+up);if(view==='top')for(let k=0;k<4;k++){await hold(ex,ey,ez,secs);const t=G.raycast(ex,ey+14,ez,0,-26,0);const top=t>1?ey-4:ey+14-26*t;if(abs(top+1.7-ey)<.1)break;ey=top+1.7} // stands on whatever is highest there
 const tx=x+ux*to,tz=z+uz*to,ty=view==='top'?ey-9:y+high,c=walk.cam;walk.day=day;await hold(ex,ey-1.6,ez,secs);walk.place(ex,ey,ez);walk.tick(.001);walk.settle(true);walk.body.body.visible=false;
 c.position.set(ex-org.x,ey,ez-org.z);c.rotation.set(atan2(ty-ey,hypot(tx-ex,tz-ez)),atan2(ex-tx,ez-tz),0);c.updateMatrixWorld();walk.draw();walk.draw()}"""
for f,x,z,ux,uz,tall in places:
    t.goto(x,z,0,days[0],load=int(os.environ.get('LOAD',30)))
    print('loaded',round(time.time()-T0),flush=True)
    for day in days:
        for v in views: t.g.evaluate(LOOK,[x,z,ux,uz,tall,v,day,int(os.environ.get('LOAD',30))]); t.take(W,H)
    t.sheet(out,len(views),keep=True); print(int(f),x,z,tall,round(time.time()-T0),'s',flush=True)
t.end()
