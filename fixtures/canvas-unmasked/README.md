# 窓を開いて撮る正解

Swift 版の地図の窓（`MapCanvasView`）を開き、コンポジタの絵（層と白。重ね描きは入らない）を撮った画像。白の描き直しの前の窓の見え方を、Web 版の画面と比べるのに使う。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の ddcd252） |
| 書き出したテスト | `goldens/swift/OmstrAppTests/GoldenCanvasUnmaskedTests.swift`（`testGoldenWriteCanvasUnmasked`） |
| 撮る準備 | Swift 版の `Tests/OmstrAppTests/CanvasPictures.swift` と `AppHarness.swift`。合成の下絵を使うので実地図は要らない |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --source "$PWD/tmp/swift/ddcd252" --commit ddcd252 --out "$PWD/fixtures"
```

## ファイル

| ファイル | 中身 |
|---|---|
| `<下絵>-<表示>.png` の 9 枚 | 下絵（`image`・`ocad-insert`・`ocad-multiply`）と表示（`course-A`・`variation-RA`・`overview-RA`）の組。中心 (60, −60) mm、3 画素/mm、390 × 390 画素。8 bit の RGBA |
| `scenes.json` | 9 枚の名前・下絵・表示・中心・細かさ・大きさと、撮った文書の `project.json` の SHA-256 |

文書は `GoldenCoursePaintTests.deterministic` を当ててから開く。そのため `project.json` は `fixtures/course-paint/<同じ名前>/project.json` と同じバイト列になり、SHA-256 で確かめられる。Web 版の比べはその `project.json` と合成の下絵を入力にする。

## 確かめていること

書き出しのテストは、撮った画像を Swift 版が記録した同じ名前の画像（`Tests/OmstrAppTests/Fixtures/canvas-unmasked/`）と比べる。許容は Swift 版のテストと同じく、RGB のどれかの成分の差が 3 を超える画素が 0.05% 以下。ddcd252 で書き出したときは 9 枚とも差が 3 を超える画素は 0 だった（id を付け替えても絵が変わらない）。

`scripts/swift-goldens.sh --compare` も、このフォルダの PNG を同じ許容で比べる（スクリプトの `png_tolerance`）。
