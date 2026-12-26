"""Leaves and comes back: the same world, place, belongings and opened things. Then rolls a different world and goes there."""
from browser import *
t=T(7,320,200,laws='.r80'); t.go(); t.step(20,.02)
t.g.evaluate("async()=>{walk.bag.worn.waist=1;walk.take({act:'take',d:3,temp:{o:new THREE.Object3D()}});walk.place(walk.me.x+12,walk.me.y,walk.me.z+12);for(let i=0;i<130;i++)walk.tick(.05)}")
was=t.ev("[walk.me.x,walk.me.z]"); READY="document.getElementById('go')&&!document.getElementById('go').disabled&&window.walk"
def again(): t.g.wait_for_function(READY,timeout=90000,polling=200); t.g.wait_for_timeout(300)
t.g.reload(); again(); at=t.ev("[walk.me.x,walk.me.z]"); assert math.dist(was,at)<5 and t.ev("walk.bag.items.join()+' '+walk.bag.worn.waist")=='3 1'; print('came back:',t.ev("document.getElementById('go').textContent"),t.ev("document.getElementById('wname').textContent"),t.ev("location.hash"))
t.ev("document.getElementById('new').click()"); t.g.wait_for_timeout(500); name=t.ev("document.getElementById('wname').textContent"); t.ev("(()=>{const e=document.getElementById('law7');e.value=95;e.dispatchEvent(new Event('input'))})()"); t.g.wait_for_timeout(500)
print('rolled:',name,'|',t.ev("document.getElementById('wsay').textContent"),'|',t.ev("document.getElementById('go').textContent"))
with t.g.expect_navigation(): t.ev("document.getElementById('go').click()")
again(); print('went there:',t.ev("document.getElementById('wname').textContent")==name,t.ev("location.hash"),'carrying',t.ev("walk.bag.items.length"))

t.ev("location.hash='w7.r80'"); t.g.reload()
again(); print('and the first world is still there:',t.ev("walk.bag.items.join()"),t.ev("document.getElementById('go').textContent")); assert t.ev("walk.bag.items.join()")=='3'; assert not t.errors(),t.errors()[:5]
