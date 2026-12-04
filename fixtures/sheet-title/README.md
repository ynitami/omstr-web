# 用紙の題と番号の字形の正解

Swift 版が用紙の題（コース名などの行）と管制の番号をどう組むかの正解。

| 段 | 使い方 |
|---|---|
| WT-1 | `number-outlines.json` の輪郭と、同梱の欧文の書体の輪郭を比べる（`omstr-model` の `number_glyphs_golden`） |
| WT-2 以降 | `layouts.json` の行の幅・原点・字の位置を Rust の題の組み方と比べる |

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 書き出しのテスト | `goldens/swift/CourseModelTests/GoldenSheetTitleTests.swift`（`testGoldenWriteSheetTitles`・`testGoldenWriteNumberOutlines`） |
| 正解を作った Mac | macOS バージョン 27.2.1（ビルド 26B131） |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit ddcd252 --out "$PWD/fixtures"
```

## ファイル

| ファイル | 中身 |
|---|---|
| `layouts.json` | 場面 2 つ（`sample` は用紙 3、`built` は用紙 6）。場面ごとに大会の JSON と、用紙ごとの題の行（文字、大きさ、太字、フォント、基線の原点、幅、字の番号と位置）と範囲。`fonts` に使ったフォントの寸法 |
| `number-outlines.json` | 番号のフォント（ArialMT）の `digitHeightPerEm` と、字の高さ 1 のときの輪郭 23（`0`〜`9`・`/`・`A`・`a`・`S`・`-`・`.`・空白と、`11`・`10`・`47`・`1/3`・`12/34`・`S1`）。輪郭ごとに幅、墨の箱（墨が無ければ `null`）、パスの要素 |

`sample` は `Fixtures/format-v9/sample.omstr` の大会を番号を振り直して使う。`built` は欧文・日本語・混ざった名前・分岐・長い名前のコースと、用紙の大きさ・題の位置・回転の違う用紙 6 枚を持つ。

## 範囲を決められる形

PNG は作らない。行と輪郭を数で持つので、画素と座標の対応は無い。座標は mm で、y は上向き。`number-outlines.json` の輪郭は字の高さを 1 とした単位で、`number_path` と同じく中心を原点に置く（行の幅の中央、基線は y = −0.5）。墨の箱は `[x, y, 幅, 高さ]`。
