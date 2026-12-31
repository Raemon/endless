"""Measures how long the main thread is kept busy, frame by frame, in real time: through a town, across country, and arriving somewhere new.

  python3 frames.py [seed] [part ...] [--json file] [--profile] [--laws .r80.c90]        parts: town country travel (these, unless named); and in a world to climb, with --laws .u1: mountain cave

Pictures are not painted: every WebGL draw is counted and dropped, because painting them here in software would swamp the rest. So this says
nothing about the graphics card, but everything the page itself does is timed, uploads and shader compiles included as far as they hold it up.

  tick     game logic for one frame                 draw     handing the frame to the renderer
  between  work done outside both, in one stretch: what worker results set off, timers, garbage collection
  frame    all three together; anything over 16.7 ms is a dropped frame, wherever it happened

Everything random is seeded and frames come 60 to the second, but workers finish when they finish, so two runs differ a little. Compare medians of runs."""
import json
from browser import *
args=sys.argv[1:]; prof='--profile' in args; out=args[args.index('--json')+1] if '--json' in args else None
laws=args[args.index('--laws')+1] if '--laws' in args else ''; args=[a for a in args if a not in ('--laws',laws) and a!='--profile' and a!='--json' and a!=out]; seed=int(args[0]) if args and args[0].isdigit() else 7
parts=[a for a in args if not a.isdigit()] or ['town','country','travel']
INIT=SEEDED+"""window.gl={calls:0,on:true};for(const k of ['drawElements','drawArrays','drawElementsInstanced','drawArraysInstanced','blitFramebuffer','generateMipmap','clear']){const f=WebGL2RenderingContext.prototype[k];WebGL2RenderingContext.prototype[k]=function(){gl.calls++;if(!gl.on)return f.apply(this,arguments)}}"""
t=T(seed,480,300,laws=laws,init=INIT); t.go()
t.ev("""window.bench=(()=>{
 const names=['stride','settle','lampLight','rebase','stream','patch','siteStream','gatherTrunks','readMood','light_','weather','animals','stones','errands','birds','grips','places','look','save'],inside={};let depth={};
 for(const n of names){const f=window[n];if(typeof f!=='function')continue;inside[n]={sum:0,max:0};window[n]=function(...a){const t0=performance.now(),r=f.apply(this,a),d=performance.now()-t0,q=inside[n];q.sum+=d;q.max=Math.max(q.max,d);return r}}
 // Between frames: a third of a millisecond at a time, let anything waiting have the thread, and note how long it kept it. Written to make next to no garbage of its own.
 const ch=new MessageChannel(),gap={end:0,last:0,busy:0,big:0,all:[],done:null};
 ch.port1.onmessage=()=>{const d=performance.now()-gap.last;if(d>.4){gap.busy+=d;gap.big=Math.max(gap.big,d);gap.all.push(d)}if(performance.now()>=gap.end){gap.done();return}while(performance.now()-gap.last<d+.33);gap.last=performance.now();ch.port2.postMessage(0)};
 const until=t=>new Promise(r=>{gap.end=t;gap.busy=gap.big=0;gap.done=r;gap.last=performance.now();ch.port2.postMessage(0)});
 const stat=a=>{const b=[...a].sort((x,y)=>x-y),q=p=>+(b[Math.min(b.length-1,Math.floor(p*b.length))]||0).toFixed(2);return {median:q(.5),p95:q(.95),p99:q(.99),worst:q(1),mean:+(a.reduce((x,y)=>x+y,0)/(a.length||1)).toFixed(2)}};
 return {async run(secs,each){
  for(const q of Object.values(inside))q.sum=q.max=0;gap.all.length=0;const ticks=[],draws=[],betweens=gap.all,frames=[],bad=[],calls=[],heap=performance.memory?.usedJSHeapSize;let n=0,next=performance.now();const t0=next;
  while(performance.now()-t0<secs*1000){each(n++,(performance.now()-t0)/1000);const a=performance.now();walk.tick(1/60);const b=performance.now();gl.calls=0;walk.draw();const c=performance.now();ticks.push(b-a);draws.push(c-b);calls.push(gl.calls);let busy=c-a,big=0;next=Math.max(next+1000/60,c);
   await until(next);busy+=gap.busy;big=gap.big;frames.push(busy);if(busy>16.7)bad.push([+((a-t0)/1000).toFixed(1),+(b-a).toFixed(1),+(c-b).toFixed(1),+big.toFixed(1)])}
  const f=o=>Object.fromEntries(Object.entries(o).sort((a,b)=>b[1].max-a[1].max).slice(0,9).map(([k,q])=>[k,[+(q.sum/n).toFixed(3),+q.max.toFixed(1)]]));
  return {n,tick:stat(ticks),draw:stat(draws),between:stat(betweens),frame:stat(frames),dropped:frames.filter(x=>x>16.7).length,over33:frames.filter(x=>x>33.3).length,lost:+frames.reduce((s,x)=>s+Math.max(0,x-16.7),0).toFixed(0),calls:stat(calls).median,worst:bad.sort((x,y)=>Math.max(...y.slice(1))-Math.max(...x.slice(1))).slice(0,8),inside:f(inside),far:[Math.round(walk.me.x),Math.round(walk.me.z)]}},
 /** Heads for one point after another, and is put past whatever cannot be walked round. */
 along(way,loop){let i=0,seen=0,wx=1e9,wz=1e9;const m=walk.me;return (n,s)=>{let [x,z]=way[i];if(Math.hypot(x-m.x,z-m.z)<3){i=loop?(i+1)%way.length:Math.min(i+1,way.length-1);[x,z]=way[i]}m.yaw=Math.atan2(m.x-x,m.z-z);m.pitch=-.05;
   if(n-seen>=60){const d=Math.hypot(x-m.x,z-m.z);if(Math.hypot(m.x-wx,m.z-wz)<2){const k=Math.min(1,14/d),nx=m.x+(x-m.x)*k,nz=m.z+(z-m.z)*k;const y=surf(nx,nz),t=walk.ground.raycast(nx,y+40,nz,0,-40,0);walk.place(nx,y+40-40*Math.min(t,1)+.3,nz)}wx=m.x;wz=m.z;seen=n}}}}})();
 walk.limb.die=()=>{};walk.day=.12""")
