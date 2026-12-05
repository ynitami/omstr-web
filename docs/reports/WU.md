# WU 報告（下絵）

## 引き継ぎ

終わった。区切り 3 まで全部コミットした。完了条件 1〜14 の結果は「完了条件」の節にある。名指しで外した見本は無い。

## 持ち込み

| 項目 | 値 |
|---|---|
| 追いついた Swift 版のコミット | ddcd252 |
| 持ち込んだコミット | 無し |
| 持ち込まなかった物 | ux4 |
| 正解を作った元 | 自分用のコピー `tmp/swift/ddcd252-WU`（ddcd252 から clone） |

## 完了条件

### 結果

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1 Rust のテスト | 満たす | `cargo test` が通った（600 通過・17 ignore）。始めの名前は全部ある。増えた ignore は無い（`tmp/WU/ignored-diff.txt` が空） |
| 2 画面のテストを消していない | 満たす | 一つ目のコマンドも、`render-check.spec.ts` と `textCheck.ts` の消した行の確かめも何も出さない。判定は `web/tests/support/pixelJudge.ts` に新しく置き、`render-check.spec.ts` は自分の判定を持ったまま、末尾のテストで共通の判定が W1-2 の入力に同じ数と同じ合否を出すことを確かめる |
| 3 下絵の比べ | 満たす | 下の「下絵の比べ」。`scripts/test.sh` の中で WebKit と Chromium の両方で通った。結果の JSON は 8 見本 × 2 ブラウザの 16 と、升を分けた道の 4 で計 20。比べた見本の数 8 は `fixtures/underlay/` の描き方の記録の数と同じ |
| 4 正解 | 満たす | `fixtures/underlay/` に入力・記録・基準 PNG・README がある。PDF は 1、PNG は 12（基準 8・入力 4）。`goldens-source.json` に `underlay/` が並ぶ。既にある正解は変えていない（三つ目は何も出さない）。`--compare` の出力は「作った正解」にある。ゴールの指定は `--compare tmp/WU/rebuild` だが、`rebuild` は 2 頁目の見本を直したコミット（0ca3e93）の前に作った物で、今の正解とは合わない。0ca3e93 のあと `tmp/WU/rebuild-2` に作り直して比べた |
| 5 範囲の外 | 満たす | 一つ目は 0 で終わる。消した行は 4（下の表） |
| 6 許した範囲 | 満たす | 何も出さない。`scripts/swift-goldens.sh` は変えていない（PNG が完全に一致したので `png_tolerance()` の行は要らなかった）。`goldens/swift/` の既にあるファイルは変えていない |
| 7 全テスト | 満たす | `OMSTR_TEST_OUT="$PWD/tmp/WU" scripts/test.sh` が 0 で終わった（Rust 600 通過・17 ignore、Playwright WebKit 37 通過・5 skip、Chromium 41 通過・1 skip）。ログは `tmp/WU/test-all.log`。確かめの直しのあとにもう一度流し、0 で終わった（Rust 600 通過・17 ignore、Playwright WebKit 40 通過・5 skip、Chromium 44 通過・1 skip。ログは `tmp/WU/test-all-4.log`）。skip は計測のテスト（`OMSTR_MEASURE_UNDERLAY=1` のときだけ流す）と、前の段からの Chromium だけ・WebKit だけのテスト |
| 8 配信のビルド | 満たす | `tmp/WU/deploy.ndCWuZ` で流した。見本と正解は無い（二つ目は何も出さない）。pdf.js の部品は `assets/pdf.worker.min-<hash>.mjs` と wasm の三つ（openjpeg・jbig2・qcms）で、どれも `sw.js` の前もって保存する一覧にある。19 ファイル、7,744 KB（下の表 2） |
| 9 告知の一覧 | 満たす | `node scripts/third-party-list.mjs --check` が 0 で終わる。npm の節に pako・pdfjs-dist・utif2 があり、wasm の三つの出どころの表とライセンス全文がある。配信の `third-party-notices.txt` に PDF.js が 12 回出る |
| 10 測った物 | 満たす | 下の表 1〜3。フレームの表（優先 B）は作っていない（「未検証」） |
| 11 テストの書き写し | 満たす | `docs/test-port/WU.md` に 11 メソッドを振り分けた（「テストの書き写し」） |
| 12 参照用のコピー | 満たす | `git -C tmp/swift/ddcd252 status --short` が空、HEAD は ddcd252 |
| 13 報告の見出し | 満たす | 見出しの確かめが何も出さない |
| 14 コミット | 満たす | 変更は全部コミットした。ブランチは `main` のまま |

### 消した行（`src` の 4 行）

