# WT-3 報告（地図の文字を描く）

## 引き継ぎ

終わった。区切り 3 まで全部コミットした。完了条件 1〜12 の結果は「完了条件」の節にある。

## 持ち込み

| 項目 | 値 |
|---|---|
| 追いついた Swift 版のコミット | ddcd252 |
| 持ち込んだコミット | 無し |
| 持ち込まなかった物 | ux4 |
| 使った正解 | WT-1 の `fixtures/text/` と W0c の `fixtures/ocad/`（新しく作っていない） |

## 完了条件

### 結果

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1 Rust のテスト | 満たす | 三つの crate の `cargo test` が 0 で終わった。始めの名前は全部ある（二つ目のコマンドは何も出さない）。増えた ignore は無い（`tmp/WT-3/ignored-diff.txt` が空） |
| 2 画面のテストを消していない | 満たす | 一つ目のコマンドも、`render-check.spec.ts` の消した行の確かめも何も出さない |
| 3 文字の比べのテスト | 満たす | 下の「文字の比べ」。`scripts/test.sh` の中で両方のブラウザで通った |
| 4 範囲の外 | 満たす | 一つ目は 0 で終わる。消した行は 9（下の表）。三つ目は何も出さない |
| 5 許した範囲 | 満たす | 何も出さない |
| 6 全テスト | 満たす | `OMSTR_TEST_OUT="$PWD/tmp/WT-3" scripts/test.sh` が 0 で終わった（Rust 577 通過・17 ignore、Playwright WebKit 24 通過・4 skip、Chromium 28 通過）。直しの 1 回目のあとも同じ数で通った。そのあとの `git status --short` は、この報告の書きかけだけだった（このあとコミットした） |
| 7 配信のビルド | 満たす | `tmp/WT-3/deploy.8eWhAW` で流した。Arimo のファイルは無い。BIZ UDGothic の二つは `assets/BIZUDGothic-Regular-<hash>.ttf` と `assets/BIZUDGothic-Bold-<hash>.ttf` で、`fonts/` と同じバイト列で、`sw.js` の一覧にある。hash 付きの名前は、条件の `for` の探し方（`名前-*.ttf`）でそのまま見つかる。告知の `grep -c` は 4。見本と正解は無い。15 ファイル、5,420 KB |
| 8 告知の一覧 | 満たす | `node scripts/third-party-list.mjs --check` が 0 で終わる（npm の依存は足していない） |
| 9 測った物 | 満たす | 下の表 1〜3 |
| 10 参照用のコピー | 満たす | `git -C tmp/swift/ddcd252 status --short` が空、HEAD は ddcd252 |
| 11 報告の見出し | 満たす | 見出しの確かめが何も出さない |
| 12 コミット | 満たす | 変更は全部コミットした。ブランチは `main` のまま |

### 差し替えたテストと新しいテスト

| 前の名前 | 新しい名前 |
|---|---|
| `synthetic_maps_leave_no_notes_and_text_adds_no_ops` | `synthetic_maps_leave_no_notes_and_only_the_text_map_adds_text_ops` |
| `rectangle_symbol_becomes_a_closed_outline_and_notes_its_square_corners` | `rectangle_symbol_becomes_a_closed_outline_beside_the_line_text_and_both_are_noted` |

| 新しいテスト | 確かめること |
|---|---|
| `omstr-symbolize/tests/text_ops.rs` の `the_scene_substitutes_the_fonts_and_notes_the_text_as_swift_did` | `MapScene::substituted_fonts` と注記が `fixtures/text/runs.json` の `substitutedFonts`・`notes` と一致する |
| 同 `text_ops_stand_in_their_color_layer_where_the_runs_put_each_glyph` | 文字の op を、`text_runs` の run の数・色・字の位置から別に求めた期待と比べる |
| 同 `every_text_op_fills_the_nonzero_union_of_its_line_outlines` | 全部の文字の op の偶奇の面積が、`line_outline` の和を非零で塗った面積と 1e-6 で合う。重なりを消さない形では合わない（負の対照） |
| 同 `bundled_glyphs_with_overlapping_contours_fill_their_nonzero_area` | `OVERLAPPING_GLYPHS` の 47 字（写し）で、三角形の面積が非零の面積と合い、偶奇とは合わない |
| 同 `triangulation_reuses_glyph_triangles_keyed_by_face_size_and_outline` | 使い回した三角形が op ごとの `triangles(op.ink())` と一致する。鍵から書体・大きさ・縁取りの幅を抜くと落ちる |
| 同 `without_the_japanese_font_the_japanese_characters_are_left_out` | 日本語の書体が無いとき、日本語の字を描かない |
| 同 `the_japanese_font_is_needed_by_the_characters_and_not_by_the_font_name` | 物 24・26・27 と線の文字で、日本語の書体が要ると判定する |
| `omstr-wasm/tests/japanese_fonts.rs` の 4 つ | 書体を渡す口、壊れた書体を断ること、日本語の無い地図、字ごとの情報 |
| `web/tests/japanese-fonts.spec.ts` の 4 つ | 開発サーバーと `vite preview` で、描けない字 0・応答 ok・`fonts/` と同じバイト列。日本語の無い地図では取得しない。告知に書体の名前と OFL の全文がある |
| `web/tests/render-check.spec.ts` の「WebGL で描いた文字ありの地図が、文字の所に絞った比べと物ごとの墨の箱・重心・量で Swift の PNG と合い、負の対照は落ちる」と、「SVG で …」で始まる同じ形の名前 | 下の「文字の比べ」 |

