"""Opens the page as somebody would: a picture of the world is there at once, and what is near in it is made ready while nobody waits; no world is begun until it is asked for; it is the one last gone to unless the address says otherwise; the mist hides whatever has not come; and another world is gone to straight away."""
from browser import *
class Opened(T):
    def begin(s): s.g.wait_for_function("!document.getElementById('go').disabled",timeout=30000,polling=50)
t=Opened(7,240,150,init=UNPAINTED+"window.isUnprepared=false;")
nothing="world===null&&nodes.size===0&&!walk.playing"; outlook="document.querySelector('#outlook .on')?.id"; made="Ahead.state.held===toHash(draft)&&Ahead.state.hasCommon&&!Ahead.state.isRunning"
def ready(): t.g.wait_for_function(made,timeout=60000,polling=50)
button="document.getElementById('go').textContent"; name="document.getElementById('wname').textContent"; click="document.getElementById('go').click()"
def opened(at=''): t.g.goto('about:blank'); t.g.goto('http://w.test/'+at); t.begin(); t.g.wait_for_function(name+".trim().length>1")
def let_in(): t.g.wait_for_function("window.walk?.playing",timeout=60000,polling=50)

assert t.ev(outlook)=='of-normal' and t.ev(button)=='Start'; t.g.wait_for_function("document.getElementById('of-normal').naturalWidth>0",timeout=5000); ready(); assert t.ev(nothing) and t.ev("Ahead.state.kept")==4; print('open, with a picture; three places and the close-ups put away, and no world begun')
t.ev("window.T0=performance.now();"+click); assert t.ev("document.getElementById('title').classList.contains('off')&&document.getElementById('fade').style.opacity!=='1'&&!!document.querySelector('#outlook .on')"); let_in(); print('let in after',t.ev("Math.round(performance.now()-T0)"),'ms'); wanted,had=t.ev("[SHOWN.normal.keys.length,Gen.served]"); print('of',wanted,'things known to be near,',had,'were ready, close-ups among them'); assert had>wanted*.9+9 and t.ev("Math.hypot(me.x-SHOWN.normal.x,me.z-SHOWN.normal.z)<3&&!"+outlook.replace('?.id',''))

# the mist, as frames go by, and as somebody runs on into it
ahead=t.run("""key.KeyW=key.ShiftLeft=true;let worst=-Infinity,seen=[],n=0;while(Mist.isUp&&n++<4000){walk.tick(1/30);const least=Math.min(landMissing(),Rocks.missing(),sitesMissing());if(Mist.isUp&&Mist.far>46&&n>1)worst=Math.max(worst,1-least/Mist.far);if(n%60===0)seen.push(Math.round(Mist.far));await H_wait(8)}release();return [worst,seen,Mist.isUp]""".replace('H_wait','(ms=>new Promise(r=>setTimeout(r,ms)))'))
print('saw as far as',ahead[1][:16],'; all had come but for, at most, the last',round(ahead[0]*100),'% of that, where the mist is thick'); assert not ahead[2] and ahead[1][0]<400 and ahead[0]<.27

t.load(20); t.run("for(let i=0;i<150;i++)walk.tick(.05);pause()"); first=t.ev("toHash(world)"); opened(); assert t.ev("toHash(draft)")==first and t.ev(button)=='Continue' and t.ev("location.hash")==''; assert t.ev(outlook)=='of-last'; print('without an address it is the last one, as they left it:',t.ev(name))
ready(); t.ev(click); let_in(); wanted,had=t.ev("[readKept(NEAR_LAST).keys.length,Gen.served]"); print('of',wanted,'things about where they were,',had,'were ready'); assert had>wanted*.8+9
opened()
t.ev("document.getElementById('new').click()"); t.g.wait_for_timeout(300); assert t.ev(button)=='Start' and t.ev(nothing) and t.ev(outlook)=='of-normal'; t.ev(click); let_in(); second=t.ev("toHash(world)"); assert second!=first and t.ev("location.hash")=='#'+second; print('another, at once, for nothing had been made')
opened(); assert t.ev("toHash(draft)")==second; print('and that is the last one now, though nothing was done there')
opened('#'+first); assert t.ev("toHash(draft)")==first and t.ev(button)=='Continue'; print('but an address is heeded')

t.ev(click); let_in(); t.ev("pause();document.getElementById('leave').click()"); assert t.ev(button)=='Continue' and not t.ev(outlook); t.ev("document.getElementById('mountain').click()"); t.g.wait_for_timeout(300); assert t.ev(button)=='Start' and t.ev(outlook)=='of-mountain'
with t.g.expect_navigation(): t.ev(click)
let_in(); assert t.ev("toHash(world)")==first+'.u1' and t.ev("world.mode==='mountain'"); print('from one world to another with one click')
t.end()