| 行 | ファイル | 理由 |
|---|---|---|
| `import init, { MapDocument, type MapMesh } from "../pkg/omstr_wasm.js";` | `web/src/renderCheck/main.ts` | 下絵の関数を同じ import に足した |
| `const { origin } = current();` | `web/src/renderCheck/main.ts` | 地図を開かずに下絵だけを描く見本のため、origin を `opened?.origin ?? [0,0]` にした |
| `import type { OpenedMap } from "../heavy/protocol";` | `web/src/vertical/mapView.ts` | 同上 |
| `this.renderer.draw(this.camera);` | `web/src/vertical/mapView.ts` | 下絵を地図の下に描くため、描く所を `drawMap` にまとめた |

前の段の公開の関数の形（引数と戻り値）は変えていない。

### 画素の上限で縮める道のテスト

上限で縮めるかどうかは、いつも流れる二つのテストで確かめる。前は計測のテスト（`OMSTR_MEASURE_UNDERLAY=1` のときだけ流れ、縮めなくても通る）にしか無かった。

| テスト | 確かめること |
|---|---|
| `underlay-check.spec.ts` の「画素の上限を超える下絵は縦横の比を保って上限の中に縮め、上限までの下絵は縮めない」 | `pages.pdf` と `image-a.png` を、上限を指定せず・上限を画素の数ちょうどに・上限を 5 分の 1 にして開く。5 分の 1 のときだけ `reduced` が true で、縮んだ幅 × 高さが上限以下で上限の 98% を超え、縦横の比を保ち、範囲は変わらない |
| `underlay-open.spec.ts` の「縦通しで画素の上限を超える PDF を開くと、上限の中に縮めたことを画素の数と一緒に出す」 | `vertical.html` で A1 の 100 本の線の PDF（12 px/mm で約 7,200 万画素）を開くと、文言が「画素が多すぎるので、W×H 画素に縮めて描きました」の形で、W×H が 16M 以下、縦横の比が A1 の頁と同じ |

わざと壊して落ちることを一度確かめた。上限の判定 `requestedPixels <= pixelLimit` を `requestedPixels <= pixelLimit * 8` に変えると、二つとも落ちた（一つ目は `reduced` が false、二つ目は文言が「開きました」で形に合わない）。確かめたあと元に戻した。

### 下絵の比べ

判定は W1-2 の `judge()` と同じ式と許容（色の差 16、割合 0.03、縁を除いた割合 0.001、升の割合 0.005、升 8 画素）。描くのは WebGL だけ。割合は「色の差が 16 を超える画素の割合」。負の対照は全部が許容を超えて落ちた。

| 見本 | ブラウザ | 割合 | 縁を除いた割合 | 升の割合 | 負の対照（割合） |
|---|---|---|---|---|---|
| jpeg-gray-dim | chromium | 0.0030 | 0.0000 | 0.0000 | 下絵を描かない 0.162・右に 3 画素ずらす 0.021・上下逆さ 0.200・表示の調整を付けない 0.387 |
| jpeg-gray-dim | webkit | 0.0029 | 0.0000 | 0.0000 | 下絵を描かない 0.162・右に 3 画素ずらす 0.021・上下逆さ 0.200・表示の調整を付けない 0.387 |
| ocad-insert | chromium | 0.0206 | 0.0000 | 0.0000 | 下絵を描かない 0.383・右に 3 画素ずらす 0.032・上下逆さ 0.075・表示の調整を付けない 0.383・重ねる順を逆にする 0.473 |
| ocad-insert | webkit | 0.0214 | 0.0000 | 0.0000 | 下絵を描かない 0.383・右に 3 画素ずらす 0.032・上下逆さ 0.075・表示の調整を付けない 0.383・重ねる順を逆にする 0.474 |
| ocad-multiply | chromium | 0.0104 | 0.0000 | 0.0000 | 下絵を描かない 0.614・右に 3 画素ずらす 0.030・上下逆さ 0.366・表示の調整を付けない 0.616・重ねる順を逆にする 0.473 |
| ocad-multiply | webkit | 0.0128 | 0.0000 | 0.0000 | 下絵を描かない 0.614・右に 3 画素ずらす 0.030・上下逆さ 0.366・表示の調整を付けない 0.616・重ねる順を逆にする 0.473 |
| pdf-gray-dim | chromium | 0.0015 | 0.0000 | 0.0000 | 下絵を描かない 0.557・右に 3 画素ずらす 0.022・上下逆さ 0.123・表示の調整を付けない 0.556 |
| pdf-gray-dim | webkit | 0.0029 | 0.0000 | 0.0000 | 下絵を描かない 0.557・右に 3 画素ずらす 0.023・上下逆さ 0.124・表示の調整を付けない 0.556 |
| pdf-rotate | chromium | 0.0052 | 0.0000 | 0.0000 | 下絵を描かない 0.082・右に 3 画素ずらす 0.012・上下逆さ 0.106・頁を取り違える 0.196 |
| pdf-rotate | webkit | 0.0061 | 0.0000 | 0.0000 | 下絵を描かない 0.082・右に 3 画素ずらす 0.012・上下逆さ 0.106・頁を取り違える 0.196 |
| pdf-second-page | chromium | 0.0054 | 0.0000 | 0.0000 | 下絵を描かない 0.089・右に 3 画素ずらす 0.011・上下逆さ 0.098・頁を取り違える 0.196 |
| pdf-second-page | webkit | 0.0059 | 0.0000 | 0.0000 | 下絵を描かない 0.089・右に 3 画素ずらす 0.011・上下逆さ 0.098・頁を取り違える 0.196 |
| png-default | chromium | 0.0048 | 0.0000 | 0.0000 | 下絵を描かない 0.230・右に 3 画素ずらす 0.022・上下逆さ 0.140 |
| png-default | webkit | 0.0051 | 0.0000 | 0.0000 | 下絵を描かない 0.230・右に 3 画素ずらす 0.022・上下逆さ 0.140 |
| tiff-field | chromium | 0.0110 | 0.0000 | 0.0000 | 下絵を描かない 0.316・右に 3 画素ずらす 0.034・上下逆さ 0.168 |
| tiff-field | webkit | 0.0111 | 0.0000 | 0.0000 | 下絵を描かない 0.316・右に 3 画素ずらす 0.034・上下逆さ 0.168 |

