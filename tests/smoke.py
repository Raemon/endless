"""Starts the page and walks for a few seconds: enough to catch a page that would not load, or a shader that would not compile."""
from browser import *
t=T(7,480,300); t.go(); t.ev("dispatchEvent(new KeyboardEvent('keydown',{code:'KeyW'}))"); t.step(60,.03); moved=t.ev("Math.hypot(walk.me.vx,walk.me.vz)>.5")
t.ev("walk.me.yaw=2.2"); t.step(60,.03); t.shot('smoke.png') # away from the tower's wall
drawn=len(Image.open('smoke.png').convert('RGB').getcolors(1<<24))
print('moving',moved,'colours',drawn,t.errors()[:5]); assert not t.errors() and drawn>2000
