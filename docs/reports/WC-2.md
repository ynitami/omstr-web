# WC-2 の報告

## 引き継ぎ

終わった。区切り 1〜4 を済ませ、完了条件を全部確かめた（満たせなかった物は「未検証」）。

## 持ち込み

- 追いついた Swift 版のコミットは ddcd252（Swift 版の main）。上流の取り込みは無い。
- 移す正は「c066669 ＋ 入れたコミットの WC-2 の部分」。
- 入れたコミット: 0badc35 の `CanvasOverlay+MaskList`（37 行全部と `drawMaskList` を呼ぶ 1 行。スクロールと鍵は W4d）、951ce90 の `drawPrintPreview` の 5 行（枠は `print_page` の `frame`、暗がりの穴は `printed_area`）。
- 外したコミット: 652292d（WX。窓は直径で保存されるので、読む側のテストで半分にした）、7d2b7da（W5a）、ux4 の 64e3e00・4bd81a0・4269adc・efbd005・6f0919a・a57163e・47d4cb8。
- 正解は ddcd252 から書き出した（`fixtures/canvas-unmasked/` の 9 枚、`fixtures/canvas-scenes/` の 31 枚と札の JSON 3 つ）。

## 完了条件

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| 1 テストが通り、上流のテストを消していない | 満たした | 下の「完了条件 1 の出力」 |
| 2 書き写したテストが全部ある | 満たした | 下の「完了条件 2・3 のスクリプト」 |
| 3 振り分けが漏れていない | 満たした | 同上 |
| 4 計画の WC の「機械で判定」 | 満たした（外した 6 項目と未検証の行を除く） | 9 枚の比べ（両方の browser で 18 回）、`canvas-scenes` の 31 場面と 8 画素/mm の文字の比べ、押した物の一致 13 点、確かめの 1〜36（下の表） |
| 5 わざと壊すと落ちる | 満たした（下の表の注を除く。層の濃さを物ごとにかける壊し方は手作りのテストだけが受け持つ） | 下の「わざと壊した確かめ」 |
| 6 上流を変えていない | 満たした | 下の「消した行と足した行」 |
| 7 変えたファイルが許した範囲 | 満たした | 範囲の外のファイルは 0。`core/Cargo.lock` は `omstr-wasm` の依存に `omstr-edit`・`omstr-export` を足した 2 行だけ。`omstr-edit/Cargo.toml`・`web/package.json`・`pnpm-lock.yaml` は変えていない |
| 8 全テストが一つのスクリプトで通る | 満たした | `tmp/WC-2/test-sh-9.log`（司令塔の指摘を直したあと） |
| 9 告知の一覧 | 満たした | `node scripts/third-party-list.mjs --check` が 0（`scripts/test.sh` の中で流れる） |
| 10 参照用のコピー | 満たした | `tmp/swift/c066669`・`tmp/swift/ddcd252` とも `status --short` が空、HEAD は c066669・ddcd252 |
| 11 正解がそろっている | 満たした | PNG は `canvas-unmasked` 9・`canvas-scenes` 31。`scripts/swift-goldens.sh --compare tmp/WC-2/rebuild-1` が 0（`tmp/WC-2/compare-1.log`）。その後 `fixtures/` は変えていない |
| 12 配信のビルドと大きさ | 満たした | 下の「配信のビルドの大きさ」 |
| 13 報告の見出し | 満たした | 見出しの確かめのループが何も出さない |
| 14 未コミットの変更が無い | 満たした | 最後のコミットのあと `git status --short` が空、ブランチは main |

### 完了条件 1 の出力

`OMSTR_TEST_OUT="$PWD/tmp/WC-2" scripts/test.sh` は 0 で終わり、最後に「すべて通った」と出した（流し直しは無い）。

| 組 | 通った | 失敗 | 飛ばし・無視 |
|---|---|---|---|
| Rust（`cargo test`） | 1508 | 0 | 18（前からある ignore） |
| Playwright WebKit | 102 | 0 | 12（前からある環境の条件つきのテスト） |
| Playwright Chromium | 110 | 0 | 4（同上） |

一覧の確かめ（`tmp/WC-2/final/cond1.out`）は、始めのテストで消えた名前・新しい ignore・`#[ignore]` を足した行・消えた Playwright のテスト・飛ばしの grep のどれも何も出さなかった。`listed.txt` は 1522 件、`listed-playwright.txt` は 228 件（直したあと）。新しい spec を JSON で流した結果は、直す前で `{"webkit":{"skipped":0,"expectedFailure":0,"total":30},"chromium":{"skipped":0,"expectedFailure":0,"total":30}}`。直したあとに足した `canvas-session.spec.ts` は両方の browser で 1 件ずつ流れて通った（`test-sh-9.log`） で、node の確かめは 0 で終わった。`browserName` の行は新しい spec に無い。

### 完了条件 2・3 のスクリプト

スクリプトは `tmp/WC-2/final/check-port.sh`、出力は `tmp/WC-2/final/check-port.out`。取り出し方: `docs/test-port/WC-2.md` の節ごとに、英字で始まる表の行を awk で取り、「書き写した」の 5 列目（テスト名）から、6 列目（ファイル）が `.rs` の行はバッククォートの snake_case の名前を、`.spec.ts` の行は英字の名前を取る。Rust の名前は `tmp/WC-2/listed.txt` に、Playwright の名前は `listed-playwright.txt` に chromium と webkit の両方の行としてあるかを grep で見る。「WC-1 から引き取った行」の 4 列目の名前も同じに見る。振り分けは `methods-target.tsv` の 18 行のそれぞれが三つの表にちょうど一度あるか、保留の引き取る段が W4a〜W5a のどれかか、`white-rows.txt` の 3 行が一度ずつあるかを見る。

