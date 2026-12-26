#!/bin/sh
# gen/ (Rust -> WebAssembly) -> site/generator.js, and climber/ (TypeScript) -> site/climber.js
set -e
cd "$(dirname "$0")"
(cd climber && { [ -d node_modules ] || npm ci --silent; } && npm run --silent build)
cd gen
cargo build --release --target wasm32-unknown-unknown
{
  echo '// Built from the Rust sources by build.sh. Do not edit.'
  printf 'const GENERATOR_WASM="'
  base64 < target/wasm32-unknown-unknown/release/gen.wasm | tr -d '\n'
  echo '";'
} > ../site/generator.js