`tests/symbolize.rs` の差:

```diff
diff --git a/core/crates/omstr-symbolize/tests/symbolize.rs b/core/crates/omstr-symbolize/tests/symbolize.rs
index b41ae96..4179951 100644
--- a/core/crates/omstr-symbolize/tests/symbolize.rs
+++ b/core/crates/omstr-symbolize/tests/symbolize.rs
@@ -48,12 +48,16 @@ fn layers_follow_the_color_table_including_colors_without_objects() {
 }
 
 #[test]
-fn synthetic_maps_leave_no_notes_and_text_adds_no_ops() {
+fn synthetic_maps_leave_no_notes_and_only_the_text_map_adds_text_ops() {
     let without = Symbolizer::scene(&fixture("ocad/synthetic-without-text.ocd"));
     let with = Symbolizer::scene(&fixture("ocad/synthetic-with-text.ocd"));
     assert!(without.notes.is_empty() && with.notes.is_empty());
-    let ops = |s: &MapScene| s.layers.iter().map(|l| l.ops.len()).collect::<Vec<_>>();
-    assert_eq!(ops(&without), ops(&with));
+    let is_text = |op: &&DrawOp| matches!(op, DrawOp::Text(_));
+    let text_ops = |s: &MapScene| s.layers.iter().map(|l| l.ops.iter().filter(is_text).count()).sum::<usize>();
+    assert_eq!(text_ops(&without), 0);
+    assert!(text_ops(&with) > 0);
+    let other_ops = |s: &MapScene| s.layers.iter().map(|l| l.ops.iter().filter(|op| !is_text(op)).cloned().collect::<Vec<_>>()).collect::<Vec<_>>();
+    assert_eq!(other_ops(&with), other_ops(&without));
 }
 
 #[test]
@@ -75,24 +79,28 @@ fn triangle_area_of_every_op_matches_its_even_odd_fill_area_within_one_millionth
 }
 
 #[test]
-fn rectangle_symbol_becomes_a_closed_outline_and_notes_its_square_corners() {
+fn rectangle_symbol_becomes_a_closed_outline_beside_the_line_text_and_both_are_noted() {
     let scene = Symbolizer::scene(&fixture("ocad-read/fixture-line-text-and-rectangle.ocd"));
     let ops: Vec<&DrawOp> = scene.layers.iter().flat_map(|l| &l.ops).collect();
-    assert_eq!(ops.len(), 1);
+    assert_eq!(ops.len(), 2);
     assert_eq!(scene.layers[0].ops.len(), 1);
+    assert_eq!(ops.iter().filter(|op| matches!(op, DrawOp::Text(text) if !text.glyphs.is_empty())).count(), 1);
     let DrawOp::Shape(GlyphShape::Stroke(path, style)) = ops[0] else { panic!("rectangle is a stroke") };
     assert_eq!(*style, plain_stroke(0.3));
     let outline = path.flatten(0.01);
     assert_eq!(outline.len(), 1);
     assert!(outline[0].closed);
     assert_eq!(outline[0].points[..4], [Point::new(0.0, 0.0), Point::new(30.0, 0.0), Point::new(30.0, 20.0), Point::new(0.0, 20.0)]);
-    assert_eq!(scene.notes, BTreeMap::from([("rectangle corner radius drawn square".to_string(), 1)]));
+    assert_eq!(
+        scene.notes,
+        BTreeMap::from([("line text drawn straight from its first segment".to_string(), 1), ("rectangle corner radius drawn square".to_string(), 1)])
+    );
 }
 
 fn layer_with(op: DrawOp) -> MapScene {
     let mut layer = SceneLayer::new(OcadColor::new(0, "0", Cmyk::new(0.0, 0.0, 0.0, 100.0)), [0.0; 3]);
     layer.append(op);
-    MapScene { layers: vec![layer], extent: Rect::new(0.0, 0.0, 30.0, 30.0), notes: BTreeMap::new() }
+    MapScene { layers: vec![layer], extent: Rect::new(0.0, 0.0, 30.0, 30.0), notes: BTreeMap::new(), substituted_fonts: BTreeMap::new() }
 }
 
 fn square(x: f64, y: f64, size: f64) -> Path {
```

`tests/scene_order.rs` の差:

```diff
diff --git a/core/crates/omstr-symbolize/tests/scene_order.rs b/core/crates/omstr-symbolize/tests/scene_order.rs
index 07efb10..7eb72e1 100644
--- a/core/crates/omstr-symbolize/tests/scene_order.rs
+++ b/core/crates/omstr-symbolize/tests/scene_order.rs
@@ -29,6 +29,7 @@ fn scene(top_opacity: f64) -> MapScene {
         layers: vec![square(color(0, top_opacity), RED), square(color(1, 100.0), BLUE)],
         extent: full(),
         notes: BTreeMap::new(),
+        substituted_fonts: BTreeMap::new(),
     }
 }
```

### 消した行（`src` の 9 行）

