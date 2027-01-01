// Fingerprints of what the generator makes and shape.js makes ready, over a spread of worlds and places: node same.js [site directory] [part of 4]
// Run it on two builds; where the worlds are the same, so are the lines.   diff <(node same.js ../../main/site) <(node same.js)
const fs = require('fs'), path = require('path'), { createHash } = require('crypto'), dir = path.resolve(process.argv[2] || path.join(__dirname, '../site')), part = process.argv[3];
const read = f => fs.readFileSync(path.join(dir, f), 'utf8'), code = read('generator.js') + read('shape.js') + read('gen.js');
const { wrap, bytes, shared } = new Function(code.replace('return api;', 'return { wrap: (b, s) => (b.length ? WebAssembly.compile(b) : Promise.resolve(b)).then(m => wrap(m, s)), bytes, shared: typeof SHARED === "undefined" ? null : SHARED };') + '; return Gen;')();
const N = -1, WORLDS = [[7, [N, N, N, N, N, N, N, N]], [12, [.8, .9, N, N, N, N, N, .6]], [3, [.3, .2, .8, .9, .7, .9, .2, .9]], [90210, [.9, .5, .1, .5, .2, .1, .9, 0]]];
(async () => {
  for (const [w, [seed, laws]] of WORLDS.entries()) {
    if (part !== undefined && +part !== w) continue; const { g, run, text } = await wrap(bytes, shared); run.init(seed, laws); g.world(); const sums = {};
    const add = v => { if (ArrayBuffer.isView(v)) sum.update(v.constructor.name).update(new Uint8Array(v.buffer, v.byteOffset, v.byteLength)); else if (v && typeof v === 'object') for (const k in v) { sum.update(k); add(v[k]); } else sum.update(String(v)); };
    let sum; const note = (name, v) => { sum = sums[name] ||= createHash('sha256'); add(v); }; note('laws', text());
    for (const [x, z] of [[0, 0], [5, -7], [-40, 33], [100003, -70001]]) for (let lod = 0; lod < 6; lod++) for (const d of [0, 1]) note('chunk' + lod, run.chunk((x >> lod) + d, z >> lod, 96 * 2 ** lod, 48, lod));
    for (const [x, z] of [[0, 0], [900, -1300], [-5000, 2600]]) { note('patch', run.patch(x, z, 2, 96)); note('landing', [run.landing(x, z, 0), run.landing(x, z, 60)]); for (let k = 0; k < 400; k++) { const px = x + k % 20 * 61, pz = z + (k / 20 | 0) * 53; g.spot(px, pz); note('spot', [g.height(px, pz), g.water(px, pz), g.rough(px, pz), g.buried(px, pz), new Float32Array(g.memory.buffer, g.fptr(1), 10)]); if (k % 40 === 0) { g.mood(px, pz); note('mood', text()); } } }
    for (let i = -16; i < 16; i++) for (let j = -16; j < 16; j++) { const q = run.rocky(i, j, 64); note('rocky', q); if ((i * 7 + j) % 5 || q.span[0] >= q.span[1]) continue; for (const s of [16, 64]) for (let y = Math.floor(q.span[0] / s), n = 0; y * s < q.span[1] && n < 3; y++, n++) note('rock' + s, run.rock(i * 64 / s, y, j * 64 / s, s)); }
    for (let i = -7; i <= 7; i++) for (let j = -7; j <= 7; j++) { note('kinds', g.site_kind(i, j)); note(g.site_kind(i, j) === 2 ? 'towns' : 'sites', run.site(i, j)); } note('kinds', [run.kinds(0, 0), run.kinds(-4, 9)]);
    for (const [i, j] of [[0, 0], [2, -3], [-6, 5], [40, 11]]) {
      for (let slot = 0; slot < 6; slot++) for (let one = 0; one < (slot < 3 ? 9 : 6); one += 2) note('species', run.species(i, j, slot, one, one % 4 ? .3 : 1)); for (let slot = 0; slot < 5; slot++) note('leaves', run.leaves(i, j, slot, slot < 3 ? 0 : 1, 1));
      for (const [role, kin] of [[0, 0], [0, 1], [0, 2], [1, 0]]) note('fauna', run.fauna(i, j, role, kin)); for (const [k, s] of [[3, 1], [3, 2], [7, 1]]) note('creature', run.creature(k, s, i, j));
      for (let k = 0; k < 9; k++) note('gift', run.gift(k, k * 7919 + 5, i * 5, j * 5)); for (let k = 0; k < 6; k++) note('person', run.person(i * 5, j * 5, 1000 + k * 77)); for (let k = 0; k < 4; k++) { note('cobble', run.cobble(i, j, k * 7717)); note('errand', run.errand(i, j, k * 77, k & 1)); }
    }
    for (let k = 0; !w && k < 9; k++) note('texture', run.texture(k)); for (const k in sums) console.log(seed, k.padEnd(9), sums[k].digest('hex').slice(0, 24));
  }
})();
