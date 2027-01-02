"""Drives the game in headless Chrome, stepping frames by hand so it works without a graphics card. What several tests need is here, for Python in `T` and `S` and for the page in `H`."""
import math,sys,time,base64,os,subprocess,threading
from PIL import Image
from playwright.sync_api import sync_playwright
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SITE=os.path.join(ROOT,'site')
# headless Chrome that is given the mouse makes ten thousand moves a second of its own, and keeps them all: gigabytes, when the page is busy. So the page never gets it, unless a test brings its own
UNLOCKED="HTMLElement.prototype.requestPointerLock=()=>{};"
# to be run before the page's own scripts: the same `random` every time; and pictures drawn only while `paint` is true, since painting in software is slow and most frames need none
SEEDED="""{let s=12345;Math.random=()=>{s=s+0x6D2B79F5|0;let t=Math.imul(s^s>>>15,1|s);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
"""
UNPAINTED="""window.paint=false;for(const k of ['drawElements','drawArrays','drawElementsInstanced','drawArraysInstanced']){const f=WebGL2RenderingContext.prototype[k];WebGL2RenderingContext.prototype[k]=function(){if(paint)return f.apply(this,arguments)}}
"""
HELP="""window.H={/** How far a spot is from the rock that is drawn, less than nothing inside it, up to `r`. */
 offRock:(v,r=.12)=>{let best=r,sign=1;const T=new THREE.Triangle(),near=new Vector3(),n=new Vector3();for(const {p,s,t,I} of Rocks.about(v.x,v.y,v.z,r))for(let i=0;i<I.length;i+=3){[T.a,T.b,T.c].forEach((q,k)=>q.set(p[I[i+k]]+t.x*s,p[I[i+k]+1],p[I[i+k]+2]+t.z*s));const d=T.closestPointToPoint(v,near).distanceTo(v);if(d<best-1e-5){best=d;sign=T.getNormal(n).dot(v.clone().sub(near))<0?-1:1}}return best*sign},
 /** What a bare climber is asked for in a frame: nothing, but for what is given. */ ask:(o={})=>({forward:0,right:0,run:false,jump:false,crouch:false,...o,pressed:{jump:false,crouch:false,letGo:false,hands:[false,false],...o.pressed}}),
 /** A wall that faces them on open ground, with a rail across it at each of these heights, and the spot it stands on, from which they are counted. */
 wall:(...rails)=>{const m=walk.me;let {x,z}=m;for(let k=0;k<400;k++){const px=m.x+k%20*4-40,pz=m.z+Math.floor(k/20)*4-40,q=Gen.now.spot(px,pz);if(q.slope<.12&&q.h>q.level+1&&walk.ground.query(px-3,q.h-1,pz-5,px+3,q.h+6,pz+6,[]).length===0){x=px;z=pz;break}}
  const y=groundH(x,z);walk.ground.addBoxes(new Float64Array([x-3,y-2,z-2,x+3,y+7,z-1,1,...rails.flatMap(up=>[x-2,y+up-.1,z-1,x+2,y+up,z-.86,1])]));return {x,y,z}},
 /** Waits until nothing is missing within a few hundred metres, and does away with the mist. */
 clear:async()=>{for(let i=0;i<1200&&landMissing()<400|Rocks.missing()<400|sitesMissing()<200;i++){walk.stream(true);patch();siting.now();siteStream();await H.wait(25)}survey();walk.settle(true);Mist.clear()},
 wait:ms=>new Promise(r=>setTimeout(r,ms)),key:(c,d)=>dispatchEvent(new KeyboardEvent(d?'keydown':'keyup',{code:c})),
 /** A block as the generator gives it: its middle, turn and half sizes, which way it turns, and how solid it is. And some of them sorted into squares, as the page has them. */
 block:([x,y,z,turn,w,h,d],axis=0,solid=1)=>{const {BLOCK:B,PACK:[AXIS,SOLID]}=SHARED,b=new Array(B.n).fill(0);b[0]=x;b[1]=y;b[2]=z;b[B.turn]=turn;b[B.wide]=w;b[B.high]=h;b[B.deep]=d;b[B.kind]=axis*AXIS+solid*SOLID;return b},
 build:blocks=>shaping(SHARED).squares(new Float32Array(blocks.flat()),24,[0,0,0]),
 /** Has these squares of blocks be all that is drawn, for a climber alone in a world of its own. */
 drawOnly:(ground,squares)=>{Masonry.squares=()=>squares;Masonry.parts=()=>[];Rocks.about=()=>[];Skin.forget();ground.skin=Skin},
 seen:new Map(),site:async(i,j)=>{const k=i+','+j;if(!H.seen.has(k))H.seen.set(k,(await Gen.ask('site',i,j)).json);return H.seen.get(k)},
 /** The nearest place to the middle of the world of a kind (any, if 0) that will do, passing over the first few. */
 find:async(kind,ok=()=>true,skip=0)=>{for(let r=0;r<40;r++)for(let i=-r;i<=r;i++)for(let j=-r;j<=r;j++){if(Math.max(Math.abs(i),Math.abs(j))!==r)continue;const k=Gen.now.kind(i,j);if(!k||kind&&k!==kind)continue;const s=await H.site(i,j);if(ok(s)&&!skip--)return s}},
 town:()=>H.find(SHARED.KIND.Town,s=>s.alive),
 /** Goes to a place, and waits until it stands. */
 go:async(s,dx=0,dz=0)=>{await walk.travel(s.x+dx,s.z+dz);if(Math.hypot(walk.me.x-s.x,walk.me.z-s.z)>60)walk.place(s.x+dx,Gen.now.height(s.x+dx,s.z+dz)+.1,s.z+dz);/* in a wood one arrives at its edge */let q;for(let n=0;n<400&&!(q=walk.sites.get(s.i+','+s.j))?.grp;n++){walk.tick(.01);await H.wait(20)}walk.settle(true);return q},
 /** Stands at a spot, and stays there until all the rock about it has come; and in a cave, until there is a floor to stand on. Hardly any time goes by: after eight seconds without one they would be taken away. */
 stay:async(x,y,z)=>{const once=async()=>{walk.place(x,y,z);walk.tick(.001);walk.stream(true);await H.wait(15)},inCave=y<Gen.now.height(x,z)-.5,isDrawn=()=>[...walk.rocks.tiles.values()].every(t=>t.d>9||!t.busy);for(let i=0,q=0;i<300&&q<6;i++){await once();q=walk.rocks.ready()?q+1:0}walk.settle(true);for(let i=0;i<2000&&inCave&&!(walk.rocks.ready()&&walk.rocks.isFirm(x,y,z)&&isDrawn());i++){await once();walk.settle(true)}},
 /** Stands so far from a thing, on one side of it, and looks at it. Gives what would be used. */
 face:(h,d,a)=>{const m=walk.me;walk.place(h.x+Math.sin(a)*d,h.y-1.15,h.z+Math.cos(a)*d);walk.settle(true);for(let i=0;i<8;i++)walk.tick(.02);m.yaw=Math.atan2(m.x-h.x,m.z-h.z);m.pitch=Math.atan2(h.y-(m.y+1.62),Math.hypot(m.x-h.x,m.z-h.z));for(let i=0;i<4;i++)walk.tick(.03);return walk.hot}}"""
