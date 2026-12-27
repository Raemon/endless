"""Two people walk in one world, through the real server: they see each other as they stand, and share what is opened, turned, laid down and taken, the time, and the animals. Then one leaves, and the server is lost and comes back.
Takes `people` or `world` to do only that half."""
import json,urllib.request
from browser import *
PART=(sys.argv[1:] or ['all'])[0]; PORT=8100+os.getpid()%800; URL='http://localhost:%d/'%PORT
def serve():
    p=subprocess.Popen(['node',os.path.join(ROOT,'server/index.js')],env={**os.environ,'PORT':str(PORT)},stdout=subprocess.PIPE)
    p.stdout.readline(); return p
class Two(T): # as T, but from the server, and with whoever `beside` is, in the same browser
    def __init__(s,at,beside=None):
        if beside: s.p,s.b=beside.p,beside.b
        else: s.p=sync_playwright().start(); s.b=s.p.chromium.launch(args=['--use-angle=swiftshader','--enable-webgl','--ignore-gpu-blocklist','--enable-unsafe-swiftshader'])
        s.c=s.b.new_context(viewport={'width':640,'height':400}); s.g=s.c.new_page(); s.err=[]
        s.g.on('console',lambda m:s.err.append(m.text[:800]) if m.type in('error','warning') else None); s.g.on('pageerror',lambda e:s.err.append('PAGE '+str(e)+(e.stack or '')[:500]))
        s.g.route('**/*',lambda r:r.continue_() if 'localhost' in r.request.url else r.abort())
        s.g.add_init_script("window.requestAnimationFrame=()=>0;"+UNLOCKED+UNPAINTED); s.g.goto(URL+'#'+at)
        try: s.g.wait_for_function("window.walk&&!document.getElementById('go').disabled",timeout=60000,polling=200)
        except Exception: print('%.0fs'%(time.time()-T0),"NOT READY",s.err[:6]); raise
        s.ev(HELP)
def both(n,d=.03):
    for _ in range(n):
        for t in (a,b): t.ev("walk.tick(%f)"%d)
        a.g.wait_for_timeout(12)
def till(t,what,n=200):
    for _ in range(n):
        if t.ev(what): return
        both(2)
    raise AssertionError('never came: '+what)
