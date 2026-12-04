# WT-3 報告（地図の文字を描く）

## 引き継ぎ

区切り 2 まで。文字の op（`DrawOp::Text`）、注記、置き換えの表、非零の塗り、字形の三角形の使い回し、SVG、差し替えた二つのテストと新しいテスト `tests/text_ops.rs` ができた。

残り（区切り 3）: 境界の crate に日本語の書体を渡す口、フォントを配る、確かめのページとテスト、配信のビルド、大きさと時間、地図の頂点の数とフレームでの三角形の確かめ。

## 持ち込み

| 項目 | 値 |
|---|---|
| 追いついた Swift 版のコミット | ddcd252 |
| 持ち込んだコミット | 無し |
| 持ち込まなかった物 | ux4 |
| 使った正解 | WT-1 の `fixtures/text/` と W0c の `fixtures/ocad/`（新しく作っていない） |

## 完了条件

区切り 3 で書く。

## Swift 版と Rust の対応

| Swift（`MapScene.swift`） | Rust（`omstr-symbolize`） |
|---|---|
| `DrawOp.text(TextRun)` | `DrawOp::Text(TextOp)`。run を描く時でなく記号化の時に並べ、字ごとの `TextGlyph { key, ink, transform }` を持つ |
| `DrawOp.boundingBox` の `.text`（届く範囲の粗い正方形） | `TextOp::bounding_box`（字ごとの墨の箱を置いた所の外接） |
| `TextPainter.draw` の基準点へ動かして回す | `transform` = 行の原点 + 字の x へ動かし、`angle_degrees` で回し、`anchor` へ動かす |
| 行 i の位置 `origin.x − width × alignmentFactor`、`origin.y − i × lineSpacing` | 同じ式（`GlyphInks::text_op`）。幅は WT-2 の `layout_lines` の行の幅 |
| 縁取り（`outlineWidth > 0`）は `.stroke` で丸い角の線 | 字の輪郭を丸い角・幅 `outline_width` の線にし、非零でまとめた形を塗る。縁取りの run は本体の run より先に返るので、`append` が先に積む |
| 塗り（CoreText は非零） | 字の輪郭を非零でまとめてから、偶奇の面として三角形と SVG に渡す（Arimo の重なった輪郭 47 字と、隣の字の重なりも塗りつぶす） |
| `MapScene.substitutedFonts` | `MapScene::substituted_fonts`（`FontResolver::substitutions()` の写し） |
| 注記「text shadow or rectangle framing not drawn」「line text drawn straight from its first segment」 | `text_runs` が返す注記を `Symbolizer::note` に足す |
| 色の表に無い色の run（87〜93 行） | 既にある `append` が落として「color number not in color table」を付ける |

## ux4 を外した所

無し。

## 作った正解

無し。

## 推奨案で決めたこと

### 最初に確かめる前提（区切り 1 の計測）

使い捨ての計測 `tmp/WT-3/glyph-measure/`（`omstr-text` の `glyph_outline` を非零で正規化し、`omstr-symbolize` の `triangles` で三角形にする）。出力は `tmp/WT-3/glyph-measure.txt`。点は輪郭の要素（移動・直線・曲線の終点）の数、頂点は三角形の数 × 3。

10 pt（3.53 mm）の字形ごとの数:

| 書体 | 字形の数 | 点 平均 / 最大 | 頂点 平均 / 最大 |
|---|---|---|---|
| Arimo Regular（全部の字形） | 369 | 24.1 / 63 | 130.5 / 522 |
| Arimo Bold | 369 | 24.1 / 63 | 128.9 / 516 |
| Arimo Italic | 369 | 25.6 / 74 | 131.8 / 519 |
| Arimo Bold Italic | 369 | 25.6 / 74 | 131.6 / 516 |
| BIZ UDGothic Regular（JIS 第 1 水準から 5 字おきに 500 字） | 500 | 60.7 / 117 | 255.1 / 498 |
| BIZ UDGothic Bold（同じ 500 字） | 500 | 60.9 / 119 | 257.5 / 510 |

頂点の数は曲線を 0.005 mm の許容で折れ線にするので、字の大きさで変わる。日本語 Regular の頂点の平均は 6 pt で 226.7、10 pt で 255.1、20 pt で 305.6。

日本語を 2,000 字並べた見積もり（10 pt）: 約 51 万頂点（8 バイト/頂点で約 4.1 MB）。W1 の計測の実地図は 76 万〜216 万頂点で、いちばん小さい地図に足しても 1.67 倍。

書体を読む時間（この Mac のネイティブ、release）: 欧文 4 書体 0.2 ms、日本語 2 書体 0.01 ms 未満（`ttf-parser` は表の位置を読むだけで、字形はその場で読む）。wasm32 で Chromium の中で読む時間は、境界の crate に口を足した区切り 3 で、Worker の中の時間として測る。

### 決め（仮）

| 判断の材料 | 三角形 | SDF |
|---|---|---|
| 出力（PDF・SVG） | 画面と同じ輪郭を使う | 画面だけ別の表現（字ごとの距離場の画像）を持つ |
| 日本語の字数 | 字形ごとに一度三角形にし、出るたびに使い回す | 地図に出た字だけをその場で焼く置き場と追い出しが要る |
| 拡大の滑らかさ | どの倍率でも輪郭どおり（MSAA 4） | 焼いた解像度を超えると角が丸まる |
| 頂点 | 字あたり平均 130（欧文）・255（日本語） | 字あたり 6 |

三角形に仮に決めた。三角形にしない判断の線（文字の多い地図で Chromium のフレームの平均が文字なしの 1.5 倍を超える、または頂点の数が 3 倍を超え、使い回しで下げられない）は、区切り 3 で、実地図に日本語を 2,000 字足した地図と足さない地図で確かめる。合成の地図だけだと、文字なしの地図の頂点がほぼ 0 で、比が意味を持たないため。

## 持ち主の確認

区切り 3 で書く。

## 計画への追記

区切り 3 で書く。

## 次の段へ

区切り 3 で書く。

## 未検証

区切り 3 で書く。

## テストの書き写し

この段に割り当てたテストファイルは無い（WT-2 が全部扱った）。一覧は作っていない。

## コミット

区切り 3 で書く。
