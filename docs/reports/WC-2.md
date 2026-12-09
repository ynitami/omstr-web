# WC-2 の報告（区切り 3 の時点）

## 引き継ぎ

区切り 3 まで終わった。区切り 4（重ね描きの列と描き手・段の流れのテスト・配信のビルドの大きさ・一覧と報告の仕上げ）は未着手。区切り 3 の終わりで文脈が足りなくなったので、決まりにしたがって区切り 3 のコミットで止めた。

区切り 3 で入れた物:
- 白の面。Rust で winding の塗りの三角形にし、画面の大きさの一枚のテクスチャに MSAA で描く。変わった範囲だけ描き直すのは、`since` が前に描いた世代と同じで濃さも同じときだけ。
- 隠した場面・北線の場面・OCAD の下絵の場面を使い捨ての Worker で作る道（`web/src/canvas/underlayScenes.ts`、wasm の `build_underlay_scene`）。
- 確かめのページの編集の口（白の濃さ・白を足す編集・コントロールを動かす・北線の記号を外す・置く道具）。
- `canvas-scenes` の比べ（31 場面）と 8 画素/mm の文字の所の比べ（`web/tests/canvas-scenes.spec.ts`）。
- `web/tests/canvas-white.spec.ts`（確かめの 6〜8・13〜17・30・31 と、WhiteTileReuseTests・紫の GPU のテスト）。

司令塔の答えで、`canvas-scenes` の上限を 4% にし、6 件を外した（下の「計画への追記」）。区切り 2・3 のわざと壊す確かめ 18 は、答えを入れたあとに流し直して全部落ちる（`tmp/WC-2/breaks/checkpoint-2-after-answers.out`・`checkpoint-3-after-answers.out`、道具は `breaks/break.py`・`breaks/break3.py`）。`OMSTR_TEST_OUT="$PWD/tmp/WC-2" scripts/test.sh` は、Rust・wasm32 のビルド・型検査・告知の一覧・配信のビルドが通り、Playwright の WebKit の組で `tests/vertical.spec.ts:60` の 1 件だけが並列のときに落ちた（完了条件 8 が名指しする形。`tmp/WC-2/test-sh-6.log`）。その 1 件は単独で通り（`tmp/WC-2/vertical-webkit-alone.log`）、Chromium の組は `--project=chromium` で 103 件が通った。外から流したために更新の目印が無くて落ちた PWA の 2 件は、スクリプトと同じ目印を渡して通った（`tmp/WC-2/chromium-group.log`・`chromium-pwa.log`）。

区切り 4 を始めるときの手がかり:
- 移植元は ddcd252 の `Sources/OmstrApp/Canvas/CanvasOverlay.swift` と `CanvasOverlay+*.swift`（`+Cut` を除く。合わせて約 980 行）。並び順は `CanvasOverlay.draw`（18 行から）。移す物と読む物は、ゴールプロンプトの「重ね描きの決まり」の表。
- 区切り 1 で作った Rust の部品: 札（`omstr-export/src/canvas_tags.rs`）、当たりを埋める関数（`canvas_hits.rs`）、紙の上の札の置き場（`notice_tag_placement.rs`・`paper_notice_tags.rs`）、地図の窓の印の読み口（`omstr-edit/src/document_state/canvas_marks.rs`）、光らせる物と白の一覧の読み口（`canvas_reading.rs`）。重ね描きの列は `omstr-export` の新しいモジュールに作り、wasm の口は `omstr-wasm/src/canvas.rs` の `CanvasSession` に足す。
- 2D の描き手は `web/src/canvas/` の新しいファイルに置き、y の裏返しは地図の mm から CSS の画素への変換の一か所だけにする（`web/src/canvas/coordinates.ts` の換算を使う）。
- 確かめの 2（重ね描きの画面の座標の負の対照）・3（2D の重ね描きの読み出し）・23・34 と、［区切り 4］のわざと壊す確かめ 3 つ。段の流れのテストの写しは `tmp/WC-2/screens/` に。配信のビルドの大きさは、`git archive "$START" | tar -x -C tmp/WC-2/start-tree` で始めの木を作って比べる。
- 確かめのページは `web/canvas-check.html`、比べの補助は `web/tests/support/canvasScenes.ts`、この段の許容の定数は `web/tests/support/canvasTolerances.ts`、外す項目は `web/tests/fixtures/canvas-exclusions.json` だけに書く。
- 絵の差を見る道具: `tmp/WC-2/scripts/side.ts`（並べる）・`diff.ts`（差の画素を赤に）・`flat.ts`（縁の無い所の差の一覧）・`crop.ts`（切り出して拡大）・`column.ts`（一列の値）。