def settle(): # everything about here is loaded and has been drawn once, as it would be by the time anyone has walked in
    t.load(25); t.run("walk.rehearse();for(let i=0;i<60;i++){walk.tick(1/60);walk.draw();await new Promise(r=>setTimeout(r,8))}")
res={}
if prof: cdp=t.c.new_cdp_session(t.g); cdp.send('Profiler.enable'); cdp.send('Profiler.setSamplingInterval',{'interval':250})
def measure(name,secs,setup):
    if prof: cdp.send('Profiler.start')
    r=t.run(setup+";const r=await bench.run(%s,each);H.key('KeyW',0);H.key('ShiftLeft',0);return r"%secs); res[name]=r
    print('%-8s %d frames, %d dropped, %d over 33 ms, %d ms lost past 16.7; %d draw calls; ended at %s'%(name,r['n'],r['dropped'],r['over33'],r['lost'],r['calls'],r['far']))
    for k in ('tick','draw','between','frame'): print('   %-8s'%k,'  '.join('%s %6.2f'%(a,b) for a,b in r[k].items()))
    print('    worst frames [at s, tick, draw, longest between]:',r['worst'][:6]); print('    parts of a tick [mean, worst]:',r['inside'],flush=True)
    if prof:
        p=cdp.send('Profiler.stop')['profile']; N={n['id']:n for n in p['nodes']}; up={c:n['id'] for n in p['nodes'] for c in n.get('children',[])}; own={}; under={}; stretch=[]; now={}; idle=0
        name=lambda i:'%s %s:%d:%d'%(N[i]['callFrame']['functionName'],N[i]['callFrame']['url'].split('/')[-1][:14],N[i]['callFrame']['lineNumber']+1,N[i]['callFrame']['columnNumber'])
        for i,d in zip(p['samples'],p['timeDeltas']):
            stack=[]; k=i
            while k in up: stack.append(name(k)); k=up[k]
            d/=1000; own[stack[0]]=own.get(stack[0],0)+d
            if stack[0][0]=='(' and 'garbage' not in stack[0]: idle+=d; continue
            for q in set(stack): under[q]=under.get(q,0)+d
            if any(q.startswith(('tick ','draw ','run ')) or 'onmessage :' in q for q in stack[-1:]+[q for q in stack if q.startswith(('tick ','draw '))]) or idle>1.5:
                if sum(now.values())>4: stretch.append(now)
                now={}; idle=0
                if any(q.startswith(('tick ','draw ','run ')) for q in stack): continue
            idle=0; k=' < '.join(q.split(' ')[0]+(' '+q.split(':')[-1] if 'three' in q else '') for q in stack[:1]+stack[-2:]); now[k]=now.get(k,0)+d
        print('    own time'); [print('      %7.0f ms %s'%(v,k)) for v,k in sorted(((v,k) for k,v in own.items()),reverse=True)[:22]]
        print('    with what they call'); [print('      %7.0f ms %s'%(v,k)) for v,k in sorted(((v,k) for k,v in under.items() if 'three' not in k),reverse=True)[:45]]
        print('    longest stretches between frames'); [print('      %7.0f ms '%sum(q.values()),', '.join('%s %.0f'%x for x in sorted(q.items(),key=lambda x:-x[1])[:5])) for q in sorted(stretch,key=lambda q:-sum(q.values()))[:14]]
