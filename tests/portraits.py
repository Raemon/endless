"""Takes the picture that each kind of world is shown by on the title page, and writes down what has to be made of the land about it: site/shown-*.webp and site/shown.js.

  python3 portraits.py [normal] [mountain] [horror]       those named, or all

Run it after a change to how things look, or to what stands or grows near those spots. To show another place, change SPOTS. What is out of date in shown.js does no harm, but that much is not ready before it is asked for."""
from browser import *
import json
SPOTS={ # the world; where one stands in it, which way one looks; and the time of day
 'normal':dict(world='w7',x=-285.7,z=-420.7,yaw=1.4,pitch=.04,day=.12),
 'mountain':dict(world='w7.u1',x=1259.1,z=739.1,yaw=1.04,pitch=.27,day=.14),
 'horror':dict(world='w12345.n1',x=-843.1,z=316.6,yaw=.225,pitch=.15,day=.03)}
FILE=os.path.join(SITE,'shown.js'); HEAD="""// Where each kind of world is shown from, and started in by whoever has not been anywhere yet. Written by tests/portraits.py, which also takes the pictures, shown-*.webp.
const SHOWN = """
class Sitter(T):
    def begin(s):
        s.g.wait_for_function("window.walk&&!document.getElementById('go').disabled",timeout=60000); s.ev(HELP)
        s.g.evaluate("async([k,o])=>{for(const q in SHOWN)delete SHOWN[q];SHOWN[k]=o;await loadWorld();await together;await H.clear()}",[s.kind,SPOTS[s.kind]])
def sit(kind):
    seed,_,laws=SPOTS[kind]['world'][1:].partition('.'); Sitter.kind=kind
    t=Sitter(int(seed),1280,720,laws=laws and '.'+laws,init=SEEDED); t.load(60)
    place=t.ev("placeNow()"); t.ev("for(const e of ['title','hud','outlook'])document.getElementById(e).style.display='none';const d=day;for(let i=0;i<12;i++)walk.tick(.05);day=d;walk.tick(.0001);walk.draw();walk.draw()")
    t.g.screenshot(path='portrait-%s.png'%kind,timeout=120000); Image.open('portrait-%s.png'%kind).convert('RGB').save(os.path.join(SITE,'shown-%s.webp'%kind),quality=72,method=6); os.remove('portrait-%s.png'%kind)
    print(kind,len(place['keys']),'things near',t.errors()[:3]); t.end(); return {**SPOTS[kind],'tells':place['tells'],'keys':place['keys']}
if __name__=='__main__':
    kinds=sys.argv[1:] or list(SPOTS); was=json.loads(open(FILE).read().split(HEAD)[1].rstrip().rstrip(';')) if HEAD in open(FILE).read() else {}
    for k in kinds: was[k]=sit(k)
    open(FILE,'w').write(HEAD+json.dumps({k:was[k] for k in SPOTS if k in was},separators=(',',':'))+';\n')
