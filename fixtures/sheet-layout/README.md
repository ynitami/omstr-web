# シートと分割の正解データ

Swift 版の窓の配置（`windowLayouts(of:)`）・分割範囲の配置（`layout(of:in:)` ほか）・分岐の重ね描き（`overviewLayout(of:)`）・コースの用紙（`printPage(of:)` ほか）を、Rust の `omstr-model` と突き合わせるための正解データ。`core/crates/omstr-model/tests/sheet_layout_golden.rs` が読む。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenSheetLayoutTests.swift`（`testGoldenWriteSheetLayouts`） |

作り直すコマンドは次の通り（リポジトリの根で）。ddcd252 を取り出した clone を `--source` に渡す。

```bash
scripts/swift-goldens.sh --commit ddcd252 --source <ddcd252 の clone の絶対パス> --out "$PWD/fixtures"
```

## ファイル

| ファイル | 場面 | 中身 |
|---|---|---|
| `windows.json` | 8 場面・38 窓 | 場面の event の全部のシートの `windowLayouts(of:)` |
| `split-ranges.json` | 21 場面・46 範囲 | 場面のコースの全部の分割範囲の配置・長さ・描き方・コピー・マスク |
| `overviews.json` | 5 コース | `GoldenForkingScenes.all()` の分岐のあるコースの `overviewLayout(of:)` |
| `print-pages.json` | 20 場面・28 コース | 場面の全部のコースの `printPage(of:)`・`courseExtent(of:)`・`automaticPrintContent(of:)` と `referenceMapExtent` |
| `number-widths.json` | 7 組 | この段の場面に出る（文字列, `digitHeight`）の組の Swift の幅と `path` の外接矩形 |

### 場面の event

場面は、event をそのまま書く物と、`fixtures/course-layout/layouts.json` の場面を名前で指す物がある。

- `event`: `ProjectFormat.encode` の封筒をそのまま置いた物。
- `layoutScene`: `layouts.json` の場面の `name`（`sample` か `forking/<場面名>`）。その場面の `event` を読む。

| 場面 | ファイル | event |
|---|---|---|
| `sample` | 窓・用紙 | `layoutScene`（`SampleProject.event`） |
| `forking/<場面名>` | 重ね描き・用紙 | `layoutScene`（`GoldenForkingScenes.all()`） |
| `sheet-subject` | 窓 | `SheetSubject.event()` に、回し 0°・30°・45°・90°・135° の丸と四角の窓と、手で決めた枠の窓 3 つを足した物 |
| `sheet-subject/far-special` | 窓 | `SheetSubject.event(farSpecial: true)` に窓 2 つ |
| `split/line`・`split/line-corridor` | 窓 | `SplitSubject.line`（後者は 1〜3 番目に幅 2mm のコリドー）に、全体と 3 つの分割範囲と、無い範囲を指す窓 |
| `empty/map`・`empty/print-area`・`empty/nothing` | 窓・用紙 | ポストの無いコース。参照の地図（`extent` と `toReference`）がある物、`printArea` がある物、どちらも無い物（79cdb4a の空の窓の中心の枝） |
| `paper/<幅>x<高さ>@<縮尺>`・`paper/manual` | 用紙 | 用紙の選び方を通す自動の範囲と、手で決めた範囲 |
| `line`・`twice` ほか | 分割 | SplitRangeTests の `SplitSubject` の場面と、`SplitRangeWhiteTests.subject` の 8 場面（`white/…`） |

### `windows.json`

最上位は `{"scenes": [...]}`。場面ごとに `name`、`event` か `layoutScene`、`sheets`（シートごとの `sheet` と `windows`）を持つ。窓ごとのキー:

| キー | 中身 |
|---|---|
| `window`・`number`・`course` | 窓（`SheetWindow` の JSON）・番号・コースの id |
| `paperSize`・`size`・`fittedSize` | `[幅, 高さ]`（紙の mm）。`fittedSize` は無ければ `null` |
| `drawsCourse`・`symbolsFit` | 真偽 |
| `mapCenter` | `[x, y]`（地図の mm） |
| `paperFromMap`・`paperFromRotatedMap` | `[a, b, c, d, tx, ty]` |
| `enclosureOffset` | `[dx, dy]`（紙の mm） |
| `range` | `{number, after, bounds}`。無ければ `null` |
| `outline`・`outlinePath` | 外形（`circle` の `center`・`radius` か、`rectangle` の `rect`）と、その道のり |
| `badgeCenter` | 切り取り線なし（`plain`）とあり（`cutLines`）のバッジの中心 |
| `rotatedLayout` | 回した配置の `items`・`pickOnlyItems`・`numbers`。無ければ `null` |
| `maskCourseElements`・`maskSections` | マスクに使うコースのポストの id と、区間の `section`・`first`・`last` |
| `splitDrawing` | 分割範囲の描き方（`points`・`numberTexts`・`numberCenters`）。無ければ `null` |

### `split-ranges.json`

最上位は `{"scenes": [...]}`。場面ごとに `name`・`event`・`course`・`frame`（マスクの枠 `[x, y, 幅, 高さ]`）・`numberTexts`（範囲ごとの番号の文字）・`ranges` を持つ。範囲ごとのキー:

| キー | 中身 |
|---|---|
| `range`・`length` | 範囲と、`length(of:in:)`（`millimetres`・`metres`） |
| `drawing` | `splitRangeDrawing(of:range:)` |
| `copyElements`・`copySections`・`copyEdits` | `splitRangeCopy(_:)` のポストの id・区間・編集の id |
| `layout` | `layout(of:in:)` の `items`・`pickOnlyItems`・`numbers` |
| `mask`・`hasGeometry`・`geometry`・`corridorEdges` | 範囲のコピーの `maskLayout(of:drawing:)` の要約と、`maskGeometry(of:frame:drawing:)` の面と回廊の縁（`fixtures/mask/` と同じ書き方）。無ければ `null` |

### `overviews.json`

最上位は `{"courses": [...]}`。コースごとに `layoutScene`・`course`・`items`・`numbers`（重ね描きは番号を持たないので空）。

### `print-pages.json`

最上位は `{"scenes": [...]}`。場面ごとに `name`、`event` か `layoutScene`、`referenceMapExtent`、`courses` を持つ。コースごとのキー:

| キー | 中身 |
|---|---|
| `paperPerCanonical` | `paperPerCanonical(of:)` |
| `courseExtent`・`automaticPrintContent` | 矩形か `null` |
| `extentItems` | `courseExtent` の元にした配置（分岐があれば `overviewLayout`、無ければ `layout(of:)`）の全部の項目の `symbol`・`owner`・`isSpecial`・`boundingBox` |
| `printPage` | `paper`・`fits`・`isAutomatic`・`paperPerCanonical`・`paperArea`・`printedArea`・`frame`・`paperName`。無ければ `null` |

### 項目

配置の項目は `fixtures/course-layout/README.md` と同じ書き方に、`isSpecial`（特設記号か）と `boundingBox`（`LayoutItem.boundingBox`。`[x, y, 幅, 高さ]`、null の矩形は `null`）を足した物。道のりは全部の窓と範囲に書いた（減らしていない）。

## 読むときの決まり

- 矩形は `[x, y, 幅, 高さ]`。CGRect の null（重ならない矩形など）は `null`。
- `Set` と `Dictionary` から作った列（描き方の `points`・`numberTexts`・`numberCenters`、範囲ごとの番号の文字）は、鍵の文字列の順に並べた。
- 区間の `"radius"` は、ddcd252 では直径（652292d）。Rust は `tests/support/swift_event.rs` の `swift_event` で半分にして読む。
- ux4 の出力（`disc`・`wholeCutLegs`・`hit` の結果・`drawnRange`）は書いていない。
- id なしで作られる物は、場面を作ったあとに場面の中の順番で付け替えた（k は 0 始まり）: レッグ `leg-<k>`（コースごと）、区間 `section-<k>`、編集 `edit-<k>`、特設記号 `special-<k>`、シート `sheet-<k>`、窓 `window-<k>`（場面の中の通し番号）。`layoutScene` で指す場面は付け替えていない。
