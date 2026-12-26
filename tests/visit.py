"""Goes to places as a player would and takes pictures on the way: from the road, before whatever works its first secret, the door when that is done, and what is in the room.

  python3 visit.py out.png seed i,j [i,j ...]        a row for each place"""
from browser import *
out,seed=sys.argv[1],int(sys.argv[2]); t=S(seed,640,370); t.go(); t.bare(); t.ev("walk.choosePreset?.('low')"); t.step(5,.02)
t.ev("""window.Visit={at:(h,d,a)=>{const m=walk.me;walk.place(h[0]+Math.sin(a)*d,h[1]-1.1,h[2]+Math.cos(a)*d);walk.settle(true);for(let i=0;i<8;i++)walk.tick(.02);m.yaw=Math.atan2(m.x-h[0],m.z-h[2]);m.pitch=Math.atan2(h[1]-(m.y+1.62),Math.hypot(m.x-h[0],m.z-h[2]));for(let i=0;i<3;i++)walk.tick(.02);return walk.hot},
 before:(s,h,d)=>{let best=null;for(const e of [d,d*.7])for(let k=0;k<16;k++){const a=k*Math.PI/8;const g=Visit.at([h.x,h.y,h.z],e,a);if(g===h){best=[e,a];break}}if(best)Visit.at([h.x,h.y,h.z],...best);return !!best}}""")
for q in sys.argv[3:]:
    i,j=map(int,q.split(','))
    s=t.g.evaluate("async([i,j])=>{const s=(await Gen.ask('site',i,j)).json;await walk.travel(s.x,s.z+s.r+16);for(let k=0;k<300&&!walk.sites.get(i+','+j)?.grp;k++){walk.tick(.01);await new Promise(r=>setTimeout(r,20))}const g=window.G=walk.sites.get(i+','+j);return {x:s.x,z:s.z,y:s.y,r:s.r,form:s.form,kind:s.kind,how:g.secrets.map(q=>q.how+'>'+q.gives)}}",[i,j]); print(q,s,flush=True)
    t.load(6); t.g.evaluate("s=>{const m=walk.me;walk.day=.2;walk.place(s.x+8,Gen.height(s.x+8,s.z+s.r+14)+.2,s.z+s.r+14);m.yaw=Math.atan2(8,s.r+14);m.pitch=.03;for(let i=0;i<4;i++)walk.tick(.02)}",s); t.snap('v%d.png'%os.getpid(),w=640,h=370)
    k=t.ev("G.secrets.findIndex(q=>q.how!=='latch')")
    r=t.g.evaluate("k=>{const q=G.secrets[k],hs=G.hots.filter(h=>h.act==='work'&&h.s===k);return hs.length?Visit.before(G,hs[hs.length>>1],2.2):(Visit.at([G.x+q.foot[0]+q.spot[0]/2,G.y+1,G.z+q.foot[1]+q.spot[1]/2],5,.6),true)}",k); t.step(4,.02); t.snap('v%d.png'%os.getpid(),w=640,h=370)
    t.g.evaluate("k=>{const m=walk.me,q=G.secrets[k];walk.solve(q);const w=q.wait.find(w=>!w.on);if(w){const c=[(w.b[0]+w.b[3])/2,w.b[1]+1.2,(w.b[2]+w.b[5])/2],thin=w.b[3]-w.b[0]<w.b[5]-w.b[2],a=thin?Math.PI/2:0,h=G.hots.filter(h=>h.act==='work'&&h.s===k)[0],side=h&&((thin?h.x-c[0]:h.z-c[2])<0)?Math.PI:0;Visit.at(c,2.6,a+side)}}",k); t.step(9,.05); t.snap('v%d.png'%os.getpid(),w=640,h=370); t.step(60,.05)
    r2=t.g.evaluate("k=>{const h=G.hots.find(h=>h.by?.includes(k))||G.hots.find(h=>h.act!=='work');return h?[h.act,Visit.before(G,h,2.2)]:null}",k); t.step(4,.02); t.snap('v%d.png'%os.getpid(),w=640,h=370); print('  at the working',r,'found',r2,t.ev("document.getElementById('label').textContent"),flush=True)
    ims=list(t.ims); t.sheet(out,4); t.ims=ims
t.sheet(out,4); print(t.errors()[:3])
os.remove('v%d.png'%os.getpid())
