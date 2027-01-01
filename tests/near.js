// Whether two builds of the generator make the same country, and if not quite, by how much they differ: node near.js old/generator.js [new/generator.js] [world 0 to 5]
// For changes that only make it quicker. Buffers of different lengths are counted apart: a plant or a stone that one has and the other has not.
const fs = require('fs'), path = require('path'), [, , was, is = path.join(__dirname, '../site/generator.js'), part] = process.argv;
const load = async f => (await WebAssembly.instantiate(f.endsWith('.wasm') ? fs.readFileSync(f) : Buffer.from(/GENERATOR_WASM="([^"]+)"/.exec(fs.readFileSync(f, 'utf8'))[1], 'base64'))).instance.exports;
const N = -1, WORLDS = [[7, [N, N, N, N, N, N, N, N]], [12, [.8, .9, N, N, N, N, N, .6]], [3, [.3, .2, .8, .9, .7, .9, .2, .9]], [90210, [.9, .5, .1, .5, .2, .1, .9, 0]], [7, [N, N, N, N, N, N, N, N], 'mountain'], [21, [N, N, N, N, N, N, N, N], 'haunted']];
(async () => {
  const gens = [await load(was), await load(is)]; let bad = 0;
  for (const [w, [seed, laws, how]] of WORLDS.entries()) {
    if (part !== undefined && +part !== w) continue; for (const g of gens) { g.init(seed, ...laws); if (how === 'mountain') g.mountain(); if (how === 'haunted') { g.coast(); const { wood: w } = JSON.parse(Buffer.from(g.memory.buffer, g.tptr(), g.tlen()).toString()); g.haunted(w.x, w.z, 300, w.phase, w.i, w.j); } }
    const sums = {}, all = g => [0, 1, 2, 3, 4].map(i => new Float32Array(g.memory.buffer, g.fptr(i), g.flen(i))).concat([0, 1].map(i => new Uint32Array(g.memory.buffer, g.iptr(i), g.ilen(i))), [new Uint8Array(g.memory.buffer, g.bptr(), g.blen())]);
    const ask = (op, of, ...args) => {
      const ms = [], r = gens.map(g => { const t = performance.now(), v = g[op](...args); ms.push(performance.now() - t); return v === undefined ? of.map(i => all(g)[i]) : [[+v]]; }), q = sums[op + (op === 'chunk' ? args[4] : op === 'rock' ? args[3] : '')] ||= { n: 0, lengths: 0, worst: 0, off: 0, was: 0, is: 0 }; q.n++; q.was += ms[0]; q.is += ms[1];
      r[0].forEach((a, k) => { const b = r[1][k]; if (a.length !== b.length) { q.lengths++; return; } for (let i = 0; i < a.length; i++) { const d = Math.abs(a[i] - b[i]); if (d > 1e-3) q.off++; if (d > q.worst || d !== d) q.worst = d; } });
    };
    for (const [x, z] of [[0, 0], [5, -7], [-40, 33], [10003, -7001]]) for (let lod = 0; lod < 7; lod++) for (const d of [0, 1]) ask('chunk', [0, 1, 2, 3, 4, 5, 6, 7], (x >> lod) + d, z >> lod, 96 * 2 ** lod, 48, lod);
    for (const [x, z] of [[0, 0], [900, -1300], [-5000, 2600]]) { ask('patch', [0, 1], x, z, 2, 96, 96); for (let k = 0; k < 300; k++) { const px = x + k % 20 * 61, pz = z + (k / 20 | 0) * 53; ask('spot', [1], px, pz); ask('height', [], px, pz); ask('water', [], px, pz); ask('rough', [], px, pz); } }
    for (let i = -2; i < 2; i++) for (let j = -2; j < 2; j++) { ask('rocky', [0], i, j, 64); ask('rocky', [0], i, j, 256); const g = gens[0], h = g.height(i * 64 + 32, j * 64 + 32); for (const s of [16, 64]) ask('rock', [0, 1, 2, 3, 5, 7], i * 64 / s, Math.floor(h / s), j * 64 / s, s); ask('body', [2], i * 4, Math.floor(h / 16), j * 4); }
    for (let i = -4; i <= 4; i++) for (let j = -4; j <= 4; j++) { ask('site_kind', [], i, j); ask('site', [0, 1], i, j); }
    console.log('world', w); for (const [k, q] of Object.entries(sums)) { console.log('  ' + k.padEnd(10), String(q.n).padStart(5), 'asked;', q.lengths, 'of other lengths; differ by', q.worst.toPrecision(3), 'at most, by over a millimetre', q.off, `; ${(q.was / q.n).toFixed(2)} ms was, ${(q.is / q.n).toFixed(2)} is`); bad += q.lengths; }
  }
  console.log(bad ? 'NOT THE SAME' : 'same');
})();
