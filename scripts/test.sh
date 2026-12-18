#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/scripts/lib/jobs.sh"
jobs=${OMSTR_JOBS:-$(half_of_cores)}
part=${1:-all}
case "$part" in
  all | rust | web) ;;
  *)
    echo "使い方: scripts/test.sh [all|rust|web]" >&2
    exit 2
    ;;
esac

export OMSTR_TEST_OUT="${OMSTR_TEST_OUT:-$root/tmp/W0a}"
export OMSTR_UPDATE_MARK_A=aaaaaaa0000000000000000000000000000000a
export OMSTR_UPDATE_MARK_B=bbbbbbb0000000000000000000000000000000b
maps_fixture="$OMSTR_TEST_OUT/maps-fixture"
vite="$root/web/node_modules/.bin/vite"

step() {
  printf '\n==> %s\n' "$1"
}

if [ "$part" != web ]; then
  step "cargo test（並列 ${jobs}）"
  cargo test --manifest-path "$root/core/Cargo.toml" --workspace --locked -j "$jobs" -- --test-threads="$jobs"

  step "cargo clippy（警告を失敗として扱う）"
  cargo clippy --manifest-path "$root/core/Cargo.toml" --workspace --all-targets --locked -j "$jobs" -- -D warnings

  step "地図を読む機能つきの omstr-track（lint とテスト）"
  cargo clippy --manifest-path "$root/core/Cargo.toml" -p omstr-track --features ocad --all-targets --locked -j "$jobs" -- -D warnings
  cargo test --manifest-path "$root/core/Cargo.toml" -p omstr-track --features ocad --locked -j "$jobs"

  step "地図を読む機能なしの omstr-track（テスト）"
  cargo test --manifest-path "$root/core/Cargo.toml" -p omstr-track --locked -j "$jobs"
fi

if [ "$part" = rust ]; then
  step "すべて通った（Rust）"
  exit 0
fi

step "cargo build（wasm32-unknown-unknown、ワークスペースの全部）"
cargo build --manifest-path "$root/core/Cargo.toml" --workspace --locked --target wasm32-unknown-unknown -j "$jobs"
cargo build --manifest-path "$root/core/Cargo.toml" -p omstr-track --features ocad --lib --locked --target wasm32-unknown-unknown -j "$jobs"

step "境界の crate の WebAssembly"
"$root/scripts/build-wasm.sh"

step "npm の依存"
(cd "$root/web" && pnpm install --frozen-lockfile)

step "型検査"
(cd "$root/web" && pnpm run typecheck)

step "TypeScript の lint（oxlint、型を使う規則も）"
(cd "$root/web" && pnpm run lint)

step "構成図（docs/architecture.md）と部品の決まり"
node "$root/scripts/architecture.mjs" --check

step "コードにコメントが無いこと"
node "$root/scripts/check-comments.mjs"

step "第三者の告知の一覧"
node "$root/scripts/third-party-list.mjs" --check

step "リポジトリの決まり（依存のライセンスと版、地図のファイル、.ocd の例外、Purple Pen の表示）"
node "$root/scripts/check-repository-rules.mjs"

step "実地図の環境変数とダミーの .ocd を渡した配信のビルド（web/dist）"
mkdir -p "$maps_fixture"
printf 'omstr dummy map for build isolation test\n' > "$maps_fixture/dummy-map.ocd"
(cd "$root/web" && OMSTR_MAPS_DIR="$maps_fixture" VITE_OMSTR_TESTING=1 "$vite" build --logLevel warn)

step "自動更新の確かめに使う二つのビルド"
(cd "$root/web" && CF_PAGES_COMMIT_SHA="$OMSTR_UPDATE_MARK_A" "$vite" build --logLevel warn --emptyOutDir --outDir "$OMSTR_TEST_OUT/update-a")
(cd "$root/web" && CF_PAGES_COMMIT_SHA="$OMSTR_UPDATE_MARK_B" "$vite" build --logLevel warn --emptyOutDir --outDir "$OMSTR_TEST_OUT/update-b")

specs=${OMSTR_SPECS:-}
if [ -n "$specs" ]; then
  only_specs="（$specs だけ）"
else
  only_specs=""
fi

for project in ${OMSTR_BROWSERS:-webkit chromium}; do
  step "Playwright ${project}（並列 ${jobs}）$only_specs"
  (cd "$root/web" && ./node_modules/.bin/playwright test --project="$project" --workers="$jobs" --pass-with-no-tests $specs)
  if [ "$project" = chromium ]; then
    step "Playwright chromium-timing（時間を測るテストを、ほかと重ねずに並列 1 で）$only_specs"
    (cd "$root/web" && ./node_modules/.bin/playwright test --project=chromium-timing --workers=1 --pass-with-no-tests $specs)
  fi
done

if [ -n "$specs" ]; then
  step "すべて通った（Playwright は $specs だけ）"
else
  step "すべて通った"
fi