if 'town' in parts:
    t.run("const s=window.home=await H.town();await walk.travel(s.x,s.z+s.r*.8)"); settle()
    measure('town',25,"const s=home,R=s.r,each=bench.along([[0,0],[.7,.1],[.7,.7],[0,.4],[-.7,.7],[-.6,-.2],[0,-.7],[.6,-.6]].map(([a,b])=>[s.x+a*R,s.z+b*R]),true);H.key('KeyW',1)")
if 'country' in parts:
    t.run("const s=window.home=await H.town();await walk.travel(s.x,s.z+s.r*1.5)"); settle()
    measure('country',50,"walk.bag.items=[2];const m=walk.me,each=bench.along([[m.x+2000,m.z+900]]);H.key('KeyW',1);H.key('ShiftLeft',1)")
if 'travel' in parts:
    settle(); measure('travel',12,"const m=walk.me;let went=false;const each=n=>{if(n===30&&!went){went=true;walk.travel(m.x+4100,m.z-3300)}}")
if 'mountain' in parts: # up from the shore toward the summit at a run, past whatever is in the way
    settle(); measure('mountain',40,"const m=walk.me,s=.55,each=bench.along([[m.x*(1-s),m.z*(1-s)]]);H.key('KeyW',1);H.key('ShiftLeft',1)")
if 'cave' in parts: # through every room of the nearest cave, a room every second or so, which is faster than anybody goes
    t.run("const m=walk.me;window.cave=(await Gen.ask('caves',m.x-600,m.z-600,1200)).filter(c=>c.rooms.length>4)[0];await walk.travel(cave.x,cave.z)"); settle()
    measure('cave',20,"let at=-1;window.dropped=0;const each=(n,s)=>{const k=Math.min(cave.rooms.length-1,Math.floor(s/1.4)),[x,y,z]=cave.rooms[k];if(k!==at){at=k;walk.place(x,y+.15,z)}else if(walk.me.y<y-9){window.dropped++;walk.place(x,y+.15,z)}walk.me.yaw=n*.03}")
    print('    fell through the floor %d times'%t.ev('dropped')); assert t.ev('dropped')==0
if out: json.dump(res,open(out,'w'),indent=1)
t.end()
