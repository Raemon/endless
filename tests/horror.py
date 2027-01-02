"""Plays a haunted world. Takes `wood` (the coast, the dark), `creeping` (how it spreads, how it looks) or `hunt` (what comes, whom it catches) to do only that part."""
from browser import *

PART=(sys.argv[1:] or ['all'])[0]
NOON,NIGHT=.3,.8

def there(seed=12345,laws='.n1'):
    t=T(seed,240,150,laws=laws,init=UNPAINTED); t.ev("walk.choosePreset('Low')")
    t.ev("""window.pass=async(day,n,each=()=>{},d=.05)=>{for(let i=0;i<n;i++){walk.tick(d);if(day!==null)walk.day=day;if(each()===true)return i;if(i%9===0)await H.wait(1)}return -1};
      window.planted=async()=>{for(let i=0;i<900&&(want.length||replanting||[...nodes.values()].some(n=>n.busy||n.stale));i++){walk.tick(.02);await H.wait(8)}};
      window.meet=async(seed,x,z)=>{[...fiends].forEach(banish);respite=1e9;const f=spawn(seed,x,z);while(!f.j)await H.wait(5);return f};
      window.stand=async(x,z)=>{await walk.travel(x,z);await H.stay(x,Gen.now.height(x,z)+.1,z)};0""")
    return t

# ---- The wood ----

def address_keeps_the_mode(t):
    assert t.ev("['#w7','#w7.r90.x80','#w7.r90.n1'].map(h=>fromHash(h).mode).join()+toHash(fromHash('#w7.r90.n1'))")=='normal,normal,horrorw7.r90.n1'

def starts_by_the_sea(t):
    sea="[...Array(64).keys()].some(i=>[20,35,50,65].some(d=>{const q=spotAt(me.x+Math.sin(i/10.2)*d,me.z+Math.cos(i/10.2)*d);return q.level===0&&q.h<-.3}))"
    out,by_sea=t.ev("[-woodIn(me.x,me.z),%s]"%sea); print('starts',round(out),'m from the wood, by the sea:',by_sea); assert by_sea and 30<out<160

def shaders_agree(t):
    """The same sums in a shader and on the page, over the whole wood."""
    off=t.run("""paint=true;const n=64,step=17,rt=new THREE.WebGLRenderTarget(n,n,{type:THREE.FloatType}),s=new THREE.Scene(),c=new THREE.OrthographicCamera(-1,1,1,-1,0,1);
      const m=new THREE.ShaderMaterial({uniforms:U,depthTest:false,vertexShader:'void main(){gl_Position=vec4(position.xy,0.,1.);}',fragmentShader:HAUNT+'void main(){ vec2 p=uHaunt.xy+(gl_FragCoord.xy-32.)*17.; gl_FragColor=vec4(woodIn(p),gladeAt(p),gloomAt(p),rotAt(p)); }'});
      const q=new THREE.Mesh(new THREE.PlaneGeometry(2,2),m);q.frustumCulled=false;s.add(q);placeInShaders();R.setRenderTarget(rt);R.render(s,c);const a=new Float32Array(n*n*4);R.readRenderTargetPixels(rt,0,0,n,n,a);R.setRenderTarget(null);paint=false;
      const off=[0,0,0,0];let shady=0;for(let j=0;j<n;j++)for(let i=0;i<n;i++){const x=wood.x+(i+.5-32)*step,z=wood.z+(j+.5-32)*step,k=(j*n+i)*4,own=[woodIn(x,z),gladeAt(x,z),gloomAt(x,z),rotAt(x,z)];if(own[2]>.5)shady++;own.forEach((v,e)=>{off[e]=Math.max(off[e],Math.abs(v-a[k+e]))})}return [...off,shady]""")
    print('shader and page differ by at most',[round(v,4) for v in off[:4]],'over',off[4],'shady spots'); assert off[0]<.05 and max(off[1:4])<.02 and off[4]>50

