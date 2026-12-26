"""Clicks at marked holds with a real mouse, as a player would, on buildings and on cliffs: whatever is marked must be taken.

  python3 grab.py [seed] [place ...]        places: Town Farm Beacon Cliff (Town, Farm and Cliff, unless named)

Also says how much of the walls in reach offers anything to hold."""
from browser import *
args=sys.argv[1:]; seed=int(args.pop(0)) if args and args[0].isdigit() else 7; places=args or ['Town','Farm','Cliff']
INIT="""{let s=12345;Math.random=()=>{s=s+0x6D2B79F5|0;let t=Math.imul(s^s>>>15,1|s);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
{let on=null;Object.defineProperty(document,'pointerLockElement',{get:()=>on}); // headless Chrome never grants it; this does, a moment later, as a real one would
HTMLElement.prototype.requestPointerLock=function(){setTimeout(()=>{on=this;document.dispatchEvent(new Event('pointerlockchange'))},5)}; window.unlock=()=>{on=null;document.dispatchEvent(new Event('pointerlockchange'))}}"""
t=T(seed,480,300,laws='.c90' if places==['Cliff'] else '',init=INIT); t.g.mouse.move(240,150); t.go(); t.step(20,.02)
t.ev("""window.P={
 frames(n,f){for(let i=0;i<n;i++){walk.tick(1/60);if(f&&f())return i}return n},
 async load(n){for(let i=0;i<n;i++){walk.tick(.004);walk.stream(true);await new Promise(r=>setTimeout(r,20))}},
 /** Stands half an arm from whatever is that way, if it is a wall and there is ground to stand on. */
 before(x,z,yaw,y){const l=walk.limb,G=walk.ground;y??=l.hills.floor(x,z,1e3);if(!l.fits(x,y+.05,z,1.75))return null;const dx=-Math.sin(yaw),dz=-Math.cos(yaw),info={},t=G.raycast(x,y+1.5,z,dx*8,0,dz*8,info);if(t>1||info.box.kind==='hill')return null;
  const d=t*8-.55,px=x+dx*d,pz=z+dz*d,py=l.hills.floor(px,pz,y+1);if(!l.fits(px,py+.05,pz,1.75))return null;return {x:px,y:py,z:pz,yaw}},
 stand(s,yaw=s.yaw,pitch=0){walk.place(s.x,s.y+.03,s.z);walk.me.yaw=yaw;walk.me.pitch=pitch;P.frames(8);return walk.limb.onGround},
 /** Back to a wall found earlier, if they have been somewhere else since. */
 async back(s){if(Math.hypot(walk.me.x-s.x,walk.me.z-s.z)>25)await walk.travel(s.x,s.z);await P.wait(s.x,s.y+.03,s.z)},
 /** Stays at a place until all the rock about it has come. */
 async wait(x,y,z){for(let i=0,q=0;i<300&&q<6;i++){walk.place(x,y,z);walk.tick(.004);walk.stream(true);q=walk.rocks.ready()?q+1:0;await new Promise(r=>setTimeout(r,15))}walk.settle(true)},
 /** Looks all over what is in reach from there: how much of it there is, and where something is marked. */
 survey(s){let reach=0;const marked=[];for(let p=-.3;p<=1.2;p+=.15)for(let q=-.6;q<=.6;q+=.2){const l=walk.limb;walk.me.yaw=s.yaw+q;walk.me.pitch=p;walk.tick(1/60);if(walk.ground.raycast(l.eye.x,l.eye.y,l.eye.z,l.look.x*1.1,l.look.y*1.1,l.look.z*1.1)>1)continue;reach++;const h=walk.body.holds();if(h.length)marked.push([s.yaw+q,p,h.map(o=>o.hand)])}return {reach,marked}},
 hand:i=>walk.limb.hands[i].state,
 async walls(kind,n){const m=walk.me,out=[];let s;
  if(kind==='Cliff'){const x0=m.x,z0=m.z;let far=0;for(let d=40;d<2400&&out.length<n;d+=8)for(let a=0;a<6.28&&out.length<n;a+=.4){const x=x0+Math.cos(a)*d,z=z0+Math.sin(a)*d,q=Gen.spot(x,z);if(!(q.slope>1.5&&q.h>q.level+4)||out.some(o=>Math.hypot(o.x-x,o.z-z)<50))continue;if(++far>14)return out;await walk.travel(x,z);await P.load(80);await P.wait(x,Gen.height(x,z)+3,z);let here=0;
    for(let i=0;i<3000&&here<n/3&&out.length<n;i++){const w=P.before(x+(Math.random()-.5)*18,z+(Math.random()-.5)*18,Math.floor(Math.random()*4)*Math.PI/2);if(w&&Gen.spot(w.x,w.z).slope<.8&&walk.ground.raycast(w.x,w.y+2.6,w.z,-Math.sin(w.yaw)*2,0,-Math.cos(w.yaw)*2)<=1&&P.stand(w)){here++;out.push(w)}}
    }return out}
  s=[...walk.sites.values()].filter(s=>!s.wait&&s.kind===kind).sort((a,b)=>Math.hypot(a.x-m.x,a.z-m.z)-Math.hypot(b.x-m.x,b.z-m.z))[0];if(!s)return out;
  await walk.travel(s.x,s.z);await P.load(150);for(let a=0;a<900&&out.length<n;a++){const w=P.before(s.x+(Math.random()-.5)*50,s.z+(Math.random()-.5)*50,Math.random()*6.28);if(w&&P.stand(w))out.push(w)}return out}}""")
