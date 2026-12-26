"""Drives the game in headless Chrome, stepping frames by hand so it works without a graphics card."""
import math
from PIL import Image
import sys,time,base64
from playwright.sync_api import sync_playwright
import os,subprocess
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SITE=os.path.join(ROOT,'site')
THREE=os.path.join(ROOT,'tests','.cache','package','build','three.min.js')
if not os.path.exists(THREE): # the page loads three.js from a CDN; tests use a local copy
    d=os.path.join(ROOT,'tests','.cache'); os.makedirs(d,exist_ok=True); subprocess.run('npm pack three@0.160.0 --silent && tar xzf three-0.160.0.tgz',shell=True,cwd=d,check=True)
class T:
    def __init__(s,seed=7,w=960,h=600,touch=False):
        s.p=sync_playwright().start(); s.b=s.p.chromium.launch(args=['--use-angle=swiftshader','--enable-webgl','--ignore-gpu-blocklist','--enable-unsafe-swiftshader'])
        s.c=s.b.new_context(viewport={'width':w,'height':h},has_touch=touch,is_mobile=touch); s.g=s.c.new_page(); s.err=[]
        s.g.on('console',lambda m:s.err.append(m.text[:1500]) if m.type in('error','warning') else None); s.g.on('pageerror',lambda e:s.err.append('PAGE '+str(e)+(e.stack or '')[:500]))
        def r(route):
            u=route.request.url
            if 'three.min.js' in u: route.fulfill(path=THREE,content_type='text/javascript')
            elif 'w.test' in u:
                f=u.split('w.test/')[1].split('#')[0] or 'index.html'
                try: route.fulfill(path=SITE+'/'+f)
                except Exception: route.fulfill(status=404)
            else: route.abort()
        s.g.route('**/*',r)
        s.g.add_init_script("window.requestAnimationFrame=()=>0;")
        s.g.goto('http://w.test/#w%d'%seed)
        try: s.g.wait_for_function("!document.getElementById('go').disabled",timeout=150000,polling=200)
        except Exception as e: print('NOT READY',s.err[:6]); raise
    def ev(s,j): return s.g.evaluate(j)
    def go(s): s.ev("document.getElementById('go').click()")
    def step(s,n=30,d=.04): s.ev("async([n,d])=>{for(let i=0;i<n;i++){walk.tick(d);if(i%5==0)await new Promise(r=>setTimeout(r,4))}}",[n,d]) if False else s.g.evaluate("async([n,d])=>{for(let i=0;i<n;i++){walk.tick(d);if(i%5==0)await new Promise(r=>setTimeout(r,4))}}",[n,d])
    def load(s,sec=20): # until the whole view has streamed in
        return s.g.evaluate("async(ms)=>{const t0=performance.now();let q=0;while(performance.now()-t0<ms){walk.tick(.004);walk.stream(true);await new Promise(r=>setTimeout(r,30));if(walk.want()===0&&[...walk.nodes.values()].every(n=>!n.busy)){if(++q>12)break}else q=0}walk.tick(.05);return Math.round(performance.now()-t0)}",sec*1000)
    def shot(s,name): 
        s.ev("walk.draw();walk.draw()"); s.g.screenshot(path=name,timeout=120000)

class S(T):
    ims=None
    def goto(s,x,z,yaw=0,day=.2,pitch=0,load=40):
        s.g.evaluate("async a=>{await walk.travel(a[0],a[1]);walk.day=a[3];Object.assign(walk.me,{x:a[0],z:a[1],yaw:a[2],pitch:a[4]});walk.me.y=Gen.height(a[0],a[1])+.2}",[x,z,yaw,day,pitch]); s.load(load); s.step(3,.02)
    def snap(s,name=None,up=0,pitch=None,yaw=None,w=960,h=560):
        s.ev("document.getElementById('place').textContent='';")
        s.g.evaluate("([up,p,y])=>{if(p!==null)walk.me.pitch=p;if(y!==null)walk.me.yaw=y;walk.tick(.001);const c=walk.cam;c.position.y+=up;c.updateMatrixWorld();walk.draw();walk.draw()}",[up,pitch,yaw]); f=name or 's.png'; s.g.screenshot(path=f,timeout=120000)
        if s.ims is None: s.ims=[]
        s.ims.append(Image.open(f).convert('RGB').resize((w,h)))
    def sheet(s,f,W=2):
        w,h=s.ims[0].size; n=len(s.ims); m=Image.new('RGB',(w*W,h*((n+W-1)//W)))
        for i,a in enumerate(s.ims): m.paste(a,(i%W*w,i//W*h))
        m.save(f); s.ims=[]