def generator_agrees(t):
    wrong=t.ev("""(()=>{const n=[0,0],w=wood;for(let i=0;i<4000;i++){const a=i*2.4,d=Math.sqrt(i/4000)*(told+60),x=w.x+Math.sin(a)*d,z=w.z+Math.cos(a)*d,k=told-reachOf(day)+woodIn(x,z),q=Gen.now.spot(x,z);
      if(k>60&&!gladeAt(x,z)&&crownsAt(x,z)>.99&&q.slope<.4&&q.woods<.8)n[0]++;if(gladeAt(x,z)>.95&&k>10&&q.woods>.1)n[1]++}return n})()""")
    print('spots the generator plants otherwise:',wrong); assert max(wrong)<8

def dark_where_it_should_be(t):
    d=t.ev("[darkAt(wood.x,wood.z,%f),darkAt(me.x,me.z,%f),darkAt(me.x+60*Math.sin(me.yaw+1.6),me.z+60*Math.cos(me.yaw+1.6),%f),darkAt(hearth.x+3,hearth.z,%f)]"%(NOON,NOON,NIGHT,NIGHT))
    print('dark at noon in the wood and on the shore, at night on the shore and by the fire:',[round(v,2) for v in d]); assert d[0]>.6 and d[1]<.05 and d[2]>.9 and d[3]<.35

TREES="""(()=>{const s={};for(const n of nodes.values())if(!n.l&&n.g)for(const d of n.stands)if(d.slot<3&&d.spots)for(let i=0;i<d.spots.length;i+=4)s[(n.x*96+d.spots[i]).toFixed(1)+','+(n.z*96+d.spots[i+2]).toFixed(1)]=d.spots[i+3];return s})()"""
def wood_creeps(t):
    t.run("respite=1e9;walk.day=.3;creeping.now();walk.tick(.01);await planted()"); a=t.ev(TREES); reach=t.ev("reachOf(day)")
    asked=t.run("let n=0;const ask=Gen.ask;Gen.ask=(op,...v)=>{if(op==='replanted')n++;return ask(op,...v)};walk.day=2.3;creeping.now();walk.tick(.01);await planted();Gen.ask=ask;return n"); b=t.ev(TREES)
    same=[k for k in a if k in b]; print('two days on it reaches %.0f m, not %.0f; near by %d trees, not %d; %d squares planted again'%(t.ev("reachOf(day)"),reach,len(b),len(a),asked))
    assert len(b)>len(a) and len(same)>.9*len(a) and all(b[k]>=a[k]-1e-3 for k in same) and t.ev("replanting===0")

def no_ghost_trees(t):
    """Plants that are drawn are just those that their squares have."""
    t.run("walk.day=4.3;creeping.now();for(let i=0;i<12;i++){walk.tick(.3);await H.wait(20)}await planted()")
    assert t.ev("[...groves.values()].every(v=>[...v.of].every(q=>q.n.g&&q.n.in.includes(q)&&q.n.stands.includes(q.d)))&&[...nodes.values()].every(n=>!n.g||n.in.length===n.stands.length)")
    assert t.ev("[...kinds.values()].every(s=>s.uses>=0&&s.near>=0)"); print('no plant is left over from before')

def compiles(t):
    t.ev("paint=true;walk.draw();walk.draw();paint=false"); assert not t.errors(),t.errors()[:3]

# ---- The hunt ----

def nothing_comes_by_day(t):
    t.go(); t.run("respite=0;await pass(%f,500)"%NOON); assert t.ev("fiends.length")==0; print('by day nothing comes in the open')

def they_come_by_night(t):
    seen=t.run("const seen=[],had=new Set();respite=0;await pass(%f,1400,()=>{for(const f of fiends)if(!had.has(f)){had.add(f);seen.push([darkAt(f.x,f.z),farOff(f,me)])}return seen.length>1});return seen"%NIGHT)
    print('by night, how dark there and how far off:',[[round(v,2) for v in s] for s in seen]); assert seen and all(dark>.6 and far>25 for dark,far in seen)

