"""One leap from a wall: it takes half the strength, and there is no second, however fresh the hands, until the feet have been on something."""
from browser import *
t=S(7,320,200); t.watch(); t.go(); t.step(20,.02)
r=t.g.evaluate("""async()=>{
 const l=walk.limb,m=walk.me,x=m.x,z=m.z,y=Gen.now.height(x,z);let leaps=0;const emit=l.emit;l.emit=function(type,...a){if(type==='dyno')leaps++;return emit.call(this,type,...a)};
 const run=n=>{for(let i=0;i<n;i++)walk.tick(1/60)};
 // a wall six metres high, with a rail across it at three: they are held up to it, having stood at its foot
 walk.ground.addBoxes(new Float64Array([x-2,y-3,z-5,x+2,y+6,z-3,1, x-2,y+2.9,z-3,x+2,y+3,z-2.9,1]));
 const foot=()=>{walk.place(x,y+.05,z-2.3);m.yaw=0;m.pitch=.4;run(200);walk.place(x,y+1.5,z-2.5);m.yaw=0;m.pitch=.4},hang=()=>{for(let i=0;i<40&&l.mode!=='hang';i++){walk.press.hands[i%2]=true;run(4)}run(20);return l.mode};
 const leap=()=>{walk.press.jump=true;H.key('Space',1);run(6);H.key('Space',0);run(1);return leaps},o={};
 foot();o.first=hang();l.stamina=.45;o.tired=leap();l.stamina=1;o.one=leap();o.left=l.stamina;o.again=hang();l.stamina=1;o.two=leap();
 walk.press.letGo=true;run(5);foot();o.third=hang();l.stamina=1;o.rested=leap();return o}""")
print(r); t.end()
assert r['first']==r['again']==r['third']=='hang'
assert [r[k] for k in('tired','one','two','rested')]==[0,1,1,2] and .4<r['left']<=.5
