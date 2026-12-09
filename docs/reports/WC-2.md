# WC-2 の報告（区切り 2 の時点）

## 引き継ぎ

区切り 2 まで進めて止まっている。区切り 3（重ね描き・白の描き直し・文字の比べ・canvas-scenes の比べ・残りのテストの書き写し）は未着手。

区切り 2 の完了の条件のうち、9 枚の基準 PNG の比べだけが通っていない。`ocad-insert-overview-RA` の 1 枚が、Chromium で 3.09%、WebKit で 3.11% と、`judge` の差の大きい画素の上限 3% をわずかに超える。縁の無い所の差と 8 画素の塊の差はどちらも 0 で、差は全部が縁にある。Swift の絵は 4 画素/mm のタイルを線形で縮めた物で、Web 版は 3 画素/mm で直接描くので、細い線の縁の濃さが違う（例: 黒の 0.5 mm の線で、Swift が 43、Web 版が 63）。許容を広げるか、描き方を変えるかは止まって聞く条件に当たるので、決めずに止まっている。そのため `scripts/test.sh` もこの 1 件で 0 で終わらない（下の「未検証」）。

区切り 3 を始めるときは、`tmp/WC-2/` の道具（壊す確かめの `breaks/break.py`、穴の確かめの `holes/check.sh`・`holes/breaks.py`、絵の差を見る `scripts/diff.ts`・`column.ts`・`row.ts`）をそのまま使える。

## 持ち込み

区切り 3 で書く。追いついたのは ddcd252。区切り 2 までに入れた物は、区切り 1 の Rust（札・紙の注意の札の置き場・当たりを埋める関数）と、ddcd252 で撮り直した正解。

## 完了条件

区切り 2 の時点の結果。

| 項目 | 結果 | 根拠 |
|---|---|---|
| 完了条件 11（9 枚・canvas-scenes・`--compare`） | 満たした | 9 枚と canvas-scenes の 31 枚（23 ＋ 8 画素/mm の 4 ＋足した 4 場面）を ddcd252 から書き直し、`scripts/swift-goldens.sh --compare tmp/WC-2/rebuild-1` が 0 で終わった（`tmp/WC-2/compare-1.log`） |
| 完了条件 5（穴の三つ） | 満たした | 埋めた状態で hidden・unknown-skip・carry の三つが PASS。一つずつ戻すと FAIL（下の表） |
| 9 枚の比べ（文字の外の `judge`） | 満たしていない | 18 回のうち 16 回が通る。`ocad-insert-overview-RA` が両方の browser で落ちる |
| 押した物の一致（確かめの 19・20 の画面の側） | 満たした | 13 点（何も無い所・スタート・番号・レッグ・カスタム・置いたコントロール・番号とカスタムの重なり・分岐のあるコースの置いたコントロール・地図の窓の線・地図の窓の札・分割の札・印刷範囲の枠・印刷範囲の中）が、画面の点と地図の点で同じ結果。両方の browser |
| `scripts/test.sh` | 満たしていない | 1 で終わる。Rust は 1497 通過・0 失敗・18 無視。Playwright は WebKit の 9 枚の比べの 1 件だけが落ち、その時点で止まるので Chromium の組は流れていない（`tmp/WC-2/test-sh.log`） |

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

- 層の描き先は 4 倍の MSAA。採らなかった案: 描き先を 4 回ずらして足す（縁がぼけて差が 4% 台に増えた）、MSAA を使わない（OCAD の絵で 6〜7%）。
- ラスターの下絵は、縮めるときも線形で読む（縮めると mipmap の段の差で 3% を超えた）。
- 押した物の確かめは、画面の格子を押して当たりの種類を集め、決めた 13 点をテストに書いた。
- 押す関数の許しは TypeScript の側で `4 / pointsPerMm` にして wasm に渡す。

## 持ち主の確認

区切り 3 で書く。

## 計画への追記

- 9 枚の比べの許容は、W1-2 の `judge` の値のまま（色の差 16、差の大きい画素 3%、縁の無い所 0.1%、8 画素の塊 0.5%）。Swift の絵がタイルを縮めた物であることによる差は、9 枚で 0.68%〜3.11%（下の「未検証」）。
- 印刷範囲が紙と交わらない形は作れなかった。紙は印刷範囲の中心に置かれるので、どの印刷範囲も紙と交わる。代わりに、A3 に入らない大きい印刷範囲（`printed_area` が `frame` と違う形）で白を足す場面（`white-add-edit`）を撮った。比べは区切り 3。

## 次の段へ

区切り 3 で書く。

## 未検証

- 9 枚の比べのうち `ocad-insert-overview-RA`（両方の browser）。測った差は次のとおり。差の大きい画素は全部が縁にある。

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

  埋めるのに要る物: 持ち主の判断（許容を広げる、OCAD の層だけ 4 画素/mm で描いて縮める、のどちらか）。
- `scripts/test.sh` は上の 1 件で 0 で終わらない。
- 確かめの 35 のうち、地図の窓の札がコントロールに重なった所で何も光らないこと（重なる場面がまだ無い）。
- 層の中の物ごとの multiply は、透明な描き先の上では色が残らない（CoreGraphics の multiply と違う）。今の画面の層の物は全部 normal なので、絵には出ない。
- 分岐のあるコースの「他の分岐」を押す点は、格子を押して探しても見つからなかった（`image-variation-RA` の段階 2）。押した物の一致には、分岐のあるコースの置いたコントロールで代えた。
- OCAD の下絵の場面は、いまは主の thread で作っている。Worker に移すのは区切り 3。
- 知らない `--skip` の穴を戻した確かめを打ち切ったときに、使い捨てのコピー `tmp/swift/swift-goldens.NRLpwm`（2.9 MB）が残った。`rm -r` を使わない決まりなので消していない。

## テストの書き写し

`docs/test-port/WC-2.md`。区切り 2 の時点で 18 メソッドのうち 3 を書き写した。

## コミット

区切り 2 のコミットは最後のメッセージに挙げる。