| 行 | ファイル | 理由 |
|---|---|---|
| `use std::collections::BTreeMap;` | `scene_mesh.rs` | `HashMap` を足した `use` に書き直した |
| `use crate::map_scene::{Ink, MapScene};` | `scene_mesh.rs` | `winding`・`DrawOp` を足した `use` に書き直した |
| `let Ink { shapes, opacity } = op.ink();` とその次の 2 行 | `scene_mesh.rs` | `triangulate` の層の中の繰り返しを、文字の op は字ごとの三角形を使い回す `op_triangles` に通す形に直した。文字でない op の三角形は前と同じ |
| `MapScene { layers: self.layers, extent, notes: self.notes }` | `symbolizer.rs` | `substituted_fonts` を足した |
| `OcadSymbolKind::Text(_) \| OcadSymbolKind::LineText(_) => {}` | `symbolizer.rs` | 文字の物から `text_runs` を呼ぶ枝にした |
| `OcadFile::parse(bytes).map(...)` | `omstr-wasm/src/lib.rs` | `MapDocument::new` の中身。欧文だけの書体の欄 `fonts` を足した。関数の形は同じ |
| `self.scene.get_or_init(...)` | `omstr-wasm/src/lib.rs` | 渡された書体で記号化するよう `scene_with_fonts` を呼ぶ形にした |

公開の関数の形（引数と戻り値）を変えた行は無い。

### 文字の比べ

結果の JSON は `tmp/WT-3/render-check/<ブラウザ>-<描き方>-<地図>-text.json` の 12（2 × 2 × 3）。比べた地図は W0c の `synthetic-with-text` と、WT-1 の `text-points`・`text-lines` の全部（全部で 52 物、欧文 35・日本語 17）。

差の大きい画素の割合（欧文は 0.30 以下で判定。日本語は記録だけ。理由は「計画への追記」）:

| ブラウザ | 描き方 | 地図 | 欧文の所 | 日本語の所（記録だけ） | 所の外 | 描かない 欧文 / 日本語 | 3 画素ずらす 欧文 / 日本語 | 物 |
|---|---|---|---|---|---|---|---|---|
| chromium | svg | synthetic-with-text | 0.185 | 0.286 | 0.0038 | 0.371 / 0.367 | 0.462 / 0.506 | 2 |
| chromium | svg | text-lines | 0.295 | 0.309 | 0.0000 | 0.389 / 0.462 | 0.522 / 0.510 | 2 |
| chromium | svg | text-points | 0.286 | 0.371 | 0.0000 | 0.404 / 0.358 | 0.504 / 0.462 | 48 |
| chromium | webgl | synthetic-with-text | 0.194 | 0.290 | 0.0239 | 0.371 / 0.367 | 0.471 / 0.500 | 2 |
| chromium | webgl | text-lines | 0.274 | 0.300 | 0.0000 | 0.389 / 0.462 | 0.513 / 0.503 | 2 |
| chromium | webgl | text-points | 0.260 | 0.350 | 0.0000 | 0.404 / 0.358 | 0.496 / 0.448 | 48 |
| webkit | svg | synthetic-with-text | 0.184 | 0.290 | 0.0003 | 0.371 / 0.367 | 0.461 / 0.506 | 2 |
| webkit | svg | text-lines | 0.296 | 0.310 | 0.0000 | 0.389 / 0.462 | 0.524 / 0.511 | 2 |
| webkit | svg | text-points | 0.287 | 0.373 | 0.0000 | 0.404 / 0.358 | 0.505 / 0.463 | 48 |
| webkit | webgl | synthetic-with-text | 0.198 | 0.285 | 0.0237 | 0.371 / 0.367 | 0.471 / 0.498 | 2 |
| webkit | webgl | text-lines | 0.275 | 0.299 | 0.0000 | 0.389 / 0.462 | 0.512 / 0.504 | 2 |
| webkit | webgl | text-points | 0.260 | 0.350 | 0.0000 | 0.404 / 0.358 | 0.497 / 0.448 | 48 |

物ごとの比べ（全部の物、両方の描き方とブラウザ。外した物は無い）:

| 比べ | 許容 | 出どころ | 差の最大 欧文 / 日本語 | 負の対照（ずらした量） |
|---|---|---|---|---|
| 左右の辺 | 0.25 em + 1 画素（欧文・日本語） | 計画の初期値 | 0.51 mm / 0.30 mm | 許容 + 3 画素（8.2〜17.9 画素）。全部落ちた |
| 上下の辺 | 0.06 em + 1 画素。かぎ括弧のある物（物 21）だけ 0.23 em + 1 画素 | 0.06 em は計画の初期値（日本語のかぎ括弧の無い物の測った最大は 0.056 em）。0.23 em は WT-1 が測ったかぎ括弧の 0.2202 em | 0.25 mm / 0.25 mm | 許容 + 3 画素（5.0〜10.4 画素）。全部落ちた |
| 重心 | 2 画素（0.254 mm） | 計画の初期値 | 0.19 mm / 0.18 mm | 5 画素。全部落ちた。日本語の字だけ 4 画素ずらした版も全部落ちた（下） |
| 字ごとの墨 | 墨のある字ごとに Rust ÷ Swift が 0.5〜2 | この段で測った（「計画への追記」） | 0.67〜1.40 | 物の墨のある字を 1 字ずつ描かない対照（208 物の 1,784 字）。全部落ちた（その字の比が 0） |
| 墨の量（色ごと） | 欧文・日本語 0.75〜1.1、縁取りの色 0.9〜1.3 | この段で測った（「計画への追記」） | 欧文 0.80〜1.00、日本語 0.81〜1.04、縁取り 1.14〜1.18 | 物を描かないと全部落ちた。物 12 と 14 の取り違えは 1.23〜1.25 と 0.58〜0.59 で落ちた |

壊した版での確かめ（`tmp/WT-3/break-shift`・`tmp/WT-3/break-drop` に複製を作り、上の二つのテストを両方のブラウザで流した。結果は `tmp/WT-3/shift-out`・`tmp/WT-3/drop-out`）:

