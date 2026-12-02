# OCAD の読み込みと書き出しの正解データ

Swift 版の OCADKit が .ocd を読んだ結果を全部のフィールドで書き出したもの。Rust の `omstr-ocad` と突き合わせるために使う。`core/crates/omstr-ocad/tests/swift_golden.rs` が読む。

| 段 | 使い方 |
|---|---|
| W1-1 | 地図ごとに読んだ結果を全部のフィールドで比べる。書き直したバイト列を比べる。Rust の `OcadFixture` が同じ地図を組むことを比べる。単一バイトの文字列の解き方を比べる |
| W1-2 | 記号化が使う線・面・文字の記号のフィールドと要素の `flags` は、`fixture-rich-symbols` でどれも 0 でない互いに違う値を読んで比べた。線の文字（種類 6）と四角（種類 7）は `fixture-line-text-and-rectangle` の 1 つずつ、物の状態は `fixture-object-states` で比べた。点の記号の要素の `flags` と、文字の記号の読み飛ばす領域に 0 でない値が入る場合は比べていない |
| W5b | Swift 版と同じ .ocd を書き出すことの基準として `rewrite-*.ocd` を読める。線・面・文字の記号は `rewrite-fixture-rich-symbols.ocd` で、読むフィールドを全部 0 でない値にして比べた |

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（今は omstr の `c06666992efba8a220a3dd9fd99d70e928282ac4`） |
| 書き出したテスト | `goldens/swift/MapRenderTests/GoldenOcadReadTests.swift`（`testGoldenWriteOcadRead`） |
| JSON の形 | `JSONSerialization` の `.prettyPrinted`・`.sortedKeys`・`.withoutEscapingSlashes` と末尾の改行 |

作り直すコマンドは次の通り（リポジトリの根で）。clone の元の既定は `../omstr`。

```bash
scripts/swift-goldens.sh --commit c066669 --out "$PWD/fixtures"
```

## JSON の形

Swift の値を `Mirror` でそのまま起こしている。キーは Swift のプロパティ名のまま。

| Swift の値 | JSON |
|---|---|
| 構造体・名前付きタプル | プロパティ名をキーにした辞書 |
| 値を持たない enum の case | case の名前の文字列（例 `"normal"`） |
| 値を持つ enum の case | case の名前を一つだけキーにした辞書（例 `{"other": 5}`、`{"line": {...}}`） |
| Optional | 無ければ `null` |
| 整数（`Int`・`Int32`・`UInt8` など） | 生の整数 |
| `Double` | 数。無限大と NaN は `"inf"`・`"-inf"`・`"nan"` の文字列 |
| `Character`（値の文字列のフィールドの記号） | Unicode のスカラー値の配列 |

地図の JSON のキーは次の通り。