total=taken=0; both=[]; missed=[]
for kind in places:
    walls=t.g.evaluate("([k,n])=>P.walls(k,n)",[kind,25])
    if not walls: print(kind,'none near'); continue
    reach=offered=bare=tried=got=0; shares=[]
    for n,w in enumerate(walls):
        r=t.g.evaluate("async w=>{await P.back(w);P.stand(w);return P.survey(w)}",w); reach+=r['reach']; offered+=len(r['marked']); bare+=not r['marked']; shares.append(round(100*len(r['marked'])/max(1,r['reach'])))
        spots=r['marked']
        for k in range(min(2,len(spots))):
            yaw,pitch,hands=spots[(n*7+k*len(spots)//2)%len(spots)]; hand=hands[(n+k)%len(hands)]
            now=t.g.evaluate("([w,yaw,pitch])=>{P.stand(w,yaw,pitch);P.frames(8);return walk.body.holds().map(h=>[h.hand,h.y-walk.me.y,h.L.box.thin])}",[w,yaw,pitch])
            mine=[h for h in now if h[0]==hand]
            if not mine: continue
            tried+=1
            if n%4==0: t.ev("unlock();document.getElementById('resume').click()") # losing the mouse pauses; the first click after must do as well as any
            button='right' if hand else 'left'; t.g.mouse.move(240,150); t.g.mouse.down(button=button); time.sleep(.03); t.ev("P.frames(2)"); t.g.mouse.up(button=button)
            r=t.g.evaluate("i=>{const L=[];P.frames(50,()=>{const s=P.hand(i);if(s!==L[L.length-1])L.push(s);return s==='grip'});P.frames(20);return [L.join(' '),P.hand(i),walk.limb.mode]}",hand)
            if r[1]=='grip': got+=1
            else: missed.append((kind,'resumed' if n%4==0 else '',mine[0],r,t.ev('[walk.limb.exhausted,walk.limb.onGround,walk.away(),!!document.pointerLockElement,walk.hot?.act]')))
            t.ev("(()=>{walk.press.letGo=true;P.frames(30)})()")
        # one button after the other, the first still down, as someone in a hurry does it
        two=next((m for m in spots if len(m[2])==2),None)
        if two and len(both)<12:
            t.g.evaluate("([w,yaw,pitch])=>{P.stand(w,yaw,pitch);P.frames(8)}",[w,two[0],two[1]]); t.g.mouse.move(240,150); t.g.mouse.down(button='left'); t.g.mouse.down(button='right'); t.ev("P.frames(2)"); t.g.mouse.up(button='left'); t.g.mouse.up(button='right')
            both.append(t.ev("(()=>{let on=[0,0];P.frames(50,()=>{on=on.map((o,i)=>o||+(P.hand(i)==='grip'));return on[0]&&on[1]});walk.press.letGo=true;P.frames(30);return on[0]+on[1]})()"))
    total+=tried; taken+=got
    print(f'{kind}: {len(walls)} walls, {round(100*offered/max(1,reach))}% of what is in reach offers a hold, {bare} walls offer none; {got} of {tried} clicks at a marked hold took it',shares,flush=True)
print('both buttons at once, hands that took hold:',both)
for m in missed[:12]: print('  missed',m)
assert not t.errors(),t.errors()[:3]
assert total>=10 and taken==total,f'{taken} of {total}'
assert min(both)>0 and sum(both)>=1.5*len(both),both