「右に 3 画素ずらす」は割合が 0.011〜0.034 と小さいが、縁を除いた割合（0.001）か升の割合（0.005）で落ちる。三つの割合のどれかが許容を超えれば落ちる判定なので、全部落ちている。

升を分ける道（テクスチャの上限を 100 画素にして、一枚の絵を複数の升に分けて描く）も同じ判定で確かめた。

| 見本 | ブラウザ | 升の数 | 割合 | 縁を除いた割合 | 升の割合 |
|---|---|---|---|---|---|
| pdf-gray-dim | chromium | 143 | 0.0015 | 0.0000 | 0.0000 |
| pdf-gray-dim | webkit | 143 | 0.0029 | 0.0000 | 0.0000 |
| tiff-field | chromium | 6 | 0.0110 | 0.0000 | 0.0000 |
| tiff-field | webkit | 6 | 0.0111 | 0.0000 | 0.0000 |

表は `tmp/WU/check-table.md`、結果の JSON は `tmp/WU/underlay-check/` にある。ocad-insert の割合 0.021 は、紫の差し込みの縁の均し方の差で、縁を除くと 0 になる。

黙って誤らないための確かめ（ゴールプロンプトの届けるものの 4）は、どれも見本か Rust のテストで受け持った。

| 誤り方 | 受け持つ所 |
|---|---|
| DPI の読み違い（PNG の pHYs・JPEG の JFIF と Exif・TIFF の分数と単位） | `dpi.json` の 12 ファイルの値を ImageIO と比べる Rust のテスト |
| 300 dpi の既定 | png-default の見本と、`an_image_placed_without_a_resolution_is_three_hundred_dpi_and_a_wider_file_changes_the_extent` |
| JPEG の向き | jpeg-gray-dim の入力の向き 6 と、向きを書き換えるテスト |
| TIFF を解けない | tiff-field の見本 |
| PDF の頁の取り違え | pdf-second-page と pdf-rotate の負の対照 |
| PDF の回転と箱 | pdf-rotate の見本と `pdf-boxes.json` |
| 白黒と薄くの式 | jpeg-gray-dim・pdf-gray-dim と「表示の調整を付けない」負の対照 |
| 重ねる順（差し込みと掛け合わせ） | ocad-insert・ocad-multiply と「重ねる順を逆にする」負の対照 |
| 升の継ぎ目 | 升を分ける道の 4 つの比べ |

### 表 1 最初に確かめる前提（部品の比べ）

| 観点 | pdf.js（pdfjs-dist 6.5.438） | PDFium（@embedpdf/pdfium 2.15.1） |
|---|---|---|
| ライセンス | Apache-2.0。同梱の wasm（openjpeg・jbig2・qcms）の出どころとライセンスも配布物にある | 本体は BSD と Apache-2.0。wasm に入っている FreeType と libpng のライセンスが配布物に無い |
| 大きさ（配信に足す物） | 1,692,992 B（解析の Worker 1,271,915 B と wasm 三つ 421,077 B）。描く側は Worker に 560 KB ほど入る | wasm だけで 4,646,932 B |
| Worker で動くか | 動く（OffscreenCanvas の描き手と、自前で起こした解析の Worker を渡す） | 測っていない |
| メモリと時間 | 表 3（pages.pdf を 829 ms で開き、renderer の山の増えは +90 MB） | 測っていない |
| 同梱の物 | 標準の書体と cmap は配らない（「未検証」）。wasm の三つは配る | — |
| 決め | 採った | ライセンスの一覧を揃えられないので外した |