途中で見つけて直した物: 別の文書を開いても白の世代が同じだと前の文書の白のテクスチャを使い回していた（白を捨てたときに描いた白も忘れるようにした）。自由文字の字形が足りないときに日本語の書体を読まなかった（`custom_missing_glyphs` を足した）。`no-course` を Swift と同じく course A を見せてからコースを外す順で開いていなかった。

## 持ち込み

区切り 3 で書く。追いついたのは ddcd252。区切り 2 までに入れた物は、区切り 1 の Rust（札・紙の注意の札の置き場・当たりを埋める関数）と、ddcd252 で撮り直した正解。

## 完了条件

区切り 2 の時点の結果。

| 項目 | 結果 | 根拠 |
|---|---|---|
| 完了条件 11（9 枚・canvas-scenes・`--compare`） | 満たした | 9 枚と canvas-scenes の 31 枚（23 ＋ 8 画素/mm の 4 ＋足した 4 場面）を ddcd252 から書き直し、`scripts/swift-goldens.sh --compare tmp/WC-2/rebuild-1` が 0 で終わった（`tmp/WC-2/compare-1.log`） |
| 完了条件 5（穴の三つ） | 満たした | 埋めた状態で hidden・unknown-skip・carry の三つが PASS。一つずつ戻すと FAIL（下の表） |
| 9 枚の比べ（文字の外の `judge`） | 満たした | 差の大きい画素の上限を 3.5% にして、18 回とも通る。広げたあとも区切り 2 の壊す確かめは全部落ちる（`tmp/WC-2/breaks/checkpoint-2-again.out`） |
| 押した物の一致（確かめの 19・20 の画面の側） | 満たした | 13 点（何も無い所・スタート・番号・レッグ・カスタム・置いたコントロール・番号とカスタムの重なり・分岐のあるコースの置いたコントロール・地図の窓の線・地図の窓の札・分割の札・印刷範囲の枠・印刷範囲の中）が、画面の点と地図の点で同じ結果。両方の browser |
| `scripts/test.sh` | 満たした | 0 で終わる。Rust は 1497 通過・0 失敗・18 無視。Playwright は WebKit 83 通過・12 飛ばし、Chromium 91 通過・4 飛ばし。飛ばしは前からある環境の条件つきのテストで、新しい spec には無い |

確かめの受け持ち（区切り 2 の分）。

