#!/bin/sh
# gen/ (Rust -> WebAssembly) -> site/generator.js, and climber/ (TypeScript) -> site/climber.js
set -e
cd "$(dirname "$0")"
(cd climber && { [ -d node_modules ] || npm ci --silent; } && npm run --silent build)
cd gen
cargo build --release --target wasm32-unknown-unknown
node - target/wasm32-unknown-unknown/release/gen.wasm > ../site/generator.js <<'E'
const wasm = require('fs').readFileSync(process.argv[2]);
WebAssembly.instantiate(wasm).then(({ instance: { exports: g } }) => {
  g.init(0, ...Array(8).fill(-1)); g.shared(); const shared = Buffer.from(g.memory.buffer, g.tptr(), g.tlen()).toString();
  console.log(`// Built from the Rust sources by build.sh. Do not edit.\nconst SHARED=${shared};\nconst GENERATOR_WASM="${wasm.toString('base64')}";`);
});
E
