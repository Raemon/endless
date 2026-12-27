"""Finds names the page's scripts use but nobody declares, or that two of them do. They share one scope and have no imports, so only this or a crash will tell."""
import os,re,subprocess,sys,tempfile
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); SITE=os.path.join(ROOT,'site'); PAGE=open(os.path.join(SITE,'index.html')).read()
ours=[f for f in re.findall(r'<script src="([^"]+)"',PAGE) if f not in('three.min.js','climber.js','generator.js')]
with tempfile.TemporaryDirectory() as d:
    all_=os.path.join(d,'all.js'); known=os.path.join(d,'known.d.ts')
    open(all_,'w').write('\n'.join(open(os.path.join(SITE,f)).read() for f in ours)); open(known,'w').write('declare var THREE:any, Climb:any, GENERATOR_WASM:any, SHARED:any;')
    out=subprocess.run([os.path.join(ROOT,'climber/node_modules/.bin/tsc'),'--noEmit','--allowJs','--checkJs','--target','es2022','--lib','es2022,dom',all_,known],capture_output=True,text=True).stdout
made=[]; lost=sorted(set(re.findall(r"error TS(?:2304|2552|18004|2451|2393|2300): (.*)",out))-{"Cannot redeclare block-scoped variable '%s'."%n for n in('frames','open')}); # the page's own, which may be hidden
for f in ours: made+=re.findall(r'^(?:async )?function (\w+)',open(os.path.join(SITE,f)).read(),re.M)
lost+=['Two functions called %s.'%n for n in sorted(set(made)) if made.count(n)>1] # which nothing complains of: the later is taken
print(len(ours),'scripts;',lost or 'every name is declared'); sys.exit(bool(lost))
