"""A click that finds nothing: the hand gropes for what is looked at, then waits just over the bottom edge of the view until it or the body is needed."""
from browser import *
t=T(7,400,260,init=UNPAINTED); t.go(); t.step(5,.02)
# the climber alone, on a plain, with a ledge before it that only the left hand can have; and where the right hand's knuckles and fingertips are in the view
t.ev("""window.bare=(pitch,boxes=[])=>{const w=new Climb.Walk(()=>0,()=>-999),l=w.climber,eye=w.view.camera,hand=w.figure.hands.hands[1];if(boxes.length)w.ground.addBoxes(new Float64Array(boxes));w.put(0,.01,0,0);w.view.pitch=pitch;
 const go=(secs,o={},hands=[false,false])=>{for(let i=0;i<secs*60;i++)w.advance({forward:0,right:0,run:false,jump:false,crouch:false,...o,pressed:{jump:!!o.jump&&!i,crouch:false,letGo:false,...(i?{}:o.pressed),hands:i?[false,false]:hands}},1/60,1.6)};
 const at=i=>{const p=hand.fingers[1][i].getWorldPosition(new THREE.Vector3()).project(eye);return [p.x,p.y].map(v=>+v.toFixed(2))},place=()=>[...at(0),...at(2)],click=secs=>go(secs,{},[false,true]);go(1);return {w,l,go,place,click,hand}};0""")
def waits(q): x,y,_,tip=q; return .2<x<.7 and -1<y<-.7 and y<tip<-.4
def check(name,got,ok): print(name.ljust(44),got,flush=True); assert ok,(name,got)
for name,pitch in (('level',0),('up',.9),('down',-.7)):
    groped,rested,later,held=t.ev("(()=>{const b=bare(%g);b.click(.3);const g=b.place();b.go(1.2);const r=b.place();b.go(15);return [g,r,b.place(),b.l.hands.map(h=>h.state).join(' ')]})()"%pitch)
    check('looking %s it reaches out'%name,groped,groped[1]>-.6); check(' then waits at the edge',rested,waits(rested)); check(' and still does, holding nothing',[later,held],waits(later) and held=='free free')
for name,then,stays in (('walking','{forward:1}',True),('running','{forward:1,run:true}',False),('a jump','{jump:true}',False),('Ctrl','{pressed:{letGo:true}}',False)):
    q,up=t.ev("(()=>{const b=bare(0);b.click(1.5);b.go(1,%s);b.go(.5);return [b.place(),b.l.hands[1].raised]})()"%then); check('after %s'%name,[q,up],up==stays and waits(q)==stays)
before,after,again=t.ev("(()=>{const b=bare(0);b.click(1.5);b.w.view.yaw=2;b.w.view.pitch=.5;b.go(.6);const r=b.place();b.w.view.pitch=0;b.go(1);const e=b.place();b.click(.3);return [r,e,b.place()]})()")
check('it goes along with the look',[before,after],waits(before) and waits(after)); check('another click, and it tries again',again,again[1]>-.6)
hung,after,tried,rested=t.ev("""(()=>{const b=bare(.2,[-3,-1,-2,3,5,-.6,1, -.55,1.9,-.74,-.41,1.99,-.55,1]);b.go(.8,{},[true,false]);b.go(1);const h=b.l.hands.map(h=>h.state).join(' ')+' '+b.l.mode,a=b.place();b.w.view.pitch=.6;b.click(.3);const g=[...b.place(),b.l.hands[1].state];b.go(1.2);return [h,a,g,b.place()]})()""")
check('on a wall a free hand waits there too',[hung,after],hung=='grip free hang' and waits(after)); check(' and gropes only at a click',[tried,rested],tried[1]>-.6 and waits(rested))
# an edge well out of reach, above and to the right of one who hangs; whatever else there is to take is not taken, so that it is this one that is groped for
far,held,moved=t.ev("""(()=>{const b=bare(.2,[-3,-1,-2,3,5,-.6,1, -.55,1.9,-.74,-.41,1.99,-.55,1, .6,3.2,-.74,1.2,3.3,-.55,1]);b.go(.8,{},[true,false]);b.go(1);const {w,l,hand}=b,view=w.view,to=new THREE.Vector3(.9,3.25,-.55),v=to.clone().sub(view.camera.position);
 l.findGrip=()=>null;view.yaw=Math.atan2(-v.x,-v.z);view.pitch=Math.asin(v.y/v.length());b.click(1/60);let long=0,near=0,out=[];for(let i=0;i<50;i++){b.go(1/60);if(i===25){view.yaw+=.5;view.pitch-=.5}const s=hand.upper.position,a=hand.pos.clone().sub(s);if(i>12){const p=a.clone().normalize().dot(to.clone().sub(s).normalize());(i>25?out:[]).push(p);near=Math.max(near,p);long=Math.max(long,a.length())}}
 return [[long,near].map(x=>+x.toFixed(2)),l.hands.map(h=>h.state).join(' '),+Math.min(...out).toFixed(2)]})()""")
check('hanging, it strains for an edge out of reach',[far,held],far[0]>.55 and far[1]>.95 and held=='grip free'); check(' wherever one looks meanwhile',moved,moved>.85)
t.end()
