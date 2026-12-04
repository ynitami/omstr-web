#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "usage: $0 <names.tsv> <swift-copy-dir>" >&2
  echo "  each line: <swift|web> <TAB> <path|symbol> <TAB> <name>" >&2
  exit 2
}

[[ $# -eq 2 ]] || usage
names_file=$1
swift_root=$2
web_root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)

[[ -f $names_file ]] || { echo "no such names file: $names_file" >&2; exit 2; }
[[ -d $swift_root ]] || { echo "no such swift copy: $swift_root" >&2; exit 2; }

symbol_exists() {
  local root=$1 name=$2
  grep -rqwF \
    --exclude-dir=.git --exclude-dir=.build --exclude-dir=node_modules \
    --exclude-dir=target --exclude-dir=tmp --exclude-dir=dist \
    -- "$name" "$root"
}

checked=0
missing=0
while IFS=$'\t' read -r side kind name || [[ -n ${side:-} ]]; do
  [[ -z ${side:-} || $side == \#* ]] && continue
  case $side in
    swift) root=$swift_root ;;
    web) root=$web_root ;;
    *) echo "bad side '$side' in: $side	$kind	$name" >&2; exit 2 ;;
  esac
  case $kind in
    path) [[ -e $root/$name ]] && found=1 || found=0 ;;
    symbol) symbol_exists "$root" "$name" && found=1 || found=0 ;;
    *) echo "bad kind '$kind' in: $side	$kind	$name" >&2; exit 2 ;;
  esac
  checked=$((checked + 1))
  if [[ $found -eq 0 ]]; then
    missing=$((missing + 1))
    echo "missing	$side	$kind	$name"
  fi
done < "$names_file"

echo "checked $checked, missing $missing"
[[ $missing -eq 0 ]]
