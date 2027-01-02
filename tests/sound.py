"""Listens to places without waiting for them: each is played faster than it would be heard, and measured. In calm weather there must be real silence between the sounds, and what does go on must not be a hiss.

  python3 sound.py [directory]        with a directory, writes what it heard there, to be listened to"""
import base64,concurrent.futures,os,sys,wave
from playwright.sync_api import sync_playwright
SITE=os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),'site'); LONG=60 # seconds of each
CALM=dict(rain=0,wind=.2,woods=.3,snow=0,day=1,dawn=0,night=0,stream=0,lake=0,sea=0,warm=1,damp=0,roof=0,cave=0,dread=0)
PLACES=dict(meadow={},woods=dict(woods=.9,wind=.4),gale=dict(wind=1,woods=.5,dread=1),night=dict(day=0,night=1,woods=.6,damp=.8),lake=dict(lake=1),sea=dict(sea=1,wind=.4,dread=1),stream=dict(stream=.4,dread=1),torrent=dict(stream=1,dread=1),rain=dict(rain=1,wind=.6,dread=1),indoors=dict(rain=1,wind=.6,roof=1),cave=dict(cave=1),maker=dict(hum=.05),walk=dict(walk='grass'),climb=dict(climb=1),dread=dict(dread=1,woods=1))
# where there is dread there is neither music nor life, so that what is asked about is all there is to hear
# for every quarter of a second, how loud it is, in decibels; of all of it, what share is above 5 kHz; the highest peak; how uneven it is between 1.2 and 4 kHz from one hundredth of a second to the next, about .2 for plain noise; and the loudest of those
PLAY="""async([place,n])=>{const rate=44100,ac=new OfflineAudioContext(2,rate*n,rate);window.AudioContext=function(){return ac};
 Snd.start();await Snd.ready;Snd.region(3);for(let t=.1;t<n;t+=.1)ac.suspend(t).then(()=>{Snd.ambience(place);if(place.hum)Snd.hum(place.hum,0);if(place.walk&&Math.round(t*10)%5==0)Snd.step(0,0,place.walk);if(place.climb&&Math.round(t*10)%6==0){Snd.take('grip',.15);Snd.take(['foot','scrape','grit','grunt','heave','hup','breath','gasp','pant'][Math.round(t*10)/6%9],.12)}ac.resume()});
 const b=await ac.startRendering(),[L,R]=[b.getChannelData(0),b.getChannelData(1)],q=rate/4,db=[];let peak=0;
 for(let s=0;s<n*4;s++){let e=0;for(let i=s*q;i<(s+1)*q;i++){e+=(L[i]**2+R[i]**2)/2;peak=Math.max(peak,Math.abs(L[i]),Math.abs(R[i]))}db.push(10*Math.log10(e/q+1e-12))}
 const c=new OfflineAudioContext(1,L.length,rate),s=c.createBufferSource();s.buffer=b;let to=s;for(let i=0;i<2;i++){const f=c.createBiquadFilter();f.type='highpass';f.frequency.value=5000;to.connect(f);to=f}to.connect(c.destination);s.start();
 const e=new OfflineAudioContext(1,L.length,rate),q2=e.createBufferSource();q2.buffer=b;let z=q2;for(const [type,f] of [['highpass',1200],['highpass',1200],['lowpass',4000],['lowpass',4000]]){const g=e.createBiquadFilter();g.type=type;g.frequency.value=f;z.connect(g);z=g}z.connect(e.destination);q2.start();
 const M=(await e.startRendering()).getChannelData(0),few=[];for(let i=rate*4;i+441<=M.length;i+=441){let s=0;for(let k=0;k<441;k++)s+=M[i+k]**2;few.push(Math.sqrt(s/441))}const mean=few.reduce((a,b)=>a+b)/few.length,uneven=mean&&Math.sqrt(few.reduce((a,b)=>a+(b-mean)**2,0)/few.length)/mean,shrill=20*Math.log10(Math.max(...few)+1e-6);
 const H=(await c.startRendering()).getChannelData(0);let high=0,all=0;for(let i=0;i<L.length;i++){high+=H[i]**2;all+=((L[i]+R[i])/2)**2}
 const pcm=new Int16Array(L.length*2);for(let i=0;i<L.length;i++){pcm[i*2]=Math.max(-1,Math.min(1,L[i]))*32767;pcm[i*2+1]=Math.max(-1,Math.min(1,R[i]))*32767}
 let text='';const bytes=new Uint8Array(pcm.buffer);for(let i=0;i<bytes.length;i+=32768)text+=String.fromCharCode(...bytes.subarray(i,i+32768));
 return {db,peak,uneven,shrill,bright:all&&high/all,pcm:btoa(text)}}"""

def hear(name):
    with sync_playwright() as p:
        b=p.chromium.launch(); g=b.new_page(); g.route('**/*',lambda q:q.fulfill(path=os.path.join(SITE,'climbing.mp3')) if 'climbing' in q.request.url else q.fulfill(body='',content_type='text/html')); g.goto('http://w.test/'); g.add_script_tag(content='const Q={volume:1};Date.now=()=>12345;'); g.add_script_tag(path=os.path.join(SITE,'sound.js')); h=g.evaluate(PLAY,[{**CALM,**PLACES[name]},LONG]); b.close(); return h

with concurrent.futures.ThreadPoolExecutor(max(1,min(4,(os.cpu_count() or 4)//2))) as pool: heard=dict(zip(PLACES,pool.map(hear,PLACES)))
wrong=[]
for name,h in heard.items():
    db=sorted(h['db'][8:]); quiet=sum(v<-60 for v in db)/len(db); mid,loud=db[len(db)//2],db[int(len(db)*.95)]
    print('%-8s half the time under %4.0f dB, loudest %4.0f dB, peak %.2f, silent %3.0f%%, above 5 kHz %.2f%%, uneven %.2f, shrill %3.0f dB'%(name,mid,loud,h['peak'],quiet*100,h['bright']*100,h['uneven'],h['shrill']))
    if len(sys.argv)>1:
        with wave.open(os.path.join(sys.argv[1],name+'.wav'),'wb') as w: w.setnchannels(2); w.setsampwidth(2); w.setframerate(44100); w.writeframes(base64.b64decode(h['pcm']))
    if name in('meadow','night','lake','cave','maker','dread') and quiet<.2: wrong.append(name+' is never quiet')
    if h['bright']>.05: wrong.append(name+' hisses')
    if name in('rain','stream','torrent') and h['uneven']<.45: wrong.append(name+' is plain noise')
    if name=='night' and not -58<h['shrill']<-38: wrong.append('crickets are too faint or too loud')
    if h['peak']>.5: wrong.append(name+' is too loud')
    if name in('walk','climb') and h['peak']<.01: wrong.append(name+' cannot be heard')
    if name in('gale','sea','torrent','rain') and mid<-60: wrong.append(name+' cannot be heard')
assert not wrong,wrong
