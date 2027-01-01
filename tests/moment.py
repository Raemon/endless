"""Copies a moment from the corner of the pane, with a hand on a wall and a good deal going on, and goes back to it in a new page: all must be as it was.
Then does so while a horror gives chase and a puzzle is about to open. Takes `climb` or `chase` to do only that part."""
from replay import *
PARTS=sys.argv[1:] or ['climb','chase']
def near(a,b,at=''):
    if isinstance(a,dict): return [w for k in a for w in near(a[k],b.get(k) if isinstance(b,dict) else None,at+'.'+k)]
    if isinstance(a,list): return [w for i,v in enumerate(a) for w in near(v,b[i] if isinstance(b,list) and i<len(b) else None,at+'.'+str(i))]
    same=abs(a-b)<.001 if all(isinstance(v,(int,float)) for v in(a,b)) else a==b
    return [] if same else [(at,a,b)]
if 'climb' in PARTS:
    t=T(7,480,300,laws='.r80',init=UNPAINTED+"Object.defineProperty(navigator,'clipboard',{value:{writeText:async s=>{window.copied=s}}});"); t.go(); t.step(20,.02)
    held=t.run("""const l=walk.limb,m=walk.me,{x:X,y:Y,z:Z}=m,late=performance.now()+25000;do{for(let i=0;i<20;i++){walk.tick(.01);walk.settle(true);await H.wait(20)}
      for(const L of walk.ground.ledgesNear(X,Z,16,[],Y-4,Y+8)){const at=(L.lo+L.hi)/2,ex=L.alongZ?L.e:at,ez=L.alongZ?at:L.e,x=ex+L.nx*.5,z=ez+L.nz*.5,y=Gen.now.height(x,z)+.02;if(L.y<y+1.3||L.y>y+2||l.standSpot(ex,L.y,ez,L.nx,L.nz)/* or W takes them over it */)continue;
       walk.place(x,y,z);m.yaw=Math.atan2(L.nx,L.nz);m.pitch=Math.atan2(L.y-l.eye.y,.5);for(let i=0;i<3;i++)walk.tick(1/60);if(!l.findGrip(l.hands[0]))continue;
       walk.press.hands[0]=true;for(let i=0;i<40;i++)walk.tick(1/60);if(l.mode==='hang')return true}walk.place(X,Y,Z)}while(performance.now()<late);return false"""); print('hangs by a hand:',held); assert held
    t.run("""const m=walk.me;walk.day=.61;walk.bag.items.push(3);walk.W.rain=.4;walk.opened.add('9,9');for(const b of walk.boulders)b.vx=1;layDown(2,m.x+2,m.y,m.z,[1,0,0]);sprout(m.x+9,m.y,m.z+9);fire(m.x+30,m.z+30,m.y);boulderAgain({of:[...moodNow.id.split(',').map(Number),5],r:1.2,at:[m.x+20,m.y+3,m.z+20,1,0,0,true,0],turned:[0,0,0,1]});
     const isComing=()=>{const q=walk.momentNow();return !(q.herds.length&&q.boulders.length&&q.vines.length&&q.tools.length&&q.works.length)};for(let i=0;i<260||i<2000&&(i%25||isComing());i++){if(i%25===0)await H.wait(i<260?40:200);walk.tick(1/30);walk.limb.stamina=1}H.key('KeyW',1);for(let i=0;i<5;i++)walk.tick(1/60)""")
    assert t.ev("document.getElementById('moment').hidden"); t.ev("H.key('Escape',1)"); said=t.ev("document.getElementById('moment').innerText"); print('in the corner:',said); assert said.startswith('w7.r80 @ ')
    t.g.click('#moment'); t.g.wait_for_timeout(200); assert t.ev("document.getElementById('where').textContent")=='Copied'; text=t.ev("copied"); m=read(text); print(len(text),'characters;',len(m['herds']),'herds',len(m['boulders']),'stones',len(m['works']),'workings',len(m['tools']),'tools'); print(text[:300])
    assert m['held']['keys']==['KeyW'] and m['limb']['mode']=='hang' and m['herds'] and m['boulders'] and m['fires'] and m['vines'] and m['tools'] and 3 in m['bag']['items']
    u=begin(m,init=UNPAINTED,beside=t); now=json.loads(u.ev("JSON.stringify(walk.momentNow())"))
    for one in (m,now): one['works']={k:v for k,*v in one['works']} # places come in any order
    m['works']={k:v for k,v in m['works'].items() if k in now['works']}; assert m['works']
    off=near({k:v for k,v in m.items() if k not in('held','settings')},now); print('not as it was:',off[:20]); assert not off
    settle(u); assert u.ev('key.KeyW'); u.step(30,1/60); assert u.ev("walk.limb.mode")=='hang'; print('and hangs on')
    # where the clipboard is refused, the old way
    t.ev("navigator.clipboard.writeText=()=>Promise.reject();document.addEventListener('copy',()=>{window.copied=document.activeElement.value},{once:true});copied=''"); t.g.click('#moment'); t.g.wait_for_timeout(200); assert t.ev("document.getElementById('where').textContent")=='Copied' and read(t.ev("copied"))['limb']==m['limb']
    t.g.wait_for_timeout(1600); assert t.ev("document.getElementById('where').textContent")==said; t.ev("H.key('Escape',1)"); assert t.ev("document.getElementById('moment').hidden")
    assert not u.errors(),u.errors()[:5]; t.end()
if 'chase' in PARTS:
    t=T(12345,400,260,laws='.n1',init=UNPAINTED); t.go(); t.step(10,.02)
    t.run("""walk.day=.8;const m=walk.me;const s=await H.find(0,s=>s.secrets.some(q=>q.how==='scales'));const S=await H.go(s);walk.day=.8;walk.tick(.001);
     for(let i=0;darkAt(m.x,m.z)<.9;i++){const a=i*.7,d=s.r+20+i,x=s.x+Math.sin(a)*d,z=s.z+Math.cos(a)*d;if(Gen.now.spot(x,z).slope<.3)await H.stay(x,Gen.now.height(x,z)+.1,z)}
     const q=S.secrets.find(q=>q.how==='scales');window.which=q.key;q.solving=true;later(.7,()=>solve(q));
     const [x,z]=[...Array(60).keys()].map(i=>[m.x+Math.sin(i)*(9+i/4),m.z+Math.cos(i)*(9+i/4)]).find(([x,z])=>darkAt(x,z)>DARK);const f=spawn(1234567,x,z);await horrid(1234567);await H.wait(50);Object.assign(f,{mode:'chase',t:15});stick.y=-1;walk.tick(.001);pause()""")
    m=json.loads(t.ev("JSON.stringify(walk.momentNow())")); assert m['fiends'][0]['mode']=='chase' and m['held']['stick']['y']==-1
    u=begin(m,init=UNPAINTED,beside=t); settle(u); got=u.ev("[fiends[0].mode,stick.y]"); print('after it all has come:',got); assert got==['chase',-1]
    u.step(50,.02); key=t.ev("which"); print('opened by itself:',key); assert u.g.evaluate("k=>walk.opened.has(k)",key)
    assert not u.errors(),u.errors()[:5]; t.end()
