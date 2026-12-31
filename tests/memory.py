"""Holds what the page's process takes of the computer's memory under a limit, through a long run and journeys between steep places. `climb.py` does the same for a climb.

  python3 memory.py [preset]"""
from browser import *
MOST,LEFT=1000,150 # megabytes: ever, and more at the end than at the start
t=T(7,320,200,laws='.r80.c90',init=UNPAINTED); now=t.watch(); t.go(); t.ev("walk.limb.die=()=>{}"); cd=t.c.new_cdp_session(t.g)
if len(sys.argv)>1: t.ev("walk.choosePreset('%s')"%sys.argv[1])
def swept(): cd.send('HeapProfiler.enable'); cd.send('HeapProfiler.collectGarbage'); time.sleep(1); return now()
t.run("await walk.travel(-58,-339)"); t.load(20); start=swept(); print('at the start:',start,'MB',flush=True)
ran=t.run("""const x0=walk.me.x,z0=walk.me.z;for(let i=1;i<=3000;i++){const x=x0+.45*i,z=z0+.13*i;walk.place(x,surf(x,z)+.1,z);walk.tick(.05);if(i%20==0)await H.wait(4)}return Math.round(walk.me.x-x0)""")
print('ran',ran,'m; most so far',t.peak,'MB',flush=True)
for i in range(8):
    t.run("await walk.travel(...arg);for(let i=0;i<100;i++){walk.tick(.05);await H.wait(8)}",[900*math.cos(i*2.4),900*math.sin(i*2.4)])
t.run("await walk.travel(-58,-339)"); t.load(20); end=swept(); print('after 8 journeys and back:',end,'MB; most ever',t.peak,'MB')
assert ran>1000 and t.peak<MOST and end-start<LEFT; t.end()
