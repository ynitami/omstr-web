#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
src="${FONTS_SRC:-$root/tmp/fonts-src}"
out="${OUT:-$root/fonts}"
google=https://raw.githubusercontent.com/google/fonts/main

sources=(
  "arimo/Arimo[wght].ttf|$google/ofl/arimo/Arimo%5Bwght%5D.ttf|e43898b143ec826ac8cb4034816458a7047fbe0836558de2a1f8c6223ae3e0ca"
  "arimo/Arimo-Italic[wght].ttf|$google/ofl/arimo/Arimo-Italic%5Bwght%5D.ttf|a80fc54fd0233c1dfe298577c4d00f5ae81d5bb83510975e473c47e699b7f4ed"
  "bizudgothic/BIZUDGothic-Regular.ttf|$google/ofl/bizudgothic/BIZUDGothic-Regular.ttf|709fcd41e3209fb765da750472f55ccdf925653e9fa7e1eb007cb65c8f749c75"
  "bizudgothic/BIZUDGothic-Bold.ttf|$google/ofl/bizudgothic/BIZUDGothic-Bold.ttf|98a528b6b638463041968783cc0f63adaf4cdc26f5398afed68bab712d1113f3"
)

latin_unicodes="20-7E,A0-17F,192,218-21B,2C6,2C7,2D8-2DD,2013,2014,2018-201A,201C-201E,2020-2022,2026,2030,2039,203A,20AC,2122,2212"

fail() {
  echo "subset-fonts: $*" >&2
  exit 1
}

command -v hb-subset >/dev/null || fail "hb-subset (HarfBuzz) is required"

fetch_and_check() {
  local rel=$1 url=$2 sum=$3 file="$src/$1"
  if [ ! -f "$file" ]; then
    mkdir -p "$(dirname "$file")"
    curl -fsSL "$url" -o "$file.part"
    mv "$file.part" "$file"
  fi
  local actual
  actual=$(shasum -a 256 "$file" | cut -d' ' -f1)
  [ "$actual" = "$sum" ] || fail "SHA-256 of $rel is $actual, expected $sum"
}

for entry in "${sources[@]}"; do
  IFS='|' read -r rel url sum <<< "$entry"
  fetch_and_check "$rel" "$url" "$sum"
done

mkdir -p "$out"
work=$(mktemp -d "${TMPDIR:-/tmp}/subset-fonts.XXXXXX")
trap 'rm -f "$work"/*; rmdir "$work"' EXIT

cells_bytes() {
  LC_ALL=C awk -v encoding="$1" '
    function row(ku) { return ku <= 8 ? "non-kanji" : (ku <= 47 ? "level-1" : "level-2") }
    BEGIN {
      for (ku = 1; ku <= 84; ku++) {
        if (ku > 8 && ku < 16) continue
        for (ten = 1; ten <= 94; ten++) {
          if (encoding == "cells") { print row(ku), ku "-" ten; continue }
          if (encoding == "EUC-JP") { printf "%c%c\n", 160 + ku, 160 + ten; continue }
          s1 = int((ku - 1) / 2) + (ku <= 62 ? 129 : 193)
          if (ku % 2 == 1) { s2 = ten + 63; if (s2 >= 127) s2++ } else { s2 = ten + 158 }
          printf "%c%c\n", s1, s2
        }
      }
    }'
}

decoded() {
  cells_bytes "$1" | iconv -c -f "$1" -t UTF-32BE 2>/dev/null | od -An -v -tx1 | LC_ALL=C awk '
    { for (i = 1; i <= NF; i++) bytes[n++] = $i }
    END {
      line = 1
      for (i = 0; i + 3 < n; i += 4) {
        cp = toupper(bytes[i] bytes[i + 1] bytes[i + 2] bytes[i + 3])
        if (cp == "0000000A") { line++; continue }
        sub(/^0+/, "", cp)
        while (length(cp) < 4) cp = "0" cp
        print line, "U+" cp
      }
    }'
}

cells_bytes cells > "$work/cells"
for encoding in EUC-JP CP932; do decoded "$encoding"; done |
  LC_ALL=C awk 'NR == FNR { cell[FNR] = $1 " " $2; next } { print cell[$1], $2 }' "$work/cells" - |
  LC_ALL=C sort -u | LC_ALL=C sort -k1,1 -k3,3 > "$work/list"

jis_list="$out/jis-x0208.txt"
{
  echo "# JIS X 0208 rows 1-8 and 16-84, read as EUC-JP and as CP932 (union). Columns: range, ku-ten, code point."
  cat "$work/list"
} > "$jis_list"

awk '{print substr($3, 3)}' "$work/list" | LC_ALL=C sort -u | paste -sd, - > "$work/jis-unicodes"

subset() {
  local input=$1 output=$2 unicodes=$3 variations=${4:-}
  local args=(--unicodes="$unicodes" --no-hinting --layout-features='*' --name-IDs='*' --name-languages='*' -o "$out/$output")
  [ -n "$variations" ] && args+=(--variations="$variations")
  hb-subset "$src/$input" "${args[@]}"
}

subset "arimo/Arimo[wght].ttf" Arimo-Regular.ttf "$latin_unicodes" "wght=400"
subset "arimo/Arimo[wght].ttf" Arimo-Bold.ttf "$latin_unicodes" "wght=700"
subset "arimo/Arimo-Italic[wght].ttf" Arimo-Italic.ttf "$latin_unicodes" "wght=400"
subset "arimo/Arimo-Italic[wght].ttf" Arimo-BoldItalic.ttf "$latin_unicodes" "wght=700"
japanese_unicodes="20-7E,$(cat "$work/jis-unicodes")"
subset "bizudgothic/BIZUDGothic-Regular.ttf" BIZUDGothic-Regular.ttf "$japanese_unicodes"
subset "bizudgothic/BIZUDGothic-Bold.ttf" BIZUDGothic-Bold.ttf "$japanese_unicodes"

for range in non-kanji level-1 level-2; do
  echo "subset-fonts: $range $(awk -v r="$range" '$1 == r {print $3}' "$work/list" | LC_ALL=C sort -u | wc -l | tr -d ' ')"
done
echo "subset-fonts: total $(awk '{print $3}' "$work/list" | LC_ALL=C sort -u | wc -l | tr -d ' ')"
ls -l "$out"