MuPDF と Poppler は GPL・AGPL なので読んでいない。

### 表 2 成果物と Service Worker の大きさ

同じ手順（`git archive` を新しい空のフォルダに展開し `scripts/build-deploy.sh`）で、始めのコミット 598ffe7 と今を作った。

| 観点 | 始めのコミット | 今 |
|---|---|---|
| ファイルの数 | 15 | 19 |
| 合計 | 5,518,316 B（5,420 KB） | 7,883,051 B（7,744 KB） |
| Service Worker の前もって保存する一覧 | 14 件・5,516,785 B | 18 件・7,881,387 B（1.43 倍） |

| 増えたファイル | 大きさ |
|---|---|
| `pdf.worker.min-<hash>.mjs` | 1,271,915 B |
| `openjpeg-<hash>.wasm` | 220,817 B |
| `jbig2-<hash>.wasm` | 103,671 B |
| `qcms_bg-<hash>.wasm` | 96,589 B |
| heavyWorker（pdf.js の描く側と utif2 が入った） | 9,745 B → 570,389 B |
| omstr_wasm（`omstr-underlay` が入った） | 685,855 B → 752,872 B |

2 倍を超えないので、前もって保存する決まりのまま入れた。

### 表 3 大きな PDF のメモリと時間

Chromium のヘッドレスで、`vertical.html` に合成の地図を開いてから下絵を開き、3 回の中央値を取った。renderer と GPU はプロセスの常駐の大きさ（`ps` の rss）で、50 ms ごとに測った山。テストは `web/tests/underlay-memory.spec.ts`（`OMSTR_MEASURE_UNDERLAY=1` のときだけ流す）。結果は `tmp/WU/underlay-memory/chromium-16M.json` と `chromium-32M.json`。

| 物 | 画素の上限 | 開く時間 | renderer の山の増え | 後に残る renderer の増え | GPU の山の増え | 本体の heap の増え |
|---|---|---|---|---|---|---|
| `pages.pdf`（見本） | 16M | 829 ms | +90 MB | +19 MB | +5 MB | 0.39 MB |
| A1 の頁に 10 万本の線の PDF（3.58 MB） | 16M | 2,131 ms | +717 MB | +250 MB | +135 MB | 39.8 MB |
| 同上 | 32M | 2,735 ms | +971 MB | +316 MB | +226 MB | 4.3 MB |

16M の上限では、A1 の頁（12 px/mm なら 7,128×10,092 画素）は 3,442×4,873 画素に縮み、画面に「画素が多すぎるので…縮めて描きました」と出た。WebKit は CDP が無いので測っていない（「未検証」）。

## Swift 版と Rust の対応

| Swift | Rust と `web/` |
|---|---|
| `UnderlayRendering.nativeBounds`（画像は画素 ÷ px/mm、欄が無ければ 300/25.4。PDF は MediaBox の pt を mm に） | `omstr-underlay` の `native_bounds` |
| `UnderlayRendering` の範囲を `toReference` で写す | `reference_bounds` |
| `CGImageSource` の DPI（`pixelsPerMillimetre(at:)`） | `pixels_per_millimetre`（ImageIO と同じ規則。下の「計画への追記」） |
| ImageIO が向きを付けずに描くこと | `without_orientation`（Exif の向きを 1 に書き換え、ほかのバイトを変えない）のあと `createImageBitmap` |
| `CGPDFPage.getBoxRect(.mediaBox)` と `rotationAngle` | `pdf_page_box`（Rust の小さな PDF の読み手）。描くのは pdf.js（`web/src/workers/pdfPages.ts`） |
| TIFF の読み込み（ImageIO） | utif2（`web/src/workers/underlayRaster.ts`） |
| `UnderlayLibrary` の種類・相対パス・`sameExtent`・読み込みの状態 | `kind_of`・`relative_path`・`same_extent`・`UnderlayLoadOutcome::after_load`・`needs_reload` |
| `DisplayAdjustment`（白黒・薄く） | `omstr-symbolize` の `DisplayAdjustment` と `MapScene::adjusted`（地図の色）、下絵は `web/src/bench/underlayRenderer.ts` のシェーダー |
| `CanvasScene.layers` の下絵の順と `purpleMode` | `purple_mode`・`underlay_layer_order` |
| 画面のタイル（`UnderlayRendering.draw(in:visible:)` を透明な context に描き、白の地に重ねる） | WebGL の升ごとの TRIANGLE_STRIP（mat2 と offset で `to_reference`、ミップマップ、ONE と ONE_MINUS_SRC_ALPHA で重ねる） |
| wasm の境界 | `omstr-wasm/src/underlay.rs` |

