#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/scripts/lib/jobs.sh"
cargo build --manifest-path "$root/core/Cargo.toml" --locked --release --target wasm32-unknown-unknown -p omstr-wasm -j "$(half_of_cores)"
"${WASM_BINDGEN:-wasm-bindgen}" --target web --out-dir "$root/web/src/pkg" \
  "$root/core/target/wasm32-unknown-unknown/release/omstr_wasm.wasm"
