# Geometry の正解データ

Swift 版の Geometry モジュールが出した形を、Rust の `omstr-path` と突き合わせるための正解データ。`core/crates/omstr-path/tests/swift_golden.rs`（場面ごと）と `tests/primitives.rs`（基本の形の要素の並び）が読む。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | omstr の `c066669`（`c06666992efba8a220a3dd9fd99d70e928282ac4`） |
| 書き出したテスト | `goldens/swift/GeometryTests/GoldenGeometryTests.swift`（`testGoldenWriteGeometry`） |
| 平らにする細かさ | 0.0002（Swift の `RegionMeasure` と同じ） |
| 丸めた桁 | 結果の輪郭の座標だけ小数 7 桁。面積・入力・基本の形の要素の座標は丸めない |

使い捨ての複製（`tmp/swift/c066669-W0b`）に上のテストのファイルを足して、次の手順で書き出した。複製に足したファイルはこの一つだけで、Swift 版のコードは変えていない。

```bash
git clone -q tmp/swift/c066669 tmp/swift/c066669-W0b
git -C tmp/swift/c066669-W0b checkout -q --detach c066669
cp goldens/swift/GeometryTests/GoldenGeometryTests.swift tmp/swift/c066669-W0b/Tests/GeometryTests/
(cd tmp/swift/c066669-W0b && swift build --build-tests -j 5)
(cd tmp/swift/c066669-W0b && OMSTR_GOLDEN_OUT="$PWD/../../../fixtures/geometry" swift test --skip-build --filter GeometryTests.Golden)
```

## 件数

場面の数は次のコマンドで数える。`swift_golden.rs` のテストの数（`--include-ignored` で数えたもの）と同じ 41 になる。

```bash
jq '.scenes | length' fixtures/geometry/scenes.json
```

基本の形は 15 件。

```bash
jq '.primitives | length' fixtures/geometry/primitives.json
```

## scenes.json の形

一番上は `source`（書き出したテスト）、`flatteningTolerance`、`roundedDigits`、`scenes` を持つ。`scenes` の各要素は次のキーを持つ。

| キー | 中身 |
|---|---|
| `name` | 場面の名前。Rust のテスト名と同じ |
| `input` | 形の作り方。`op` が演算の名前で、残りのキーがその引数 |
| `result` | Swift 版の結果 |
| `fillDifferenceBoundsFromPrevious` | fill_difference の場面の一部だけが持つ。直前の場面との `fillDifferenceBounds` で、`[x, y, 幅, 高さ]` か `"null"` |

`input.op` は `window`・`corridor`・`band`・`union`・`unionPairwise`・`subtract`・`intersection`・`symmetricDifference`・`visibleArea`・`mask`・`lineSubtracting` のどれか。引数の形は `op` ごとに決まり、入れ子の形は同じ `input` の形をとる。入れ子の中には `circle`・`rectangle`・`path`・`droppingClosedLoops` も出る。素のパスは `{"op": "path", "elements": [...]}` で、要素の並びは下の primitives.json と同じ。塗りの規則はどれも winding。

`result` は次のキーを持つ。`area` から `rasterArea` までは面の結果だけが持ち、線の結果には無い。

| キー | 中身 |
|---|---|
| `kind` | `area`（面）か `lines`（線） |
| `contours` | 平らにした輪郭。各要素が `points`（`[x, y]` の並び）と `closed` を持つ |
| `area` | 輪郭から求めた符号付きの面積。入れ子の深さで符号を決める |
| `components` | 外側の輪郭の数 |
| `holes` | 穴の数 |
| `rasterArea` | CoreGraphics で 40 px/単位に塗って数えた面積。参考の値で、比べるときには使わない |

## primitives.json の形

一番上は `source` と `primitives` を持つ。`primitives` の各要素は `name`・`call`（作り方。`op` は `circle`・`rectangle`・`addArc`・`circleArcsPath` のどれか）・`elements` を持つ。`elements` は CoreGraphics の要素の並びをそのまま書いたもので、各要素は `type`（`move`・`line`・`cubic`・`close`）と `points` を持つ。
