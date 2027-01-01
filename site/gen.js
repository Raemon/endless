// Runs the Rust generator (generator.js holds it as base64). A few copies live in workers and build everything, and what they build
// is made ready to draw and to stand on before it is sent (site/shape.js). One more copy on this thread is for the odd quick question
// about a place nothing has been built for yet, and answers at once: `Gen.now`. The first question about new country can take it tens
// of milliseconds, so while walking ask the squares in land.js, or `Gen.ask`, and not this.
const Gen = (() => {
  const wrap = async (module, S) => {
    const shape = shaping(S), { VERTEX, SPOT } = S;
    const { exports: g } = await WebAssembly.instantiate(module);
    const floats = i => new Float32Array(g.memory.buffer, g.fptr(i), g.flen(i)).slice(), ints = i => new Uint32Array(g.memory.buffer, g.iptr(i), g.ilen(i)).slice(), raw = () => new Uint8Array(g.memory.buffer, g.bptr(), g.blen()).slice();
    const text = () => new TextDecoder().decode(new Uint8Array(g.memory.buffer, g.tptr(), g.tlen()));
    const four = (n = 4) => Array.from({ length: n }, (_, i) => floats(i));
    const spot = (x, z) => { g.spot(x, z); const f = new Float32Array(g.memory.buffer, g.fptr(1), SPOT.n), o = {}; for (const k in SPOT) if (k !== 'n') o[k] = f[SPOT[k]]; return o; };
    const run = {
      init: (seed, laws) => (g.init(seed, ...laws), {}),
      chunk: (x, z, size, n, lod) => {
        g.chunk(x, z, size, n, lod); const pos = floats(0), water = floats(2);
        return { pos, nor: floats(1), water, idx: ints(0), widx: ints(1), mat: raw(), lie: floats(4), ball: shape.ball(pos, 3), pool: water.length ? shape.ball(water, 6) : null, stands: shape.stands(floats(3), lod, x * size, z * size) };
      },
      rock: (x, y, z, size, firm) => {
        const solid = firm && run.body(x, y, z).solid; g.rock(x, y, z, size); const pos = floats(0), some = []; floats(2).forEach((is, k) => { if (is) some.push(k); }); return { pos, nor: shape.small(floats(1)), mat: raw(), idx: pos.length < 196605 ? Uint16Array.from(ints(0)) : ints(0), ball: shape.ball(pos, 3), some, from: floats(3), solid };
      },
      body: (x, y, z) => (g.body(x, y, z), { solid: shape.placed(floats(2), x * S.NEAR, z * S.NEAR) }),
      rocky: (x, z, size) => (g.rocky(x, z, size), { span: floats(0) }),
      buried: (x, z) => ({ is: !!g.buried(x, z) }),
      patch: (x, z, step, n, l = n) => (g.patch(x, z, step, n, l), { a: floats(0), b: floats(1) }),
      species: (i, j, slot, one, share) => { g.species(i, j, slot, one, share); const [radius, bare] = floats(1); return { ...shape.plant(floats(0), ints(0)), radius, bare, called: text().split('|') }; },
      leaves: (i, j, slot, kin, first) => (g.leaves(i, j, slot, kin, first), { px: raw() }),
      cobble: (i, j, seed) => (g.cobble(i, j, seed), { mesh: shape.creased(floats(0), .8) }),
      texture: k => (g.texture(k), { px: raw() }),
      kinds: (i, j) => (g.kinds(i, j), { kinds: raw() }),
      site: (i, j) => {
        g.site(i, j); const json = JSON.parse(text()), mesh = floats(0), blocks = floats(1);
        for (const h of json.hots) if (h.act === 'errand') h.e = run.errand(h.i ?? i, h.j ?? j, h.sd ?? json.seed, h.turn || 0).errand;
        return { json, parts: json.parts.map(p => shape.creased(mesh.subarray(p.o * VERTEX.n, (p.o + p.c) * VERTEX.n))), blocks: shape.squares(blocks, 24, [json.x, json.y, json.z]), panes: shape.panes(blocks) };
      },
      errand: (i, j, seed, turn) => (g.errand(i, j, seed, turn), { errand: JSON.parse(text()) }),
      creature: (kind, seed, i, j) => (g.creature(kind, seed, i, j), { parts: four().map(p => shape.creased(p)) }),
      fauna: (i, j, role, kin) => (g.fauna(i, j, role, kin), { json: JSON.parse(text()), parts: four(5).map(p => shape.creased(p, .3)) }),
      gift: (id, form, i, j) => (g.gift(id, form, i, j), { mesh: shape.creased(floats(0)) }),
      mountain: () => { g.mountain(); const start = JSON.parse(text()); g.relief(); return { start, h: floats(0), lie: [...floats(1)] }; },
      raised: (h, lie) => { g.room(h.length); new Float32Array(g.memory.buffer, g.fptr(0), h.length).set(h); g.raised(...lie); return {}; },
      caves: (x0, z0, size) => (g.caves(x0, z0, size), JSON.parse(text())),
      coast: () => { g.coast(); return JSON.parse(text()); },
      haunted: (x, z, r, phase, i, j) => (g.haunted(x, z, r, phase, i, j), {}),
      horror: seed => { g.horror(seed); const json = JSON.parse(text()), mesh = floats(0); let o = 0; return { json, parts: json.bones.map(b => shape.creased(mesh.subarray(o * VERTEX.n, (o += b.n) * VERTEX.n), .3)) }; },
      crowns: () => (g.crowns(), { map: raw() }),
      hearth: () => (g.hearth(), { pit: shape.creased(floats(0), .3), flame: shape.creased(floats(1), .3) }),
      replanted: (...square) => { const { stands, lie } = run.chunk(...square); return { stands, lie }; },
      growth: (kind, seed) => (g.growth(kind, seed), { mesh: shape.creased(floats(0), .3) }),
      person: (i, j, seed) => (g.person(i, j, seed), { mesh: shape.creased(floats(0)) }),
      /** The spot itself, or with `tries`, somewhere near it that is dry, not steep, and out of the woods if that can be had. And how high it is. */
      landing: (x, z, tries) => {
        for (let i = 60 - tries; i < 60; i++, x += 23, z += 11) { const { h, level, woods, slope } = spot(x, z); if (h > level + 1 && h > 1.5 && slope < .6 && !g.buried(x, z) && (i > 30 || woods < .55)) break; }
        return { x, z, y: g.height(x, z) };
      },
    };
    return { g, run, text, spot };
  };
  const text = atob(GENERATOR_WASM), bytes = new Uint8Array(text.length); for (let i = 0; i < bytes.length; i++) bytes[i] = text.charCodeAt(i);
  const module = WebAssembly.compile(bytes); // once, for all the copies
  const api = {}, waiting = new Map();
  let crew = [], local, next = 0;
  /** What a world would be like: its name and its laws. Any law given as less than 0 is left to the seed. */
  api.peek = async (seed, laws, mode) => { const w = await (api.spare ||= module.then(m => wrap(m, SHARED))); w.g.init(seed, ...laws); if (mode === 'horror') w.g.flood(); w.g.world(); return JSON.parse(w.text()); };
  api.start = async (seed, laws) => {
    const { g, run, text, spot } = await wrap(await module, SHARED);
    g.init(seed, ...laws);
    api.now = { height: g.height, water: g.water, rough: g.rough, kind: g.site_kind, spot, mood: (x, z) => { g.mood(x, z); return JSON.parse(text()); }, coast: run.coast };
    const body = `const shaping=${shaping},wrap=${wrap};let w;onmessage=async e=>{const{id,op,args,module}=e.data;if(module)w=await wrap(module,${JSON.stringify(SHARED)});
      const r=w.run[op](...args);const t=new Set(),find=v=>{if(ArrayBuffer.isView(v))t.add(v.buffer);else if(v&&typeof v==='object')for(const q of Object.values(v))find(q)};find(r);postMessage({id,r},[...t])}`;
    local = run; // used if workers can't start
    try {
      const compiled = await module, url = URL.createObjectURL(new Blob([body], { type: 'text/javascript' }));
      crew = Array.from({ length: Math.max(1, Math.min(touch ? 4 : 6, (navigator.hardwareConcurrency || 4) - 1)) }, () => { const w = new Worker(url); w.doing = []; w.onmessage = e => { const { id, r } = e.data; w.doing = w.doing.filter(j => j.id !== id); share(); waiting.get(id)?.(r); waiting.delete(id); }; return w; });
      await Promise.race([Promise.all(crew.map(w => send(w, 'init', [seed, laws], compiled))), new Promise((_, no) => { crew.forEach(w => { w.onerror = no; }); setTimeout(no, 12000); })]);
    } catch { crew.forEach(w => w.terminate()); crew = []; waiting.clear(); queue.length = 0; }
  };
  const send = (w, op, args, module) => new Promise(ok => { const id = next++; waiting.set(id, ok); hand(w, { id, op, args }, module); });
  const hand = (w, { id, op, args }, module) => { w.doing.push({ id, op }); w.postMessage({ id, op, args, module }); };
  /* What is asked waits here, and not with a worker, until one is about to be free: so what is wanted most is always next, however much was asked before it. A worker is given one thing beyond what it
     is at, or it would stand idle until this thread had time for it; but nothing is left waiting behind rock, which can take long. */
  const queue = [], homes = new Map(), SLOW = new Set(['rock', 'body', 'rocky', 'mountain']);
  const isFree = w => !w.doing.length || w.doing.length < 2 && !SLOW.has(w.doing[0].op);
  function share() {
    while (queue.length) {
      const free = crew.filter(isFree); if (!free.length) return; const w = free.reduce((a, b) => b.doing.length < a.doing.length ? b : a);
      // whoever has worked on a stretch of land knows it already: it is left to them, unless it is wanted a good deal more than what else there is
      let at = 0, best = Infinity; queue.forEach((j, i) => { const whose = homes.get(j.home), r = j.rank + (!j.home || whose === w ? 0 : whose ? .3 : .1); if (r < best) { best = r; at = i; } });
      const [j] = queue.splice(at, 1); if (j.home) { if (homes.size > 500) homes.clear(); homes.set(j.home, w); } hand(w, j);
    }
  }
  /** Asks a worker. */
  api.ask = (op, ...args) => api.wish({ op, args });
  /** The same, saying how soon it is wanted, the least `rank` first; what is merely asked has rank -1. `home` is a name for the stretch of land it is about, if that takes a while to get to know; `ofLand` says that nobody will want it who has left. */
  api.wish = ({ op, args, rank = -1, home, ofLand }) => new Promise(ok => { if (!crew.length) { setTimeout(() => ok(local[op](...args))); return; } const id = next++; waiting.set(id, ok); queue.push({ id, op, args, rank, home, ofLand }); share(); });
  /** Forgets what has been asked `ofLand` and not begun. It is never answered. */
  api.drop = () => { for (let i = queue.length; i--;) if (queue[i].ofLand) waiting.delete(queue.splice(i, 1)[0].id); };
  /** Says something to every copy, before whatever they are asked next. Gives what the one here answers. */
  api.tell = (op, ...args) => { for (const w of crew) send(w, op, args); return local[op](...args); };
  /** Makes the world one to climb. Its relief takes long to wear: one worker does it for all. Gives where one starts. */
  api.raise = async () => { if (!crew.length) return local.mountain().start; const { start, h, lie } = await api.ask('mountain'); api.tell('raised', h, lie); return start; };
  api.size = () => Math.max(1, crew.length);
  return api;
})();