```text
rust names 11 (rows 11), spec names 5 (rows 5), WC-1 row names 4
書き写した 16
保留 2
不要 0
total 18
fail=0
```

### 確かめの受け持ち

| 確かめ | 受け持ち | 結果 |
|---|---|---|
| 1 | 足したファイルへの grep | 何も出ない |
| 2 | `canvas-pick.spec.ts`（換算の式と y を逆にした負の対照）、`canvas-overlay.spec.ts` の `TheMapWindowTagIsDrawnOnTheTopSideOfItsFrameOnTheScreen`・`ThePaperViewPutsARightTopNoticeTagBesideTheTopRightOfItsWindow`、9 枚の上下を逆にした壊す確かめ | 通る。重ね描きの y を裏返さない・二度裏返すと両方の browser で落ちる |
| 3 | `TheSameScreenPointPressesTheSameThingWhateverTheDevicePixelRatio`・`TheVisibleCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio`・`TheOverlayCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio` | 通る（WebKit 2・Chromium 1）。2D の重ね描きは選んだコントロールの光りの輪の位置で見た |
| 4 | `NormalAndMultiplyMixPremultipliedSrgbColoursAsComputedByHand` | 通る |
| 5 | `ALayersOpacityAppliesOnceToTheWholeLayer`（手で作った二つの層） | 手作りのテストが受け持つ。絵の比べ（9 枚・`canvas-scenes`）では落ちない（正解の場面に、濃さを下げた層で物が重なる所が無いため） |
| 6・8 | `TheWhiteFactorsFollowTheFormulaInsideOutsideAndOnTheEdge` | 通る |
| 7 | `TheWhiteIsFilledByTheWindingRule`・`two_overlapping_white_edits_are_filled_by_the_winding_rule` | 通る |
| 9 | `omstr-wasm/tests/mark_mesh.rs` | 通る |
| 10 | `grep -rnE 'dash\|clip' web/src/canvas` | 7 行。どれも `overlayPainter.ts` で、Rust が返した破線の長さ（`item.stroke.dash`）と切り抜く形（`item.clipOut`）をそのまま 2D の canvas に渡す行。コースの層には無い。`special-objects` は `canvas-scenes` の比べに入っている |
| 11 | `TheInsertedPurpleSitsBetweenTheTwoBandsOfTheUnderlay`、帯を入れ替えた壊す確かめ | 通る |
| 12 | `CanvasScenesMatchSwiftOutsideTheText`（作る頼みを全部こなしてから描く。`-reduced`・`-north` の層 id を見る） | 通る |
| 13 | `ChangingTheWhiteNeverRebuildsTheUnderlayTriangles` | 通る |
| 14 | WhiteTileReuseTests の 3 | 通る（差 0） |
| 15 | `BendingAtStageThreeLightensTheWhiteUntilPressUp` | 通る |
| 16 | `ChangingThePurpleSettingRebuildsTheLoadedUnderlay` | 通る |
| 17 | `TheOcadUnderlayDisplayFollowsTheAdjustmentFormula` | 通る |
| 18 | `white-add-edit` の比べ | 合った（Chromium 1.14%・WebKit 1.08%） |
| 19 | `APointOnTheScreenPressesWhatTheSameMapPointPressesInRust`（13 点）、`hovering_leaves_the_document_the_selection_and_the_undo_history_as_they_were` | 通る |
| 20 | `TheControlIsPickedWithinFourPointsOfItsRimAt3PointsPerMm`・`…At12PointsPerMm`・`a_press_reaches_a_control_within_four_points_of_its_circle_at_any_zoom` | 通る |
| 21 | `canvas_tags.rs` の箱と当たりのテスト、`canvas_tag_goldens.rs` の札の比べ (a)・(b)、`notice_tag_placement.rs` | 通る |
| 22 | `windows_of_another_course_neither_show_tags_nor_answer_a_press`・`only_the_selected_window_of_the_open_sheet_stands_apart_and_closing_the_sheet_merges_it_back`、`grep -rnE 'sheet\|window' web/src/canvas` | grep は何も出さない（TypeScript に窓の絞り込みが無い） |
| 23 | `canvas_overlay.rs` の 4 本と `a_split_tag_points_away_from_the_number_and_lacking_one_down_to_the_right` | 通る。期待は Swift の式から手で計算した値（他の分岐の題の箱は円の半径 + 3 と半径 × 0.3、暗がりの穴は A3 横の紙を印刷範囲の中心に置いた 420 × 297 mm、行の印は半径 + 7、なぞりの点は 5 ポイントおきで角をまたいで余りを持ち越す） |
| 24 | `canvas-unmasked.spec.ts`・`canvas-scenes.spec.ts` | 番号の枠は Rust ∪ Swift、`no-course` は course A を見せてから外す |
| 25 | `TheTextOfTheFinePicturesMatchesSwift` | 欧文は通る。番号を描かない対照と 3 画素ずらした対照で落ちる。日本語は記録だけ |
| 26 | 壊す確かめ（コースを描かない・上下を逆・帯の入れ替え・白を描かない・白の中の係数を p） | 落ちる。白の 2 項目は `canvas-scenes` の比べでも落ちる（確かめ役が Chromium で流した結果では、白の場面は 70〜80% で落ち、`white-corridor-50-*` の 2 場面だけが p = 0.5 のため変わらない）。層の濃さを物ごとにかける壊し方は、絵の比べでは落ちず（9 枚の値は壊す前と同じ。`tmp/WC-2/breaks/opacity-per-object-chromium-results.json`）、手作りのテスト `ALayersOpacityAppliesOnceToTheWholeLayer` だけが落ちる。縁の差は下の「計画への追記」 |
| 27 | どの比べにも数が 0 でない行を置いた | 9 枚、31 場面、13 点、札 6 以上、注意の札 8 以上 |
| 28 | `canvasTolerances.ts`・`canvas-exclusions.json` | 外した項目は 6 件。`fails` に二つ目の引数を渡す行は無い。`EXCLUDED` は変えていない |
| 29 | `DrawingTheSameSceneTwiceGivesTheSamePixels` | 通る |
| 30 | `HiddenScenesAndOcadScenesAreBuiltInThrowawayWorkers`、`grep -rn build_hidden_scene core/crates/omstr-wasm/src web/src` | 呼ぶ所は `canvas_scenes.rs` の 78 行（Worker が呼ぶ `build_underlay_scene` の中）だけ |
| 31 | `JapaneseFontsAreLoadedOnlyWhenTheLayersNeedThem` | 通る。重ね描きの文字（印刷範囲の題など）で字形が足りないときは、確かめのページが重ね描きを出す時にだけ日本語の書体を読む |
| 32 | `git diff "$START" HEAD -- core/crates/*/src web/src \| grep -nE 'halve\|…'` | 何も出さない |
| 33 | `the_print_area_answers_on_the_drawn_frame_and_not_on_the_edge_of_the_printed_part` | 通る。重ね描きの枠も同じ `print_frame` から作る |
| 34 | `the_print_shade_shows_in_every_stage_with_a_print_area_and_not_for_a_course_without_one` | 通る |
| 35 | `hovering_a_split_tag_lights_its_control_and_a_window_tag_over_a_control_lights_nothing`、`TheSplitTagLightsItsControlOnlyBecauseTheHitsAreFilledIn` | Rust は両方、画面の側は分割の札だけ（未検証） |
| 36 | 新しい spec の grep と JSON | 下の「完了条件 1 の出力」 |

