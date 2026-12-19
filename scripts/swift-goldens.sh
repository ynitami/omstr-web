#!/bin/bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
. "$root/scripts/lib/jobs.sh"

png_tool="$root/scripts/lib/png.swift"
fixtures="$root/fixtures"
goldens="$root/goldens/swift"
record_name="goldens-source.json"
copy_parent="$root/tmp/swift"
copy_prefix="swift-goldens"
build_timeout=3600
target_timeout=1800
minimum_free_gb=5

png_tolerance() {
  case "$1" in
    canvas-unmasked|canvas-scenes) echo "3 0.0005" ;;
    *) echo "0 0" ;;
  esac
}

usage() {
  cat <<'EOF'
使い方:
  scripts/swift-goldens.sh --commit <SHA> [--revert <SHA>]... [--skip <ターゲット>]... [--source <パス>] [--keep] --out <絶対パス>
  scripts/swift-goldens.sh --compare <絶対パス>

正解を作る:
  Swift 版を <SHA> で clone し（tmp/swift/swift-goldens.* の使い捨てのコピー）、--revert を渡した順に git revert する。
  goldens/swift/<ターゲット>/Golden*.swift をコピーのテストターゲットへ写し、
  swift build --build-tests と swift test --skip-build --filter <テストターゲット>.(<クラス>|…) で書き出す。
  テストターゲットはふつうフォルダと同じ名前で、test_target_of の一覧にあるフォルダだけ別のターゲットに写す。
  クラスは Golden*.swift のファイル名で、同じ名前のクラスを持たなければ止まる。
  書き出しのテストは OMSTR_GOLDEN_OUT の下の自分のフォルダに書く。フォルダに render.json があれば、
  コピーの ocad-render でそのとおりに描き、書いてある条件を確かめる。
  終わったら --out へ写し、作った元の記録 goldens-source.json を --out の根に書く。
  記録はターゲットごとに、書き出したコミット・戻したコミット・書いたファイルを持つ。
  --skip したターゲットは、--out に前の記録があればその記録を引き継ぐ。
  --out に同じパスのファイルがあり、--compare と同じ規則で一致するなら上書きしない。

  --commit <SHA>   書き出す Swift 版のコミット
  --revert <SHA>   コピーで戻すコミット（何度でも。渡した順に戻す）
  --skip <名前>    写さず流さないテストターゲット（何度でも）
  --source <パス>  clone の元（既定は omstr-web の根から見た ../omstr）
  --keep           使い捨てのコピーを消さずに残す
  --out <パス>     書き出す先の絶対パス（例 "$PWD/fixtures"）

比べる:
  --compare <パス> 渡したフォルダと fixtures/ を比べる。一致すれば 0、違えば違いを出して 1。
                   PNG は解いた画素で、PDF は作成日・更新日・/ID を除いたバイトで、
                   ほかはバイトで比べる。記録はターゲットごとに、
                   コミット・戻したコミット・ファイルの一覧を比べる。どちらかが書かなかった
                   ターゲット（記録の skipped）は比べない。
EOF
}

fail() {
  echo "swift-goldens: $*" >&2
  exit 1
}

relative_files() {
  (cd "$1" && find . -type f ! -path '*/.*' | sed 's|^\./||' | LC_ALL=C sort)
}

without_pdf_dates() {
  LC_ALL=C perl -0777 -pe 's{/(CreationDate|ModDate)\s*\(D:[^)]*\)}{}g; s{/ID\s*\[\s*<[0-9A-Fa-f]*>\s*<[0-9A-Fa-f]*>\s*\]}{}g' "$1"
}