| 確かめ | 受け持ち | 結果 |
|---|---|---|
| 1 | 足したファイルへの grep | 何も出ない |
| 2 | `canvas-pick.spec.ts`（換算の式と y を逆にした負の対照） | 通る。重ね描きの側は区切り 3 |
| 3 | `canvas-pick.spec.ts`（WebKit 2・Chromium 1。描き先の大きさ、円の位置） | 通る。2D の重ね描きの側は区切り 3 |
| 4 | `canvas-compositor.spec.ts`（灰の上の半透明の紫を normal と multiply で） | 通る。期待は手で計算した値 |
| 5 | `canvas-compositor.spec.ts`（濃さ 0.4 の層の中の重なった二つ） | 通る。`otherStageOpacity` の場面での確かめは区切り 3 |
| 9 | `omstr-wasm/tests/mark_mesh.rs` | 通る |
| 10 | `grep -rnE 'dash|clip' web/src/canvas` | 何も出ない。破線と切り抜きは `Mark::ink` の三角形だけで届く |
| 11 | `canvas-compositor.spec.ts`（層の並びと帯の範囲）と、帯を入れ替えた壊す確かめ | 通る |
| 19 | `canvas-pick.spec.ts` | 通る。`hover_target` の前後で文書・選んだ物・取り消しの数が同じことも確かめた |
| 20 | `canvas-pick.spec.ts`（3 と 12 ポイント/mm、縁から 3.9 と 4.1 CSS 画素） | 通る。縁の位置は Rust の当たりを許し 0 で二分して求めた |
| 24 | `canvas-unmasked.spec.ts`（番号の枠は Rust ∪ Swift） | 9 枚の分は入れた。全体表示には番号が無く、Rust も Swift も 0 |
| 26 | 壊す確かめ（下の表） | コースを描かない・上下を逆・帯の入れ替えで落ちる。白の二つは区切り 3（9 枚は白の無い絵） |
| 29 | `canvas-compositor.spec.ts` | 通る（両方の browser） |
| 35 | `canvas-pick.spec.ts`（分割の札で札のコントロールが光る、当たりを空にすると光らない） | 半分。窓の札がコントロールに重なる場面は区切り 3 |
| 36 | 新しい spec の grep | `test.skip`・`fixme`・`fail`・`browserName` は無い |

わざと壊した確かめ（`tmp/WC-2/breaks/checkpoint-2.out`・`checkpoint-2-pictures.out`）。

| 壊し方 | 落ちたテスト |
|---|---|
| multiply を normal にする | 重ね方の式（両方）。9 枚では `ocad-multiply` の 3 枚が 3.0〜4.4% に上がる |
| 層の濃さを物ごとにかける | 層の濃さを一度だけかける（両方） |
| 差し込みの帯の範囲を入れ替える | 9 枚の `ocad-insert` の 3 枚が 4.6〜6.1% |
| 濃さ 0 の層を描く | 重ね方の式（描いた層の数） |
| 換算で y を反転しない | 押した物の一致・dpr・分割の札（両方） |
| 換算に devicePixelRatio を掛ける | WebKit の押した物の一致・縁の許し・分割の札 |
| 許しを 4×dpr にする | WebKit の縁の許し・押した物の一致 |
| 許しを 8 にする | 両方の縁の許し・押した物の一致 |
| 本番の描き手の 1 mm あたりの画素に dpr を掛けない | WebKit の見える canvas の円の位置 |
| コースを描かない | 9 枚のうち 6 枚 |
| 上下を逆にする | 9 枚のうち 8 枚 |
| swift-goldens.sh の穴を一つずつ戻す | 隠しファイルを比べる: `--compare` が `.DS_Store` を「fixtures に無い」として落とす。知らない `--skip` を通す: 1 で止まらず組み立てへ進み、40 秒の打ち切りで 124。引き継ぎをやめる: 終了は 0 だが targets が fixtures と食い違う（`tmp/WC-2/holes/breaks.out`） |

## Swift 版と Web 版の対応

区切り 2 の分。

| Swift | Web 版 |
|---|---|
| `TileCompositor` の重ね方（白い地、層ごとの tint、normal と multiply の pipeline） | `web/src/canvas/compositor.ts` の `CanvasCompositor.render` と `compositeTint`・`blendFactors` |
| `tileFragment` の `factor = tint.x * (1 - tint.y * w) * mix(1, w, tint.z)` | 同じ式を重ねるシェーダーに書いた |
| `MapCanvasView.mapPoint`・`localPoint`・`tolerance` | `web/src/canvas/coordinates.ts` の `mapPoint`・`screenPoint`・`pickTolerance` |
| `hovered`（マウスの動き） | wasm の `CanvasSession.hover`（`hover_target` に当たりを埋めた入力を渡す） |