### わざと壊した確かめ

壊した変更はコミットしていない。道具は `tmp/WC-2/breaks/run.py`・`break.py`・`break3.py`・`break4.py`、出力は同じフォルダ。

| 区切り | 壊し方 | 落ちたテスト |
|---|---|---|
| 1 | 札の大きさの `+ 8` を抜く | `a_tag_answers_on_its_low_edges_and_not_on_its_high_edges`・`a_tag_is_its_text_plus_eight_by_two_points_divided_by_the_points_per_millimetre`。正解を書き出したあとの比べ (a) でも、`canvas_tag_goldens.rs` の 4 本が落ちる（`tags-against-swift.out`） |
| 1 | 札のまとめを 2 から行う | `two_overlapping_tags_stack_instead_of_merging`。正解の札の場面は 4 つ重なる窓なので、比べ (a) では落ちない（2 から行っても同じまとめ方になる） |
| 1 | `NoticeTagPlacement` の右上と左上を入れ替える | `the_tag_goes_right_top_then_left_top_then_below`・`an_obstacle_that_only_touches_the_right_top_tag_leaves_it_there`、比べ (a) の `paper_notice_tags_with_swifts_text_sizes_land_where_swift_put_them` |
| 1 | `hover_target` で `reaches` を見ない | `leg_tools_also_pick_the_stages_controls_and_placing_tools_pick_nothing_of_other_stages` |
| 1 | `hover_target` を当たりを空にした入力で呼ぶ | `hovering_a_split_tag_lights_its_control_and_a_window_tag_over_a_control_lights_nothing` |
| 1 | 印刷範囲の当たりに `printed_area` を渡す | `the_print_area_answers_on_the_drawn_frame_and_not_on_the_edge_of_the_printed_part` |
| 1 | 紙の注意の札の障害物を選んだ窓の印だけにする | `a_notice_tag_steps_aside_from_the_dial_of_its_own_window_even_when_no_window_is_selected`。正解の場面の比べ (a) は落ちない（場面の窓は題の枠で右上を塞がれ、印が無くても同じ置き場になる。未検証に書いた） |
| 1 | 日本語を幅 0 で数えて続ける | `a_japanese_tag_without_the_japanese_font_fails_instead_of_counting_its_characters_as_nothing` |
| 1 | `map_window_marks` の今のコースの絞り込みを外す | 読み口の `the_map_shows_only_windows_of_the_top_bar_course_with_their_tags` ほかと、当たりの `windows_of_another_course_neither_show_tags_nor_answer_a_press` の両方 |
| 2 | multiply を normal にする | 重ね方の式（両方）、9 枚の `ocad-multiply` |
| 2 | 層の濃さを物ごとにかける | `ALayersOpacityAppliesOnceToTheWholeLayer`（両方）だけ。9 枚と `canvas-scenes` の比べは落ちない |
| 2 | 差し込みの帯を入れ替える | 9 枚の `ocad-insert` の 3 枚 |
| 2 | 濃さ 0 の層を描く | 重ね方の式（描いた層の数） |
| 2 | 換算で y を反転しない | 押した物の一致・dpr・分割の札（両方） |
| 2 | 換算に dpr を掛ける | WebKit の押した物の一致・縁の許し・分割の札 |
| 2 | 許しを 4 × dpr か 8 にする | 縁の許し・押した物の一致 |
| 2 | 本番の描き手の 1 mm あたりの画素に dpr を掛けない | WebKit の見える canvas の円の位置 |
| 2 | `swift-goldens.sh` の三つの穴を一つずつ戻す | それぞれ、穴を起こす手の確かめが落ちる（`tmp/WC-2/holes/breaks.out`） |
| 3 | `dimmedInWhite` から p を抜く | `TheWhiteFactorsFollowTheFormulaInsideOutsideAndOnTheEdge` |
| 3 | `onlyInWhite` を濃さ 0 でも描く | 同上 |
| 3 | 白を even-odd で塗る | `TheWhiteIsFilledByTheWindingRule` |
| 3 | 白が変わったとき下絵の三角形を作り直す | `ChangingTheWhiteNeverRebuildsTheUnderlayTriangles` ほか |
| 3 | `since` が違っても変わった範囲だけ描き直す | `AChangeMeasuredFromAnotherGenerationRedrawsTheWholeWhite` |
| 3 | OCAD の下絵に `adjusted` を当てない | `TheOcadUnderlayDisplayFollowsTheAdjustmentFormula` |
| 3 | Worker を捨てずに使い回す | `HiddenScenesAndOcadScenesAreBuiltInThrowawayWorkers` |
| 4 | 暗がりの穴を `frame` にする | `the_shade_leaves_the_printed_part_open_and_the_frame_goes_round_the_whole_print_area` |
| 4 | 暗がりを段階 4 のときだけ出す | `the_print_shade_shows_in_every_stage_with_a_print_area_and_not_for_a_course_without_one` |
| 4 | 重ね描きの y を裏返さない | `TheMapWindowTagIsDrawnOnTheTopSideOfItsFrameOnTheScreen`・`ThePaperViewPutsARightTopNoticeTagBesideTheTopRightOfItsWindow`・`TheOverlayCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio`（両方） |
| 4 | 重ね描きの y を二度裏返す | `TheMapWindowTagIsDrawnOnTheTopSideOfItsFrameOnTheScreen`・`ThePaperViewPutsARightTopNoticeTagBesideTheTopRightOfItsWindow`（両方） |