| 壊し方 | 結果 |
|---|---|
| 日本語の字だけを行の向きに 0.508 mm（4 画素）ずらす（`text_op.rs` で日本語の書体の字の変換に足す） | 4 つとも落ちた。日本語の字を持つ物は、3 枚の地図と 4 通りの描き方の全部（68）で重心が落ちた。日本語の字ごとのずれの中央値は 0.48〜0.60 mm。欧文だけの物は通った |
| 物ごとに UTF-16 の位置 2 の字を描かない | 4 つとも落ちた。位置 2 の字に墨がある物は全部「字ごとの墨」で落ちた（比 0）。通ったのは物 17 だけで、位置 2 が空白の物 |

特徴ごとの物（外した物は無い）: 欧文は回した物・揃え方 1・揃え方 2・複数行・縁取り・線の文字・太字・斜体の全部。日本語は回した物・揃え方 1・複数行・線の文字・太字・斜体。日本語の揃え方 2 と縁取りの物は `fixtures/text/` に無い。結果の JSON に `unverified` は無い。

### 表 1 成果物と Service Worker の大きさ

| 項目 | 着手前（63c5f91） | WT-3 |
|---|---|---|
| ファイルの数 | 13 | 15 |
| 合計 | 525,482 バイト | 5,518,316 バイト |
| Service Worker が前もって保存する一覧 | 12 件、524,034 バイト | 14 件、5,516,785 バイト |
| WebAssembly | 430,219 バイト（gzip 161,129・brotli 131,872） | 685,855 バイト（gzip 278,667・brotli 228,671） |

着手前の WebAssembly にも Arimo は入っている（WT-1）。増えた分は、文字の op と字形の三角形の使い回しと、日本語の書体を読む口。

| フォント | そのまま | gzip -9 | brotli 11 |
|---|---|---|---|
| `BIZUDGothic-Regular-<hash>.ttf` | 2,371,784 | 1,642,406 | 1,422,833 |
| `BIZUDGothic-Bold-<hash>.ttf` | 2,361,436 | 1,654,841 | 1,436,760 |

### 表 2 フォントの読み込みの時間

`vite preview` で配信のビルドを開き、`/vertical.html` で `fixtures/text/text-points.ocd` を開いた。3 回の中央値（ms）。

- 取得: Worker の中で二つの書体を `fetch` して読み終わるまで。
- Worker で読む: `use_japanese_fonts`。
- 初めの描画: 地図のファイルを選んでから、描き終わって 2 フレームまで。
- Service Worker を止めた: Playwright で Service Worker を止めた形（HTTP の保存だけ）。
- Service Worker を許した: 初めては、Service Worker がまだページを受け持っていない初めての訪問。二度目は読み直して受け持った後（`controller` があることを確かめた）。

同じ Mac の上の配信なので、取得の時間に回線の待ちは入らない（実際の回線では 4.7 MB の転送が加わる）。

| ブラウザ | Service Worker | 開いた回 | 取得 | Worker で読む | 初めの描画 | 描けない字 |
|---|---|---|---|---|---|---|
| chromium | 止めた | 初めて | 11.7 | 0.7 | 121 | 0 |
| chromium | 止めた | 二度目 | 10.9 | 0.5 | 106 | 0 |
| chromium | 許した | 初めて | 8.8 | 0.6 | 103 | 0 |
| chromium | 許した | 二度目 | 11.0 | 0.6 | 115 | 0 |
| webkit | 止めた | 初めて | 9.0 | 1.0 | 110 | 0 |
| webkit | 止めた | 二度目 | 7.0 | 1.0 | 87 | 0 |
| webkit | 許した | 初めて | 5.0 | 1.0 | 98 | 0 |
| webkit | 許した | 二度目 | 5.0 | 1.0 | 72 | 0 |

### 表 3 SDF か三角形か（地図の頂点の数とフレーム）

`web/bench.html` の自動計測（20 秒）を、Playwright のヘッドレスの Chromium と WebKit（1280 × 800）で 3 回ずつ流した中央値。結果は `tmp/WT-3/bench-results.jsonl`。

- 着手前: 63c5f91 を `tmp/WT-3/start-src` に展開して作った物。文字の op が無い（文字なしと同じ）。
- 日本語 2,000 字の地図: 10 pt の日本語 50 字の物を 40 行（JIS 第 1 水準から選んだ 500 字を 4 回ずつ）と、同じ所に線を 40 本置いた物。文字なしの地図は同じ線だけの物。