class T:
    def __init__(s,seed=7,w=960,h=600,touch=False,laws='',init='',url=None,beside=None): # from the server at `url`, if given; in the same browser as `beside`
        s.p=beside.p if beside else sync_playwright().start(); s.b=beside.b if beside else s.p.chromium.launch(args=['--use-angle=swiftshader','--enable-webgl','--ignore-gpu-blocklist','--enable-unsafe-swiftshader'])
        s.c=s.b.new_context(viewport={'width':w,'height':h},has_touch=touch,is_mobile=touch); s.g=s.c.new_page(); s.err=[]
        s.g.on('console',lambda m:s.err.append(m.text[:1500]) if m.type in('error','warning') else None); s.g.on('pageerror',lambda e:s.err.append('PAGE '+str(e)+(e.stack or '')[:500]))
        def r(route):
            u=route.request.url
            if 'w.test' in u:
                f=u.split('w.test/')[1].split('#')[0] or 'index.html'
                try: route.fulfill(path=SITE+'/'+f)
                except Exception: route.fulfill(status=404)
            elif url and u.startswith(url): route.continue_()
            else: route.abort()
        s.g.route('**/*',r)
        s.g.add_init_script("window.requestAnimationFrame=()=>0;window.isUnprepared=true;"+UNLOCKED+init)
        s.g.goto((url or 'http://w.test/')+'#w%d%s'%(seed,laws))
        try: s.begin()
        except Exception as e: print('NOT READY',s.err[:6]); raise
    def begin(s): # makes the world, which the page does only when asked to, and stays on the title page; comes back once all about is there and the mist is gone, as do journeys from then on
        s.g.wait_for_function("window.walk&&!document.getElementById('go').disabled",timeout=60000,polling=100); s.ev(HELP)
        s.run("for(const k in SHOWN)delete SHOWN[k];await loadWorld();await together;await H.clear();walk.travel=async(...a)=>{await travel(...a);await H.clear()}")
    def weigh(s): # how many megabytes the page's process holds, workers and all
        pids=[str(p['id']) for p in s.b.new_browser_cdp_session().send('SystemInfo.getProcessInfo')['processInfo'] if p['type']=='renderer']
        return lambda:max([int(v) for v in subprocess.run(['ps','-o','rss=','-p',','.join(pids)],capture_output=True,text=True).stdout.split()] or [0])//1024
    def watch(s): # from now on, notes the most it ever holds, in `peak`
        s.peak=0; now=s.weigh()
        def go():
            while s.b.is_connected(): s.peak=max(s.peak,now()); time.sleep(.5)
        threading.Thread(target=go,daemon=True).start(); return now
    def ev(s,j): return s.g.evaluate(j)
    def run(s,j,a=None): return s.g.evaluate('async arg=>{'+j+'}',a) # what may wait; `arg` is what is given with it
    def end(s): e=s.errors(); s.b.close(); assert not e,e[:5]
    def errors(s): return [e for e in s.err if not any(w in e for w in ('GL Driver','deprecated','ERR_FAILED'))]
    def go(s): s.ev("document.getElementById('go').click()")
    def step(s,n=30,d=.04): s.g.evaluate("async([n,d])=>{for(let i=0;i<n;i++){walk.tick(d);if(i%5==0)await new Promise(r=>setTimeout(r,4))}}",[n,d])
    def load(s,sec=20): # until the whole view has streamed in
        return s.g.evaluate("async(ms)=>{const t0=performance.now();let q=0;while(performance.now()-t0<ms){walk.tick(.004);walk.stream(true);await new Promise(r=>setTimeout(r,30));if(walk.want()===0&&[...walk.nodes.values()].every(n=>!n.busy)){if(++q>12)break}else q=0}walk.tick(.05);return Math.round(performance.now()-t0)}",sec*1000)
    def shot(s,name): 
        s.ev("walk.draw();walk.draw()"); s.g.screenshot(path=name,timeout=120000)