### 消した行と足した行

`git diff --diff-filter=M "$START" HEAD` で数えた。

| 数え口 | 数 | 中身 |
|---|---|---|
| src から消した行 | 5 | `omstr-edit/src/document_state/map_windows.rs` の `struct MapWindowMark`・欄 3 つ・`fn map_window_marks` の見え方を変える前の行 |
| src に足した行 | 16 | 上の 5 行を `pub(super)` にした行、`omstr-edit` の `pub mod canvas_marks;`、`omstr-export` の `pub mod` 6 行（`canvas_hits`・`canvas_overlay`・`canvas_tags`・`core_graphics_rect`・`notice_tag_placement`・`paper_notice_tags`）、`omstr-wasm` の `mod canvas;`・`mod canvas_scenes;` と `pub use` 2 行。`canvas_reading.rs`・`canvas_marks.rs` は新しいファイル。`Cargo.toml` の依存は `omstr-edit`・`omstr-export` の 2 行 |
| テストから消した行 | 19 | どれも `web/tests/support/textCheck.ts` を広げた所。1 mm の画素の数を固定の `MM_PER_PIXEL` から、字の表とともに渡す枠の細かさに替えた行で、WT-3 の呼び方では同じ値になる。WT-3 のテスト（`TextMatchesSwift…` ほか）は変えずに通る |
| web の既にあるファイルの変えた行 | 40 | `heavy/protocol.ts` に `underlayScene` の仕事の型を足した行と、`workers/heavyWorker.ts` にその中身を足した行。`heavyWorker.ts` の 2 行の `-` は import に名前を足した行。`vite.config.ts` は変えていない |
| `goldens-source.json` | — | `commit` は ddcd252、`reverts`・`skipped` は空のまま。OmstrAppTests の `targets` に `canvas-unmasked/`・`canvas-scenes/` のファイルを足しただけ |
| `swift-goldens.sh` | — | `png_tolerance` の 1 行、隠しファイルを比べない 1 行、知らない `--skip` で止まる 4 行、`--skip` したターゲットの記録を引き継ぐ 5 行と `targets` を合わせる 1 行 |

### 配信のビルドの大きさ

`scripts/build-deploy.sh` は 0 で終わり、`web/dist` に `canvas-check.html` は無い。始めの分は `git archive "$START" | tar -x -C tmp/WC-2/start-tree` で取り出した木で同じスクリプトを流した（道具は `OMSTR_TOOLS_DIR` で同じ物を使った）。

| 数え口 | 始め（618a6b0） | 終わり |
|---|---|---|
| `web/dist` の wasm と JS の合計 | 2,827,310 バイト | 4,379,502 バイト |
| うち `omstr_wasm_bg-*.wasm` | 1,748,427 バイト | 3,279,847 バイト |
| うち `heavyWorker-*.js` | 577,140 バイト | 587,991 バイト |

wasm が増えたのは、`omstr-wasm` が `omstr-edit`・`omstr-export`（文書の規則・層・重ね描き）を持つようになったため。本番の画面はまだ `CanvasSession` を使わない（W4a が組み込む）が、同じ wasm に入る。W4a で読み込みの時間を見て、要れば分ける（「次の段へ」）。

## Swift 版と Web 版の対応