## ux4 を外した所

区切り 3 で書く。区切り 2 で足したファイルには ux4 の物が無い（確かめの 1）。

## 推奨案で決めたことと、採らなかった案

- 確かめのページは、WebGL の立ち上げでシェーダーの組み立てが落ちたら、作り直して試し直す（10 回まで）。WebKit で 5 枚のページを同時に開いたときだけ、最初のシェーダーが理由の文の無いまま落ちることがあった。
- 層の描き先は 4 倍の MSAA。採らなかった案: 描き先を 4 回ずらして足す（縁がぼけて差が 4% 台に増えた）、MSAA を使わない（OCAD の絵で 6〜7%）。
- ラスターの下絵は、縮めるときも線形で読む（縮めると mipmap の段の差で 3% を超えた）。
- 押した物の確かめは、画面の格子を押して当たりの種類を集め、決めた 13 点をテストに書いた。
- 押す関数の許しは TypeScript の側で `4 / pointsPerMm` にして wasm に渡す。

## 持ち主の確認

区切り 3 で書く。

## 計画への追記

- 許容の追記（WC-2）: 9 枚の基準 PNG の比べだけ、差の大きい画素の上限を 3% から 3.5% にした。色の差 16、縁の無い所 0.1%、8 画素の塊 0.5% は変えない。値は `web/tests/support/canvasTolerances.ts` の `PIXEL_THRESHOLD_AGAINST_SWIFT_TILES_SHRUNK_FROM_4_TO_3_PIXELS_PER_MM`（0.035）で、判定は同じファイルの `failsAgainstSwiftShrunkTiles`（引数一つ）。`pixelJudge.ts` は変えていない。理由: Swift の 3 画素/mm の絵は 4 画素/mm のタイルを線形で縮めた物で、Web 版は直接描くので、細い線の縁の濃さが違う（0.5 mm の黒線で Swift 43・Web 版 63）。差は全部が縁にあり、縁の無い所と塊の差は 9 枚とも 0。上限は、測った最大 3.11% のおよそ 1.1 倍。採らなかった案: OCAD の層だけ 4 画素/mm で描いて縮める（Swift のタイルの縮め方に Web 版を合わせることになり、「Web 版でタイルを作って合わせない」に反する）。測った割合は次のとおり。

  | 絵 | Chromium | WebKit |
  |---|---|---|
  | image-course-A | 0.68% | 0.69% |
  | image-variation-RA | 1.03% | 1.03% |
  | image-overview-RA | 1.26% | 1.27% |
  | ocad-insert-course-A | 2.35% | 2.35% |
  | ocad-insert-variation-RA | 2.63% | 2.64% |
  | ocad-insert-overview-RA | 3.09% | 3.11% |
  | ocad-multiply-course-A | 2.16% | 2.17% |
  | ocad-multiply-variation-RA | 2.36% | 2.36% |
  | ocad-multiply-overview-RA | 2.75% | 2.76% |
- 許容の追記（WC-2、区切り 3）: `canvas-scenes` の比べ（31 場面）だけ、差の大きい画素の上限を 3% から 4% にした（司令塔の答え）。色の差 16、縁の無い所 0.1%、8 画素の塊 0.5% は変えない。9 枚の基準 PNG は 3.5% のまま。値は `web/tests/support/canvasTolerances.ts` の `PIXEL_THRESHOLD_FOR_SCENES_AGAINST_SWIFT_TILES_SHRUNK_FROM_4_TO_3_PIXELS_PER_MM`（0.04）で、判定は同じファイルの `sceneItemsFailingAgainstSwiftShrunkTiles`（引数一つ。外す項目と突き合わせるため、落ちた項目の名前を返す）。理由は 9 枚と同じく、Swift の絵が 4 画素/mm のタイルを縮めた物で、細い線の縁の濃さが違うこと。3% を超えた場面は次のとおりで、最後の場面を除いて縁の無い所と塊の差は 0。

  | 場面 | Chromium | WebKit |
  |---|---|---|
  | white-corridor-100-image | 3.02% | 3.04% |
  | drawn-whole-below-map-up | 3.78% | 3.80% |
  | drawn-white-above-map-up | 3.01% | 3.04% |
  | drawn-whole-above-true-north | 3.60% | 3.62% |
  | special-objects | 3.00% 未満 | 3.00% |
