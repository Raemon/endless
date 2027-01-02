"""Hands lie on what they hold as it is drawn, and so does the edge that the mark is laid along: on a cliff of stones that lean every way, somebody hangs from one edge after another, and where their fingertips are is measured against the rock."""
from browser import *
t=T(7,320,200,init=SEEDED+UNPAINTED); t.go(); t.step(3,.02)
t.ev("""/** Hangs by the right hand from the middle of an edge, and by the left from beside it. */
 window.hangFrom=L=>{const q=limb.makeHold(L,(L.lo+L.hi)/2),f=Climb.drawnEdge(ground,q),at=[q.x+f.nx*.48,q.y-1.95,q.z+f.nz*.48];if(!limb.fits(...at,1.72))return false;walk.place(...at);limb.stamina=1;
  const reach=(hand,p,n)=>{for(let i=0;i<n;i++){const e=limb.eye;walk.me.yaw=Math.atan2(e.x-p.x,e.z-p.z);walk.me.pitch=Math.atan2(p.y-e.y,Math.hypot(p.x-e.x,p.z-e.z));if(i===1)walk.press.hands[hand]=true;limb.stamina=1;walk.tick(1/60)}};reach(1,q,16);if(limb.hands[1].state!=='grip')return false;reach(0,{x:q.x-f.nz*.3,y:q.y,z:q.z+f.nx*.3},45);return true};
 window.tips=i=>body.figure.hands.hands[i].fingers.map(f=>{const p=f[2].localToWorld(new Vector3(0,0,-.012));p.x+=org.x;p.z+=org.z;return H.offRock(p)});0""")
r=t.run("""const k=-1,[x,z]=[1747+.81*k,3449-.59*k];await H.stay(x,groundH(x,z)+.1,z);const m=walk.me,all=ground.ledgesNear(m.x,m.z,7,[],m.y+1.9,m.y+7).filter(L=>L.hi-L.lo>.08),out={hands:0,good:0,sunk:0,tips:0,marks:0,tilted:0,off:0,slips:0};
 const pushed=body.events.push;body.events.push=(...es)=>{out.slips+=es.filter(e=>e.type==='slip'&&e.reach).length;return pushed.apply(body.events,es)};
 for(let i=0;i<all.length&&out.hands<30;i+=3){if(!hangFrom(all[i]))continue;limb.hands.forEach((h,k)=>{if(h.state!=='grip')return;const d=tips(k),on=d.filter(v=>v>.003&&v<.02).length;out.hands++;out.tips+=d.length;out.sunk+=d.filter(v=>v<-.003).length;if(on>2)out.good++;
  // the edge the mark is laid along: on the rock, and tilted where that is
  const e=Climb.drawnEdge(ground,h.hold);if(!e.isFelt)return;out.marks++;const a=e.spots[0],b=e.spots[e.spots.length-1];if(Math.abs(a.y-b.y)>.1*Math.hypot(a.x-b.x,a.z-b.z))out.tilted++;out.off=Math.max(out.off,...e.spots.filter(s=>Math.abs(s.at)<.056).map(s=>Math.abs(H.offRock(new Vector3(s.x,s.y,s.z)))))})}
 // over a lip: the moment can be written down all the while, and what is held is given back as it was
 const w=new Climb.Walk(()=>0,()=>-999);w.ground.addBoxes(new Float64Array([-2,0,-3,2,1.9,-.6,1]));w.put(0,.01,0,0);w.view.pitch=.3;let over=0;for(let i=0;i<400;i++){const l=w.climber,hands=[i===10,i===20];w.advance(H.ask({forward:i>60?1:0,pressed:{hands}}),1/60,1.6);if(l.mode==='mantle'){over++;JSON.stringify(l.snapshot())}}out.over=over;
 return out""")
print(r,flush=True); assert r['over']>3 and not r['slips'],r; assert r['hands']>=20 and r['good']>=.9*r['hands'] and r['sunk']<=.05*r['tips'],r; assert r['marks']>=.9*r['hands'] and r['tilted']>2 and r['off']<.004,r
t.end()