| Swift | Web 版 |
|---|---|
| `TileCompositor` の重ね方（白い地、層ごとの tint、normal と multiply の pipeline） | `web/src/canvas/compositor.ts` の `CanvasCompositor.render` と `compositeTint`・`blendFactors` |
| `TileCompositor.swift` 236 行 `factor = tint.x * (1 - tint.y * w) * mix(1.0, w, tint.z)` | `compositor.ts` 68 行に同じ式。`none` は (opacity, 0, 0)、`dimmedInWhite` は (opacity, p, 0)、`onlyInWhite` は (opacity, 0, 1)（p ≤ 0 なら描かない） |
| 白の sampler（`.linear`） | 白のテクスチャを線形で読む |
| `CanvasOverlay.draw` | `omstr-export/src/canvas_overlay.rs` の `canvas_overlay`（列を返す）と `web/src/canvas/overlayPainter.ts` の `paintOverlay`（描くだけ） |
| `CanvasOverlay+Paper` の `drawPaper` | `canvas_overlay.rs` の `paper_overlay` |
| `NoticeTagPlacement` | `omstr-export/src/notice_tag_placement.rs` |
| `mapWindowTags`・`mapWindowTagHit`・`splitTags`・`splitTagHit`・`tagSize`・`overlappingClusters`・`stacked`・`numberList`・`awayFromNumber` | `omstr-export/src/canvas_tags.rs` |
| `selectedWindowMarks` の矩形・紙の注意の札 | `omstr-export/src/paper_notice_tags.rs` |
| `mapWindowMarks` | `omstr-edit/src/document_state/canvas_marks.rs` の `shown_map_windows`（`map_window_marks` を呼ぶだけ） |
| `hovered` | `omstr-edit` の `hover_target`、当たりを埋める `omstr-export/src/canvas_hits.rs` の `hover_target` |
| `LaterStageHits` を埋める所 | `canvas_hits.rs` の `later_stage_hits`・`canvas_press_input` |
| `MapCanvasView.mapPoint`・`localPoint`・`tolerance` | `web/src/canvas/coordinates.ts` の `mapPoint`・`screenPoint`・`pickTolerance` |
| `printAreaTitle` | `canvas_overlay.rs` の `print_area_title` |

重ね描きの描く物と Swift の関数（並び順も Swift と同じ）:

| Swift | 列の `kind` |
|---|---|
| `poolControls` | `pool-control`・`pool-label`・`pool-label-text` |
| `drawOtherBranches` | `other-branch-legs`（円を切り抜く）・`other-branch-circle`・`other-branch-title` |
| `drawHover` | `hover` |
| `drawnBends` | `bend` |
| `drawMaskEdits` | `mask-edit` |
| `drawSelectedCustomObject` | `custom-bounds`・`custom-vertex` |
| `drawPrintPreview` | `print-shade`・`print-frame`・`print-title` |
| `drawMapWindows`・`drawNumberBadge` | `window-outline-rim`・`window-outline`・`window-badge`・`window-number`・`window-tag` |
| `drawSplitTags` | `split-tag`・`split-tag-dot` |
| `drawMaskList` | `mask-outline-rim`・`mask-outline`・`mask-row` |
| `drawSelected` | `selected` |
| `drawInsertionAnchor` | `insertion-anchor` |
| `drawTrace`・`drawMovedGapEnds`・`drawTraceTarget`・`drawDots`・`drawTag` | `moved-gap`・`trace-target`・`trace-dot-rim`・`trace-dot`・`trace-tag` |
| `findingMarkers` | `finding` |
| `branchMarkers` | `branch-marker` |
| `pendingPoints` | `pending` |
| 地理参照・登録 | `georeference`・`georeference-pending`・`registration-source`・`registration-target` |
| `drawPaper` | `desk`・`paper`・`clearance`・`paper-outer-outline`・`paper-window-outline`・`paper-notice-tag` |

移さなかった関数と行き先は `docs/test-port/WC-2.md` の「移さなかった関数と行き先」。

## ux4 を外した所

`drawCuts`・`brokenSelection`・`CanvasOverlay+Cut.swift`・6f0919a の部分（`drawSectionEnds` となぞりの線の分け方）・`MapCanvasView` の ux4 の部分（切る引き方と差し込みの影）は移していない。`drawSelected` は c066669 の形で移した。PickableTests の 2 つ目は c066669 の形（`.gap` を含む）で書き写した。確かめの 1 の grep は何も出さない。

## 推奨案で決めたことと、採らなかった案