- 外した項目（WC-2、区切り 3）: 6 件。一覧は `web/tests/fixtures/canvas-exclusions.json` だけに書き、比べのテストで今も合わないことを確かめ続ける。
  - `drawn-whole-above-true-north` の縁の無い所（0.16%、上限 0.1%）と 8 画素の塊（0.84%、上限 0.5%）の 2 件。Swift は描いた北線が印刷範囲の上の端から約 2.3 mm で切れ、Web 版は絵の端まで描くので、絵の上の 8 行が違う。何で切れるかは未確認。
  - 8 画素/mm の 4 場面（`image-course-A-8px`・`ocad-insert-course-A-8px`・`ocad-multiply-course-A-8px`・`custom-insert-8px`）の番号「1」（コントロール 31@8 の番号）の 4 件。同梱の Arimo の「1」には下に横棒があり、Swift の Helvetica には無い。右の辺が約 1.27 画素ずれ（許容 1.10 画素）、重心も許容を超える。
- 白を足す編集のある場面（`white-add-edit`、確かめの 18）は Swift と合った（差の大きい画素 Chromium 1.14%・WebKit 1.08%、縁の無い所と塊は上限の中）。WC-1 の「Swift 版と違えた規則」に足す行は無い。
- 印刷範囲が紙と交わらない形は作れなかった。紙は印刷範囲の中心に置かれるので、どの印刷範囲も紙と交わる。代わりに、A3 に入らない大きい印刷範囲（`printed_area` が `frame` と違う形）で白を足す場面（`white-add-edit`）を撮った。比べは区切り 3。

## 次の段へ

- W5a（出力の北線）: 描いた北線が Swift の画面で印刷範囲の上の端から約 2.3 mm で切れる理由を確かめる。WC-2 では `drawn-whole-above-true-north` の 2 項目として外している。

## 未検証

- 区切り 4 の全部（上の「引き継ぎ」）。
- 描いた北線が Swift で印刷範囲の上の端から約 2.3 mm で切れる理由（W5a で確かめる。上の「次の段へ」）。
- 8 画素/mm の文字の比べで、番号を 1 画素・2 画素ずらした対照が WebKit の 3 場面（`custom-insert-8px`・`ocad-insert-course-A-8px`・`ocad-multiply-course-A-8px`。`custom-insert-8px` は 2 画素も）で落ちない。落ちることを求めているのは、文字を描かない対照と 3 画素ずらした対照だけ。
- 日本語の文字の所（`custom-insert-8px`）は記録だけで、合否を決めていない（確かめの 25）。
- 確かめの 35 のうち、地図の窓の札がコントロールに重なった所で何も光らないこと（重なる場面がまだ無い）。
- 層の中の物ごとの multiply は、透明な描き先の上では色が残らない（CoreGraphics の multiply と違う）。今の画面の層の物は全部 normal なので、絵には出ない。
- 分岐のあるコースの「他の分岐」を押す点は、格子を押して探しても見つからなかった（`image-variation-RA` の段階 2）。押した物の一致には、分岐のあるコースの置いたコントロールで代えた。
- 知らない `--skip` の穴を戻した確かめを打ち切ったときに、使い捨てのコピー `tmp/swift/swift-goldens.NRLpwm`（2.9 MB）が残った。`rm -r` を使わない決まりなので消していない。

## テストの書き写し

`docs/test-port/WC-2.md`。区切り 2 の時点で 18 メソッドのうち 3 を書き写した。

## コミット

区切り 2 のコミットは最後のメッセージに挙げる。
