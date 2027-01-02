"""Every check that plays the game, each short enough to wait for, side by side. None may take longer than LONGEST: split it, or do without it.

  python3 all.py [words]        only those with one of these words in them        python3 all.py --list     what there is, as JSON, for the checks before a deployment"""
import concurrent.futures,json,os,subprocess,sys,time
LONGEST=90 # seconds, on a slow machine; they are meant to take less than a minute
CHECKS=['smoke.py','sound.py','exert.py','starting.py','hands.py','holds.py','edges.py','grips.py','masonry.py','roofs.py','aim.py','far.py','groping.py','label.py','leap.py','cling.py','head.py','rooms.py','bounce.py','footing.py','indoors.py','saving.py back','saving.py roll','moment.py climb','moment.py chase',
 'puzzles.py 7 wheels figure bells','puzzles.py 7 tally scales mirrors','puzzles.py 7 shade rings','puzzles.py 7 flow','puzzles.py 7 push latch cairn','puzzles.py 7 slab earth','puzzles.py 7 carry','puzzles.py 7 errand',
 'pause.py pausing','pause.py knobs','pause.py more_knobs','pause.py presets','horror.py wood','horror.py creeping','horror.py hunt','chains.py stone fire','chains.py hunt',
 'mountain.py 7 shore,crawl','mountain.py 7 gallery','mountain.py 7 fall','company.py people','company.py things','company.py animals']

def check(what):
    t=time.time()
    try: p=subprocess.run([sys.executable,'-u',*what.split()],cwd=os.path.dirname(os.path.abspath(__file__)),capture_output=True,text=True,timeout=LONGEST); said,ok=p.stdout+p.stderr,p.returncode==0
    except subprocess.TimeoutExpired as e: said,ok=(e.stdout or b'').decode()+'\ntook too long',False
    print('%-9s %3.0f s  %s'%('ok' if ok else 'NOT OK',time.time()-t,what),flush=True)
    if not ok: print(said[-3000:],flush=True)
    return ok

if __name__=='__main__':
    words=sys.argv[1:]
    if words==['--list']: print(json.dumps(CHECKS)); sys.exit()
    todo=[c for c in CHECKS if c==' '.join(words)] or [c for c in CHECKS if not words or any(w in c for w in words)]
    with concurrent.futures.ThreadPoolExecutor(max(1,(os.cpu_count() or 4)//2)) as pool: sys.exit(not all(list(pool.map(check,todo))))