T0=time.time(); server=serve()
try:
    assert urllib.request.urlopen(URL+'healthz').read()==b'ok'
    a=Two('w7'); a.go(); a.step(10,.03); b=Two('w7',a); assert b.ev("walk.live&&walk.friends.size==1"),b.err; b.go(); both(30)
    ids=[t.ev("walk.myId") for t in (a,b)]; A,B=["[...walk.friends.values()][0]"]*2; print('%.0fs'%(time.time()-T0),'met:',ids)
    if PART!='world':
        # they see each other
        b.ev("(()=>{const m=walk.me;walk.place(m.x+3,m.y,m.z+2);m.yaw=1})()"); b.ev("H.key('KeyW',1)"); both(20); b.ev("H.key('KeyW',0)"); both(40)
        seen=a.ev("(()=>{const f=%s;return [f.x,f.y,f.z,f.grp.visible,f.loose.length,f.turning.length]})()"%A); there=b.ev("[walk.me.x,walk.me.y,walk.me.z]"); print('%.0fs'%(time.time()-T0),'seen',seen,'there',there); assert math.dist(seen[:3],there)<.1 and seen[3]
        # every joint is where it is on its own body
        JOINTS="o.updateWorldMatrix(true,false);const e=o.matrixWorld.elements;return [e[12],e[13],e[14],e[8],e[9],e[10]]"
        mine=b.ev("(()=>{const {body:B,hands:H}=walk.body.figure,{org}={org:walk.body.body.position};const L=[B.chest,B.pelvis,B.head,...B.legs.flatMap(g=>[g.thigh,g.shin,g.foot]),...H.hands.flatMap(h=>[h.hand,h.fore,h.upper])];return L.map(o=>{%s}).map(e=>[e[0]-org.x,e[1],e[2]-org.z,...e.slice(3)])})()"%JOINTS)
        theirs=a.ev("(()=>{const f=%s,org=walk.body.body.position;return f.loose.map(o=>{%s}).map(e=>[e[0]-org.x,e[1],e[2]-org.z,...e.slice(3)])})()"%(A,JOINTS)); off=max(math.dist(p,q) for p,q in zip(mine,theirs)); print('%.0fs'%(time.time()-T0),'joints off by at most %.3f'%off); assert off<.08
        # a picture of it
        a.g.evaluate("([x,y,z])=>{const m=walk.me;m.yaw=Math.atan2(m.x-x,m.z-z);m.pitch=-.12}",there); both(3); a.ev("paint=true"); a.shot('company.png')
        # the time
        days=[t.ev("walk.day") for t in (a,b)]; print('%.0fs'%(time.time()-T0),'time of day',days); assert abs(days[0]-days[1])<.002
        a.ev("open_('1,1#9')")
        # someone new hears what has been done, and can go to them
        b.g.close(); till_=time.time()
        while a.ev("walk.friends.size") and time.time()-till_<8: a.ev("walk.tick(.03)"); a.g.wait_for_timeout(50)
        assert a.ev("walk.friends.size")==0; print('%.0fs'%(time.time()-T0),'gone')
        a.ev("walk.tick(.03)"); b=Two('w7',a)
        for _ in range(40): a.ev("walk.tick(.03)"); a.g.wait_for_timeout(50)
        assert b.ev("walk.opened.has('1,1#9')")
        assert b.ev("!document.getElementById('join').hidden"); b.run("await walk.joinOthers()"); both(20); d=b.ev("(()=>{const f=[...walk.friends.values()][0];return Math.hypot(f.x-walk.me.x,f.z-walk.me.z)})()"); print('%.0fs'%(time.time()-T0),'joined, %.1f m away'%d); assert d<12
        # the server is lost, and comes back knowing nothing
        server.terminate(); server.wait(); t0=time.time()
        while a.ev("walk.live") and time.time()-t0<8: a.g.wait_for_timeout(50)
        assert not a.ev("walk.live"); a.step(10,.03); server=serve(); t0=time.time()
        while not (a.ev("walk.live&&walk.friends.size") and b.ev("walk.live&&walk.friends.size")) and time.time()-t0<60: both(1); a.g.wait_for_timeout(100)
        assert a.ev("walk.live&&walk.friends.size==1"); print('%.0fs'%(time.time()-T0),'found each other again')
    if PART!='people':
        # what is turned and opened
        key=a.run("for(const s of walk.sites.values())for(const q of s.secrets||[])if(!q.done&&q.key)return q.key"); 
        if key: a.g.evaluate("k=>{for(const s of walk.sites.values())for(const q of s.secrets||[])if(q.key===k)walk.solve(q)}",key); both(20); assert b.g.evaluate("k=>walk.opened.has(k)&&(walk.sites.get(k.split('#')[0])?.secrets?.find(q=>q.key===k)?.done??true)",key); print('%.0fs'%(time.time()-T0),'opened for both:',key)
        where=a.run("const s=await H.find(0,s=>s.i+','+s.j!==(arg||'').split('#')[0]&&s.secrets.some(q=>['wheels','figure','tally','scales'].includes(q.how)));return [s.i,s.j]",key)
        for t in (a,b): t.g.evaluate("async([i,j])=>{await H.go(await H.site(i,j),3,3)}",where)
        Q="walk.sites.get('%d,%d').secrets.find(q=>['wheels','figure','tally','scales'].includes(q.how))"%tuple(where); before=a.ev(Q+".set.join()"); a.ev("(()=>{const q=%s,s=q.s,h=s.hots.find(h=>h.act==='work'&&h.s===q.k);works_=q.set.join();for(let i=0;i<9&&q.set.join()===works_;i++)workOn(s,q.k,i%%q.set.length)})()"%Q); both(10); sets=[t.ev(Q+".set.join()") for t in (a,b)]; print('%.0fs'%(time.time()-T0),'turned',before,'->',sets,a.ev(Q+".how")); assert sets[0]==sets[1]!=before
        # what is laid down and taken
        a.ev("layDown(3,walk.me.x+1,walk.me.y,walk.me.z,[1,0,0])"); LIES="temp.filter(t=>t.hot?.act==='take').length"; till(b,LIES+"===1"); b.ev("walk.take(temp.find(t=>t.hot?.act==='take').hot)"); till(a,LIES+"===0"); assert b.ev("walk.bag.items.join()")=='3' and a.ev("walk.bag.items.length")==0; till(a,"[...walk.friends.values()][0].held?.length===1"); print('%.0fs'%(time.time()-T0),'one laid it down, the other took it and is seen to hold it')
        # animals: the same ones, in the same places
        TAGS="walk.herds.map(h=>h.tag+'')"; till(b,"walk.herds.some(h=>h.by)||%s.length>4"%TAGS,400); till(a,"walk.herds.length>0"); both(60)
        HERD="Object.fromEntries(walk.herds.map(h=>[h.tag,{by:h.by||0,mode:h.mode,own:h.all.map(b=>b.own.k),at:h.all.map(b=>[b.x,b.z])}]))"; ha,hb=a.ev(HERD),b.ev(HERD); same=[k for k in ha if k in hb]; far=max(math.dist(p,q) for k in same for p,q in zip(ha[k]['at'],hb[k]['at'])); print('%.0fs'%(time.time()-T0),'herds',len(ha),len(hb),'in common',len(same),'apart by at most %.1f m'%far); assert same and far<4 and all(ha[k]['own']==hb[k]['own'] for k in same) and all(bool(ha[k]['by'])!=bool(hb[k]['by']) for k in same)
        # one stops, and the other minds the animals
        b.ev("face('pane')"); t0=time.time()
        while time.time()-t0<8: a.ev("walk.tick(.03)"); a.g.wait_for_timeout(30)
        assert a.ev("walk.herds.length>0&&walk.herds.every(h=>!h.by)"),a.ev(HERD); b.ev("face(null)"); both(20); print('%.0fs'%(time.time()-T0),'animals change hands')
    for t in (a,b): e=[x for x in t.errors() if 'WebSocket' not in x and 'ERR_' not in x]; assert not e,e[:5]
    a.b.close()
except Exception: print('%.0fs'%(time.time()-T0),[t.err[:4] for t in (globals().get('a'),globals().get('b')) if t]); raise
finally: server.kill()