- 描き先と重ね方: 層ごとに 4 倍の MSAA の描き先に描き、係数をかけて重ねる。見える canvas は `antialias: false`・`premultipliedAlpha: true`（重ねる式が premultiplied で、縁のならしは層の描き先の MSAA で決めるため）。採らなかった案: 描き先を 4 回ずらして足す（縁がぼけて差が 4% 台に増えた）、MSAA を使わない（OCAD の絵で 6〜7%）。
- 白のテクスチャ: 白の面を Rust で winding の三角形にし、画面の大きさの一枚のテクスチャに描いて線形で読む。採らなかった案: 白を三角形にして層ごとに切り抜く（縁のならしが Swift と違う形になる）。
- 三角形の控え: 層の id と世代ごとに控え、中心と拡大率では作り直さない。
- wasm の口: `CanvasSession`（`DocumentState` と `CanvasCache` を持つ）に層・白・重ね描きの列・札・当たり・`hover` を足した。重ね描きの列は JSON で返す（小さく、描くたびに作る）。三角形は `Float32Array`。
- 重ね描きの列と描く先: Rust が形（地図の mm のパスか、地図の点からの CSS 画素のずれ）と色・線の幅・破線を返し、TypeScript は WebGL の canvas の上の 2D の canvas に描くだけ。y の裏返しは `overlayPainter.ts` の `overlayPoint` の一か所。採らなかった案: 重ね描きも WebGL で描く（細い線・破線・文字を作り直すことになる）。
- 札と重ね描きの文字の書体: 同梱の Arimo（太字は Arimo Bold、日本語は BIZ UDGothic）の字形の輪郭を塗る。Swift の 10・11 ポイントのシステムの書体を同じ大きさの Arimo にした。採らなかった案: CSS の書体で描く（札の箱と字の幅がずれる）。
- 色: Swift の `NSColor.system*` は macOS のライトの見た目の sRGB の値にした（teal 89,173,196・blue 0,122,255 ほか。`canvas_overlay.rs` の定数）。
- 文書の id: `CanvasSession` の本番の作り方（`new CanvasSession(project)`）は、id の 16 バイトを `crypto.getRandomValues` から作る（`js-sys` で呼ぶ。新しい依存は無い）。1, 2, 3… と数える作り方は `CanvasSession.with_counting_ids` と Rust の `counting_ids` として残し、確かめのページ（結果を決めたい所）とテストだけが使う。`ReopeningASavedDocumentNeverReusesTheIdsOfWhatWasAddedBefore`（web/tests/canvas-session.spec.ts）が、乱数の作り方で開き、コントロールを足して保存し、開き直してもう一つ足しても id が重ならないことを確かめる。本番の口を数える作り方に戻すと、開き直したあとの id が前の物と重なって 1 つ上書きされ、両方の browser で落ちる（`tmp/WC-2/breaks/fix-ids-counting.log`）。採らなかった案: id の作り方を JS から渡す（呼ぶ側が毎回選ぶことになり、本番で数える作り方を選び違える）。
- 確かめのページの重ね描きで字形が足りないときは、日本語の書体を読んでから作り直す。
- 正解の場面と JSON: 9 枚は `GoldenCanvasUnmaskedTests` を広げ、残りは `GoldenCanvasScenesTests`。札の JSON は文と矩形と、文の大きさ（+8・+2 を足す前の値）を書いた。比べ (a) で差し込んだのはこの素の値。地図の窓の札は、まとめる前の一つずつの札の文を Swift が書いていないので、その文だけ同梱の書体で測った。
- テストの補助: 確かめのページ（`web/canvas-check.html`）は配信のビルドに入れない。`tests/support/canvasScenes.ts` が場面を開き、許容は `canvasTolerances.ts`。
- 段の流れの写しは `tmp/WC-2/screens/<browser>-1-open.png` 〜 `-5-paper.png`。白のある場面（`white-corridor-50-image`）でコントロールを一つ置き、白を濃くして足す編集を置き、窓の札の場面で札を押し、紙の見方に替える流れにした。採らなかった案: コースの無い文書から白を付ける（区間の無いコースでは足す編集だけでは白が出ない）。

## 持ち主の確認

開き方: リポジトリの根で `pnpm --dir web dev` を流し、Chrome か Safari で `http://localhost:5173/canvas-check.html` を開く。確かめのページは場面を開く口（`window.omstrCanvasCheck.open`）を持つだけなので、開発者ツールのコンソールで `fixtures/` の場面を開く（手順は `web/tests/canvas-overlay.spec.ts` の `TheStageFlowOpensPlacesWhitensPressesATagAndShowsThePaper` と同じ）。実地図は `OMSTR_MAPS_DIR` を渡して開発サーバーを起こす。本番の画面への組み込みは W4a なので、実地図で動かして滑らかさを見るのは W4a の画面でも行う。

- 滑らかさ（計画の WC の確認点）: Chrome と Safari で、実地図にコースと白を重ねて中心と拡大率を動かしたとき、引っかからないか。Playwright で測った描く時間は「未検証」（測っていない）。
- 重ね描きの見た目: 選んだ物の光り・他の分岐・印刷範囲の暗がり・窓の札・分割の札・紙の見方が、Swift 版と並べて同じに見えるか（色・太さ・破線・文字の大きさ）。札の文字は Swift のシステムの書体でなく Arimo なので、字の形と幅が少し違う。写しは `tmp/WC-2/screens/`。
- Retina の画面（Safari）で、コースの線と番号がにじまないか。

## 計画への追記

- X を ddcd252 にし、移す正を「c066669 ＋ 入れたコミット（0badc35 の `CanvasOverlay+MaskList`、951ce90 の `drawPrintPreview` の 5 行）の WC-2 の部分」にした。
- 許容の追記（WC-2）: 9 枚の基準 PNG の比べだけ、差の大きい画素の上限を 3% から 3.5% にした（`canvasTolerances.ts` の `PIXEL_THRESHOLD_AGAINST_SWIFT_TILES_SHRUNK_FROM_4_TO_3_PIXELS_PER_MM`）。色の差 16、縁の無い所 0.1%、8 画素の塊 0.5% は変えない。理由: Swift の 3 画素/mm の絵は 4 画素/mm のタイルを線形で縮めた物で、Web 版は直接描くので細い線の縁の濃さが違う（0.5 mm の黒線で Swift 43・Web 版 63）。差は全部が縁にあり、縁の無い所と塊の差は 9 枚とも 0。測った最大は 3.11%（`ocad-insert-overview-RA`、WebKit）。採らなかった案: OCAD の層だけ 4 画素/mm で描いて縮める（Web 版でタイルを作って合わせることになる）。測った割合:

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
- 許容の追記（WC-2）: `canvas-scenes` の比べ（31 場面）だけ、差の大きい画素の上限を 4% にした（司令塔の答え。`PIXEL_THRESHOLD_FOR_SCENES_AGAINST_SWIFT_TILES_SHRUNK_FROM_4_TO_3_PIXELS_PER_MM`）。3% を超えた場面: `white-corridor-100-image` 3.02%・3.04%、`drawn-whole-below-map-up` 3.78%・3.80%、`drawn-white-above-map-up` 3.01%・3.04%、`drawn-whole-above-true-north` 3.60%・3.62%、`special-objects` 3.00% 未満・3.00%（Chromium・WebKit）。理由は 9 枚と同じ。
- 札の幅の割合の上限（WC-2）: 同梱の書体で測った札の文の幅と Swift の幅の差は、Swift の幅の 15% 以内（`canvasTolerances.ts` の `TAG_WIDTH_SHARE_LIMIT`。Rust のテストもこのファイルを読む）。測った差:

  | 文 | 同梱の書体 | Swift | 差 |
  |---|---|---|---|
  | 練習・窓 1〜4 | 70.29 | 69.75 | +0.8% |
  | 練習・窓 1・3・4 | 87.41 | 90.08 | −3.0% |
  | 練習・窓 2・0°・記号に合わせる | 162.69 | 157.76 | +3.1% |
  | ここから分割範囲 2 | 97.17 | 91.29 | +6.4% |
  | ここから分割範囲 3 | 97.17 | 91.58 | +6.1% |
