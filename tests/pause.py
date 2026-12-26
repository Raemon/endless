"""Pauses and resumes, turns every setting down and up, reloads, and listens for words where there should be none."""
from browser import *
PAINT="window.paint=true;for(const k of ['drawElements','drawArrays','drawElementsInstanced','drawArraysInstanced']){const f=WebGL2RenderingContext.prototype[k];WebGL2RenderingContext.prototype[k]=function(){if(paint)return f.apply(this,arguments)}}" # painting in software is slow, and most frames here need none
# headless Chrome never gives the mouse away, so a stand-in does, and refuses as often as `noes` says
LOCK=";window.noes=0;let on=null;const tell=e=>setTimeout(()=>document.dispatchEvent(new Event(e)));HTMLElement.prototype.requestPointerLock=function(){if(noes-->0)return Promise.reject(new Error('too soon'));on=this;tell('pointerlockchange');return Promise.resolve()};Document.prototype.exitPointerLock=()=>{on=null;tell('pointerlockchange')};Object.defineProperty(Document.prototype,'pointerLockElement',{get:()=>on})"
t=T(7,240,150,init=PAINT+LOCK); t.go(); t.ev("walk.choosePreset('Low');paint=false"); t.step(20,.02); t.g.wait_for_timeout(400)
t.ev("""window.N=performance.now();window.frames_=async(n,ms=16)=>{for(let i=0;i<n;i++){walk.frame(N+=ms);if(i%5===0)await new Promise(r=>setTimeout(r,3))}};window.tapKey=c=>dispatchEvent(new KeyboardEvent('keydown',{code:c}));
window.state=()=>JSON.stringify([walk.time,walk.day,walk.me.x,walk.me.y,walk.me.z,walk.U.uTime.value,walk.beasts.map(b=>[b.x,b.z])]);
window.nudge=(k,v)=>{const e=document.getElementById('k-'+k);e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}))};
window.onCard=()=>{const {textures,geometries}=walk.R.info.memory;return [textures,geometries]}""")
up="[walk.paused,walk.playing,!document.getElementById('pane').classList.contains('off'),document.getElementById('hud').classList.contains('on')].join()"
# what is said while playing, noted at every change
t.ev("""window.said=new Set();new MutationObserver(()=>{for(const e of document.querySelectorAll('#hud *:not(button)'))for(const c of e.childNodes)if(c.nodeType===3&&c.data.trim()&&!c.parentElement.closest('button'))said.add(c.data)}).observe(document.getElementById('hud'),{childList:true,subtree:true,characterData:true})""")
ev=lambda j: t.g.evaluate("async()=>{"+j+"}")

# the generator may say what piece of what each block is, in the high bits of its number
ev("const s=[...walk.sites.values()].find(s=>s.kind==='Beacon');s.pieces=['','beacon/tower/wall'];for(const b of s.blocks)for(let i=7;i<b.a.length;i+=12)b.a[i]=b.a[i]%2048+2048;await frames_(12)"); w=t.ev("document.getElementById('label').textContent"); print(w); assert 'wall · tower · beacon' in w
ev("tapKey('KeyW');await frames_(30)"); assert t.ev("Math.hypot(walk.me.vx,walk.me.vz)>.5")
t.ev("tapKey('Escape');tapKey('Escape')"); assert t.ev("walk.paused"),'the Escape that paused must not also resume'; was=t.ev("state()"); ev("await frames_(40)"); assert t.ev(up)=='true,false,true,false',t.ev(up); assert t.ev("state()")==was; print('paused: nothing moves'); t.g.wait_for_timeout(350)
ev("tapKey('Escape');await frames_(20)"); assert t.ev(up)=='false,true,false,true' and t.ev("state()")!=was; print('resumed: time goes on')
ev("dispatchEvent(new Event('blur'))"); assert t.ev("walk.paused"); t.ev("document.getElementById('resume').click()"); assert t.ev("walk.playing")
t.g.wait_for_timeout(100); assert t.ev("!!document.pointerLockElement"); t.ev("document.exitPointerLock()"); t.g.wait_for_timeout(60); assert t.ev("walk.paused"); print('losing the mouse pauses')
t.ev("noes=2;document.getElementById('resume').click();window.yaw0=walk.me.yaw;dispatchEvent(new MouseEvent('mousemove',{movementX:50}))"); assert t.ev("walk.playing&&!document.pointerLockElement&&walk.me.yaw!==yaw0"); t.g.wait_for_timeout(900); assert t.ev("!!document.pointerLockElement"); print('refused twice, then had the mouse again; the view turned meanwhile'); t.ev("tapKey('Escape')")

ends=t.ev("Object.entries(walk.KNOBS).map(([k,v])=>[k,v[1],v[2]])")
for k,lo,hi in ends:
    got=[]
    for v in (lo,hi):
        ev("nudge('%s',%s);paint=true;walk.frame(N+=16);paint=false;walk.frame(N+=16)"%(k,v)); got.append(t.ev("walk.Q['%s']"%k)); n=t.errors(); assert not n,(k,v,n[:3])
    assert got==[lo,hi],(k,got); ev("nudge('%s',%s)"%(k,min(hi,max(lo,1)))); print(k,lo,hi,end='; ',flush=True)
print(); assert t.ev("walk.Q.auto")==False
cycle="for(const p of ['Low','Ultra','Medium']){document.querySelector('[data-p='+p+']').click();await frames_(12);await new Promise(r=>setTimeout(r,300));await frames_(2)}"
sizes=[]
for i in range(3): ev(cycle); sizes.append(t.ev("onCard()")); assert t.ev("document.querySelector('[aria-pressed=true]')?.dataset.p")=='Medium'
print('textures and shapes held after each round of presets:',sizes); assert abs(sizes[2][0]-sizes[1][0])<=6

ev("document.querySelector('[data-p=Auto]').click();tapKey('Escape')"); t.g.wait_for_timeout(350); ev("if(!walk.playing)tapKey('Escape')"); a=t.ev("walk.Q.scale+walk.Q.grass+walk.Q.aa"); ev("await frames_(200,45)"); assert t.ev("walk.Q.auto&&walk.Q.rung>0") and t.ev("walk.Q.scale+walk.Q.grass+walk.Q.aa")<a; print('Auto gave way',t.ev("walk.Q.rung"),'steps when frames were slow')
ev("tapKey('Escape');nudge('grass',.7);nudge('fov',80);nudge('volume',.35)"); assert not t.ev("walk.Q.auto")
ev("document.getElementById('leave').click()"); assert t.ev("!document.getElementById('title').classList.contains('off')&&!walk.paused"); print('title page:',t.ev("document.getElementById('go').textContent"))
kept=t.ev("JSON.stringify(walk.Q)"); said=t.ev("[...said]"); t.g.reload(); t.g.wait_for_function("window.walk&&!document.getElementById('go').disabled",timeout=90000,polling=200); assert t.ev("JSON.stringify(walk.Q)")==kept,t.ev("JSON.stringify(walk.Q)")+kept; print('kept after reload:',kept)

print('said while playing:',said[:12]); assert said
for w in said: assert len(w)<70 and not any(c in w for c in '!?;,') and not w.rstrip().endswith('.') and max(len(p.split()) for p in w.split(' · '))<=5,w
assert t.ev("['text','act','place','job','far','lh','wsay'].every(i=>!document.getElementById(i))"); assert not t.errors(),t.errors()[:5]
