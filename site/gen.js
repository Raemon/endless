// Runs the Rust generator (generator.js holds it as base64). A few copies live in workers and do the heavy building;
// one more on this thread answers quick questions such as "how high is the ground here?" while walking.
const Gen = (() => {
  const wrap = async bytes => {
    const { instance: { exports: g } } = await WebAssembly.instantiate(bytes);
    const floats = i => new Float32Array(g.memory.buffer, g.fptr(i), g.flen(i)).slice(), ints = i => new Uint32Array(g.memory.buffer, g.iptr(i), g.ilen(i)).slice(), raw = () => new Uint8Array(g.memory.buffer, g.bptr(), g.blen()).slice();
    const text = () => new TextDecoder().decode(new Uint8Array(g.memory.buffer, g.tptr(), g.tlen()));
    const four = () => [0, 1, 2, 3].map(floats);
    const run = {
      init: (seed, laws) => (g.init(seed, ...laws), {}),
      chunk: (x, z, size, n, lod) => (g.chunk(x, z, size, n, lod), { pos: floats(0), nor: floats(1), water: floats(2), plants: floats(3), idx: ints(0), widx: ints(1), mat: raw(), blocks: floats(4) }),
      patch: (x, z, step, n) => (g.patch(x, z, step, n), { a: floats(0), b: floats(1) }),
      species: (i, j, slot, one) => (g.species(i, j, slot, one), { mesh: floats(0), radius: floats(1)[0] }),
      texture: k => (g.texture(k), { px: raw() }),
      site: (i, j) => (g.site(i, j), { json: JSON.parse(text()), mesh: floats(0), blocks: floats(1) }),
      creature: (kind, seed, i, j) => (g.creature(kind, seed, i, j), { parts: four() }),
      fauna: (i, j, role) => (g.fauna(i, j, role), { json: JSON.parse(text()), parts: four() }),
      gift: id => (g.gift(id), { mesh: floats(0) }),
    };
    return { g, run, text, floats };
  };
  const bytes = Uint8Array.from(atob(GENERATOR_WASM), c => c.charCodeAt(0));
  const api = {}, waiting = new Map();
  let crew = [], local, next = 0;
  /** What a world would be like: its name, a line about it, and its laws. Any law given as less than 0 is left to the seed. */
  api.peek = async (seed, laws) => { const w = await (api.spare ||= wrap(bytes)); w.g.init(seed, ...laws); w.g.world(); return JSON.parse(w.text()); };
  api.start = async (seed, laws) => {
    const here = await wrap(bytes), g = here.g;
    g.init(seed, ...laws);
    api.height = g.height; api.water = g.water; api.rough = g.rough; api.kind = g.site_kind;
    api.spot = (x, z) => { g.spot(x, z); const f = new Float32Array(g.memory.buffer, g.fptr(1), 10); return { h: f[0], level: f[1], bank: f[2], fx: f[3], fz: f[4], temp: f[5], woods: f[6], slope: f[7], dx: f[8], dz: f[9] }; };
    api.mood = (x, z) => { g.mood(x, z); return JSON.parse(here.text()); };
    api.errand = (i, j, s, turn) => { g.errand(i, j, s, turn); return JSON.parse(here.text()); };
    api.letter = s => { g.letter(s); return here.text(); };
    const body = `const wrap=${wrap};let w;onmessage=async e=>{const{id,op,args,bytes}=e.data;if(bytes)w=await wrap(bytes);
      const r=w.run[op](...args);const t=[];for(const v of Object.values(r)){if(ArrayBuffer.isView(v))t.push(v.buffer);else if(Array.isArray(v))for(const q of v)if(ArrayBuffer.isView(q))t.push(q.buffer)}
      postMessage({id,r},t)}`;
    local = here.run; // used if workers can't start
    try {
      const url = URL.createObjectURL(new Blob([body], { type: 'text/javascript' }));
      crew = Array.from({ length: Math.max(1, Math.min(4, (navigator.hardwareConcurrency || 4) - 1)) }, () => { const w = new Worker(url); w.load = 0; w.onmessage = e => { w.load--; waiting.get(e.data.id)?.(e.data.r); waiting.delete(e.data.id); }; return w; });
      await Promise.race([Promise.all(crew.map(w => send(w, 'init', [seed, laws], bytes))), new Promise((_, no) => { crew.forEach(w => { w.onerror = no; }); setTimeout(no, 12000); })]);
    } catch { crew = []; waiting.clear(); }
  };
  const send = (w, op, args, b) => new Promise(ok => { const id = next++; w.load++; waiting.set(id, ok); w.postMessage({ id, op, args, bytes: b }); });
  api.ask = (op, ...args) => crew.length ? send(crew.reduce((a, b) => b.load < a.load ? b : a), op, args) : new Promise(ok => setTimeout(() => ok(local[op](...args))));
  api.size = () => Math.max(1, crew.length);
  return api;
})();
