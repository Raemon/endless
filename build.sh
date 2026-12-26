#!/bin/sh
# Rust -> WebAssembly -> site/generator.js
set -e
cd "$(dirname "$0")/gen"
cargo build --release --target wasm32-unknown-unknown
{
  echo '// Built from the Rust sources by build.sh. Do not edit.'
  printf 'const GENERATOR_WASM="'
  base64 < target/wasm32-unknown-unknown/release/gen.wasm | tr -d '\n'
  echo '";'
} > ../site/generator.js
