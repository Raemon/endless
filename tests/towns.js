// Counts blocks and times the building of towns and houses in WebAssembly, as a worker would. node towns.js [worlds] [generator.js]
const fs = require('fs'), path = require('path');
const file = process.argv[3] || path.join(__dirname, '../site/generator.js'), worlds = +process.argv[2] || 4;
const bytes = Buffer.from(fs.readFileSync(file, 'utf8').match(/GENERATOR_WASM="([^"]+)"/)[1], 'base64');
const middle = a => a.sort((x, y) => x - y)[a.length >> 1], line = a => `median ${middle(a).toFixed(1)}, most ${a[a.length - 1].toFixed(1)}`;
WebAssembly.instantiate(bytes).then(({ instance: { exports: g } }) => {
  const by = {};
  for (let w = 1; w <= worlds; w++) {
    g.init(w, -1, -1, -1, -1, -1, -1, -1, -1);
    for (let i = -8; i < 8; i++) for (let j = -8; j < 8; j++) {
      const kind = g.site_kind(i, j); if (!kind) continue;
      g.site(i, j); // the first time also works out the land
      const t = performance.now(); g.site(i, j); const ms = performance.now() - t, n = g.flen(1) / 12;
      const json = JSON.parse(new TextDecoder().decode(new Uint8Array(g.memory.buffer, g.tptr(), g.tlen()))); if (n) (by[json.kind] ||= []).push([n, ms]);
    }
  }
  for (const [k, v] of Object.entries(by)) console.log(`${k.padEnd(9)} ${String(v.length).padStart(3)}  blocks: ${line(v.map(q => q[0]))}  ms: ${line(v.map(q => q[1]))}`);
});
