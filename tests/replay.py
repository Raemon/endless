"""Goes back to a moment that somebody copied from the corner of the pane, and takes a picture of it, still paused; then does what it is told, and takes another.

  python3 replay.py moment.txt out.png ['walk.press.jump=true;for(let i=0;i<60;i++)walk.tick(1/60)']        `-` reads the moment from what is piped in

Keys that were down stay down until the script lets go: `release()`."""
from browser import *
import json

def read(text): return json.loads(text[text.index('{'):text.rindex('}')+1])

def warn(m):
    made=m['commit']
    if not made: print('CAREFUL: it does not say which version it is from'); return
    same=subprocess.run(['git','diff','--quiet',made,'--','site','gen','climber'],cwd=ROOT,capture_output=True).returncode==0
    print('from version',made,'' if same else 'CAREFUL: this is another, or not known here; the land or the rules may differ')

def begin(m,init='',of=T,**more):
    """A page that stands in the moment exactly as it was written down. Nothing in it moves until it is stepped."""
    seed,_,laws=m['world'][1:].partition('.'); w,h=m['screen'][:2]
    t=of(int(seed),w,h,touch=m['screen'][3],laws=laws and '.'+laws,init=init+'window.goBackTo=%s;'%json.dumps(m),**more)
    t.run('await walk.relive(goBackTo)'); return t

def settle(t):
    """Waits for all that is in view, with time standing still; then takes hold of what was held."""
    t.run("""face(null);walk.tick(1e-6);face('pane');for(let i=0,q=0;i<900&&q<12;i++){walk.tick(0);await H.wait(25);q=isLoading()||Rocks.left()?0:q+1}
     face(null);walk.tick(1e-6);for(const k of goBackTo.held.keys??[])key[k]=true;Object.assign(stick,goBackTo.held.stick)""")

if __name__=='__main__':
    m=read(sys.stdin.read() if sys.argv[1]=='-' else open(sys.argv[1]).read()); out=sys.argv[2]; warn(m); t=begin(m); settle(t)
    def say(): print(t.ev("(({x,y,z,yaw,pitch})=>({x,y,z,yaw,pitch,mode:walk.limb.mode,hands:walk.limb.hands.map(h=>h.state),looksAt:document.getElementById('label').innerText}))(walk.me)"))
    say(); t.shot(out)
    if len(sys.argv)>3: t.run(sys.argv[3]); say(); t.shot(out.replace('.png','-after.png'))
    t.end()
