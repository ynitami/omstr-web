# 文字の正解

Swift 版が文字の物をどう描くかの正解。WT の段（文字の描画）で Rust の結果と比べる。

| 段 | 使い方 |
|---|---|
| WT-1 | `mac-fonts.json` と `runs.json` の `substitutedFonts` で、フォント名の置き換えの規則を確かめる |
| WT-2 以降 | `runs.json` の行の幅・原点・字の位置と、PNG を Rust の描画と比べる |

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 書き出しのテスト | `goldens/swift/MapRenderTests/GoldenTextTests.swift`（`testGoldenWriteText`） |
| PNG を描いた道具 | Swift 版の `ocad-render`。描き方は `render.json` のとおり |
| 正解を作った Mac | macOS バージョン 27.2.1（ビルド 26B131）。`mac-fonts.json` の `macOS` にも書いてある |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit ddcd252 --out "$PWD/fixtures"
```

CoreText の字の形と入っているフォントは macOS の版で変わる。別の版で作り直して差が出たら、版の違いを先に疑う。

## ファイル

| ファイル | 中身 |
|---|---|
| `text-points.ocd` | 点の文字と枠の文字の地図。文字の物 48。色は黒・青・白の 3 つだけ |
| `text-lines.ocd` | 線に沿う文字の地図。文字の物 2（Arial と Hiragino Sans） |
| `text-points.png` | `text-points.ocd` を描いた PNG |
| `text-lines.png` | `text-lines.ocd` を描いた PNG |
| `runs.json` | 地図ごとの文字の物と、`Symbolizer` が作った文字の描き方（フォント、原点、行ごとの幅・ascent・descent・leading、字の番号と位置）。地図の `substitutedFonts` と `notes` も持つ |
| `mac-fonts.json` | 正解を作った Mac のフォントのファミリー名 244 と PostScript 名、名前ごとの `isInstalled` の答え |
| `render.json` | ocad-render で描く物の一覧と、描いたあとに確かめる条件 |

`text-points.ocd` の物は、揃え方（0〜10）、大きさと太字・斜体、語、フォント名（`ArialMT`・`arial`・`HiraginoSans-W3`・`Hiragino Sans`・入っていない名前・Windows の名前）、日本語の太字と斜体、複数行、枠（0〜3）、角度、書式つきの文字（座標が 4 つ以上の物を含む）、長い日本語の行を、重ならない位置に並べる。

## 範囲を決められる形

白の地にした。どちらの地図も、文字の物のほかに物を置かない。PNG で白でない画素は、どれも文字（と枠）から来る。WT-3 はこの PNG をそのまま文字の所の比べに使える。

## 画素と地図の座標

200 dpi で描く。1 画素は 25.4 / 200 = 0.127 mm。画素の数は範囲の幅（mm）に 200/25.4 を掛けて、いちばん近い整数に丸める。形式は 8 bit の RGBA、sRGB で、白で塗ってから描くので不透明。

| PNG | 範囲（mm） | 画素の大きさ |
|---|---|---|
| `text-points.png` | x −0.8〜200.8、y −0.8〜150.8 | 1587 × 1194 |
| `text-lines.png` | x −0.8〜80.8、y −0.8〜40.8 | 643 × 328 |

地図の y は上向き、画素の y は下向き。画素 (0, 0) の左上の角が範囲の左上（x の最小、y の最大）に当たる。

```text
画素の x = (地図の x + 0.8) × 200 / 25.4
画素の y = (範囲の y の最大 − 地図の y) × 200 / 25.4
```

範囲の y の最大は `text-points.png` で 150.8、`text-lines.png` で 40.8。色の換算は `fixtures/ocad/README.md` と同じ素朴な CMYK→RGB。比べるときの許容は完全な一致（`scripts/swift-goldens.sh` の `png_tolerance`）。
