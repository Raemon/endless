"""Roofs can be climbed from eave to ridge: of real places, on slopes from gentle to steep, by somebody who looks about for the highest hold and pulls."""
from browser import *
ROOF="""window.Roof={
 /** The slats of a place's roofs: where the middle of the low and of the high end of each is, which way is up it on the map, and how steep it is. */
 slats:blocks=>blocks.flatMap(({a,at})=>{const o=[];for(let i=0;i<a.length;i+=BLOCK.n){const {axis,solid}=unpack(a[i+BLOCK.kind]),turn=a[i+BLOCK.turn],h=[a[i+BLOCK.wide],a[i+BLOCK.high],a[i+BLOCK.deep]],k=axis===1?2:0;if(!axis||solid!==1||Math.abs(Math.sin(turn))<.15||h[1]>.1||h[2-k]<.6||h[k]<.1)continue;
   const s=Math.sin(turn)*(k?-1:1),up=s<0?-1:1,c=Math.cos(turn)*up,end=e=>[0,1,2].map(q=>at[q]+a[i+q]+e*h[k]*(q===1?Math.abs(s):q===k?c:0));o.push({k,half:h[2-k],low:end(-1),high:end(1),u:[k?0:Math.sign(c),k?Math.sign(c):0],slope:Math.abs(s/c)})}return o}),
 /** From each slat with none below it, to the top of those above it. */
 runs:slats=>{const over=(a,b)=>b.k===a.k&&b.u+''===a.u+''&&Math.abs(b.low[a.k]-a.high[a.k])<.3&&Math.abs(b.low[1]-a.high[1])<.4&&Math.abs(b.low[2-a.k]-a.low[2-a.k])<a.half;
  return slats.filter(s=>!slats.some(o=>o!==s&&over(o,s))).map(low=>{let top=low,n=1,slope=low.slope;for(;n<60;n++){const next=slats.find(o=>o!==top&&over(top,o));if(!next)break;top=next;slope=Math.max(slope,top.slope)}return {low,top,n,slope}}).filter(r=>r.n>2&&r.top.high[1]-r.low.low[1]>1.4)},
 /** From a scaffold under the eave: how much of the way up they get, in so many seconds. */
 climb:(blocks,{low,top},secs)=>{const w=new Climb.Walk(()=>-50,()=>-999),l=w.climber,v=w.view,[x,y,z]=low.low,[a,b]=low.u,feet=[x-a*.42,y-1.55,z-b*.42],yaw=Math.atan2(-a,-b),goal=top.high[1]-.5;H.drawOnly(w.ground,blocks);for(const s of blocks)w.ground.addBoxes(s.solid);w.ground.addBoxes(new Float64Array([feet[0]-.5,feet[1]-.3,feet[2]-.5,feet[0]+.5,feet[1],feet[2]+.5,3]));
  const go=(n,hands,forward)=>{for(let i=0;i<n;i++)w.advance(H.ask({forward,pressed:{hands:i?[false,false]:hands}}),1/60,1.6)},highest=h=>{let best=null;for(let p=-.4;p<1.3;p+=.2)for(let t=-1;t<1.1;t+=.5){v.yaw=yaw+t;v.pitch=p;l.look.x=-Math.sin(v.yaw)*Math.cos(p);l.look.y=Math.sin(p);l.look.z=-Math.cos(v.yaw)*Math.cos(p);l.fh.x=-Math.sin(v.yaw);l.fh.z=-Math.cos(v.yaw);const q=l.findGrip(h,true,true);if(q&&(!best||q.y>best.y))best={y:q.y,p,yaw:v.yaw}}return best};
  w.put(...feet,yaw);go(20,[false,false],0);let most=feet[1];for(let t=0,turn=0,tired=0;t<secs*60&&!(l.onGround&&l.pos.y>=goal);){let n=40,hands=[false,false],forward=1;
   if(l.mode==='hang'){const free=l.hands.findIndex(h=>h.state==='free'),k=free<0?l.hands[0].hold.y<l.hands[1].hold.y?0:1:free,q=free<0?null:highest(l.hands[k]);if(free>=0?q:tired++%2){hands[k]=true;if(q){v.pitch=q.p;v.yaw=q.yaw}n=70}else{v.yaw=yaw;v.pitch=.2;n=70}}
   else if(l.onGround){v.yaw=yaw;v.pitch=.1;const p={...l.pos};go(15,hands,1);t+=15;if(Math.hypot(l.pos.x-p.x,l.pos.z-p.z)<.1){const k=turn++%2,q=highest(l.hands[k]);if(q&&q.y>l.pos.y+.5){hands[k]=true;v.pitch=q.p;v.yaw=q.yaw;forward=0;n=40}}}
   go(n,hands,forward);t+=n;if(l.onGround||l.mode==='hang')most=Math.max(most,l.pos.y)}
  return +Math.min(1,(most-feet[1])/(goal-feet[1])).toFixed(2)}};0"""
WANTED={7:[[-7,3,.43],[-7,7,.85],[-6,-1,1.45]],5:[[2,2,2.37]]} # of each world some places, and how steep the steepest of the way up is to be: of those as steep, the broadest
t=None
for seed,wanted in WANTED.items():
    t=T(seed,320,200,init=SEEDED+UNPAINTED,beside=t); t.ev(ROOF)
    r=t.run("""const out=[];for(const [i,j,slope] of arg){const {blocks}=await Gen.ask('site',i,j),off=r=>Math.abs(r.slope-slope),run=Roof.runs(Roof.slats(blocks)).sort((a,b)=>+(off(a)-off(b)).toFixed(2)||b.low.half-a.low.half)[0];out.push(run&&off(run)<.05?{at:[i,j],slope:+run.slope.toFixed(2),rise:+(run.top.high[1]-run.low.low[1]).toFixed(1),up:Roof.climb(blocks,run,20)}:null)}return out""",wanted)
    for q in r: print(q,flush=True)
    assert all(r),'no such roof'; assert all(q['up']==1 for q in r); assert not t.errors(),t.errors()[:5]
t.end()