白黒と薄くのシェーダーの式と、CoreGraphics の混ぜ方の対応（色は premultiplied）:

| 処理 | Swift（CoreGraphics） | WebGL のシェーダー |
|---|---|---|
| 白黒 | 下絵を描いたあと、`CGColor(gray: 0.5)` を saturation の混ぜ方で全面に塗る。saturation は彩度を 0 にし、輝度 Lum = 0.3R + 0.59G + 0.11B を残す。塗っていない所は 0.5 の灰（sRGB で 146）が残る | `gray = 146/255 · (1 − a) + dot(rgb, [0.3, 0.59, 0.11])`、α は 1 |
| 薄く | 白を `dimPercent/100` の不透明度で上に塗る（normal） | `vec4(dim) + color · (1 − dim)`、dim = min(1, dimPercent/100) |

塗っていない所の灰の 146 は、Swift の正解の PNG（pdf-gray-dim と ocad-insert の、下絵の塗っていない所）で測った値。灰の色空間の 0.5 を式で sRGB に写した値ではない（Generic Gray のγ 2.2 の 0.5 は sRGB で約 128 になり、合わない）。CoreGraphics が saturation の混ぜ方の中で灰をどう写すかは突き止めていない。ocad-insert の見本は 128 では落ち、146 で通った。

## ux4 を外した所

無し。正解は ddcd252 だけから作り、ux4 の振る舞い（下絵に触れるコミットを含む）を使う所が無かった。

## 作った正解

`goldens/swift/OmstrAppTests/GoldenUnderlayTests.swift` が、入力のファイル・8 つの描き方の記録と基準 PNG・ImageIO の DPI・PDF の箱を書き出す。描き方は画面のタイルと同じ道（下絵ごとに別の透明な CGContext に `UnderlayRendering.draw(in:visible:)`、`purpleMode` の順で白の地に重ねる）。

| 見本 | 入力 | 確かめること |
|---|---|---|
| png-default | `image-a.png`（DPI の欄が無い） | 300 dpi の既定 |
| jpeg-gray-dim | `image-b.jpg`（Exif の向き 6） | 向きを付けないこと、白黒と薄く |
| tiff-field | `image-c.tif`（DPI の欄あり） | TIFF を解くこと、欄の DPI |
| pdf-gray-dim | `pages.pdf` の 0 頁 | PDF の白黒と薄く、塗っていない所の灰 |
| pdf-second-page | `pages.pdf` の 1 頁 | 頁の取り違え |
| pdf-rotate | `pages.pdf` の回転した頁 | /Rotate を無視して MediaBox で描くこと |
| ocad-insert | 合成の `fixtures/ocad/synthetic-without-text.ocd` と `pages.pdf` | 差し込みの重ねる順 |
| ocad-multiply | 合成の `fixtures/ocad/synthetic-without-text.ocd` と `pages.pdf` | 掛け合わせの重ねる順 |

ほかに `dpi.json` と DPI の見本 9 ファイル（PNG・JPEG・TIFF の単位と値の組）、`pdf-boxes.json`。どれも合成で、地図の実データは入っていない。

作ったコミットは `7e94586` と `0ca3e93`（2 頁目の円を MediaBox の中に収めた）。コマンド:

```bash
git clone tmp/swift/ddcd252 tmp/swift/ddcd252-WU
scripts/swift-goldens.sh --commit ddcd252 --source tmp/swift/ddcd252-WU --out "$PWD/fixtures"
scripts/swift-goldens.sh --commit ddcd252 --source tmp/swift/ddcd252-WU --out "$PWD/tmp/WU/rebuild-2"
scripts/swift-goldens.sh --compare "$PWD/tmp/WU/rebuild-2"
```

`--compare` の出力（0 で終わった）:

```text
swift-goldens: <リポジトリ>/tmp/WU/rebuild-2 matches fixtures
```

全部のターゲットを流したあとの `git status --short fixtures` には、`fixtures/underlay/` と `fixtures/goldens-source.json` だけが出た。PDF の見本は実行のたびに同じバイトになる（`--compare` がバイトで比べて一致した）。

## 推奨案で決めたこと

