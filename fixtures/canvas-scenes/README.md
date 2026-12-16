# 窓を開いて撮る場面の正解

Swift 版の地図の窓のコンポジタの絵（層と白）と、札の並べ方の記録。Web 版の描き手と札を比べるのに使う。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の ddcd252） |
| 書き出したテスト | `goldens/swift/OmstrAppTests/GoldenCanvasScenesTests.swift`（`testGoldenWriteCanvasScenes`。`tags-paper-own-marks` だけは `testGoldenWritePaperNoticeOwnMarks`） |

作り直すコマンドは `fixtures/canvas-unmasked/README.md` と同じ。

## 場面

| 物 | 中身 |
|---|---|
| `<場面>.png` の 23 枚 | `GoldenCoursePaintTests.scenes` の 32 の場面のうち `canvas-unmasked` の 9 を除いた物。同じ流れ（`deterministic`・表示・段階・`no-course` の外し方・隠した場面を作り終えるまで待つ）で開き、中心 (60, −60)、3 画素/mm、390 × 390 で撮った |
| `<場面>-8px.png` の 4 枚 | `image-course-A`・`ocad-insert-course-A`・`ocad-multiply-course-A`・`custom-insert` を 8 画素/mm、1040 × 1040（同じ中心）で撮った物。文字の比べに使う |
| `white-add-edit` | コース A に窓の白を付け、白を足す編集（地図の (82, −118)〜(112, −92)）を置き、印刷範囲を A3 に入らない大きさにした物。印刷範囲は紙を範囲の中心に置くので紙と交わらない形は作れず、`printed_area` と `frame` が違う形で代えた |
| `tags-map-windows` | 段階 4、シート「練習」にコース A の窓を 4 つ置いた物。`tags-map-windows.json` に、窓を選ばないときと窓 2 を選んだときの `mapWindowTags` の文と矩形（3・6・12 ポイント/mm）と、札の文の大きさ（11 ポイントの太字のシステムの書体で測った値。余白を足す前）を書く |
| `tags-splits` | 段階 2、コース A の 3 つ目と 5 つ目のコントロールに分割を置いた物。`tags-splits.json` に `splitTags` の文と矩形と文の大きさ |
| `tags-paper-notices` | 段階 4、シート「注意」にコース A の窓を 4 つ（向き 0・90・180・270°）置き、紙の見方で開いて窓を選ばない物。`tags-paper-notices.json` に、0.5・1・2・4 ポイント/mm のそれぞれで、注意の札の文・窓の矩形・札の大きさ・窓自身の印（回す丸と角度と大きさの文）・番号の丸と題の矩形・置き場（`NoticeTagPlacement.choose`）と札の矩形を書く。座標は紙の PDF の mm にポイント/mm を掛けた物（y は上向き、平行移動なし） |
| `tags-paper-own-marks` | `tags-paper-notices` と同じ流れで、シート「印」（見出しを描かない）にコース A の窓を 1 つ（紙の (100, 140)、向き 45°）置いた物。窓自身の印（回す丸と角度と大きさの文）だけが右上を塞ぐ。`testGoldenWritePaperNoticeOwnMarks` が `tags-paper-own-marks.json`（形は `tags-paper-notices.json` と同じ）と `tags-paper-own-marks/project.json` だけを書く。PNG と `scenes.json` は作らない |
| `scenes.json` | 撮った絵の名前・場面・入力の置き場（`course-paint` か `canvas-scenes`）・中心・細かさ・大きさと、撮った文書の `project.json` の SHA-256 |

新しい場面の `project.json` と合成の下絵は `<場面>/` に置く。WC-1 の場面と同じ名前の物は、書き出しのテストが `project.json` の SHA-256 を `fixtures/course-paint/<場面>/project.json` と比べ、違えば落ちる。

`scripts/swift-goldens.sh --compare` は、このフォルダの PNG を `canvas-unmasked` と同じ許容（差 3・0.05%）で比べる。