files_match() {
  local rel=$1 first=$2 second=$3
  case "$rel" in
    *.png)
      local folder=${rel%%/*}
      set -- $(png_tolerance "$folder")
      /usr/bin/swift "$png_tool" same "$first" "$second" "$1" "$2"
      ;;
    *.pdf)
      cmp <(without_pdf_dates "$first") <(without_pdf_dates "$second")
      ;;
    *)
      cmp "$first" "$second"
      ;;
  esac
}

compare_records() {
  jq -nr --slurpfile given "$1" --slurpfile expected "$2" '
    $given[0] as $g | $expected[0] as $e |
    (($g.skipped + $e.skipped) | unique) as $skip |
    def kept(r): r.targets | with_entries(select(.key as $k | $skip | index($k) | not));
    kept($g) as $a | kept($e) as $b | ($a + $b | keys[]) as $t |
    (if $a[$t].commit != $b[$t].commit then "commit of \($t): \($a[$t].commit) / fixtures \($b[$t].commit)" else empty end),
    (if $a[$t].reverts != $b[$t].reverts then "reverts of \($t): \($a[$t].reverts) / fixtures \($b[$t].reverts)" else empty end),
    (if $a[$t].files != $b[$t].files then
      "files of \($t): \(($a[$t].files // []) - ($b[$t].files // [])) only here, \(($b[$t].files // []) - ($a[$t].files // [])) only in fixtures"
    else empty end)
  '
}

compare_with_fixtures() {
  local given=$1 status=0 rel output
  [ -d "$given" ] || fail "no such folder: $given"
  local given_record="$given/$record_name" expected_record="$fixtures/$record_name"
  if [ ! -f "$given_record" ]; then
    echo "missing: $record_name"
    status=1
  fi
  while IFS= read -r rel; do
    [ "$rel" = "$record_name" ] && continue
    if [ ! -f "$fixtures/$rel" ]; then
      echo "not in fixtures: $rel"
      status=1
      continue
    fi
    if ! output=$(files_match "$rel" "$given/$rel" "$fixtures/$rel" 2>&1); then
      echo "differs: $rel: $output"
      status=1
    fi
  done < <(relative_files "$given")
  if [ -f "$expected_record" ] && [ -f "$given_record" ]; then
    while IFS= read -r rel; do
      if [ ! -f "$given/$rel" ]; then
        echo "missing: $rel"
        status=1
      fi
    done < <(jq -r --slurpfile given "$given_record" '
      ($given[0].skipped) as $skip |
      .targets | to_entries[] | select(.key as $k | $skip | index($k) | not) | .value.files[]' "$expected_record")
    output=$(compare_records "$given_record" "$expected_record")
    if [ -n "$output" ]; then
      echo "$output" | sed "s|^|differs: $record_name: |"
      status=1
    fi
  fi
  if [ "$status" -eq 0 ]; then
    echo "swift-goldens: $given matches fixtures"
  fi
  return "$status"
}

commit=""
reverts=""
skips=""
source_repo="$root/../omstr"
keep=0
out=""
compare=""

while [ $# -gt 0 ]; do
  case "$1" in
    --commit) commit=${2:?--commit needs a SHA}; shift 2 ;;
    --revert) reverts="$reverts${2:?--revert needs a SHA}"$'\n'; shift 2 ;;
    --skip) skips="$skips${2:?--skip needs a target}"$'\n'; shift 2 ;;
    --source) source_repo=${2:?--source needs a path}; shift 2 ;;
    --keep) keep=1; shift ;;
    --out) out=${2:?--out needs a path}; shift 2 ;;
    --compare) compare=${2:?--compare needs a path}; shift 2 ;;
    --help|-h) usage; exit 0 ;;
    *) usage >&2; fail "unknown argument: $1" ;;
  esac
done

if [ -n "$compare" ]; then
  compare_with_fixtures "$compare"
  exit $?
fi

[ -n "$commit" ] || { usage >&2; fail "--commit is required"; }
[ -n "$out" ] || { usage >&2; fail "--out is required"; }
case "$out" in /*) ;; *) fail "--out must be an absolute path: $out" ;; esac

test_target_of() {
  case "$1" in
    ExportSheetTests) echo ExportTests ;;
    *) echo "$1" ;;
  esac
}

is_skipped() {
  grep -qxF "$1" <<< "$skips"
}

while IFS= read -r skip; do
  [ -n "$skip" ] || continue
  [ -d "$goldens/$skip" ] || fail "no golden target to skip: $skip"
done <<< "$skips"

mkdir -p "$copy_parent"
work=$(mktemp -d "$copy_parent/$copy_prefix.XXXXXX")
cleanup() {
  if [ "$keep" -eq 1 ]; then
    echo "swift-goldens: kept $work"
  else
    rm -rf "$work"
  fi
}
trap cleanup EXIT

copy="$work/omstr"
staging="$work/out"
lists="$work/lists"
mkdir -p "$staging" "$lists"

git clone -q "$source_repo" "$copy"
git -C "$copy" -c advice.detachedHead=false checkout -q --detach "$commit"
commit_full=$(git -C "$copy" rev-parse --verify "$commit^{commit}")
reverts_full=""
while IFS= read -r sha; do
  [ -n "$sha" ] || continue
  full=$(git -C "$copy" rev-parse --verify "$sha^{commit}")
  git -C "$copy" -c user.name=swift-goldens -c user.email=swift-goldens@localhost revert --no-edit "$full" >/dev/null
  reverts_full="$reverts_full$full"$'\n'
done <<< "$reverts"

targets=""
for dir in "$goldens"/*/; do
  target=$(basename "$dir")
  if is_skipped "$target"; then
    echo "swift-goldens: skipping $target"
    continue
  fi
  test_target=$(test_target_of "$target")
  [ -d "$copy/Tests/$test_target" ] || fail "no test target Tests/$test_target in the copy"
  classes=""
  for file in "$dir"Golden*.swift; do
    [ -f "$file" ] || continue
    class=$(basename "$file" .swift)
    grep -qE "class $class\b" "$file" || fail "$file does not define the class $class"
    [ ! -e "$copy/Tests/$test_target/$class.swift" ] || fail "$class.swift is already in Tests/$test_target"
    cp "$file" "$copy/Tests/$test_target/"
    classes="${classes:+$classes|}$class"
  done
  [ -n "$classes" ] || fail "no Golden*.swift in $dir"
  targets="$targets$target"$'\t'"$test_target.($classes)"$'\n'
done
[ -n "$targets" ] || fail "no target to write"

unexpected=$(git -C "$copy" status --porcelain | grep -vE '^\?\? Tests/[^/]+/Golden[^/]*\.swift$' || true)
[ -z "$unexpected" ] || fail "the copy has changes other than the golden tests:"$'\n'"$unexpected"

free_gb=$(df -g "$copy_parent" | awk 'NR == 2 { print $4 }')
[ "$free_gb" -ge "$minimum_free_gb" ] || fail "only ${free_gb}GB free (needs ${minimum_free_gb}GB) before building"

jobs=$(half_of_cores)
echo "swift-goldens: building $commit_full with -j $jobs"
(cd "$copy" && timeout "$build_timeout" swift build --build-tests -j "$jobs") || fail "swift build failed or timed out"
bin=$(cd "$copy" && swift build --show-bin-path)

while IFS=$'\t' read -r target filter; do
  [ -n "$target" ] || continue
  relative_files "$staging" > "$work/before"
  echo "swift-goldens: writing $target with --filter $filter"
  (cd "$copy" && SWIFT_DETERMINISTIC_HASHING=1 OMSTR_GOLDEN_OUT="$staging" timeout "$target_timeout" swift test --skip-build --filter "$filter") \
    || fail "$target failed or timed out"
  relative_files "$staging" | LC_ALL=C comm -13 "$work/before" - > "$lists/$target"
  [ -s "$lists/$target" ] || fail "$target wrote no file"
done <<< "$targets"

owner_of() {
  grep -lxF "$1" "$lists"/* | sed -n 1p
}

while IFS= read -r list; do
  [ -n "$list" ] || continue
  folder=$(dirname "$list")
  rel_list=${list#"$staging"/}
  owner=$(owner_of "$rel_list") || fail "no target wrote $rel_list"
  while IFS=$'\t' read -r input output dpi region; do
    echo "swift-goldens: ocad-render $rel_list: $input -> $output"
    "$bin/ocad-render" "$folder/$input" --out "$folder/$output" --dpi "$dpi" --region "$region" \
      || fail "ocad-render failed for $input"
    echo "${rel_list%render.json}$output" >> "$owner"
  done < <(jq -r '.renders[] | [.input, .output, (.dpi | tostring), .region] | @tsv' "$list")
  while IFS=$'\t' read -r kind images; do
    paths=()
    for image in $images; do paths+=("$folder/$image"); done
    echo "swift-goldens: check $kind $images"
    /usr/bin/swift "$png_tool" "$kind" "${paths[@]}" || fail "check $kind failed for $images in $rel_list"
  done < <(jq -r '.checks[]? | [.kind, (.images | join(" "))] | @tsv' "$list")
done < <(find "$staging" -name render.json -type f | LC_ALL=C sort)

json_lines() {
  jq -R 'select(length > 0)' | jq -s .
}

reverts_json=$(printf '%s' "$reverts_full" | json_lines)
target_map=$(for list in "$lists"/*; do
  LC_ALL=C sort -u "$list" | json_lines |
    jq --arg t "$(basename "$list")" --arg commit "$commit_full" --argjson reverts "$reverts_json" \
      '{($t): {commit: $commit, reverts: $reverts, files: .}}'
done | jq -s 'add // {}')

skip_json=$(printf '%s' "$skips" | LC_ALL=C sort -u | json_lines)
carried='{}'
if [ -n "$skips" ] && [ -f "$out/$record_name" ]; then
  carried=$(jq --argjson skip "$skip_json" '.targets | with_entries(select(.key as $k | $skip | index($k)))' "$out/$record_name")
fi

jq -n -S \
  --argjson skipped "$(jq -n --argjson skip "$skip_json" --argjson carried "$carried" '$skip - ($carried | keys)')" \
  --argjson targets "$(jq -n --argjson carried "$carried" --argjson made "$target_map" '$carried + $made')" \
  '{skipped: $skipped, targets: $targets}' > "$staging/$record_name"

mkdir -p "$out"
while IFS= read -r rel; do
  destination="$out/$rel"
  if [ -f "$destination" ] && files_match "$rel" "$staging/$rel" "$destination" >/dev/null 2>&1; then
    echo "swift-goldens: kept $rel"
    continue
  fi
  mkdir -p "$(dirname "$destination")"
  cp "$staging/$rel" "$destination"
  echo "swift-goldens: wrote $rel"
done < <(relative_files "$staging")