| 決め | 採った案 | 採らなかった案と理由 |
|---|---|---|
| PDF の部品 | pdf.js 6.5.438 を Worker の中で動かす | PDFium の wasm（配布物に FreeType と libpng のライセンスが無い。大きさも 2.7 倍）。MuPDF と Poppler（GPL・AGPL） |
| pdf.js の起こし方 | 自前の `new Worker(..., {type:"module"})` を `PDFWorker({port})` に渡し、OffscreenCanvas の描き手を渡す | pdf.js に Worker を起こさせる案（`window.location` を見るので Worker の中では偽の Worker になり、解析が描く側と同じスレッドで走る） |
| Service Worker | 今の決まりのまま全部を前もって保存（1.43 倍） | PDF の部品だけ遅らせて取る案（2 倍を超えないので要らない。離線で下絵が開けなくなる） |
| 描く解像度 | PDF は 12 px/mm（約 305 dpi）で一度だけ描く | 拡大したときに描き直す仕組み（W4a で要るか決める） |
| 画素の上限 | 一つの下絵で 16M 画素（RGBA で 64 MB）。超えたら縮め、画面に日本語で出す | 32M（表 3 で renderer の山が +971 MB、GPU が +226 MB） |
| テクスチャの分け方 | 升の大きさを min(`MAX_TEXTURE_SIZE`, 4096) にして分ける | 縮めて一枚にする案（A1 の頁の線が潰れる） |
| PDF の頁の箱 | Rust の小さな読み手で MediaBox と /Rotate を読む | pdf.js の `page.view`（CropBox を返すので、切った頁がずれる） |
| TIFF の部品 | utif2 4.1.0（MIT、pako 1.0.11 が付く） | `createImageBitmap` で解く案（Chromium は TIFF を解けない） |
| Rust の置き場所 | 新しい crate `omstr-underlay` | `omstr-model` に入れる案（下絵は大会の型と別に描く側から使い、PDF の読み手を大会の型の crate に入れたくない） |
| 判定の置き場所 | `web/tests/support/pixelJudge.ts` に置き、`render-check.spec.ts` は自分の判定を持ったまま同じ数を出すことを確かめる | `judge()` を `render-check.spec.ts` から移す案（守る行を消すことになる） |
| 下絵を開く仕事 | 仕事ごとに Worker を起こし、終わったら捨てる | 地図の Worker で開く案（pdf.js の山のメモリが地図の Worker に残る） |

## 持ち主の確認

### 1. 大きな PDF の下絵を開いてもタブが落ちないか

1. 大きな PDF を作る。リポジトリで次を流すと `tmp/WU/a1-100000-lines.pdf`（A1 の頁に 10 万本の線、3.58 MB）ができる。

   ```bash
   cd web && node --experimental-strip-types -e 'import("./tests/support/largePdf.ts").then(m => require("node:fs").writeFileSync("../tmp/WU/a1-100000-lines.pdf", m.largeLinePdf(100000)))'
   ```

   実際に使う下絵の PDF があれば、それも使う。
2. PC の Chrome で、WU のプレビューの `/vertical.html` を開く（URL の形は司令塔が push のあとに確かめる）。
3. 地図のファイルを開き、「下絵を開く」で上の PDF を開く。画面に「縮めて描きました」と出るのが正しい。
4. 拡大・縮小・移動を続け、「薄く」の帯と「白黒」を切り替える。約 5 分続ける。
5. タブが落ちないか、動きが重くならないかを見る。
6. 続けて Safari で同じことをする。

セッションが確かめた所: Chromium のヘッドレスで、この PDF を開いて縮めて描くまで 2.1 秒、renderer の山の増えは +717 MB（表 3）。縮めたときの画面の文言と画素の数は、いつも流れる Playwright のテスト（A1 の 100 本の線の PDF を開く）で、WebKit と Chromium の両方で確かめた。実機の GPU と Safari のメモリは確かめていない。

### 2. 画像の下絵が地図と同じ縮尺と位置で見えるか

1. 同じページで、DPI の欄がある PNG・JPEG・TIFF を下絵として開く。見本は `fixtures/underlay/` の `image-a.png`（欄が無い）、`image-b.jpg`、`image-c.tif` と、`dpi-*.png`・`dpi-*.jpg`・`dpi-*.tif`。
2. 下の欄の「解像度」の値が、画像を作ったアプリの DPI と同じか（px/mm で出る。300 dpi なら 11.81）。
3. 縮尺の分かる画像（例 地図を 300 dpi で書き出した物）を開き、地図の上で同じ大きさに見えるか。

セッションが確かめた所: 12 ファイルの DPI を ImageIO の値と比べ（Rust）、置いた範囲を Swift の値と 1e-9 mm で比べた。画面の欄の値と範囲は Playwright で確かめた。下絵は地図の中央に置く（位置合わせは W4a）。

## 計画への追記

