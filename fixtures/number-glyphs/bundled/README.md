# 同梱の欧文の書体の番号の字の輪郭

`fonts/Arimo-Regular.ttf` の字の輪郭を、Rust を使わない道具で書き出したもの。`omstr-model` の `number_glyphs_golden` が、Rust の輪郭をこれと比べる。

| 項目 | 値 |
|---|---|
| 道具 | HarfBuzz の `hb-vector` 15.1.0 |
| スクリプト | `scripts/bundled-number-outlines.sh`（`FONT` で書体、`OUT` で出力先を変えられる） |
| 字 | `0`〜`9`・`/`・`A`・`a`・`S`・`-`・`.`・空白（`fixtures/sheet-title/number-outlines.json` の一字の輪郭と同じ字） |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/bundled-number-outlines.sh
```

## 座標

パスの座標はフォントの単位（1 em = 2048）。原点は字の送りの始まりの基線の上。パスは `<g transform="scale(1,-1)">` の中にあり、パスの数そのものは y が上向き。`viewBox` は字の箱に余白を足したもので、比べには使わない。空白の SVG はパスを持たない。
