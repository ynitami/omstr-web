#!/bin/sh
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
results="$root/web/results/results.jsonl"
base=${BASE_URL:-http://localhost:5173}
browsers=${BROWSERS:-"chrome safari"}
maps=${MAPS:-"jynkanvuori.ocd rautaniemi.ocd puijo.ocd"}
chrome_profile="$root/.chrome-bench-profile"

mkdir -p "$(dirname "$results")"
touch "$results"

open_page() {
  url="$base/bench.html?map=$2&bench=1&snapshot=$1&label=mac-$1"
  case "$1" in
    chrome)
      open -na "Google Chrome" --args --user-data-dir="$chrome_profile" --no-first-run --no-default-browser-check \
        --disable-backgrounding-occluded-windows --disable-renderer-backgrounding --disable-background-timer-throttling \
        --new-window "$url"
      ;;
    safari)
      open -a Safari "$url"
      ;;
  esac
}

for browser in $browsers; do
  for map in $maps; do
    before=$(wc -l < "$results")
    open_page "$browser" "$map"
    waited=0
    while [ "$(wc -l < "$results")" -le "$before" ]; do
      sleep 2
      waited=$((waited + 2))
      if [ "$waited" -ge 120 ]; then
        echo "timeout: $browser $map" >&2
        exit 1
      fi
    done
    echo "done: $browser $map"
  done
done
