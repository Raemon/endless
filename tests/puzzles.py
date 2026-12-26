"""Plays every puzzle and an errand the way a person would, using only what the site shows."""
from browser import *
import math
t=T(7,320,200); t.go()
ids={'Riddle':5,'Chimes':6,'Odd':7,'Map':8,'Sundial':9,'Hum':11,'Figure':4,'Doors':2,'Works':13}
def goto(x,z,yaw=0,day=.2): t.g.evaluate("async a=>{await walk.travel(a[0],a[1]);walk.day=a[3];walk.me.x=a[0];walk.me.z=a[1];walk.me.yaw=a[2];walk.me.pitch=-.05;walk.me.y=Gen.height(a[0],a[1])+.3;walk.W.cover=.2}",[x,z,yaw,day]); t.load(12)
def find(k,n=0): return t.g.evaluate("""async([k,n])=>{for(let r=0;r<40;r++)for(let i=-r;i<=r;i++)for(let j=-r;j<=r;j++){if(Math.max(Math.abs(i),Math.abs(j))!==r)continue;if(Gen.kind(i,j)===k&&n--===0)return (await Gen.ask('site',i,j)).json}}""",[ids[k],n])
def done(s): return t.ev("(()=>{const s=walk.sites.get('%d,%d');return s&&s.done})()"%(s['i'],s['j']))
def press(x,y,z): # stand beside it, face it, press E
    return t.g.evaluate("""async([x,y,z])=>{const m=walk.me;const a=Math.atan2(m.x-x,m.z-z);m.x=x+Math.sin(a)*1.9;m.z=z+Math.cos(a)*1.9;for(let i=0;i<8;i++)walk.tick(.03);m.yaw=Math.atan2(m.x-x,m.z-z);m.pitch=Math.atan2(y-(m.y+1.7),Math.hypot(m.x-x,m.z-z));walk.tick(.02);walk.tick(.02);const l=document.getElementById('act').textContent;walk.act();walk.tick(.02);return l}""",[x,y,z])
def txt(): return t.ev("document.getElementById('text').textContent")
for n in range(1):
    s=find('Chimes',n); goto(s['x'],s['z']+3); hs=[h for h in s['hots']]
    for k in s['tune']: h=[h for h in hs if h['d']==k][0]; press(s['x']+h['p'][0],s['y']+h['p'][1],s['z']+h['p'][2])
    t.g.wait_for_timeout(900); t.step(3); print('Chimes',s['tune'],done(s),txt())
    s=find('Odd',n); goto(s['x'],s['z']+12); w=[h for h in s['hots'] if h['act']=='odd']; a=[h for h in w if h['d']==0][0]; l=press(s['x']+a['p'][0],s['y']+1.1,s['z']+a['p'][2]); d0=done(s); o=[h for h in w if h['d']==1][0]; press(s['x']+o['p'][0],s['y']+1.1,s['z']+o['p'][2]); print('Odd',s['odd'],l,'wrong->',d0,'right->',done(s),txt())
    s=find('Map',n); goto(s['x']+s['treasure'][0]+3,s['z']+s['treasure'][2]); h=[h for h in s['hots'] if h['act']=='dig'][0]; print('Map',press(s['x']+h['p'][0],s['y']+h['p'][1],s['z']+h['p'][2]),done(s))
    s=find('Hum',n); goto(s['x'],s['z']); h=s['hots'][0]; print('Hum',press(s['x']+h['p'][0],s['y']+h['p'][1],s['z']+h['p'][2]),done(s))
    s=find('Works',n); w=s['works']; goto(s['x'],s['z']); g=0
    for lv in range(w['deep']):
        bit=(w['goal']>>(w['deep']-1-lv))&1; h=[h for h in s['hots'] if h['act']=='gate'][g]
        if t.ev("walk.sites.get('%d,%d').works.set[%d]"%(s['i'],s['j'],g))!=bit: press(s['x']+h['p'][0],s['y']+h['p'][1],s['z']+h['p'][2])
        g=g*2+1+bit
    b=done(s); t.step(200,.05); print('Works',w['set'],'goal',w['goal'],'before',b,'after water arrives',done(s),txt())
    s=find('Sundial',n); goto(s['x']+9,s['z']+9,0,.03); t.ev("walk.me.sit=.01"); before=done(s); k=0; t.ev('walk.W.dx+=0')
    while not done(s) and k<60: t.ev('walk.W.cover=.2'); t.step(20,.05); k+=1
    print('Sundial hour %.2f'%s['hour'],before,done(s),'after sitting',k,'s, day=',round(t.ev("walk.day"),3),txt())
    # does the needle's shadow really fall on that slab? compare directions
    sl=[p for p in s['parts'] if p['n']=='slab'][0]['p']; su=t.ev("walk.U.uSun.value.toArray()"); print('   shadow angle',round(math.atan2(-su[2],-su[0]),2),'slab angle',round(math.atan2(sl[2],sl[0]),2))
    for right in (True,False):
        s=find('Riddle',n+(0 if right else 2)); r=s['riddle']; k=r['way'] if right else (r['way']+1)%3; f=r['ry']; o=(k-1)*6.4; P=lambda d:(s['x']+o*math.cos(f)+d*math.sin(f), s['z']-o*math.sin(f)+d*math.cos(f)); goto(*P(3)); t.ev("(()=>{const m=walk.me;m.yaw=%f;dispatchEvent(new KeyboardEvent('keydown',{code:'KeyW'}))})()"%f); t.step(45,.03); t.ev("dispatchEvent(new KeyboardEvent('keyup',{code:'KeyW'}))"); m=t.ev("walk.me"); print('Riddle',[h['d'] for h in s['hots']],'arch',k,'solved',done(s),'moved',round(math.hypot(m['x']-s['x'],m['z']-s['z'])),txt()); t.g.wait_for_timeout(2500)
    s=find('Doors',n); d=s['doors'][0]; f=d['ry']; goto(s['x']+d['p'][0]+3*math.sin(f),s['z']+d['p'][1]+3*math.cos(f),f); t.ev("dispatchEvent(new KeyboardEvent('keydown',{code:'KeyW'}))"); t.step(40,.03); t.ev("dispatchEvent(new KeyboardEvent('keyup',{code:'KeyW'}))"); t.g.wait_for_timeout(3000); m=t.ev("walk.me"); print('Doors to',d['name'],'-> now in',t.ev("walk.mood.name"),round(math.hypot(m['x']-d['x'],m['z']-d['z'])),'m from target')
