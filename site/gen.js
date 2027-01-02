// Runs the Rust generator (generator.js holds it as base64). A few copies live in workers and build everything, and what they build
// is made ready to draw and to stand on before it is sent (site/shape.js). One more copy on this thread is for the odd quick question
// about a place nothing has been built for yet, and answers at once: `Gen.now`. The first question about new country can take it tens
// of milliseconds, so while walking ask the squares in land.js, or `Gen.ask`, and not this.
// What is asked waits here until a worker is nearly free, and the nearest thing goes first: `Gen.from(metres).ask(…)` says how far off it is, and `Gen.ask(…)` that it is wanted at once.
const Gen = (() => {
  const wrap = async (bytes, S) => {
    const shape = shaping(S), { VERTEX, SPOT } = S;
    const { instance: { exports: g } } = await WebAssembly.instantiate(bytes);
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
      patch: (x, z, step, n) => (g.patch(x, z, step, n), { a: floats(0), b: floats(1) }),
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
      mountain: () => { g.mountain(); return JSON.parse(text()); },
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
  const bytes = Uint8Array.from(atob(GENERATOR_WASM), c => c.charCodeAt(0));
  const api = {}, waiting = new Map();
  const once = make => { let made; return () => made ??= make(); };
  let crew = [], local, next = 0, line = [];
  const AHEAD = 2; // how many things a worker is given at once: one to do and one to go on with
  /** What a world would be like: its name and its laws. Any law given as less than 0 is left to the seed. */
  api.peek = async (seed, laws, mode) => { const w = await (api.spare ||= wrap(bytes, SHARED)); w.g.init(seed, ...laws); if (mode === 'horror') w.g.flood(); w.g.world(); return JSON.parse(w.text()); };
  /** The workers, started the first time they are wanted. Gives whether there are any. */
  api.crewed = once(async () => {
    const body = `const shaping=${shaping},wrap=${wrap};let w;onmessage=async e=>{const{id,op,args,bytes}=e.data;if(bytes)w=await wrap(bytes,${JSON.stringify(SHARED)});
      const r=w.run[op](...args);const t=new Set(),find=v=>{if(ArrayBuffer.isView(v))t.add(v.buffer);else if(v&&typeof v==='object')for(const q of Object.values(v))find(q)};find(r);postMessage({id,r},[...t])}`;
    let all = []; try {
      const url = URL.createObjectURL(new Blob([body], { type: 'text/javascript' }));
      all = Array.from({ length: Math.max(1, Math.min(4, (navigator.hardwareConcurrency || 4) - 1)) }, () => { const w = new Worker(url); w.load = 0; w.onmessage = e => { w.load--; const ok = waiting.get(e.data.id); waiting.delete(e.data.id); hire(); ok?.(e.data.r); }; return w; });
      await Promise.race([Promise.all(all.map(w => send(w, 'init', [0, LAWLESS], bytes))), new Promise((_, no) => { all.forEach(w => { w.onerror = no; }); setTimeout(no, 12000); })]); crew = all;
    } catch { all.forEach(w => w.terminate()); waiting.clear(); }
    hire(); return crew.length > 0;
  });
  const LAWLESS = SHARED.LAWS.map(() => -1);
  let holding = null;
  /** Turns the workers to a world, and tells them what they must know of it first. What was asked of another is dropped. */
  api.gather = (id, seed, laws, tells = []) => {
    if (holding === id) return; holding = id; line = line.filter(q => q.op === 'texture'); columns.clear();
    for (const w of crew) { send(w, 'init', [seed, laws]); for (const [op, ...args] of tells) send(w, op, args); }
  };
  api.start = async (id, seed, laws) => {
    const [{ g, run, text, spot }] = await Promise.all([wrap(bytes, SHARED), api.crewed()]);
    g.init(seed, ...laws); api.told = [];
    api.now = { height: g.height, water: g.water, rough: g.rough, kind: g.site_kind, spot, mood: (x, z) => { g.mood(x, z); return JSON.parse(text()); }, coast: run.coast };
    local = run; // used if workers can't start
    api.gather(id, seed, laws); hire();
  };
  api.source = String(wrap);
  const send = (w, op, args, b) => new Promise(ok => { const id = next++; w.load++; waiting.set(id, ok); w.postMessage({ id, op, args, bytes: b }); });
  /** Which column of rock a question is about. Whoever was asked about it last remembers it, and need not work it out again. */
  const columnOf = (op, args) => op === 'rocky' ? args.join() : op === 'rock' ? [args[0], args[2], args[3]].join() : null;
  const columns = new Map();
  /** Gives out what is waiting, the nearest first; but leaves a column of rock to whoever knows it, if there is anything else to do. */
  function hire() {
    while (line.length) {
      if (!crew.length) { if (local) for (const q of line.splice(0)) setTimeout(() => q.ok(local[q.op](...q.args))); return; }
      const w = crew.reduce((a, b) => b.load < a.load ? b : a); if (w.load >= AHEAD) return;
      const isOthers = q => q.column && (columns.get(q.column) ?? w) !== w, k = Math.max(0, line.findIndex(q => !isOthers(q))), [q] = line.splice(k, 1);
      if (q.column) { if (columns.size > 400) columns.clear(); columns.set(q.column, w); }
      send(w, q.op, q.args).then(q.ok);
    }
  }
  /* What ahead.js had made before it was asked for. Each answer is given once, for whoever gets it may change it. */
  let stock = [];
  api.stock = all => { stock = all; api.served = 0; };
  const inStock = (op, args) => { const k = stock.length && JSON.stringify([op, ...args]), s = k && stock.find(s => s.answers.has(k)); if (!s) return null; const r = s.answers.get(k); s.answers.delete(k); api.served++; return Promise.resolve(r); };
  const askFrom = (far, op, args) => inStock(op, args) ?? api.work(far, op, args);
  /** Has it worked out, whether or not it has been before. */
  api.work = (far, op, args) => new Promise(ok => { let k = line.length; while (k && line[k - 1].far > far) k--; line.splice(k, 0, { far, op, args, ok, column: columnOf(op, args) }); hire(); });
  api.ask = (op, ...args) => askFrom(-1, op, args);
  api.from = far => ({ ask: (op, ...args) => askFrom(far, op, args) });
  /** Forgets what is waiting of some kinds: whoever asked is gone, and will never look at the answer. */
  api.forget = (...ops) => { line = line.filter(q => !ops.includes(q.op)); };
  /** Says something to every copy, before whatever they are asked next. Gives what the one here answers. */
  api.tell = (op, ...args) => { const k = JSON.stringify([op, ...args]); stock = stock.filter(s => !s.tells || s.tells.some(t => JSON.stringify(t) === k)); api.told = [...api.told.filter(t => t[0] !== op), [op, ...args]]; for (const w of crew) send(w, op, args); return local[op](...args); };
  api.size = () => Math.max(1, crew.length);
  return api;
})();
