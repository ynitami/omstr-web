# 窓を開いて撮る正解

Swift 版の地図の窓（`MapCanvasView`）を開いて撮った画像。白の描き直しの前の窓の見え方を、WC が Web 版の画面と比べるのに使う。今は仕組みを確かめる 1 枚だけで、残りの 8 枚は WC が足す。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（今は omstr の `c06666992efba8a220a3dd9fd99d70e928282ac4`） |
| 書き出したテスト | `goldens/swift/OmstrAppTests/GoldenCanvasUnmaskedTests.swift`（`testGoldenWriteCanvasUnmasked`） |
| 撮る準備 | Swift 版の `Tests/OmstrAppTests/CanvasPictures.swift` と `AppHarness.swift`。合成の下絵を使うので実地図は要らない |

作り直すコマンドは次の通り（リポジトリの根で）。clone の元の既定は `../omstr`。

```bash
scripts/swift-goldens.sh --commit c066669 --out "$PWD/fixtures"
```

## ファイル

| ファイル | 中身 |
|---|---|
| `image-course-A.png` | 下絵が合成の画像（`SyntheticUnderlay.image`）、コース A をバリエーションの表示で開いた窓。中心 (60, −60) mm、3 画素/mm、390 × 390 画素。8 bit の RGBA |

名前は Swift 版の `CanvasUnmaskedPictureTests` と同じく「下絵の種類-表示」。

## 確かめていること

書き出しのテストは、撮った画像を Swift 版が記録した同じ名前の画像（`Tests/OmstrAppTests/Fixtures/canvas-unmasked/image-course-A.png`）と比べる。許容は Swift 版のテストと同じく、RGB のどれかの成分の差が 3 を超える画素が 0.05% 以下。c066669 で書き出したときは、差が 3 を超える画素は 0 だった。

`scripts/swift-goldens.sh --compare` も、このフォルダの PNG を同じ許容で比べる（スクリプトの `png_tolerance`）。窓の大きさや画面の倍率で画素が変わりうるため。