def none_comes_into_firelight(t):
    r=t.run("""walk.place(hearth.x+1.5,hearth.y+.3,hearth.z+1.5);const f=await meet(3500,hearth.x+22,hearth.z);become(f,'chase',30);let least=1e9;await pass(%f,900,()=>{least=Math.min(least,farOff(f,hearth));return limb.mode==='dead'});return [least,limb.mode]"""%NIGHT)
    print('nearest one that was chasing came to the fire: %.1f m'%r[0]); assert r[0]>7 and r[1]!='dead'

def light_drives_them_off(t):
    r=t.run("""const a=me.yaw+Math.PI,f=await meet(5400,me.x+Math.sin(a)*22,me.z+Math.cos(a)*22);me.yaw=a+Math.PI;const was=woodIn(f.x,f.z);let last=null;
      await pass(%f,900,()=>{last=[farOff(f,me),isWatchedBy(f,me,.6),darkAt(f.x,f.z)];return f.gone});return [was,woodIn(f.x,f.z),f.gone??false,...last]"""%NOON)
    print('met by day, metres into the wood: %.0f, then %.0f'%tuple(r[:2])); assert r[1]>r[0]+5 and (not r[2] or not r[4] or r[3]>125)

def worse_with_time(t):
    r=t.ev("[.3,8.3].map(d=>{walk.day=d;const m=menaceAt(wood.x+60,wood.z);let n=0;while(n<20&&!isCrowdedBy(n,m))n++;return [m,n,howLong({wits:.5,x:wood.x+60,z:wood.z})]})")
    print('on the first day and the ninth: menace, how many at most, how long they wait:',[[round(v,1) for v in x] for x in r]); assert all((a<b)==up for a,b,up in zip(*r,(True,True,False)))

def hunted_and_caught(t):
    rest=t.ev("[rest.x,rest.z]"); r=t.run("""const w=wood;await stand(w.x,w.z);const f=await meet(3500,w.x+14,w.z+9),modes=new Set();me.sit=1;
      const i=await pass(2.8,1600,()=>{modes.add(f.mode);return limb.mode==='dead'});return [i*.05,[...modes].join()]""")
    print('caught after %.0f s: %s'%tuple(r)); assert r[0]>0 and 'chase' in r[1] and t.ev("me.sit===0")
    t.run("for(let k=0;k<2000&&(limb.mode==='dead'||walk.away());k++){walk.tick(.05);await H.wait(4)}")
    at,day,dark=t.ev("[me.x,me.z]"),t.ev("day"),t.ev("nightAt(day)"); print('woke %.1f m from where they rested, on day %.2f'%(math.dist(at,rest),day)); assert math.dist(at,rest)<6 and day>3 and dark<.1 and t.ev("fiends.length===0&&respite>0")

def caught_while_gliding(t):
    t.run("const w=wood;respite=1e9;await stand(w.x,w.z);await fly();walk.tick(.05);window.glider=bird.m;getCaught();"); assert t.ev("bird===null&&!glider.parent"); print('no glider is left hanging')

def without_the_mode():
    t=there(7,''); t.go(); t.step(20,.05); assert t.ev("wood===null&&fiends.length===0&&growths.length===0&&hearth===null&&location.hash==='#w7'")
    t.ev("document.getElementById('leave').click();document.getElementById('horror').click()"); t.g.wait_for_timeout(500)
    assert t.ev("document.getElementById('go').textContent+document.getElementById('title').dataset.mode")=='Starthorror'; print('a world without it has none'); assert not t.errors(),t.errors()[:3]; t.b.close(); t.p.stop()

def play(*parts):
    t=there(); [part(t) for part in parts]; e=t.errors(); t.b.close(); t.p.stop(); assert not e,e[:4]

if PART in ('all','wood'):
    play(address_keeps_the_mode,starts_by_the_sea,shaders_agree,generator_agrees,dark_where_it_should_be); without_the_mode()
if PART in ('all','creeping'):
    play(wood_creeps,no_ghost_trees,compiles)
if PART in ('all','hunt'):
    play(nothing_comes_by_day,they_come_by_night,light_drives_them_off,none_comes_into_firelight,worse_with_time,hunted_and_caught,caught_while_gliding)
