#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cargo build --manifest-path "$root/core/Cargo.toml" --release --target wasm32-unknown-unknown -j 5
wasm-bindgen --target web --out-dir "$root/web/src/pkg" \
  "$root/core/target/wasm32-unknown-unknown/release/omstr_core.wasm"