| ブラウザ | 版 | 地図 | 字 | 頂点 | 読み込み合計 ms | 図形化 ms | フレーム平均 ms | フレーム最悪 ms | 回 |
|---|---|---|---|---|---|---|---|---|---|
| chromium | WT-3 | japanese-2000-without-text | 0（描けない 0） | 240 | 54 | 3.3 | 16.7 | 50 | 3 |
| chromium | WT-3 | japanese-2000 | 2000（描けない 0） | 510,468 | 198.7 | 61 | 22.8 | 233.4 | 3 |
| chromium | WT-3 | 実地図 A | 281（描けない 0） | 2,801,238 | 1395.1 | 787.8 | 38.4 | 1466.6 | 3 |
| chromium | WT-3 | 実地図 C | 63（描けない 0） | 967,299 | 513.9 | 324.9 | 30.2 | 616.7 | 3 |
| chromium | WT-3 | 実地図 B | 263（描けない 0） | 1,170,081 | 642 | 340.4 | 27.9 | 766.6 | 3 |
| chromium | 着手前 | 実地図 A | —（描けない —） | 2,775,243 | 1319.2 | 776.5 | 38 | 1399.9 | 3 |
| chromium | 着手前 | 実地図 C | —（描けない —） | 958,398 | 507.2 | 321.7 | 29.8 | 616.7 | 3 |
| chromium | 着手前 | 実地図 B | —（描けない —） | 1,149,288 | 632 | 333.3 | 27.7 | 750 | 3 |
| webkit | WT-3 | japanese-2000-without-text | 0（描けない 0） | 240 | 12 | 4 | 16.7 | 20 | 3 |
| webkit | WT-3 | japanese-2000 | 2000（描けない 0） | 510,468 | 94 | 64 | 16.6 | 20 | 3 |
| webkit | WT-3 | 実地図 A | 281（描けない 0） | 2,801,238 | 813 | 771 | 16.7 | 20 | 3 |
| webkit | WT-3 | 実地図 C | 63（描けない 0） | 967,299 | 345 | 324 | 16.6 | 20 | 3 |
| webkit | WT-3 | 実地図 B | 263（描けない 0） | 1,170,081 | 368 | 341 | 16.6 | 20 | 3 |
| webkit | 着手前 | 実地図 A | —（描けない —） | 2,775,243 | 801 | 757 | 16.7 | 19 | 3 |
| webkit | 着手前 | 実地図 C | —（描けない —） | 958,398 | 334 | 319 | 16.6 | 19 | 3 |
| webkit | 着手前 | 実地図 B | —（描けない —） | 1,149,288 | 355 | 329 | 16.7 | 20 | 3 |

| 比 | Chromium | WebKit | 判断の線 |
|---|---|---|---|
| 実地図の頂点（WT-3 ÷ 着手前） | 1.009〜1.018 | 同じ | 3 倍 |
| 実地図のフレームの平均（WT-3 ÷ 着手前） | 1.007〜1.013 | 0.994〜1.000 | 1.5 倍 |
| 日本語 2,000 字の文字の頂点 | 510,228（見積もり 51 万） | 同じ | — |
| 日本語 2,000 字のフレームの平均（文字あり ÷ 文字なし） | 1.37（22.8 ms ÷ 16.7 ms） | 0.99 | 1.5 倍 |

日本語 2,000 字の地図の文字なしは頂点 240 なので、頂点の比は意味を持たない。頂点は実地図の比と、文字の頂点の絶対数で見た。実地図の字は 63〜281 字で、日本語は無い。ヘッドレスのブラウザは実機の GPU と違う（滑らかさは持ち主の確認 1）。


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
| `CTFontCreateWithName` で字形を引く（Mac の Arial・Hiragino） | 同梱の Arimo（WebAssembly に埋め込み）と BIZ UDGothic（Worker が取得して `use_japanese_fonts` で渡す） |

## ux4 を外した所

無し。この段は ddcd252 の正解（WT-1 の `fixtures/text/`）だけを使い、ux4 の振る舞いに触れる所が無かった。

## 作った正解

正解は作っていない。使った正解は WT-1 の `fixtures/text/`（`text-points`・`text-lines` の .ocd・PNG・`runs.json`）と W0c の `fixtures/ocad/`（`synthetic-with-text`・`synthetic-without-text`）。

比べと計測のために作った物（どれも `tmp/WT-3/` の下で、コミットしていない）:

| 物 | 場所 |
|---|---|
| 文字の所の絞りの範囲と差の画像 | テストが毎回作る。`tmp/WT-3/render-check/<ブラウザ>-<描き方>-<地図>-text-diff.png` |
| 日本語 2,000 字の地図と、同じ地図から文字を除いた地図 | `tmp/WT-3/bench-maps/japanese-2000.ocd`・`japanese-2000-without-text.ocd`（作るコード `tmp/WT-3/make-maps/`） |
| 字形ごとの頂点の計測 | `tmp/WT-3/glyph-measure/`・`tmp/WT-3/glyph-measure.txt` |
| 着手前のコミットのビルド | `tmp/WT-3/start-src/`（`git archive` で展開） |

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

日本語を 2,000 字並べた見積もり（10 pt）: 約 51 万頂点（8 バイト/頂点で約 4.1 MB）。区切り 3 で測った日本語 2,000 字の地図の文字の頂点は 510,228 頂点（日本語 2,000 字の地図の頂点 510,468 から、同じ線だけの地図の 240 を引いた数） で、見積もりと合った。

書体を読む時間（この Mac のネイティブ、release）: 欧文 4 書体 0.2 ms、日本語 2 書体 0.01 ms 未満（`ttf-parser` は表の位置を読むだけで、字形はその場で読む）。wasm32 の Worker の中で読む時間は「完了条件」の表 2 にある。

### 決め: 三角形

| 判断の材料 | 三角形 | SDF |
|---|---|---|
| 出力（PDF・SVG） | 画面と同じ輪郭を使う | 画面だけ別の表現（字ごとの距離場の画像）を持つ |
| 日本語の字数 | 字形ごとに一度三角形にし、出るたびに使い回す | 地図に出た字だけをその場で焼く置き場と追い出しが要る |
| 拡大の滑らかさ | どの倍率でも輪郭どおり（MSAA 4） | 焼いた解像度を超えると角が丸まる |
| 頂点 | 字あたり平均 130（欧文）・255（日本語） | 字あたり 6 |

