"""Two people in one world, through the real server. Takes `people`, `world` or `horror` to do only that part."""
from browser import *

PART=(sys.argv[1:] or ['all'])[0]; PORT=8100+os.getpid()%800; URL='http://localhost:%d/'%PORT; T0=time.time()
OTHER="[...walk.friends.values()][0]"

def say(*what): print('%3.0fs'%(time.time()-T0),*what,flush=True)

def serve():
    p=subprocess.Popen(['node',os.path.join(ROOT,'server/index.js')],env={**os.environ,'PORT':str(PORT)},stdout=subprocess.PIPE)
    p.stdout.readline(); return p

def walker(beside=None): return T(12345 if PART=='horror' else 7,480,300,laws='.n1' if PART=='horror' else '',init=UNPAINTED,url=URL,beside=beside)

def both(n=1,d=.03):
    for _ in range(n):
        for t in (a,b): t.ev("walk.tick(%f)"%d)
        a.g.wait_for_timeout(15)

def till(t,what,seconds=30,go=both):
    end=time.time()+seconds
    while not t.ev(what):
        assert time.time()<end,('never came: '+what,t.errors()[:4]); go()

def alone(): a.ev("walk.tick(.03)"); a.g.wait_for_timeout(30)

# ---- People ----

def see_each_other():
    b.ev("walk.place(walk.me.x+3,walk.me.y,walk.me.z+2);walk.me.yaw=1;H.key('KeyW',1)"); both(20); b.ev("H.key('KeyW',0)")
    for _ in range(80): both()
    seen=a.ev("(f=>[f.x,f.y,f.z])(%s)"%OTHER); there=b.ev("[walk.me.x,walk.me.y,walk.me.z]")
    say('seen where they are, to %.3f m'%math.dist(seen,there)); assert math.dist(seen,there)<.1 and a.ev(OTHER+".grp.visible")
    a.g.evaluate("([x,y,z])=>{const m=walk.me;m.yaw=Math.atan2(m.x-x,m.z-z);m.pitch=-.05}",there); both(4)
    label=a.ev("document.getElementById('label').textContent"); say('label:',label); assert 'person · standing' in label

def joints_match():
    where="o.updateWorldMatrix(true,false);const e=o.matrixWorld.elements,org=walk.body.body.position;return [e[12]-org.x,e[13],e[14]-org.z,e[8],e[9],e[10]]"
    own=b.ev("joints().loose.map(o=>{%s})"%where); seen=a.ev("%s.loose.map(o=>{%s})"%(OTHER,where))
    off=max(math.dist(p,q) for p,q in zip(own,seen)); say('joints off by at most %.3f'%off); assert off<.08

def postures_survive_packing():
    off=a.ev("(()=>{const {body:B}=walk.body.figure;B.root.quaternion.setFromEuler(new THREE.Euler(.4,1,-.7));{const c=B.chest.position;B.root.position.copy(c).applyQuaternion(B.root.quaternion).negate().add(c)}B.root.updateMatrixWorld(true);const p=readPosture(new DataView(posture(2))),m=new THREE.Vector3();let off=0;joints().loose.slice(0,9).forEach((o,i)=>{m.copy(o.position).applyQuaternion(B.root.quaternion).add(B.root.position).sub(walk.limb.pos);off=Math.max(off,m.distanceTo(p.loose[i].at),B.root.quaternion.clone().multiply(o.quaternion).angleTo(p.loose[i].turn))});B.root.quaternion.identity();B.root.position.set(0,0,0);return off})()")
    say('a tumbling body, packed and unpacked, is off by %.4f'%off); assert off<.005

def share_time():
    days=[t.ev("walk.day") for t in (a,b)]; assert abs(days[0]-days[1])<.002,days; say('the same time of day')

def latecomer_finds_one_who_is_away():
    global b
    b.g.close(); till(a,"walk.friends.size===0",20,alone); a.ev("openForAll('1,1#9');face('pane')"); b=walker(a)
    assert b.ev("walk.opened.has('1,1#9')&&%s.away&&!document.getElementById('join').hidden"%OTHER)
    b.ev("document.getElementById('new').click()"); b.g.wait_for_timeout(300); assert b.ev("document.getElementById('join').hidden"),'join is only for this world'
    b.run("draft=world;await walk.joinOthers()"); a.ev("face(null)"); both(20); d=b.ev("farFrom(%s)"%OTHER); say('joined one who was away, %.1f m off'%d); assert d<12

def server_is_lost():
    global server
    server.terminate(); server.wait(); till(a,"!walk.live&&!document.getElementById('cut').hidden",15,alone); a.ev("worked('9,9',[1])")
    server=serve(); together="walk.live&&walk.friends.size===1"; till(a,together,60); till(b,together,60)
    till(b,"walk.works.get('9,9')?.[0]===1"); say('found each other again, and what was done meanwhile was told')