s=find('Figure'); f=s['figure']; e=f['eye']; l=f['look']; goto(s['x']+e[0],s['z']+e[2],math.atan2(-l[0],-l[2])); t.ev("walk.me.pitch=%f"%math.atan2(l[1],math.hypot(l[0],l[2]))); t.step(40,.03); print('Figure',done(s),txt())
s=find('Doors'); h=t.ev("Gen.kind(0,-1)"); s=t.g.evaluate("async()=>(await Gen.ask('site',0,-1)).json"); goto(s['x'],s['z']+5); h=[h for h in s['hots'] if h['act']=='errand'][0]; print('Errand',press(s['x']+h['p'][0],s['y']+h['p'][1],s['z']+h['p'][2]),t.ev("walk.job.ask")); j=t.ev("walk.job"); q=t.g.evaluate("async([i,j])=>{const s=(await Gen.ask('site',i,j)).json;return [s.x,s.z,s.r]}",[j['i'],j['j']]); goto(q[0]+q[2]+2,q[1]); t.step(80,.04); t.g.wait_for_timeout(300); t.step(10); p=t.ev("walk.person&&[walk.person.x,walk.person.y+1.3,walk.person.z]"); print('  person',bool(p),press(*p)); t.g.wait_for_timeout(200); t.step(10); print('  ',txt())
print('tick ms',t.g.evaluate("async()=>{dispatchEvent(new KeyboardEvent('keydown',{code:'KeyW'}));dispatchEvent(new KeyboardEvent('keydown',{code:'ShiftLeft'}));const a=[];for(let i=0;i<1200;i++){const q=performance.now();walk.tick(.016);a.push(performance.now()-q);if(i%2==0)await new Promise(r=>setTimeout(r,2))}a.sort((x,y)=>x-y);return {median:a[600].toFixed(2),p95:a[1140].toFixed(2),p99:a[1188].toFixed(1),max:a[1199].toFixed(1),beasts:walk.beasts.length}}"))
print([e[:300] for e in t.err if 'GPU stall' not in e][2:8])