区切り 1 で三角形に仮に決め、区切り 3 で確かめた（「完了条件」の表 3）。三角形にしない判断の線（文字の多い地図で Chromium のフレームの平均が文字なしの 1.5 倍を超える、または頂点の数が 3 倍を超え、使い回しで下げられない）には当たらなかった。実地図では頂点が 1.009〜1.018 倍、フレームの平均が 0.994〜1.013 倍。日本語 2,000 字の地図では Chromium のフレームの平均が文字なしの 1.37 倍（WebKit 0.99 倍）で、1.5 倍の線の内側だった。三角形に決めた。

採らなかった案: SDF。Decisions「地図とコースの表現」（画面には三角形）と別の表現を持つことになり、PDF・SVG と画面で字形の出どころが分かれる。判断の線に当たらなかったので、止まって聞く条件にも当たらなかった。

### 三角形の使い回しの形

- 字形の墨（輪郭を非零でまとめた形、縁取りは線にしてからまとめた形）を、書体・字形番号・大きさ・縁取りの幅を鍵に記号化の中で一度だけ作る（`GlyphInks`）。op は鍵と墨と置く変換を字ごとに持つ。
- 三角形にする時は、鍵ごとに局所の座標で一度だけ三角形にし（`GlyphTriangles`）、字ごとの変換で置く。地図の全部の層で一つの置き場を使う。
- 一つの op の中で字の墨の箱が重なるとき（斜体・太字の詰まった字、縁取り）は、字ごとに塗ると重なりが偶奇で抜けるので、その op だけ字を足し合わせて非零でまとめてから三角形にする。
- 採らなかった案: 置く変換まで鍵に入れる（使い回しが効かない）。op ごとに必ずまとめる（日本語 2,000 字で字ごとの三角形化を毎回やり直すことになる）。

### フォントを配る形と取得する時

- 日本語の書体は Vite の `?url` で `fonts/` から直に取り込み、`dist/assets/BIZUDGothic-*-<hash>.ttf` として出す。`web/public/` に写しを置かない。Service Worker の保存の一覧は成果物から作るので、二つの書体は前もって保存される。
- Worker は地図を読んだあと `needs_japanese_fonts()` を聞き、日本語の字があるときだけ二つの書体を `fetch` して `use_japanese_fonts` で渡す。日本語の有無は書体の名前でなく字で決める（Arial の物の中の日本語も拾う）。
- 採らなかった案: 起動のたびに取得する（日本語の無い地図でも約 9 MB）。WebAssembly に埋め込む（WebAssembly が同じだけ大きくなり、別に保存できない）。`MapDocument::new` に書体を足す（形を変えない決まり）。

### 文字の比べの形

「計画への追記」の通り。

## 持ち主の確認

### 1. 日本語の文字を入れた地図が PC のブラウザで滑らかに動くか

手順:

1. PC の Chrome で、WT-3 のプレビューの `/vertical.html` を開く（形は司令塔が push のあとに確かめる）。
2. 「地図」のファイルの選択で、`fixtures/text/text-points.ocd`（日本語の長い文と、日本語の太字・斜体・回した物がある）を開く。「文字」の欄が「描けなかった字 0」になることを見る。
3. 拡大・縮小・移動を 2 分ほど続ける。文字がずれないか、つぶれないか、動きが重くならないかを見る。
4. 日本語の地名のある実地図を持っていれば、それを開いて同じことをする（2 枚で約 5 分）。手元の実地図 3 枚には日本語の地名が無いので、セッションは日本語 2,000 字の合成の地図で代わりに測った。
5. 続けて Safari で同じことをする。

セッションが Playwright で確かめた所: `fixtures/text/text-points.ocd` を開いて描けない字が 0 であることを、開発サーバーと配信のビルドの両方、Chromium と WebKit で確かめた（`web/tests/japanese-fonts.spec.ts`）。日本語 2,000 字の地図の自動計測（拡大・縮小・移動を 20 秒）で、フレームの平均は Chromium 22.8 ms、WebKit 16.6 ms（「完了条件」の表 3）。画面の滑らかさと文字の見た目は、ヘッドレスのブラウザでは確かめられない。

### 2. フォントの読み込みが待てる長さか

手順:

1. Chrome の開発者ツールの「Application」→「Storage」で「Clear site data」を押す（初めて開く形）。
2. `/vertical.html` で `fixtures/text/text-points.ocd` を開き、地図が出て文字が出るまでの待ちを見る。開発者ツールの「Network」の欄で `BIZUDGothic-Regular-…ttf` と `BIZUDGothic-Bold-…ttf` の「Size」（転送した大きさ）と「Content-Encoding」を見る。圧縮されていれば 4.7 MB より小さい。
3. ページを読み直し（Service Worker が保存した後）、同じ地図をもう一度開いて待ちを見る。「Size」が「(ServiceWorker)」になる。
4. Safari で同じことをする（開発メニューの「キャッシュを空にする」と、Web サイトのデータの削除）。

セッションが測った秒数（`vite preview`、この Mac のヘッドレスのブラウザ、表 2 の中央値）: 取得 Chromium 9〜12 ms・WebKit 5〜9 ms、地図を選んでから文字が出るまで Chromium 103〜121 ms・WebKit 72〜110 ms（同じ Mac の上の配信なので回線の待ちが入らない。書体は二つで 4.7 MB、brotli にすると 2.9 MB）。二度目は Service Worker が保存した物を読む。

## 計画への追記

