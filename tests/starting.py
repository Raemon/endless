"""Opens the page as somebody would: nothing is made until a world is asked for; it is the one last gone to unless the address says otherwise; the mist hides whatever has not come; and another world is gone to straight away."""
from browser import *
class Opened(T):
    def begin(s): s.g.wait_for_function("!document.getElementById('go').disabled",timeout=30000,polling=50)
t=Opened(7,240,150,init=UNPAINTED+"window.asked=[];for(const k of ['Worker'])window[k]=class extends window[k]{constructor(...a){super(...a);asked.push(k)}};")
button="document.getElementById('go').textContent"; name="document.getElementById('wname').textContent"; click="document.getElementById('go').click()"
def opened(at=''): t.g.goto('about:blank'); t.g.goto('http://w.test/'+at); t.begin(); t.g.wait_for_function(name+".trim().length>1")
def let_in(): t.g.wait_for_function("window.walk?.playing",timeout=60000,polling=50)

t.g.wait_for_timeout(1500); assert t.ev("asked.length===0&&world===null&&nodes.size===0&&!walk.playing") and t.ev(button)=='Start'; print('open, and nothing made')
t.ev("window.T0=performance.now();"+click); assert t.ev("document.getElementById('title').classList.contains('off')&&document.getElementById('fade').style.opacity==='1'"); let_in(); print('let in after',t.ev("Math.round(performance.now()-T0)"),'ms')

# the mist, as frames go by, and as somebody runs on into it
ahead=t.run("""key.KeyW=key.ShiftLeft=true;let worst=-Infinity,seen=[],n=0;while(Mist.isUp&&n++<4000){walk.tick(1/30);const least=Math.min(landMissing(),Rocks.missing(),sitesMissing());if(Mist.isUp&&Mist.far>46&&n>1)worst=Math.max(worst,Mist.far-least);if(n%60===0)seen.push(Math.round(Mist.far));await H_wait(8)}release();return [worst,seen,Mist.isUp]""".replace('H_wait','(ms=>new Promise(r=>setTimeout(r,ms)))'))
print('saw as far as',ahead[1][:16],'; at most',round(ahead[0]),'m further than all had come'); assert not ahead[2] and ahead[1][0]<400 and ahead[0]<30

t.run("for(let i=0;i<150;i++)walk.tick(.05)"); first=t.ev("toHash(world)"); opened(); assert t.ev("toHash(draft)")==first and t.ev(button)=='Continue' and t.ev("location.hash")==''; print('without an address it is the last one:',t.ev(name))
t.ev("document.getElementById('new').click()"); t.g.wait_for_timeout(300); assert t.ev(button)=='Start' and t.ev("asked.length===0"); t.ev(click); let_in(); second=t.ev("toHash(world)"); assert second!=first and t.ev("location.hash")=='#'+second; print('another, at once, for nothing had been made')
opened(); assert t.ev("toHash(draft)")==second; print('and that is the last one now, though nothing was done there')
opened('#'+first); assert t.ev("toHash(draft)")==first and t.ev(button)=='Continue'; print('but an address is heeded')

t.ev(click); let_in(); t.ev("pause();document.getElementById('leave').click()"); assert t.ev(button)=='Continue'; t.ev("document.getElementById('mountain').click()"); t.g.wait_for_timeout(300); assert t.ev(button)=='Start'
with t.g.expect_navigation(): t.ev(click)
let_in(); assert t.ev("toHash(world)")==first+'.u1' and t.ev("world.mode==='mountain'"); print('from one world to another with one click')
t.end()