- 正解は ddcd252 から作り、ux4 を戻さなかった（W2b-2・W2c・WT-1・WT-3 と同じ読み替え）。
- PDF の部品は pdf.js 6.5.438。配信に 1.69 MB 足し、Service Worker は全部を前もって保存したまま（始めの 1.43 倍）。PDFium はライセンスの一覧を揃えられず外した。
- 正解は画面のタイルと同じ道（透明な context に描いて白の地に重ねる）で作り、比べは WebGL に絞った。SVG と出力の PDF に下絵を入れるのは W5a。
- 名指しで外した見本は無い。許容は W1 のまま変えていない。
- ImageIO の DPI の読み方は、ゴールプロンプトの記述と違った。測った振る舞いに合わせた。
  - PNG の pHYs の単位 0 は「単位無し」として読まない（メートルとして読むのではない）。pHYs は整数の dpi に丸める。
  - TIFF と Exif の分数は Float で読む。JFIF と Exif の両方があれば Exif を使う。
  - TIFF と Exif の単位 3（cm）は、2.54 を掛けたあと整数の dpi に丸める。`dpi-tiff-dpcm.tif` の 40 は 101.6 から 102 dpi に、`image-c.tif` の 50 は 127 dpi になる。
  - JFIF の単位 2（dpcm）は丸めず、Float のまま 2.54 を掛ける。`dpi-jfif-dpcm.jpg` は 1 mm あたり 3.99999994 画素になる。
- Swift 版と違えた規則:
  - CoreGraphics の `drawPDFPage` は MediaBox で切らない。Web は MediaBox の大きさの絵に描くので、外の墨は描かない。見本の円を MediaBox の中に収めた。
  - 一つの下絵の画素を 16M までにした。超えたら縮め、画面に出す。Swift 版はタイルを拡大に合わせて描き直すので上限が無い。
- 白黒で塗っていない所が 146 の灰になる（Swift の見た目をそのまま写した）。PDF の背景の白は透明なので、白黒にすると灰の地になる。

## 次の段へ

- WC: wasm の `underlay_order` は、紫の分け目（`PurpleMode::Insert { split }`）を返さず、`lower_purple_position` も受け取らない。差し込みの上下に分けて描くには、分け目を返す形に足す。OCAD の下絵の表示の調整（白黒・薄く）は画面に効いていない（Rust の `MapScene::adjusted` はある）。
- WC: 下絵を重ねる順は `underlay_layer_order`（差し込みのとき OCAD の下絵を上にし、初めの差し込みの OCAD で分ける。位置合わせ中の下絵を除く）と `purple_mode`。コースを重ねるときはこの順を使う。`canvas-unmasked` の画像の下絵の見本は、この段の描き手（`web/src/bench/underlayRenderer.ts`）で描ける。
- W4a: 下絵を置く操作、2 点ずつ押す位置合わせ、ファイルの持ち方、変化の見張り（読み直す条件は `needs_reload`）、表示の調整を記録して取り消すこと。拡大したときの PDF の描き直しは作っていない（12 px/mm で一度だけ描く）。持ち主の確認で粗さが問題になれば足す。`vertical.html` の下絵は持ち主の確認のための入口だけ。
  - `UnderlayFiles.load` の組み立て（地物・紫の見積もり・色の表）は移していない。部品（`UnderlayFeatures::extract`・`PurpleInsertion::estimate`）はある。
  - wasm に出ていない物: `UnderlayStatus`（読み込みの状態）、`same_extent`、`relative_path`、`needs_reload`、`MapScene::adjusted`。どれも Rust のテストはある。
  - Worker の失敗は文字列のエラーで返る。「頁が無い」と「読めない」を型で区別できないので、画面で分けて出すなら型を足す。
  - 大きな PDF を開いたあと、Worker を捨てても renderer に +250 MB 残る（表 3）。測った値は renderer のプロセス全体の常駐の大きさで、本体と Worker に分けていない。残る理由（テクスチャ、GPU への写し、Worker の後始末の遅れなど）を調べることと、同じ PDF を開き直したときに溜まらないかを確かめることが残っている。
- W5a: pdf.js は PDF を描くだけで、出力の PDF にベクターのまま取り込む機能を持たない。取り込みには別の道が要る（PDF の頁をそのまま Form XObject として写す仕組みなど）。頁の箱は `pdf_page_box` が読める。
- W3a: `OmstrAppTests.swift` の `UnderlayUITests`（6 メソッド）は WU が振り分けた。W3a は数えなくてよい。
- W5b など: OCAD の下絵の格子（`OcadGeoreference`）は移していない。macOS の bookmark も移していない。
- 範囲の外で見つけたこと: 無し。README の `omstr-model` の行は、この段が `omstr-wasm` の依存に `omstr-model` を足して古くなったので、この段で直した。

## 未検証

