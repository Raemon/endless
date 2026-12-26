"""How much the eye goes up and down on the move: over flat ground, over rough hills and up and down rock steps; and that the view widens at a run."""
from browser import *
t=T(7,320,200); t.go(); t.step(5,.02)
r=t.ev("""(()=>{const hill=i=>{const q=Math.sin(i*12.9898)*43758.5453;return (q-Math.floor(q))*.35}, // flat pieces two metres across, as the country is drawn
 rough=(x,z)=>{const k=Math.floor(z/2),u=z/2-k;return hill(k)*(1-u)+hill(k+1)*u},steps=[];let y=.3;for(let i=1;i<40;i++){y=Math.max(.05,Math.min(.9,y+((i*7919%13)/13-.45)*.5));steps.push(-3,-1,-i*1.6-1.6,3,y,-i*1.6,1)}
 const rms=a=>Math.sqrt(a.reduce((s,v)=>s+v*v,0)/a.length),go=(floor,run,boxes)=>{const w=new Climb.Walk(floor,()=>-999),a=[];if(boxes)w.ground.addBoxes(new Float64Array(boxes));w.put(0,floor(0,0,0)+.01,0,0);
  for(let i=0;i<360;i++){w.advance({forward:1,right:0,run,jump:false,crouch:false,pressed:{jump:false,crouch:false,letGo:false,hands:[false,false]}},1/60,1.6);a.push(w.view.camera.position.y)}
  const b=a.slice(80),m=20;return {mm:+(1000*rms(b.slice(m,-m).map((v,i)=>v-b.slice(i,i+2*m+1).reduce((p,q)=>p+q)/(2*m+1)))).toFixed(1),jolt:+rms(b.slice(1,-1).map((v,i)=>(b[i+2]-2*v+b[i])*3600)).toFixed(1),wider:+w.widening.toFixed(3)}};
 return {walk:go(()=>0,false),run:go(()=>0,true),rough:go(rough,true),steps:go(()=>0,true,steps)}})()""")
for k,v in r.items(): print('%-6s %5.1f mm up and down, jolts of %4.1f m/s2, view %.2f times as wide'%(k,v['mm'],v['jolt'],v['wider']))
assert 3<r['walk']['mm']<9 and 4<r['run']['mm']<10 and r['rough']['jolt']<10 and r['steps']['jolt']<11 and r['run']['wider']>1.03 and abs(r['walk']['wider']-1)<.01
assert not t.errors(),t.errors()[:3]
