"""What is heard of a climber: goes up a tall wall with many rails, tiring, slips, leaps and pulls over the top. Hands are heard on the rock every time, a voice only now and then, and never the same take twice running."""
from browser import *
t=T(7,320,200); t.go(); t.run("await Snd.ready"); t.step(10,.02)
r=t.run("""const l=walk.limb,m=walk.me,x=m.x,z=m.z,y=Gen.now.height(x,z),said=[],take=Snd.take;let grabs=0;const emit=l.emit;l.emit=function(type,...a){if(type==='grab')grabs++;return emit.call(this,type,...a)};
 Snd.take=(what,...a)=>{said.push([what,time,a[0]]);return take(what,...a)};
 const played=[],start=AudioBufferSourceNode.prototype.start;AudioBufferSourceNode.prototype.start=function(t,from,len){if(this.buffer?.duration>20)played.push(from);return start.call(this,t,from,len)};
 const rails=[];for(let h=1.2;h<60;h+=.55)rails.push(x-2,y+h-.1,z-3,x+2,y+h,z-2.9,1);walk.ground.addBoxes(new Float64Array([x-2,y-3,z-5,x+2,y+60,z-3,1,...rails]));
 const run=n=>{for(let i=0;i<n;i++)walk.tick(1/60)},from=()=>{const k=said.length;return ()=>said.slice(k).map(s=>s[0])};
 walk.place(x,y+.05,z-2.3);m.yaw=0;m.pitch=.5;run(60);H.key('KeyW',1);const t0=time;let fresh=0;
 for(let i=0;i<60*60&&l.pos.y<y+50;i++){if(i%24===0)walk.press.hands[i/24%2]=true;if(l.mode==='hang'&&i<1800)l.stamina=Math.max(l.stamina,.8);else if(l.mode==='hang')l.stamina=Math.max(l.stamina,.3);if(i===1800)fresh=said.length;walk.tick(1/60)}
 H.key('KeyW',0);const o={secs:time-t0,high:l.pos.y-y,mode:l.mode,grabs,said:said.slice(),fresh};
 let got=from();l.stamina=.9;walk.press.jump=true;H.key('Space',1);run(6);H.key('Space',0);run(2);o.leap=got();o.twice=played.filter((p,i)=>p>14.7&&p<17&&played.slice(0,i).findLast(q=>q>14.7&&q<17)===p).length;o.played=played.length;return o""")
VOICE={'grunt','heave','hup','breath','gasp','pant'}; said=r['said']; count={k:sum(s[0]==k for s in said) for k in {s[0] for s in said}}
voices=[s[1] for s in said if s[0] in VOICE]; gaps=[b-a for a,b in zip(voices,voices[1:])]
print('%.0f s, %.0f m up, %d holds, ends in %s'%(r['secs'],r['high'],r['grabs'],r['mode'])); print(count); print('voice at',[round(v-said[0][1],1) for v in voices]); print('a leap:',r['leap'])
assert r['grabs']>15 and count['grip']==r['grabs'] and count.get('foot',0)>5 and count.get('scrape',0)<r['grabs']
assert 'gasp' not in count # nothing slipped
assert 1<=len(voices)<=r['secs']/4 and all(g>=1 for g in gaps)
assert 'foot' in r['leap'] and r['played']>50 and not r['twice'] # of the hands', which are heard most
t.end()