- 外した項目（WC-2）: 6 件。一覧は `web/tests/fixtures/canvas-exclusions.json` だけにあり、比べのテストが今も合わないことを確かめ続ける。`drawn-whole-above-true-north` の縁の無い所（0.16%）と 8 画素の塊（0.84%）の 2 件（Swift は描いた北線が印刷範囲の上の端から約 2.3 mm で切れる）、8 画素/mm の 4 場面の番号「1」の 4 件（Arimo の「1」には下の横棒があり、Helvetica には無い）。
- Swift 版と違えた規則:
  - タイルを作らない（W1-2 と同じ）。層ごとに描き先に描いて重ねる。
  - 札と重ね描きの文字を同梱の書体（Arimo・BIZ UDGothic）で測って描く。Swift は 10・11 ポイントのシステムの書体。札の箱と当たりの箱を同じ書体から決めるため。
  - 重ね描きを WebGL の canvas の上の 2D の canvas に描く。Rust が列を返し、TypeScript は描くだけ。
  - 重ね描きの `NSColor.system*` は macOS のライトの見た目の値に固定した（ダークの見た目は持たない）。
- 引き取った物: W3d が W4d に回した札（`mapWindowTags`・`mapWindowTagHit`）と、W3c が W4 に回した `NoticeTagPlacement` をこの段で引き取った。`docs/test-port/W3d.md` の 229・231・232・235・236 行（MapWindowTests の 5）と 274 行（SplitUITests の 1）の引き取り先を W4d から WC-2 に替えてほしい（司令塔が書き換える）。
- 印刷範囲が紙と交わらないときの白（確かめの 18）: 紙は印刷範囲の中心に置かれるので、紙と交わらない印刷範囲は作れなかった。代わりに A3 に入らない大きい印刷範囲（`printed_area` が `frame` と違う形）で白を足す場面（`white-add-edit`）を撮り、Swift と合った（差の大きい画素 Chromium 1.14%・WebKit 1.08%）。WC-1 の「Swift 版と違えた規則」に足す行は無い。
- 上限までの余裕: `canvas-scenes` の `drawn-whole-below-map-up` は 3.80% で上限 4% まで約 0.2%、9 枚の `ocad-insert-overview-RA` は 3.11% で上限 3.5% まで約 0.4%。この比べは色の誤りに鈍い（コースの墨の G を +25/255 ずらしても、3.5% を超えるのは 9 枚中 1 枚）。
- 「ux4 と混ざって持ち込めなかった変更」の候補: 無し。

## 次の段へ

- W4a: 描き手（`web/src/canvas/`）を本番の画面に組み込む。マウスが動いたときに `hover_target` を呼んで重ね描きに渡す。状態の文と矢印の形、引く操作（引き終わりに必ず `press_up`）、拡大と移動、`canvasStatus`・`canvasCursor`、`marqueeDraft`・`printAreaDraft`・`maskShapeDraft`。保留にした PickableTests の 2。PrintPreviewTests の `hover` の行。重ね描きの列は `canvas_overlay` に見える範囲（地図の mm）を渡して作る。
- W4b・W4d: 取っ手と＋は重ね描きの列の後ろに足す（`canvas_overlay` の最後）。`hoverPlus`、取っ手の上の `hover`、地図の窓の取っ手と回す丸、印刷範囲の取っ手、題を選んだ枠、動いた隙間の印の位置（描く関数は `OverlayInputs::moved_gap_ends` で受ける）。
- W4c: 検査の印の位置（`OverlayInputs::finding_markers` で受ける）。
- W5a: 紙の札・定義表の枠・紙の絵・紙の影、CanvasWhitePictureTests の PDF の行。描いた北線が Swift の画面で印刷範囲の上の端から約 2.3 mm で切れる理由（`drawn-whole-above-true-north` の 2 項目として外している）。
- W4a: 本番の描く流れ（層の取り直し・白・見える範囲・日本語の書体の読み直し・WebGL の文脈の設定）は今 `web/src/canvasCheck/main.ts` にしか無く、見える canvas は `readPixels` で 2D に写している。`web/src/canvas/` に本番の流れを作り、見える WebGL の canvas に直接描く。
- W4a: wasm の `hits`・`hover`・`click` は Debug の文字列を返し、確かめ用の口（`hover_without_hits`・`add_white_rectangle`・`move_course_control`・`drop_north_line_symbols`・`with_counting_ids`）も公開している。構造のある戻り値の口と確かめ用の口を分ける。本番は `new CanvasSession(project)`（id を `crypto.getRandomValues` から作る）を使う。
- W4a: 確かめの 19 の点の組に「他の分岐」を押す点が無いので、W4a の流れで確かめる。
- W4d: 窓自身の印だけが右上を塞ぐ窓を場面に足して、紙の注意の札の置き場を Swift の正解と比べる。
- 閾値を差し替えられる形で `pixelJudge.ts` の判定を import できるようにする段で、`web/tests/support/canvasTolerances.ts` が写し直している `fails` の三つの条件をまとめる（今は `pixelJudge.ts` の振る舞いを変えない決まりのため直さない）。
- W4a: 配信の wasm が 1.7 MB から 3.3 MB に増えた（`omstr-edit`・`omstr-export` が入った）。最初の読み込みの時間を本番の画面で見る。
- 範囲の外で見つけたこと: 区間の無いコースに白を足す編集を置いても白は出ない（Swift と同じかは確かめていない）。

