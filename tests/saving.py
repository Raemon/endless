"""Leaves and comes back: the same world, place, belongings and opened things. Then rolls a different world and goes there."""
from browser import *
t=T(7,320,200,laws='.r80'); t.go(); t.step(20,.02)
t.g.evaluate("async()=>{walk.bag.worn.waist=1;walk.take({act:'take',d:3,temp:{o:new THREE.Object3D()}});walk.place(walk.me.x+12,walk.me.y,walk.me.z+12);for(let i=0;i<130;i++)walk.tick(.05)}")
was=t.ev("[walk.me.x,walk.me.z].map(v=>v.toFixed(0)).join()"); READY="document.getElementById('go')&&!document.getElementById('go').disabled&&window.walk"
def again(): t.g.wait_for_function(READY,timeout=90000,polling=200); t.g.wait_for_timeout(300)
t.g.reload(); again(); print('came back:',was==t.ev("[walk.me.x,walk.me.z].map(v=>v.toFixed(0)).join()"),t.ev("walk.bag.items.join()+' '+walk.bag.worn.waist"),t.ev("document.getElementById('go').textContent"),t.ev("document.getElementById('wname').textContent"),t.ev("location.hash"))
t.ev("document.getElementById('new').click()"); t.g.wait_for_timeout(500); name=t.ev("document.getElementById('wname').textContent"); t.ev("(()=>{const e=document.getElementById('law7');e.value=95;e.dispatchEvent(new Event('input'))})()"); t.g.wait_for_timeout(500)
print('rolled:',name,'|',t.ev("document.getElementById('wsay').textContent"),'|',t.ev("document.getElementById('go').textContent"))
with t.g.expect_navigation(): t.ev("document.getElementById('go').click()")
again(); print('went there:',t.ev("document.getElementById('wname').textContent")==name,t.ev("location.hash"),'carrying',t.ev("walk.bag.items.length")); print([e for e in t.err if 'GL Driver' not in e and 'deprecated' not in e and 'ERR_FAILED' not in e][:5])