- 段を WT-1・WT-2・WT-3 に分けたこと。依存は WT-1 → WT-2 → WT-3、WT-3 → WC。W5a は WT-1 の輪郭と WT-2 の並びを使う。
- 正解を ddcd252 から取り、ux4 を戻さなかったこと（WT-1 と同じ読み替え）。この段は新しい正解を作らず、WT-1 の `fixtures/text/` と W0c の `fixtures/ocad/` を使った。
- 最初に確かめる前提の決め: 三角形。測った数は「推奨案で決めたこと」と「完了条件」の表 3。
- 文字の PNG の比べの形（`web/tests/render-check.spec.ts` の二つのテスト、判定は `web/tests/support/textCheck.ts`）:
  - 文字の所は「Swift の文字の墨 ∪ Rust の文字の墨」を 3 画素ふくらませた範囲。墨は、`fixtures/text/` では白から `PIXEL_TOLERANCE` と同じ 16 を超えて離れた画素、W0c では文字なしの描画（Swift は文字なしの PNG、Rust は文字なしの地図の描画）から 16 を超えて離れた画素。範囲の外は、`fixtures/text/` で白、W0c で文字なしの描画と同じ（W1-2 の許容 WebGL 0.03・SVG 0.01）。
  - 欧文の所の差の大きい画素の割合の許容を 0.03 から **0.30** に変えた。測った値は 0.18〜0.30。画像（`tmp/WT-3/render-check/*-text.png` と `*-text-diff.png`、`tmp/WT-3/crops/`）を見比べると、字の位置はずれていない（墨の箱と重心の差は 0.13 mm 以下）。差は字の縁に沿って出る。原因は二つ。CoreText が字の幹を太く描く（墨の量の比 Rust ÷ Swift が欧文で 0.80〜0.88、どの字でも同じ向き）ことと、Arimo と Arial の字形の違い（Arimo の `1` に足がある）。変えた許容でも負の対照は落ちる（文字を描かないと 0.37 以上、3 画素ずらすと 0.46 以上）。
  - 日本語の所の差の大きい画素の割合は比べない（記録だけ）。測った値 0.29〜0.37 に対し、文字を描かない負の対照が `text-points` で 0.36 になり、どの許容でも負の対照を落とせない。Hiragino と BIZ UDGothic は別の書体で、字の中の線の位置が違うため。墨の箱・重心・墨の量の比べは日本語でも外していない。
  - 物ごとの比べ: 墨の箱の辺は上下・左右の em の割合 + 1 画素（量子化）、重心は 2 画素、墨の量は色ごとの比、字ごとの墨は字ごとの比。値は「完了条件」の 3 の表。
  - 重心は字ごとの位置合わせで測る。Swift の墨を字ごとに分け（Swift の字の箱でいちばん近い字）、その字の墨と Rust の物の墨の全部を、画像の画素の上で ±8 画素の範囲で相関（正規化した重みの内積）を取り、山の位置を放物線で画素より細かく求める。Rust の墨は予想される差（`runs.json` の字の位置 − `PlacedGlyph::x`）だけ先に戻す。ずれを行の向きに直し、書き方（欧文・日本語）ごとの中央値を取り、その最大を重心の差とする。字の墨を分けるのはずらした後の墨に対してで、ずらす負の対照も分ける前にずらす。
  - 採らなかった案（重心）: いちばん近い字に分けてから字ごとの重心を平均する形（前の版）。ずらした墨も元の字に分けられ直すので、ずれが薄まり、日本語の字だけ 4 画素ずらしても通った。行の配置の重みで重心を予想する形（Swift の重心 − 配置の重心）。重みがずらした墨と一緒に動き、5 画素の対照が落ちなかった。字ごとのずれの平均。6 pt の小さな字（物 47 の `2`・`.`・`8`）で相関が隣の字に取り違えられ、平均がずれた。墨の全体の重心。混ざった行（物 20・21・24・26・27・46）と日本語だけの物 25 で 0.3〜0.96 mm 外れた（Hiragino と Arial の墨の多さの比が BIZ UDGothic と Arimo の比と違い、重心が墨の多い側に寄るため）。
  - 字ごとの墨: 墨のある字（空白と面積 0 の字を除く）ごとに、Rust の墨（Rust の字の箱でいちばん近い字に分けた物）÷ Swift の墨（Swift の字の箱で分けた物）を 0.5〜2 で比べる。測った値は 0.67〜1.40。下の端は物 47 の 6 pt の字、上の端は物 21 のかぎ括弧の行。Rust の墨を Swift の字の箱で分けると、欧文と日本語の混ざった行で字の幅が書体ごとに違い、隣の字の墨が入って外れた。1 字を描かないと比は 0 になり、物全体の墨の量・箱・重心では 1 字を欠いても通る（欠けた字が端でない限り）ので、この比べを足した。
  - 上下の辺の 0.23 em は、かぎ括弧を持つ物（`runs.json` の字に「」がある物、物 21）だけに使う。ほかの日本語の物は欧文と同じ 0.06 em（測った最大 0.056 em）。
  - 欧文の所の差の大きい画素の割合の許容 0.30 は、測った最大 0.296 との差が小さい。地図ごとの最大は `synthetic-with-text` 0.198、`text-lines` 0.296、`text-points` 0.287。1 物・1 字の誤りは割合ではなく物ごとの比べ（箱・重心・墨の量・字ごとの墨）で落とす。
  - 墨の量は、画素の色を物の色の向きに投影した覆いの量（0〜1）を色ごとに足した物。最も近い色に画素を数える形では、縁のぼかしの差で 0.67 まで下がり、太字の取り違えと区別できなかった。許容は欧文と日本語で 0.75〜1.1、縁取りの色で 0.9〜1.3。測った値は欧文 0.80〜1.00、日本語 0.81〜1.04、縁取り 1.14〜1.18。負の対照は物ごとの「描かない」と、`text-points` の物 12（標準）と物 14（太字、同じ語）を取り違えた比（1.23〜1.25 と 0.58〜0.59）。
  - 物ごとの範囲には、隣の物の墨が入らないよう、画素をいちばん近い物にだけ数える（字の箱からの距離）。
  - 墨の範囲（白からの差 16）は欧文と日本語で同じ。縁取りの物は 1 つ（物 35）だけで、縁取りの幅を変えた負の対照は無い。