| 項目 | 埋めていない理由 | 埋めるのに要る物 |
|---|---|---|
| 下絵ありの地図のフレームの計測（優先 B） | 時間を区切り 3 の完了条件に使った | 大きな PDF を開いた `vertical.html` で拡大・移動したときのフレームの時間を測る |
| 大きな PDF を開いたあとに残るメモリ | renderer のプロセス全体しか測っておらず、本体と Worker に分けていない。開き直しは測っていない | 同じ PDF を 3 回開き直したときの増えを測る（「次の段へ」の W4a） |
| WebKit と Safari のメモリ | WebKit に CDP が無く、プロセスのメモリを測れない | 持ち主の確認 1 |
| 実機の GPU でタブが落ちないか | ヘッドレスのブラウザは実機の GPU と違う | 持ち主の確認 1 |
| PDFium のメモリと時間 | ライセンスで外したので、比べの手間の上限のとおり測っていない | 要らない（採らない） |
| 実地図の PDF での計測（優先 B） | 手元に下絵の PDF が無い | `OMSTR_MAPS_DIR` に PDF を置いて `underlay-memory.spec.ts` を流す |
| 書体を埋め込まない PDF の字 | pdf.js の標準の書体と cmap を配っていないので、字が違って見えるか描けないことがある | 実際の下絵の PDF で確かめる。要るなら標準の書体と cmap を配り、そのライセンスを告知の一覧に足す |
| `vertical.html` の重ねる順 | OCAD を差し込みにした既定だけを通した | 掛け合わせの選択の画面（W4a） |

## テストの書き写し

`docs/test-port/WU.md` に、割り当てた 3 つの組・11 メソッドを振り分けた。

| 振り分け | 数 | 引き取り先 |
|---|---|---|
| 書き写した | 7 | Rust（`omstr-underlay`・`omstr-symbolize`）と Playwright（`underlay-check.spec.ts`・`underlay-open.spec.ts`） |
| 保留 | 3 | W5a（コースの紫の掛け合わせ）、W4a（OCAD の下絵を読んだときの組み立て、ファイルの見張り）。書き写した `testAdjustsDisplayAndDetectsChangedFiles` のうち、表示の調整を記録して取り消す所も W4a に保留した |
| W4a の Playwright で置き換え | 1 | 2 点を押して位置を合わせる操作 |
| 不要 | 0 | — |

Swift 版に無いテストとして、範囲・DPI・PDF の箱・重ねる順・JPEG の向き・PDF の構造（圧縮したオブジェクトストリームなど）・相対パス・sameExtent・画素の上限で縮めること・下絵にならないファイルを断ることを足した。`testPlacesOCADUnderlayWithPurpleEstimateAndMultiplyChoice` は、合成の地図を使っても書き写す先（読み込みの組み立て）がこの段に無いので保留にした。理由は一覧にある。

## コミット

| 件名 | 変更ファイル |
|---|---|
| Add pdf.js and UTIF.js to draw underlays in a worker | `web/package.json`、`web/pnpm-lock.yaml` |
| Port the screen-independent underlay rules to Rust with Swift goldens | `THIRD_PARTY_NOTICES.md`、`core/Cargo.{toml,lock}`、`core/crates/omstr-symbolize/{Cargo.toml,src/display_adjustment.rs,src/lib.rs,tests/display_adjustment.rs}`、`core/crates/omstr-underlay/{Cargo.toml,src/*.rs,tests/*.rs}`、`core/crates/omstr-wasm/{Cargo.toml,src/lib.rs,src/underlay.rs}`、`docs/test-port/WU.md`、`fixtures/goldens-source.json`、`fixtures/underlay/*`、`goldens/swift/OmstrAppTests/GoldenUnderlayTests.swift` |
| Keep the second-page PDF sample inside its MediaBox | `fixtures/underlay/{README.md,pages.pdf,pdf-second-page.png}`、`goldens/swift/OmstrAppTests/GoldenUnderlayTests.swift` |
| Draw image and PDF underlays in WebGL from a worker | `README.md`、`web/src/bench/underlayRenderer.ts`、`web/src/heavy/{protocol,underlays}.ts`、`web/src/renderCheck/main.ts`、`web/src/vertical/{main,mapView}.ts`、`web/src/workers/{assets.d.ts,heavyWorker.ts,pdfPages.ts,underlayRaster.ts}`、`web/tests/render-check.spec.ts`、`web/tests/support/{largePdf,pixelJudge}.ts`、`web/tests/underlay-{check,memory,open}.spec.ts`、`web/vertical.html`、`web/vite.config.ts` |
| Report WU | `docs/reports/WU.md`、`docs/test-port/WU.md` |
| Name W4a in the WU test list and update the omstr-model row | `README.md`、`docs/test-port/WU.md` |
| Test the pixel limit on every run and take the underlay kind from Rust | `web/src/heavy/{protocol,underlays}.ts`、`web/src/vertical/main.ts`、`web/src/workers/underlayRaster.ts`、`web/tests/support/largePdf.ts`、`web/tests/underlay-{check,open}.spec.ts` |
| Fix the WU report after the review | `docs/reports/WU.md` |