| キー | 中身 |
|---|---|
| `byteCount` | 入力の .ocd のバイト数 |
| `header`・`colors`・`symbols`・`indexEntries`・`objects`・`parameterStrings`・`diagnostics` | `OcadFile` の同じ名前のプロパティ |
| `parameterStringReadings` | 値の文字列ごとに、各フィールドの値を前後の空白（`.whitespaces`）を除いて `Double(_:)`・`Int(_:)` で読んだ結果（`fields`）と、記号 `m`・`x`・`K`・`;`・`` ` `` を `value(_:)`・`double(_:)`・`int(_:)` で引いた結果（`lookups`） |
| `derived.mapScale`・`printArea`・`scaleParameters`・`realWorldScaleParameters` | `OcadFile` の同じ名前の計算プロパティ |
| `derived.symbolsByNumber` | 記号の番号（文字列）から、`symbolsByNumber` が採った記号の `symbols` での位置 |
| `derived.visibleObjects` | `visibleObjects` の物の `objects` での位置 |
| `derived.extent` | `extent(of: visibleObjects)` |
| `rewrite` | 合成の地図 2 つだけ。下の「書き直し」の記録 |

## 書き直し

合成の地図 2 つと `fixture-rich-symbols.ocd` を Swift 版で読み、次のとおり `OcadMapWriter` に渡して書き直したものが `rewrite-*.ocd`。Rust の側も同じ手順で書き直し、バイト列が `rewrite-*.ocd` と同じことと、書き直しを読み戻した記号の本体（`kind`）が元と同じことを確かめる。

1. `colors` に読んだ `colors` をそのまま渡す
2. `symbols` に読んだ `symbols` をそのまま渡す
3. 読んだ `objects` を順に `add(_:)` で足す（`bounds` は渡さない）
4. `parameterStrings` に、読んだ値の文字列から色の種類（9）を除いたものを渡す。色は 1 の `colors` から書かれるため

合成の地図の JSON の `rewrite` には、書き直したバイト列が元の .ocd と同じだったか（`identical`）、違えば最初に違う位置（`firstDifference`）と違うバイトの数（`differingBytes`）、書き直した長さ（`length`）を記録する。これは Swift 版の性質の記録で、Rust の側では比べない。今は 2 つとも元の .ocd と同じになる。

`fixture-rich-symbols` の書き直しは元の .ocd と同じにはならない（元は 20051 バイト、書き直しは 20150 バイト）。地図は `OcadFixture` で組んだもので、`OcadMapWriter` とは組み方が違うため。読み戻すと、記号（本体・番号・説明・使う色・大きさ）・色・物は元と同じで、ファイルの頭・物の索引（範囲・長さ・色）・値の文字列が違う。Swift 版の書き出しのテストは、書き直しを読み戻した記号の本体が元と同じことを確かめてから書く。線・面・文字の記号で読むフィールドのうち、`OcadMapWriter` が書かないものは無い。

## ファイル

元の合成の地図（`synthetic-with-text.ocd`・`synthetic-without-text.ocd`）は `fixtures/ocad/` のものを読み、このフォルダには写さない。

| ファイル | 入力 | 中身 |
|---|---|---|
| `synthetic-with-text.json` | `fixtures/ocad/synthetic-with-text.ocd`（`GoldenSyntheticMap.bytes(includingText: true)`） | 地図の JSON と書き直しの記録 |
| `synthetic-without-text.json` | `fixtures/ocad/synthetic-without-text.ocd` | 同上 |
| `rewrite-synthetic-with-text.ocd` | 上の地図 | 書き直したバイト列 |
| `rewrite-synthetic-without-text.ocd` | 上の地図 | 書き直したバイト列 |
| `parameter-strings.ocd`・`.json` | `OcadMapWriter` で値の文字列だけを書いた地図 | 縮尺の値の文字列（種類 1039）の値の読み方。前後の空白・改行・`0x` と `0X`・`1e400`・`1e-400`・先頭の 0・`+` と `-0` など。フィールドの記号に結合文字（U+0301・U+200D・U+FE0F・U+20DD）が付く場合と U+212A。印刷範囲（1026）・下絵（8）・色（9）の文字列も 1 つずつ |
| `single-byte.json` | バイト列の一覧 | `ByteReader.decodeSingleByte` の結果。0x80〜0xFF の 1 バイトずつと、UTF-8・CP1252・CP1252 で決まっていないバイト・BOM・UTF-8 として正しくない並びの組み合わせ。`entries` の各要素が `bytes` と `scalars`（Unicode のスカラー値） |
| `fixture-default.ocd`・`.json` | `OcadFixture.build()` | 既定の色 3・記号 3（点・線・面）・物 3 |
| `fixture-object-states.ocd`・`.json` | `OcadFixture.build(objects:opacity:)` | 物の状態が 1・2・0・3・1 の 5 つ（最後は文字「Välimäki」を持つ）と、色 1 の不透明度 66。読むのは状態 1 と 2 の物だけで、見える物は状態 1 の 2 つ |
| `fixture-duplicate-symbol-numbers.ocd`・`.json` | `OcadFixture.build(symbols:)` | 番号 505000 の線の記号が色と幅を変えて 2 つ。`symbolsByNumber` が先のものを採る |
| `fixture-line-text-and-rectangle.ocd`・`.json` | `FixtureSymbol` で本体を組んだ記号 2 つ | 線の文字（種類 6。フォント名に CP1252 の 0xE9 を含む）と四角（種類 7。本体の後ろに余分な 4 バイト）の記号と、それを使う物。四角の余りは診断に出る |
| `fixture-rich-symbols.ocd`・`.json` | `FixtureSymbol` で本体を組んだ線・面・文字の記号と、既定の点の記号 | 線・面・文字の記号の読むフィールドに、0 でない互いに違う値を入れた（記号の中で重ならない。真偽の値は真）。線は主・副・角・始め・終わりの要素を 1 つずつ持ち、要素の `flags` は 0x0001・0x0002・0x0004・0x0008・0x0101、要素の点の数も互いに違う。面は模様の要素 1 つ（`flags` 0x8002）と縁の記号を持つ。文字は枠と点の記号を持つ。色は既定の 3 つに番号 3〜17 を足し、記号の色をそこから振る。それぞれの記号を使う物が 1 つずつ |
| `rewrite-fixture-rich-symbols.ocd` | 上の地図 | 書き直したバイト列 |

## 比べ方

`swift_golden.rs` は、`fixtures/ocad/synthetic-*.ocd` とこのフォルダの .ocd（`rewrite-*.ocd` を除く）を読み、同じ形の木を Rust で組んで、名前が同じ JSON と全部の項目で比べる。整数は、JSON の数が小数部 0 で絶対値が 2^53 未満であり、Rust の整数も絶対値が 2^53 未満で、値が等しいときに一致とする。小数は `f64::to_bits` が等しいときに一致とする。文字列・真偽・`null` は完全に一致させる。比べた地図の名前の集合が、このフォルダの JSON から `single-byte.json` を除いた集合と同じことも確かめる。地図を足すときは、.ocd と JSON を同じ名前で足せばテストが拾う。

`fixture-*.ocd` は、Rust の `tests/support/fixture.rs` の `OcadFixture` で Swift 版の `fixtureMaps()` と同じ組み方をした結果とバイトで比べる。Rust で組む地図の名前の集合と、このフォルダの `fixture-*.ocd` の名前の集合が同じことも確かめる。
