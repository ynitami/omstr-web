# 下絵の正解

Swift 版が画像と PDF の下絵をどう置き、どう描くかの正解。WU の段で、Rust の範囲・DPI・重ねる順と、Web の WebGL の描画を比べる。

| 使う所 | 使い方 |
|---|---|
| `core/crates/omstr-underlay/tests/swift_goldens.rs` | 見本ごとの JSON の範囲・重ねる順、`dpi.json` の解像度、`pdf-boxes.json` の頁の箱を Rust の計算と比べる |
| `web/tests/underlay-check.spec.ts` | 見本ごとの PNG を、Web の下絵の描画と W1 の三つの判定で比べる |

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 書き出しのテスト | `goldens/swift/OmstrAppTests/GoldenUnderlayTests.swift`（`testGoldenWriteUnderlays`） |
| PNG を描いた道具 | Swift 版の `UnderlayRendering.draw`。下絵ごとに sRGB の premultiplied の透明な文脈に描き、白の地に重ねる順のとおり source-over で重ねる。重ねる順は `CourseMapComposer.purpleMode` で決める |
| 正解を作った Mac | macOS バージョン 27.2.1（ビルド 26B131） |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit ddcd252 --out "$PWD/fixtures"
```

入力の画像と PDF は書き出しのテストがその場で作る。二回作ってバイトが一致することを、テストの中で確かめている。ImageIO と CoreGraphics の振る舞いは macOS の版で変わりうる。別の版で作り直して差が出たら、版の違いを先に疑う。

## 入力のファイル

| ファイル | 中身 |
|---|---|
| `image-a.png` | 色の帯と透明な帯がある PNG。eXIf に 150 dpi |
| `image-b.jpg` | JFIF に 100 dpi、Exif に 200 dpi と向き 6 を持つ JPEG |
| `image-c.tif` | 手で組んだ非圧縮の RGB の TIFF。50 画素/cm（単位 3） |
| `pages.pdf` | 手で組んだ 3 頁の PDF。0 頁目は MediaBox `40 60 340 300` と、それより狭い CropBox `60 80 300 280`。1 頁目は別の絵。2 頁目は `/Rotate 90`。どの頁も、描く物は MediaBox の中に収める（CoreGraphics は MediaBox の外の物も切らずに描くが、Web 版は MediaBox で切るため） |
| `dpi-*.png`・`dpi-*.jpg`・`dpi-*.tif` | 解像度の読み方だけを確かめる小さな見本。PNG の pHYs の単位 0 と 1、pHYs の丸め、JFIF の単位 0 と 2、TIFF の単位 1・無し・3・端数 |

OCAD の下絵の見本は `../ocad/synthetic-without-text.ocd` を使い、ここには写さない。

## 見本

どの見本も、地図の範囲 `-0.8〜100.8 mm` を 800 × 800 画素で描く。

| 見本 | 下絵 | 確かめること |
|---|---|---|
| `png-default` | `image-a.png`。画素の欄なし | 欄が無ければファイルの DPI に依らず 300 dpi。透明な所は透明のまま |
| `jpeg-gray-dim` | `image-b.jpg`。欄 200 dpi、薄く 40 と白黒 | 向き 6 を無視して描くこと、白黒の係数、薄くの重ね方 |
| `tiff-field` | `image-c.tif`。欄 4 画素/mm | TIFF の読み取りと、欄の値で置くこと |
| `pdf-second-page` | `pages.pdf` の 1 頁目 | 頁の取り違えがないこと |
| `pdf-gray-dim` | `pages.pdf` の 0 頁目。薄く 30 と白黒 | CropBox で切らずに MediaBox の全体を描くこと、塗っていない所が白黒で灰になること |
| `pdf-rotate` | `pages.pdf` の 2 頁目 | `/Rotate` を無視して描くこと |
| `ocad-insert` | OCAD（紫を差し込む）と PDF（白黒） | 差し込みのとき OCAD でない下絵が先に、OCAD が後に重なること |
| `ocad-multiply` | OCAD（紫を掛け合わせる）と PDF（薄く 50） | 行事の順に重なること |

## 書き出したファイル

| ファイル | 中身 |
|---|---|
| `<見本>.png` | 見本を描いた PNG |
| `<見本>.json` | 描いた範囲と画素の大きさ、紫の重ね方、重ねる順、下絵ごとの種類・ファイル・`to_reference`・表示の調整・`native_bounds`・`reference_bounds`・頁・画素の欄・ファイルから読めた解像度・MediaBox（pt）・画像の大きさ |
| `dpi.json` | 入力の画像ごとに、ImageIO が読んだ 1 mm あたりの画素（読めなければ `null`） |
| `pdf-boxes.json` | `pages.pdf` の頁ごとの MediaBox・CropBox・回転の角度 |
