#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/scripts/lib/jobs.sh"

tools="${OMSTR_TOOLS_DIR:-$root/tmp/tools}"
toolchain=$(sed -n 's/^channel = "\(.*\)"$/\1/p' "$root/rust-toolchain.toml")
wasm_bindgen_version=0.2.130
pnpm_version=$(sed -n 's/^ *"packageManager": "pnpm@\(.*\)",$/\1/p' "$root/web/package.json")
started=$(date +%s)

step() {
  printf '\n==> %s（%s 秒）\n' "$1" "$(($(date +%s) - started))"
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

ensure_rust() {
  PATH="$HOME/.cargo/bin:$PATH"
  export PATH
  if ! command -v rustup >/dev/null 2>&1; then
    step "rustup を入れる"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain none --no-modify-path
  fi
  if rustup run "$toolchain" rustc --version >/dev/null 2>&1 &&
    rustup target list --installed --toolchain "$toolchain" | grep -qx wasm32-unknown-unknown; then
    return
  fi
  step "Rust $toolchain と wasm32-unknown-unknown を入れる"
  rustup toolchain install "$toolchain" --profile minimal --target wasm32-unknown-unknown
}

prebuilt_wasm_bindgen() {
  case "$(uname -s)-$(uname -m)" in
    Linux-x86_64) echo "x86_64-unknown-linux-musl 9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f" ;;
    Linux-aarch64 | Linux-arm64) echo "aarch64-unknown-linux-musl 99ffc93ce80081b91632e2b539b782821a8f3439ab0fddc645287462b2f55d3d" ;;
    Darwin-arm64) echo "aarch64-apple-darwin b90ddb9357f584b1af897d58ad77e4cce2b48fc17e2a967bc249a87f72809444" ;;
    Darwin-x86_64) echo "x86_64-apple-darwin eb209c115b7cb95832423c1aa3f4d06d6c53f63ef74fc4b6fb79ef0b2eea5f10" ;;
    *) echo "" ;;
  esac
}

is_wanted_wasm_bindgen() {
  [ -n "$1" ] && [ -x "$1" ] && [ "$("$1" --version 2>/dev/null)" = "wasm-bindgen $wasm_bindgen_version" ]
}

ensure_wasm_bindgen() {
  for candidate in "$tools/bin/wasm-bindgen" "$(command -v wasm-bindgen || true)"; do
    if is_wanted_wasm_bindgen "$candidate"; then
      WASM_BINDGEN=$candidate
      return
    fi
  done
  mkdir -p "$tools/bin"
  prebuilt=$(prebuilt_wasm_bindgen)
  if [ -z "$prebuilt" ]; then
    step "wasm-bindgen $wasm_bindgen_version をソースからビルドする（$(uname -s)-$(uname -m) のビルド済みの物は無い）"
    cargo install wasm-bindgen-cli --version "=$wasm_bindgen_version" --locked --root "$tools" -j "$(half_of_cores)"
  else
    target=${prebuilt% *}
    expected=${prebuilt#* }
    archive="wasm-bindgen-$wasm_bindgen_version-$target.tar.gz"
    step "wasm-bindgen ${wasm_bindgen_version}（${target}）を取得する"
    download="$tools/download"
    mkdir -p "$download"
    curl --proto '=https' --tlsv1.2 -sSfL -o "$download/$archive" \
      "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$wasm_bindgen_version/$archive"
    actual=$(sha256_of "$download/$archive")
    if [ "$actual" != "$expected" ]; then
      echo "wasm-bindgen の SHA-256 が合わない: ${actual}（期待 ${expected}）" >&2
      exit 1
    fi
    tar -xzf "$download/$archive" -C "$download"
    cp "$download/wasm-bindgen-$wasm_bindgen_version-$target/wasm-bindgen" "$tools/bin/wasm-bindgen"
    chmod +x "$tools/bin/wasm-bindgen"
  fi
  WASM_BINDGEN="$tools/bin/wasm-bindgen"
  is_wanted_wasm_bindgen "$WASM_BINDGEN"
}

pnpm() {
  npx --yes "pnpm@$pnpm_version" "$@"
}

step "Rust"
ensure_rust
ensure_wasm_bindgen
export WASM_BINDGEN

step "境界の crate の WebAssembly"
"$root/scripts/build-wasm.sh"

step "npm の依存（pnpm ${pnpm_version}）"
pnpm --dir "$root/web" install --frozen-lockfile

step "型検査と web/dist のビルド"
pnpm --dir "$root/web" run build

step "できた（web/dist）"
