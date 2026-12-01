#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
source_dir=${1:-"$root/../omstr/tmp"}
target=${2:-"$root/tmp/maps"}
mkdir -p "$target"
ln -sf "$source_dir/10 Jynkänvuori-21のコピー.ocd" "$target/jynkanvuori.ocd"
ln -sf "$source_dir/8 Rautaniemi-22のコピー.ocd" "$target/rautaniemi.ocd"
ln -sf "$source_dir/Puijo-PohjoinenーNのコピー.ocd" "$target/puijo.ocd"
ls -l "$target"
printf '\n開発サーバーに渡すには:\n  OMSTR_MAPS_DIR="%s" pnpm --dir "%s/web" dev\n' "$target" "$root"