## 未検証

- 描く時間の計測（優先 B）。Playwright で測っていない。持ち主の確認で見る。埋めるには、確かめのページで `render` を繰り返して時間を測るテストを足す。
- 確かめの 35 の画面の側のうち、地図の窓の札がコントロールに重なった所で何も光らないこと（Rust の `hovering_a_split_tag_lights_its_control_and_a_window_tag_over_a_control_lights_nothing` では確かめた。重なる正解の場面が無い）。
- 札のまとめを 2 から行う壊し方と、紙の注意の札の障害物を選んだ窓の印だけにする壊し方は、Swift の正解の場面との比べ (a) では落ちない（手で作った場面の Rust のテストでは落ちる）。正解の場面がその違いを出さない形だったため。埋めるには、3 つ未満の札が重なる場面と、印だけが右上を塞ぐ窓を足して書き出し直す。
- 紙の注意の札の比べで、題の枠は Swift の記録した矩形を使った。Rust の題の枠（同梱の書体）で並べた置き場も Swift と同じだった（`paper_notice_tags_with_swifts_text_sizes_land_where_swift_put_them` の後半）が、題の枠そのものの値は比べていない（WT-2 の範囲）。
- 8 画素/mm の文字の比べで、番号を 1 画素・2 画素ずらした対照が WebKit の 3 場面（`custom-insert-8px` は 2 画素も）で落ちない。落ちることを求めているのは、文字を描かない対照と 3 画素ずらした対照だけ。
- 日本語の文字の所（`custom-insert-8px`）は記録だけで、合否を決めていない（確かめの 25）。
- 層の中の物ごとの multiply は、透明な描き先の上では色が残らない（CoreGraphics の multiply と違う）。今の画面の層の物は全部 normal なので、絵には出ない。
- 分岐のあるコースの「他の分岐」を押す点は、格子を押して探しても見つからなかった。押した物の一致には、分岐のあるコースの置いたコントロールで代えた。
- 重ね描きの見た目（色・太さ・文字）は Swift の窓の絵に入っていないので、位置だけを確かめた。見た目は持ち主の確認。
- 層の濃さを層の全体に一度だけかけること（確かめの 5）は、手で作った層のテストだけが受け持つ。正解の場面に濃さを下げた層で物が重なる所が無いので、絵の比べでは確かめていない。埋めるには、段階 1・3 で濃さを下げた層の物が重なる場面を足して書き出し直す。
- 知らない `--skip` の穴を戻した確かめを打ち切ったときに、使い捨てのコピー `tmp/swift/swift-goldens.NRLpwm`（2.9 MB）が残った。`rm -r` を使わない決まりなので消していない。
## テストの書き写し

`docs/test-port/WC-2.md`。18 メソッドのうち、書き写した 16、保留 2（PickableTests の 2。W4a）、不要 0、不要（ux4）0。WC-1 から引き取った行は 3 行とも受けた。

## コミット

| コミット | 件名 |
|---|---|
| a1c4501 | WC-2 part 1: canvas tags, notice placement, hits and hover in Rust |
| 52c67d2 | WC-2: canvas goldens written from ddcd252 |
| e81ec7e | WC-2: golden tests for the canvas and three holes of swift-goldens.sh |
| b519492 | WC-2: wasm canvas session for the WebGL canvas |
| 4895801 | WC-2: WebGL compositor, screen coordinates and the canvas check page |
| de8fd20 | WC-2: Playwright checks for the nine pictures, presses and blending |
| f55e4ad | WC-2: report and test-port list at checkpoint 2 |
| b229232 | WC-2: compare the nine pictures up to 3.5% of differing pixels |
| 135d21d | WC-2: white, hidden scenes in workers and the canvas-scenes comparisons |
| 13482e4 | WC-2: checkpoint 3 with the scene threshold and six exclusions |
| bd06dad | WC-2: overlay list in Rust and its 2D painter on the canvas check page |
| f7aa735 | WC-2: compare the canvas tags with the ones Swift recorded |
| 2d8111e | WC-2: report and test-port list |
| （このコミット） | WC-2: random ids for the canvas session and report fixes |

区切り 4 で変えたファイル:
- `core/crates/omstr-export/src/canvas_overlay.rs`（新しい）、`core/crates/omstr-export/src/lib.rs`（`pub mod` 1 行）
- `core/crates/omstr-export/tests/canvas_overlay.rs`・`canvas_tag_goldens.rs`（新しい）
- `core/crates/omstr-wasm/src/canvas.rs`（重ね描き・紙の注意の札・紙の見方の口）
- `web/src/canvas/overlayPainter.ts`（新しい）、`web/src/canvasCheck/main.ts`、`web/canvas-check.html`
- `web/tests/canvas-overlay.spec.ts`（新しい）、`web/tests/support/canvasScenes.ts`
- `docs/reports/WC-2.md`、`docs/test-port/WC-2.md`

段の全体で変えたファイルは `git diff --name-only 618a6b0 HEAD` のとおり（完了条件 7 の範囲の中）。