class S(T):
    ims=None; frame='.shot%d.png'%os.getpid()
    def goto(s,x,z,yaw=0,day=.2,pitch=0,load=40,y=None):
        s.g.evaluate("async a=>{while(walk.away())await new Promise(r=>setTimeout(r,50));await walk.travel(a[0],a[1]);walk.day=a[3];walk.place(a[0],a[5]??Gen.now.height(a[0],a[1])+.2,a[1]);walk.me.yaw=a[2];walk.me.pitch=a[4]}",[x,z,yaw,day,pitch,y]); s.load(load); s.step(3,.02)
    def bare(s): s.ev("document.getElementById('hud').style.display='none'")
    def snap(s,up=0,pitch=None,yaw=None,w=960,h=560):
        s.g.evaluate("([up,p,y])=>{if(p!==null)walk.me.pitch=p;if(y!==null)walk.me.yaw=y;walk.tick(.001);walk.settle(true);const c=walk.cam;c.position.y+=up;c.updateMatrixWorld();walk.draw();walk.draw()}",[up,pitch,yaw]); s.take(w,h)
    def take(s,w,h): s.g.screenshot(path=s.frame,timeout=120000); s.ims=(s.ims or [])+[Image.open(s.frame).convert('RGB').resize((w,h))]; os.remove(s.frame)
    def sheet(s,f,W=2,keep=False): # all the pictures taken so far in one; `keep` them if there are more to come
        w,h=s.ims[0].size; n=len(s.ims); m=Image.new('RGB',(w*W,h*((n+W-1)//W)))
        for i,a in enumerate(s.ims): m.paste(a,(i%W*w,i//W*h))
        m.save(f); s.ims=s.ims if keep else []