- Swift 版と違えた規則: 無し（書体の差し替えは WT-1・WT-2 の規則のまま）。

## 次の段へ

- WC: コースの番号とコース名の文字を、この段の op（`DrawOp::Text`）で描く。日本語のコース名を入れた地図の滑らかさは、WC の持ち主の確認で見直す（この段は合成の地図と実地図で確かめた）。
- W4: 本番の画面で、地図に日本語の字があれば日本語の書体を取得して `MapDocument::use_japanese_fonts` に渡す。形は `web/src/workers/heavyWorker.ts` の `openMap` と `web/src/fonts/japaneseFonts.ts`。取得に失敗したときは、欧文だけの描画のまま `missing` に描けなかった字の数を出す。
- W5a: PDF の字形の輪郭は WT-1 の `glyph_outline`、並びは WT-2 の `layout_lines`。この段の `TextOp` の字ごとの鍵（書体・字形番号）から、使った字だけを切り出せる。
- WC・W4: 日本語の書体が要るかの判定 `needs_japanese_font` は `OcadFile` しか受けない。コース名のように地図の外から来る文字には、文字列を受ける口が要る。
- W5a: `TextOp` の字は UTF-16 の位置を持たない。PDF の ToUnicode を作るには、`layout_lines` から位置を求め直す必要がある。
- WC: `web/tests/support/textCheck.ts` は `fixtures/text/runs.json` の字の表を前提にしている。コースの文字を同じ条件で比べるには、字の表を WC の正解から作る形に広げる必要がある。
- 範囲の外で見つけたこと:
  - `fixtures/text/` には、日本語の物で揃え方 2 と縁取りの物が無い。文字の比べの特徴ごとの確かめは、欧文だけで確かめた（日本語は「その物が無い特徴」）。
  - ヘッドレスの Chromium の bench では、地図を読んだ直後の数フレームが長い（最悪 0.6〜1.5 秒）。着手前のコミットでも同じ長さで出るので、文字とは関わらない。

## 未検証

| 項目 | 理由 | 埋めるのに要る物 |
|---|---|---|
| Cloudflare Pages がフォントのファイルを圧縮して配るか | この段は配信に触れない | 持ち主の確認 2 で、配信の応答の大きさと Content-Encoding を見る |
| 日本語の所の差の大きい画素の割合の比べ | 書体の違いで、文字を描かない負の対照を落とせない（「計画への追記」） | 同じ書体で描いた正解（Swift に BIZ UDGothic を入れて作り直す）が要る。墨の箱・重心・墨の量の比べは通っている |
| 日本語の揃え方 2 と縁取りの物の比べ | `fixtures/text/` にその物が無い | WT-1 の正解に物を足す（正解を作るのは止まって聞く条件） |
| 実機の GPU での滑らかさ | ヘッドレスのブラウザは実機の GPU と違う | 持ち主の確認 1 |
| 日本語の地名のある実地図での確かめ | 手元の実地図に日本語が無い | 持ち主の確認 1 |

## テストの書き写し

この段に割り当てたテストファイルは無い（WT-2 が全部扱った）。一覧は作っていない。

## コミット

| 件名 | 変更ファイル |
|---|---|
| Measure glyph vertices and decide to triangulate text before any code | `docs/reports/WT-3.md` |
| Draw map text as triangulated glyph outlines in omstr-symbolize | `core/crates/omstr-symbolize/src/{lib,map_scene,scene_mesh,symbolizer,text_op,text_run}.rs`、`core/crates/omstr-symbolize/tests/{scene_order,symbolize,text_ops}.rs`、`docs/reports/WT-3.md` |
| Hand the bundled Japanese fonts to the map document from the Worker | `core/Cargo.lock`、`core/crates/omstr-wasm/{Cargo.toml,src/lib.rs,tests/japanese_fonts.rs}`、`web/src/fonts/{assets.d.ts,japaneseFonts.ts}`、`web/src/heavy/protocol.ts`、`web/src/vertical/main.ts`、`web/src/workers/heavyWorker.ts`、`web/tests/japanese-fonts.spec.ts`、`web/tsconfig.json`、`web/tsconfig.worker.json`、`web/vertical.html`、`web/vite.config.ts` |
| Compare drawn map text with the Swift PNGs per object and per script | `web/src/renderCheck/main.ts`、`web/tests/render-check.spec.ts`、`web/tests/support/textCheck.ts` |
| Pass the Japanese fonts in the bench page and report the drawn text | `web/src/bench/main.ts` |
| Report WT-3 | `docs/reports/WT-3.md` |
| Measure the text centroid by per-glyph alignment and check every glyph's ink | `web/tests/render-check.spec.ts`、`web/tests/support/textCheck.ts` |
| Report the first WT-3 fix round | `docs/reports/WT-3.md` |