# ---- World ----

def open_for_both():
    key=a.ev("[...walk.sites.values()].flatMap(s=>s.secrets||[]).find(q=>!q.done&&q.key).key")
    a.g.evaluate("k=>walk.solve(secretOf(k))",key); till(b,"walk.opened.has('%s')&&(secretOf('%s')?.done??true)"%(key,key)); say('opened for both:',key)

def turn_for_both():
    KINDS="['wheels','figure','tally','scales'].includes(q.how)&&!q.done"
    i,j=a.run("const s=await H.find(0,s=>!walk.opened.has(s.i+','+s.j)&&s.secrets.some(q=>%s));return [s.i,s.j]"%KINDS)
    for t in (a,b): t.g.evaluate("async([i,j])=>{await H.go(await H.site(i,j),3,3)}",[i,j])
    q="walk.sites.get('%d,%d').secrets.find(q=>%s)"%(i,j,KINDS); turn="(q=>workOn(q.s,q.k,%d))("+q+")"; sets=lambda:[t.ev(q+".set.join()") for t in (a,b)]; before=sets()
    a.ev(turn%0); b.ev(turn%1); both(30); after=sets(); say('both turned at once:',before,'->',after); assert after[0]==after[1]!=before[0] and a.ev("pending.get(%s.key)===0"%q)

def share_things():
    lies="temp.filter(t=>t.hot?.act==='take').length"
    a.ev("void layDown(3,walk.me.x+1,walk.me.y,walk.me.z,[1,0,0])"); till(b,lies+"===1"); b.ev("walk.take(temp.find(t=>t.hot?.act==='take').hot)"); till(a,lies+"===0")
    assert b.ev("walk.bag.items.join()")=='3' and not a.ev("walk.bag.items.length"); till(a,OTHER+".held?.length===1"); say('one laid a tool down; the other took it and is seen to hold it')

def lightning_for_both():
    for t in (a,b): t.ev("window.bolts_=0;{const f=boltAt;boltAt=s=>{window.bolts_++;f(s)}};0")
    a.ev("walk.lightning()"); till(b,"bolts_===1"); assert a.ev("bolts_")==1; say('lightning seen by both')

HERDS="Object.fromEntries(walk.herds.map(h=>[h.tag,{by:h.by,looks:h.all.map(b=>b.own.k),at:h.all.map(b=>[b.x,b.z])}]))"
def share_animals():
    till(a,"walk.herds.length>0"); till(b,"walk.herds.some(h=>h.by>0)"); both(60); ha,hb=a.ev(HERDS),b.ev(HERDS); same=[k for k in ha if k in hb]
    off=max(math.dist(p,q) for k in same for p,q in zip(ha[k]['at'],hb[k]['at'])); say('herds',len(ha),len(hb),'in common',len(same),'apart by at most %.1f m'%off)
    assert same and off<4 and all(ha[k]['looks']==hb[k]['looks'] and bool(ha[k]['by'])!=bool(hb[k]['by']) for k in same)

def animals_change_hands():
    b.ev("face('pane')"); till(a,"walk.herds.length>0&&walk.herds.every(h=>!h.by)",20,alone); b.ev("face(null)"); b.ev("walk.tick(.03)"); assert b.ev("walk.herds.every(h=>h.by)"); both(80)
    ha,hb=a.ev(HERDS),b.ev(HERDS); assert all(not ha[k]['by'] for k in ha if k in hb); say('animals change hands, and stay there')

def malice_is_passed_over():
    a.ev("""for(let i=0;i<40;i++)tell('say','herd',i,['0,0',0,0],'graze',[walk.me.x,walk.me.z,0,0,0,0],[]);tell('say','herd',walk.herds[0].tag,walk.herds[0].from,'toString',[],[]);tell('say','strike',null);tell('works',[['0,0',[7,7,7]]])"""); both(20)
    assert b.ev("walk.herds.every(h=>h.all.length>0&&h.tag>=40&&Number.isFinite(h.x)&&h.mode in DOING&&h.mode!=='toString')"); b.err=[e for e in b.err if 'Not understood' not in e]; say('nonsense does nothing')

# ---- Horror ----

def to_the_heart():
    for t,aside in ((a,0),(b,3)):
        for _ in range(200):
            if not t.ev("limb.mode==='dead'||walk.away()"): break
            both()
        t.run("choosePreset('Low');const x=wood.x+arg,z=wood.z;await walk.travel(x,z);walk.place(x,Gen.now.height(x,z)+.1,z);respite=1e9;[...fiends].forEach(banish)",aside)
    both(30)

