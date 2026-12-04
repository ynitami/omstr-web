#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
font="${FONT:-$root/fonts/Arimo-Regular.ttf}"
out="${OUT:-$root/fixtures/number-glyphs/bundled}"

command -v hb-vector >/dev/null || { echo "bundled-number-outlines: hb-vector (HarfBuzz) is required" >&2; exit 1; }

characters=(
  "0|digit-0" "1|digit-1" "2|digit-2" "3|digit-3" "4|digit-4" "5|digit-5" "6|digit-6" "7|digit-7" "8|digit-8" "9|digit-9"
  "/|slash" "A|upper-a" "a|lower-a" "S|upper-s" "-|hyphen" ".|period" " |space"
)

mkdir -p "$out"
for entry in "${characters[@]}"; do
  character=${entry%%|*}
  name=${entry#*|}
  hb-vector "$font" "$character" > "$out/$name.svg"
done
ls "$out"
