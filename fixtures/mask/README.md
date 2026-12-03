# マスクの正解データ

Swift 版のマスクの生成（`maskLayout(of:)`・`maskGeometry(of:frame:)`・`corridorEdges`）を、Rust の `omstr-model` と突き合わせるための正解データ。次のテストが読む。

| テスト | 使い方 |
|---|---|
| `core/crates/omstr-model/tests/mask_golden.rs` の `every_swift_mask_case_matches_within_the_area_and_hausdorff_tolerance` | 全部の場面で、マスクの要約と形を面積とハウスドルフ距離の許容で比べる |
| `core/crates/omstr-model/tests/mask_generation.rs` | MaskGenerationTests の乱択の 3 メソッドを、生成器の代わりにこの場面で確かめる |
| `core/crates/omstr-model/tests/corridor_edge_shape.rs` | CorridorEdgeShapeTests の `testRandomCoursesWithBentAndSelfCrossingLegs` を、この場面で確かめる |
| `core/crates/omstr-model/tests/course_layout_golden.rs` | `fixtures/course-layout/layouts.json` の `source` が指す場面の event を読む |

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `cda3f2cf31457a96e78ff49a6a4e1e499d8cf6cf`） |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenMaskTests.swift`（`testGoldenWriteMaskCases`） |
| 入力 | Swift 版の `MaskCaseGenerator`（同じターゲットのテストの部品）の三つの流れ |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit cda3f2c --out "$PWD/fixtures"
```

## 中身

| ファイル | 流れ | 件数 | 道のりを書いた件数 |
|---|---|---|---|
| `cases-4d41534b.json` | `MaskCaseGenerator(seed: 0x4D41534B)` の `make()` | 160 | 初めの 40 |
| `cases-4f505320.json` | `MaskCaseGenerator(seed: 0x4F505320)` の `make()` と `edits()`。`edits()` を `courses[0].mask.edits` に当てたあとの event | 80 | 初めの 40 |
| `cases-c0771d0e.json` | `MaskCaseGenerator(seed: 0xC0_771D_0E)` の `make()` | 60 | 初めの 40 |

道のりを全部の場面で書くと合わせて 33MB になり、目安の 15MB を超えた。だから、道のり（`geometry` と `corridorEdges`）は流れごとに初めの 40 件だけに書いた。event と要約は全部の場面に書いてある。

各ファイルの最上位は `{"seed", "count", "edits", "shapeCount", "cases"}`。キーを並べ替えた区切りの無い JSON（`JSONEncoder` の `.sortedKeys`）。`cases` の一件は次の形。

| キー | 中身 |
|---|---|
| `seed` | 場面を作る前の生成器の状態（10 進の文字列。`UInt64` が JSON の整数に収まらないため） |
| `traits` | 生成器が付けた性質（文字列の順） |
| `event` | 場面の Event を `ProjectFormat.encode` で書いたもの |
| `course`・`frame` | コースの id と、`[x, y, 幅, 高さ]` の枠 |
| `layout` | `maskLayout(of:)` の要約。`coversWholeCourse`・`normalLegs` と `normalControls` の数・`keepClear`・区間ごとの `section` と `reach`。nil なら `null` |
| `hasGeometry` | `maskGeometry(of:frame:)` が値を返したか |
| `corridorEdgeSections` | `corridorEdges` の区間の id の並び。`layout` が `null` なら `null` |
| `writesShapes` | 道のりを書いたか |
| `geometry` | `writesShapes` のときだけ。`whiteRange`・`visibleArea`・`keptClear`・`white` の道のりと `opacity`。nil なら `null` |
| `corridorEdges` | `writesShapes` のときだけ。区間ごとの `section` と縁の道のり `edge` |

道のりは要素の列で、`GoldenGeometryTests.swift` の `elements(_:)` と同じ形（`type` が `move`・`line`・`quad`・`cubic`・`close`、`points` が `[x, y]` の列）。座標は地図の mm。

## 読むときの決まり

- 区間の `"radius"` は、cda3f2c では直径を持つ（652292d で `diameter` に変わったが、キーは `"radius"` のまま）。Rust は 652292d の前の形（半径）なので、テストの補助 `tests/support/swift_event.rs` の `swift_event` が `courses[].mask.sections[].radius.value` を半分にしてから読む。編集の形の円（`MaskShape.circle`）の `"radius"` は半径なので変えない。
- ux4（隙間の切り取り）の出力は書いていない。
- 生成器は区間・編集・レッグの id を乱数の UUID で作る。書き出しのテストで、場面の中の順番で決まる固定の値（`section-<k>`・`edit-<k>`・`leg-<k>`。k は 0 始まり）に付け替えてから計算し、書いた。UUID は種の付いた乱数を使わないので、付け替えても場面の形は変わらない。
