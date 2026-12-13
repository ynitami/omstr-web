#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

workers="${OMSTR_WORKERS:-2}"
changed=$( { git diff --name-only HEAD; git ls-files --others --exclude-standard; } | sort -u)

crates=$(printf '%s\n' "$changed" | sed -n 's|^core/crates/\([^/]*\)/.*|\1|p' | sort -u)
if [ -n "$crates" ]; then
  args=""
  for crate in $crates; do
    args="$args -p $crate"
  done
  printf '\n==> cargo test:%s\n' "$args"
  # shellcheck disable=SC2086
  nice -n 10 cargo test --manifest-path core/Cargo.toml --locked -j "$workers" $args -- --test-threads="$workers"
fi

if printf '%s\n' "$changed" | grep -q '^web/'; then
  printf '\n==> 型検査\n'
  (cd web && nice -n 10 pnpm run typecheck)
  printf '\n==> Playwright chromium（変更に関係する spec だけ、並列 %s）\n' "$workers"
  (cd web && nice -n 10 ./node_modules/.bin/playwright test --only-changed --project=chromium --workers="$workers" --pass-with-no-tests)
fi

if [ -z "$crates" ] && ! printf '%s\n' "$changed" | grep -q '^web/'; then
  echo "Rust の crate にも web にも変更が無いので、何も流しませんでした。"
fi