def hunted_together():
    to_the_heart()
    assert a.ev("reachOf(day)-0")-b.ev("reachOf(day)")<1; a.ev("void spawn(3500,wood.x+36,wood.z+3)"); till(b,"fiends.length===1&&!!fiends[0].j&&fiends[0].by>0"); till(a,"!!fiends[0]?.j")
    off=0
    for _ in range(40): both(); p,q=[t.ev("fiends[0]?[fiends[0].x,fiends[0].z]:[0,0]") for t in (a,b)]; off=max(off,math.dist(p,q))
    say('the same horror for both, apart by at most %.1f m'%off); assert off<4

def keeper_leaves():
    a.ev("face('pane')"); mode=b.ev("fiends[0]?.mode"); end=time.time()+15
    while not b.ev("fiends.length===1&&fiends[0].by===0"): assert time.time()<end; b.ev("walk.tick(.03)"); b.g.wait_for_timeout(30)
    a.ev("face(null)"); both(20); assert a.ev("fiends.every(f=>f.by)"); say('it is minded by the other when its keeper pauses (was: %s)'%mode)

def one_on_the_title_page_freezes_nothing():
    to_the_heart(); a.ev("void spawn(3500,wood.x+36,wood.z+3)"); till(b,"fiends.length===1&&!!fiends[0].j&&fiends[0].by>0")
    a.ev("face('title');0"); a.ev("fiends[0].by=0"); end=time.time()+20
    while not b.ev("fiends.length===1&&fiends[0].by===0"): assert time.time()<end; both()
    before=b.ev("fiends[0].age"); both(60); assert b.ev("fiends.length===0||fiends[0].by===0&&fiends[0].age>%f"%before) and a.ev("fiends.every(f=>f.by!==0||f.mode!=='chase')")
    a.ev("face(null)"); both(20); say('one who sits on the title page minds nothing, and tells nothing')

def tricks_are_passed_over():
    to_the_heart(); a.ev("tell('say','fiends',[[7500,'seize',0,walk.me.x+3.5,walk.me.z,0,900,.2]])"); both(15); assert b.ev("fiends.length===0"),'one out of nowhere, within arm\'s reach'
    a.ev("[...fiends].forEach(banish);void spawn(3500,wood.x+36,wood.z+3)"); till(b,"!!fiends[0]?.j"); a.ev("tell('say','fiends',[[3500,'seize',0,wood.x+36,wood.z+3,0,900,.2]])"); a.g.wait_for_timeout(200)
    assert b.ev("!(fiends[0].heldUntil>0)&&fiends[0].sp<=fiends[0].j.run"); say('no seizing out of nowhere, nor faster than it can run')

def late_day_is_heard_in_time():
    global b
    b.g.close(); till(a,"walk.friends.size===0",20,alone); a.ev("tell('day',walk.day)"); b=walker(a); d=[t.ev("[day,told-reachStep(day)]") for t in (a,b)]; say('days on arriving:',d); assert abs(d[0][0]-d[1][0])<.01 and abs(d[1][1])<=6; b.go()

def caught_alone():
    to_the_heart(); b.ev("walk.place(wood.x-60,Gen.now.height(wood.x-60,wood.z)+.1,wood.z)"); both(20); b.ev("void spawn(3500,wood.x-32,wood.z)"); till(a,"fiends[0]?.by>0&&!!fiends[0].j")
    b.ev("walk.place(wood.x-110,Gen.now.height(wood.x-110,wood.z)+.1,wood.z)")
    till(a,"limb.mode==='dead'||!!dying||walk.away()",60); assert not b.ev("limb.mode==='dead'||!!dying"); say('caught, by one that the other minds; the other was not')

server=serve()
try:
    a=walker(); a.go(); a.step(5,.03); b=walker(a); assert b.ev("walk.live&&walk.friends.size===1"),b.err; b.go(); both(20); say('met')
    if PART in ('all','people'):
        for f in (see_each_other,joints_match,postures_survive_packing,share_time,latecomer_finds_one_who_is_away,server_is_lost): f()
    if PART in ('all','world'):
        for f in (open_for_both,turn_for_both,share_things,lightning_for_both,share_animals,animals_change_hands,malice_is_passed_over): f()
    if PART=='horror':
        for f in (hunted_together,keeper_leaves,one_on_the_title_page_freezes_nothing,tricks_are_passed_over,late_day_is_heard_in_time,caught_alone): f()
    for t in (a,b): e=[x for x in t.errors() if 'WebSocket' not in x and 'ERR_' not in x]; assert not e,e[:5]
    a.b.close()
finally: server.kill()
