"""How long loading keeps anybody waiting, and how late things come while they walk. Pictures are not painted, so this is the page and its workers, not the graphics card.

  python3 loading.py [seed] [--laws .u1] [--site directory] [--runs 3]

  start    from asking for the page to being able to set out, and what of that was which part; `again` is the second visit
  journey  how long a journey, and coming back from a fall, keep the picture covered
  run      over open country at a run: how long, after it was wanted, each thing took to come, and what share of the time anything near was missing"""
import json
import browser
from browser import *
def opt(name,no): return sys.argv[sys.argv.index(name)+1] if name in sys.argv else no
if '--site' in sys.argv: browser.SITE=os.path.abspath(opt('--site',''))
laws=opt('--laws',''); runs=int(opt('--runs','1')); seed=int(sys.argv[1]) if len(sys.argv)>1 and sys.argv[1].isdigit() else 7
STAMPS="""window.marks={};addEventListener('DOMContentLoaded',()=>{marks.scripts=performance.now();const go=document.getElementById('go');const say=()=>{const s=go.disabled?go.textContent.replace(/[0-9]+%/,''):'ready';marks[s]??=performance.now()};say();new MutationObserver(say).observe(go,{attributes:true,childList:true,characterData:true,subtree:true})});
new PerformanceObserver(l=>{for(const e of l.getEntries())(window.longs??=[]).push(Math.round(e.duration))}).observe({type:'longtask',buffered:true});"""
FRAMES="window.requestAnimationFrame=f=>setTimeout(()=>f(performance.now()),16);" # after browser.py has stopped them: the page's own, at sixty to the second
mid=lambda a:sorted(a)[len(a)//2]
def start():
    first=[]; again=[]
    for _ in range(runs):
        t=T(seed,480,300,laws=laws,init=SEEDED+UNPAINTED+STAMPS); first.append(t.ev('marks')); longs=t.ev('window.longs')
        t.ev("walk.tick(.01)"); time.sleep(1.5); t.g.reload(); t.g.wait_for_function("!document.getElementById('go').disabled",timeout=150000,polling=20); again.append(t.ev('marks')); t.b.close(); t.p.stop()
    show=lambda a:'  '.join('%s %.0f'%(k.strip() or '-',mid([m.get(k,0) for m in a])) for k in a[0])
    print('start   ',show(first),'  longest kept the page:',sorted(longs or [])[::-1][:4]); print('  again ',show(again),flush=True)
start()
t=T(seed,480,300,laws=laws,init=SEEDED+UNPAINTED); t.go(); t.ev("walk.limb.die=()=>{}"); t.load(30)
r=t.run("""const m=walk.me,o={far:[],back:[],clear:[]};for(let k=0;k<4;k++){const x=m.x,z=m.z,a=k*2.4;let t0=performance.now();await walk.travel(x+Math.cos(a)*2500,z+Math.sin(a)*2500);o.far.push(performance.now()-t0);
  while(typeof Veil!=='undefined'&&Veil.isDown&&performance.now()-t0<15000){walk.tick(1/60);await H.wait(16)}o.clear.push(performance.now()-t0);for(let i=0;i<40;i++){walk.tick(1/60);await H.wait(16)}t0=performance.now();await walk.travel(m.x+60,m.z+40,true);o.back.push(performance.now()-t0);for(let i=0;i<40;i++){walk.tick(1/60);await H.wait(16)}}return o""")
print('journey  far: median %.0f worst %.0f ms   back from a fall: median %.0f worst %.0f ms'%(mid(r['far']),max(r['far']),mid(r['back']),max(r['back'])),'  the last of the fog gone after: median %.0f worst %.0f ms'%(mid(r['clear']),max(r['clear'])),flush=True)
# The run. `watch` notes when a thing of the finest sort was first near enough to be wanted, and when it was there to be seen.
t.run("await walk.travel(0,0)" if not laws else ""); t.load(30)
r=t.run("""const m=walk.me,x0=m.x,z0=m.z,since=new Map(),took={ground:[],plants:[],rock:[],place:[]},gap={},t0=performance.now();let frames=0,next=t0,far=0;
 const note=(kind,k,there)=>{k=kind+k;const now=performance.now();if(there){const s=since.get(k);if(s!==0){took[kind].push(s===undefined?0:now-s);since.set(k,0)}}else{if(!since.has(k))since.set(k,now);if(since.get(k)!==0)miss.add(kind)}};let miss;
 const shown=n=>n?.g?.visible;
 while(performance.now()-t0<arg*1000){const s=(performance.now()-t0)/1000,x=x0+s*6.4,z=z0+s*2.6;walk.place(x,Math.max(groundH(x,z),waterH(x,z))+.1,z);walk.tick(1/60);frames++;miss=new Set();
  const near=.6*walk.Q.trees*192;for(let a=-4;a<=4;a++)for(let b=-4;b<=4;b++){const i=Math.floor(m.x/96)+a,j=Math.floor(m.z/96)+b;if(away(1,i>>1,j>>1)<near){const n=walk.nodes.get(nid(0,i,j));note('ground',i+':'+j,shown(n));if(shown(n)&&s>1)note('plants',i+':'+j,n.in.length===n.stands.length)}}
  for(const [k,q] of walk.rocks.tiles)if(q.l<2&&q.d<[34,115][q.l])note('rock',k,!q.busy);
  for(const [k,q] of walk.sites)if(Math.hypot(q.i*210-m.x,q.j*210-m.z)<480)note('place',k,!!q.grp);
  for(const k of miss)gap[k]=(gap[k]||0)+1;next=Math.max(next+16.7,performance.now());await H.wait(Math.max(0,next-performance.now()))}
 const o={frames,gap};for(const k in took){const a=took[k].sort((p,q)=>p-q);o[k]={n:a.length,late:a.filter(v=>v>50).length,median:Math.round(a[a.length>>1]||0),p90:Math.round(a[Math.floor(a.length*.9)]||0),worst:Math.round(a[a.length-1]||0)}}return o""",25)
for k in ('ground','plants','rock','place'): q=r[k]; print('run      %-7s %4d came, %4d late; ms late: median %5d  p90 %5d  worst %5d;  something missing %5.1f%% of the time'%(k,q['n'],q['late'],q['median'],q['p90'],q['worst'],100*r['gap'].get(k,0)/r['frames']))
print('frames',r['frames']); t.end()
