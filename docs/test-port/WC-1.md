# WC-1 のテストの書き写し

振り分けた元は 45 メソッド。ddcd252 の割り当ての 9 ファイル（ExportTests.swift は `CourseMapComposerTests` と `ClassLabelPlacementTests` の組だけ）の 42 に、上流が WC に回した 3 を足した。42 のうち 41 は c066669 にもあり、ddcd252 にだけある 1 は `CanvasCourseLayerTests.testTheCourseIsDrawnAtFullStrengthInEveryStage`（c1de1cd）。上流の 3 は `docs/test-port/W3d.md` の 175 行（MaskEditingUITests）、`docs/test-port/W3b.md` の 122 行（CustomObjectUITests）、`docs/test-port/W3a-2.md` の 46 行（OmstrAppTests）から引いた。

| 振り分け | 数 |
|---|---|
| 書き写した | 35 |
| 上流が書き写した | 2 |
| 保留 | 8 |
| 不要 | 0 |
| 合計 | 45 |

絵を見るメソッドは、絵を作る前のデータ（描く順の列、画面の層の中身と濃さと白の掛け方、白の面、記号を隠す計画）で確かめられる行を書き写した。画素を数える行は外し、PDF の絵は W5a、画面の絵は WC-2 に回した。外した行が確かめの中心のメソッドは「保留」にした。

期待の元は c066669 の期待に、そのメソッドの中身を変えた持ち込みのコミット（`tmp/WC-1/changed-methods.tsv`）を足した物。652292d（窓を直径で測る）の行は入れず、窓の大きさは c066669 の半径の形で書き写した。7d2b7da の行は `pageGeometry` から `fallbackArea` を外す所で、Rust では `Event::print_page(course)` の `printed_area` に当たる。4269adc の行はレッグの経路をコースを指して取る所で、紫から離れた点を選んで画素を見る行の中にしか無い。その行は外したので、期待には入っていない。

## 書き写した

| 組 | メソッド | Swift のファイル | Rust のテスト名 | Rust のファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|---|
| CanvasCourseLayerTests | testTheCourseIsDrawnAtFullStrengthInEveryStage | OmstrAppTests/CanvasCourseLayerTests.swift | `the_course_is_drawn_at_full_strength_in_every_stage` | core/crates/omstr-export/tests/canvas_scene.rs | c1de1cd | 無し |
| CanvasWhitePictureTests | testAForkedCourseShowsTheChosenVariationsWhiteAndItsOverviewShowsNone | OmstrAppTests/CanvasWhitePictureTests.swift | `a_forked_course_shows_the_chosen_variations_white_and_its_overview_shows_none` | core/crates/omstr-export/tests/picture_data.rs | c066669 | 画面の絵の画素を見る行（WC-2）。白の有無と面は白の値で確かめる |
| CanvasWhitePictureTests | testChangingTheWhiteNeverRedrawsTheUnderlayTiles | OmstrAppTests/CanvasWhitePictureTests.swift | `changing_the_white_never_redraws_the_underlay_tiles` | core/crates/omstr-export/tests/picture_data.rs | c066669 | タイルを描き直した数を数える行（WC-2）。下絵の層の世代と中身が変わらないことで確かめる |
| CanvasWhitePictureTests | testTheCanvasWhitensLikeThePDFInsideAndOutsideTheWhite | OmstrAppTests/CanvasWhitePictureTests.swift | `the_canvas_whitens_like_the_pdf_inside_and_outside_the_white` | core/crates/omstr-export/tests/picture_data.rs | c066669 | 画面と PDF の画素を比べる行（WC-2・W5a）。画面の白と PDF の側のマスクの白が同じ面で、白の中の濃さが同じことで確かめる |
| ClassLabelPlacementTests | testAFrameAcrossTheTopAndBottomPushesTheLabelAlongTheSideToBlankPaper | ExportTests/ExportTests.swift | `a_frame_across_the_top_and_bottom_pushes_the_label_along_the_side_to_blank_paper` | core/crates/omstr-export/tests/class_label.rs | c066669 | 無し |
| ClassLabelPlacementTests | testAnEmptyMapPutsTheLabelInTheTopLeftCornerInsideTheMargin | ExportTests/ExportTests.swift | `an_empty_map_puts_the_label_in_the_top_left_corner_inside_the_margin` | core/crates/omstr-export/tests/class_label.rs | c066669 | 無し |
| ClassLabelPlacementTests | testEveryEdgeSpotTouchesTheInnerMarginAndStaysInside | ExportTests/ExportTests.swift | `every_edge_spot_touches_the_inner_margin_and_stays_inside` | core/crates/omstr-export/tests/class_label.rs | c066669 | 無し |
| ClassLabelPlacementTests | testOnABlankPageTheLabelStaysInTheTopLeftCorner | ExportTests/ExportTests.swift | `on_a_blank_page_the_label_stays_in_the_top_left_corner` | core/crates/omstr-export/tests/class_label.rs | c066669 | 無し |
| ClassLabelPlacementTests | testTheInkGridSumsTheInkUnderARectangle | ExportTests/ExportTests.swift | `the_ink_grid_sums_the_ink_under_a_rectangle` | core/crates/omstr-export/tests/class_label.rs | c066669 | 無し |
| ClassLabelPlacementTests | testTheLabelMovesToTheCornerWithTheLeastCourseOverprint | ExportTests/ExportTests.swift | `the_label_moves_to_the_corner_with_the_least_course_overprint` | core/crates/omstr-export/tests/class_label.rs | c066669 | 無し |
| CourseMapComposerTests | testACourseWithoutClassesGetsNoLabel | ExportTests/ExportTests.swift | `a_course_without_classes_gets_no_label` | core/crates/omstr-export/tests/class_label.rs | c066669 | PDF を書いて文字を読む行（W5a）。札の文字列が無いことで確かめる |
| CourseMapComposerTests | testTheClassesOfTheCourseArePrintedOnItsPDF | ExportTests/ExportTests.swift | `the_classes_of_the_course_are_printed_on_its_pdf_text` | core/crates/omstr-export/tests/class_label.rs | c066669 | PDF を書いて文字を読む行（W5a）。札の文字列で確かめる |
| CustomObjectPictureTests | testEachTierSitsAtItsPlaceAmongTheUnderlayBandsAndThePurple | ExportTests/CustomObjectPictureTests.swift | `each_tier_sits_at_its_place_among_the_underlay_bands_and_the_purple` | core/crates/omstr-export/tests/picture_data.rs | c066669 ＋ 7d2b7da | PDF の画素で段の上下を見る行（W5a）。描く順の列の位置で確かめる |
| CustomObjectPictureTests | testJapaneseTextWithAMissingFontIsDrawnAsRealTextAndTheSubstitutionNamesTheDrawingFonts | ExportTests/CustomObjectPictureTests.swift | `japanese_text_with_a_missing_font_is_drawn_as_real_text_and_the_substitution_names_the_drawing_fonts` | core/crates/omstr-export/tests/custom_painting.rs | c066669 ＋ 7d2b7da | PDF の画素で墨を数える行（W5a）。字形の墨と置き換えの名前で確かめる |
| CustomObjectPictureTests | testOrderWithinATierFollowsTheColorPositionAndSizesArePrintMillimetres | ExportTests/CustomObjectPictureTests.swift | `order_within_a_tier_follows_the_color_position_and_sizes_are_print_millimetres` | core/crates/omstr-export/tests/custom_painting.rs | c066669 | 無し |
| CustomObjectPictureTests | testWithoutPurpleInsertionTheTiersStayInOrderAboveTheImage | ExportTests/CustomObjectPictureTests.swift | `without_purple_insertion_the_tiers_stay_in_order_above_the_image` | core/crates/omstr-export/tests/picture_data.rs | c066669 ＋ 7d2b7da | PDF の画素で画像の下絵が隠すかを見る行（W5a）。描く順の列の位置で確かめる |
| CustomObjectUITests | testCustomLayersReachTheCanvasAtTheirTierWithoutWhiteAndFollowTheCourse | OmstrAppTests/CustomObjectUITests.swift | `custom_layers_reach_the_canvas_at_their_tier_without_white_and_follow_the_course` | core/crates/omstr-export/tests/canvas_scene.rs | c066669 | 無し（`belowUnderlayNotice` の行は W3b が書き写した） |
| MaskEditingUITests | testNorthLineChoicesAndDrawnNorthLinesReachTheCanvasLayers | OmstrAppTests/MaskEditingUITests.swift | `north_line_choices_and_drawn_north_lines_reach_the_canvas_layers` | core/crates/omstr-export/tests/canvas_scene.rs | c066669 | 無し |
| MaskedPictureTests | testAtPartialOpacityTheLowerBandNorthLinesStayDarkUnderTheLowerPurple | ExportTests/MaskedPictureTests.swift | `at_partial_opacity_the_lower_band_north_lines_stay_dark_under_the_lower_purple` | core/crates/omstr-export/tests/picture_data.rs | c066669 ＋ 7d2b7da | PDF の画素の暗さを見る行（W5a。4269adc の行はこの中）。描く順の列と白の掛け方で確かめる |
| MaskedPictureTests | testForkedOverviewsStayUnmaskedAndVariationsAndTeamPagesAreMasked | ExportTests/MaskedPictureTests.swift | `forked_overviews_stay_unmasked_and_variations_and_team_pages_are_masked` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の画素を比べる行（W5a）。頁ごとのマスクの有無で確かめる |
| MaskedPictureTests | testPurpleStaysOnTopOfTheWhiteAndNorthLinesAreRedrawnOrDrawnOnIt | ExportTests/MaskedPictureTests.swift | `purple_stays_on_top_of_the_white_and_north_lines_are_redrawn_or_drawn_on_it` | core/crates/omstr-export/tests/picture_data.rs | c066669 ＋ 7d2b7da | PDF の画素の色を見る行（W5a。4269adc の行はこの中）。描く順の列の位置で確かめる |
| MaskedPictureTests | testWhiteHidesTheUnderlayAtFullAndPartialOpacityButKeepsTheVisibleAreaUnchanged | ExportTests/MaskedPictureTests.swift | `white_hides_the_underlay_at_full_and_partial_opacity_but_keeps_the_visible_area_unchanged` | core/crates/omstr-export/tests/picture_data.rs | c066669 ＋ 7d2b7da | PDF の画素を比べる行（W5a）。白の面と白の中の濃さで確かめる |
| NorthLineDetectorTests | testPicksTheEvenlySpacedLongLinesAndIgnoresShortOrUnevenOnes | ExportTests/NorthLineDetectorTests.swift | `picks_the_evenly_spaced_long_lines_and_ignores_short_or_uneven_ones` | core/crates/omstr-export/tests/north_line_detector.rs | c066669 | 無し |
| NorthLineDetectorTests | testTheSubjectMapGivesTheBlackAndBlueNorthLinesOnly | ExportTests/NorthLineDetectorTests.swift | `the_subject_map_gives_the_black_and_blue_north_lines_only` | core/crates/omstr-export/tests/north_line_detector.rs | c066669 | 無し（実地図を使うので `OMSTR_MAP` が無いと ignore） |
| SymbolHidingCanvasTests | testAnUnderlayWithoutNorthLinesStillGetsTheReducedMapLayer | OmstrAppTests/SymbolHidingCanvasTests.swift | `an_underlay_without_north_lines_still_gets_the_reduced_map_layer` | core/crates/omstr-export/tests/canvas_scene.rs | c066669 | 無し |
| SymbolHidingCanvasTests | testChangingTheHiddenSymbolsRedrawsTheUnderlayAndOnlyTheStagesThatHideUseThem | OmstrAppTests/SymbolHidingCanvasTests.swift | `changing_the_hidden_symbols_redraws_the_underlay_and_only_the_stages_that_hide_use_them` | core/crates/omstr-export/tests/canvas_scene.rs | c066669 | 無し |
| SymbolHidingCanvasTests | testHidingEveryNorthLineSymbolStillCountsAsAnUnderlayWithNorthLines | OmstrAppTests/SymbolHidingCanvasTests.swift | `hiding_every_north_line_symbol_still_counts_as_an_underlay_with_north_lines` | core/crates/omstr-export/tests/canvas_scene.rs | c066669 | 無し |
| SymbolHidingPictureTests | testAReducedMapAtHalfOpacityKeepsHalfTheInkOfTheWhiteList | ExportTests/SymbolHidingPictureTests.swift | `a_reduced_map_at_half_opacity_keeps_half_the_ink_of_the_white_list` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の墨の平均を見る行（W5a）。白の中の濃さと縮めた地図の符号で確かめる |
| SymbolHidingPictureTests | testAnImageUnderlayIsOnlyWhitenedWhenTheCourseShowsTheReducedMap | ExportTests/SymbolHidingPictureTests.swift | `an_image_underlay_is_only_whitened_when_the_course_shows_the_reduced_map` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の画素を見る行（W5a）。計画の白の掛け方で確かめる |
| SymbolHidingPictureTests | testAnUnderlayWithoutNorthLinesStillGetsTheReducedMapInTheWhite | ExportTests/SymbolHidingPictureTests.swift | `an_underlay_without_north_lines_still_gets_the_reduced_map_in_the_white` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の画素を見る行（W5a）。描く順の列に縮めた地図があることで確かめる |
| SymbolHidingPictureTests | testHiddenEverywhereLeavesNoInkInsideOrOutsideTheWhiteAndTheReducedMapDropsTheWhiteList | ExportTests/SymbolHidingPictureTests.swift | `hidden_everywhere_leaves_no_ink_inside_or_outside_the_white_and_the_reduced_map_drops_the_white_list` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の画素を数える行（W5a）。計画の符号の集合で確かめる |
| SymbolHidingPictureTests | testHidingEveryNorthLineSymbolStillCountsAsAnUnderlayWithNorthLines | ExportTests/SymbolHidingPictureTests.swift | `hiding_every_north_line_symbol_still_counts_as_an_underlay_with_north_lines` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の赤い画素を数える行（W5a）。描く磁北線が出ないことで確かめる |
| SymbolHidingPictureTests | testPaintingWhiteRedrawsOnlyTheNorthLinesThatAreNotHiddenEverywhere | ExportTests/SymbolHidingPictureTests.swift | `painting_white_redraws_only_the_north_lines_that_are_not_hidden_everywhere` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の画素を見る行（W5a）。描き直す磁北線の符号で確かめる |
| SymbolHidingPictureTests | testTheLabelBackgroundKeysItsMapsByTheHiddenSymbolsAndIgnoresTheirInk | ExportTests/SymbolHidingPictureTests.swift | `the_label_background_keys_its_maps_by_the_hidden_symbols_and_ignores_their_ink` | core/crates/omstr-export/tests/canvas_scene.rs | c066669 ＋ 7d2b7da | 札の位置を墨から決める行（W5a）。鍵の作り方で確かめる |
| SymbolHidingPictureTests | testTheOverviewHidesOnlyEverywhereWhileVariationsAndTeamPagesHideBoth | ExportTests/SymbolHidingPictureTests.swift | `the_overview_hides_only_everywhere_while_variations_and_team_pages_hide_both` | core/crates/omstr-export/tests/picture_data.rs | c066669 | PDF の画素を見る行（W5a）。頁ごとの計画で確かめる |

上流の 2（CustomObjectUITests・MaskEditingUITests）は c066669 にもあり、中身は ddcd252 と同じ。CustomObjectUITests.swift は c066669 と ddcd252 の間に差が無い。MaskEditingUITests.swift の差（652292d・0d6c284・aa482bc）は c066669 の 117 行までに収まり、このメソッドに当たらない。どちらも ux4 の行を含まないので、期待の元を c066669 とした。

## 上流が書き写した

| 組 | メソッド | Rust のテスト名 | ファイル | 書き写した段 |
|---|---|---|---|---|
| CourseMapComposerTests | testRasterUnderlaysAlwaysTakePurpleByMultiply | `raster_underlays_always_take_the_purple_by_multiplying` | core/crates/omstr-underlay/tests/files_and_order.rs | WU |
| CourseMapComposerTests | testDimmedRasterUnderlayIsLighter | Playwright | web/tests/underlay-check.spec.ts | WU |

## 保留

| 組 | メソッド | 理由 | 引き取る段 |
|---|---|---|---|
| CourseMapComposerTests | testAPDFWithOnePageIsWrittenForACourse | PDF を書く関数が要る | W5a |
| CourseMapComposerTests | testMultipliedPurpleVanishesOnBlackAndShowsOnWhite | 掛け合わせの色を PDF の画素で見るのが中心 | W5a |
| CourseMapComposerTests | testThePDFLabelAvoidsAnInkedBandOfTheUnderlay | 下絵の墨から札の位置を決める所（`PrintedPage` と `LabelBackground` の墨の格子）が要る。鍵だけはこの段で移した | W5a |
| MaskedPictureTests | testThePartlyWhitenedEdgeIsNeverLighterThanBothOfItsSides | 白の縁の画素の明るさを見るのが中心 | W5a |
| OmstrAppTests | testDrawsTheCourseInPurpleOnTheGPUCanvas | 画面に描いた絵の色を見る | WC-2 |
| WhiteTileReuseTests | testAChangeMeasuredFromAnotherGenerationRebuildsEveryTile | 白のタイルを使い回す描き手が要る | WC-2 |
| WhiteTileReuseTests | testAChangedOpacityRebuildsEveryTile | 同上 | WC-2 |
| WhiteTileReuseTests | testMovingTheWhiteRebuildsOnlyTheTilesAroundTheChangeAndMatchesAFreshPicture | 同上。白の変わった範囲（`fill_difference_bounds`）はこの段の控えで確かめた | WC-2 |

## 不要

無い。

## 不要（ux4）

無い。ux4 のコミットが消したか名前を変えたメソッドも、ux4 が足したメソッドも、割り当ての 9 ファイルと上流の 3 には無い（`comm -3` で c066669 と ddcd252 の一覧の差を出し、ddcd252 にだけある 1 は c1de1cd の物だった）。

## 確かめたほかのテストファイル

上流の一覧で WC を引き取り先にした行（`grep -nE '\bWC(-[12])?\b' docs/test-port/*.md`）:

| 一覧の行 | 中身 | 扱い |
|---|---|---|
| W0b.md 66 | WhiteTileReuseTests の白の変わった範囲 | 割り当ての中。保留（WC-2）。範囲の求め方は `the_white_generation_moves_only_when_the_white_changes_and_measures_the_change_at_the_same_strength` で確かめた |
| W0b.md 79 | CanvasWhitePictureTests の白の面の演算 | 割り当ての中。書き写した |
| W1-2.md 43・44 | NorthLineDetectorTests の 2 | 割り当ての中。書き写した |
| W2a-1.md 200 | `CanvasPictures`（テストの部品） | メソッドは無い。画面の基準 PNG の入力は WC-2 が使う |
| W2b-1.md・W2b-2.md の「W3a・WC で c066669 の期待で書き写す」の 5 行ずつ | `legPath` を使うファイル（CourseEditorTests・LegReplacementTests・LegTraceUITests・OmstrAppTests・SidebarPageTests） | この段の割り当てには無い。期待の元の決まりは書き写した 4269adc の行に当てた |
| W3a-2.md 46 | testDrawsTheCourseInPurpleOnTheGPUCanvas | 45 に入れた。保留（WC-2） |
| W3a-2.md 83 | StageThreeBendUITests の 80〜94 行 | メソッドは W3a-2 が書き写した。白を薄くする所は `bending_a_leg_in_stage_three_lightens_the_white_until_the_release` ほか（下の表） |
| W3b.md 122 | testCustomLayersReachTheCanvasAtTheirTierWithoutWhiteAndFollowTheCourse | 45 に入れた。書き写した |
| W3b.md 266 | `movedGapEnds` を描く | 描く物は WC-2（印の位置は W4b） |
| W3b.md 267 | `customPainting` | 移した（`canvas_scene::custom_painting`） |
| W3d.md 175 | testNorthLineChoicesAndDrawnNorthLinesReachTheCanvasLayers | 45 に入れた。書き写した |
| W3d.md 226〜228 | SymbolHidingCanvasTests の 3 | 割り当ての中。書き写した |
| W3d.md 404 | `selectedMaskOutline`・`maskRowPoints`・`CanvasOverlay+MaskList` | 求め方を移した（`omstr-edit` の `canvas_reading.rs`）。描くのは WC-2 |

ほかに、この段が移す振る舞いを使う ddcd252 のテストファイル（ゴールプロンプトの名指しと `grep -lE` が出した物）。数は 45 とは別。

| ファイル | メソッドの数 | 扱い |
|---|---|---|
| OmstrAppTests/CanvasUnmaskedPictureTests.swift | 1 | 画面の基準 PNG と比べる。WC-2 |
| OmstrAppTests/StageThreeBendUITests.swift | 10 | W3a-2 が書き写した。80〜94 行の白を薄くする所は `bending_a_leg_in_stage_three_lightens_the_white_until_the_release`・`bending_a_leg_outside_stage_three_or_dragging_without_a_bend_keeps_the_white`（omstr-edit/tests/document_canvas_reading.rs）と `bending_a_leg_in_stage_three_caps_the_white_at_half_and_only_a_new_white_moves_its_generation`（canvas_scene.rs）。区間の輪郭は `the_selected_section_outline_holds_its_shape_while_a_leg_is_dragged` |
| OmstrAppTests/CustomObjectUITests.swift | 3 | 1 は 45 に入れた。ほかの 2 は W3b が振り分けた（W3b・W4） |
| OmstrAppTests/MaskEditingUITests.swift | 6 | 1 は 45 に入れた。ほかの 5 は W3d が振り分けた（W3d・W4d）。行の印は `the_chosen_rows_mark_their_controls_only_in_stage_three` |
| OmstrAppTests/MapSymbolsPanelTests.swift | 16 | W3d が W4d に振り分けた。画面の層の世代を見る 1 本（testCheckingASymbol…）の層の所は `changing_the_hidden_symbols_redraws_the_underlay_and_only_the_stages_that_hide_use_them` で確かめた |
| OmstrAppTests/NorthLineOmissionUITests.swift | 8 | W3d が W3d・W4・W5b に振り分けた |
| ExportTests/BeforeHidingPictureTests.swift | 1 | PDF の基準の絵と比べる。W5a |
| ExportTests/WholeWindowSheetPictureTests.swift | 1 | シートの PDF の絵と比べる。W5a |
| ExportTests/NorthLineOmissionExportTests.swift | 9 | W5a・W5b（W2b-2 の一覧）。描く磁北線を出さない規則は `DrawnNorthLineRules`（W2c）で、`DrawnNorthLinePainting::make` はそれを呼ぶ |
| ExportTests/OcadExportTests.swift | 8 | W5b |
| ExportTests/OcadCourseSheetTests.swift | 11 | W5b |
| ExportTests/OcadFontsTests.swift | 4 | WT-2 が書き写した。札の書体の名前の定数だけ `class_label::CLASS_LABEL_FONT_NAME` を使う形にした（`tests/ocad_fonts.rs` の 1 行） |
| ExportTests/OcadPrintedOverlayTests.swift | 5 | W5b |
| ExportTests/OcadNorthLinesTests.swift | 4 | W5b |
| ExportTests/OcadComparison.swift | 0 | テストの部品。W5b |
| ExportTests/SubjectCustomObjectTests.swift | 1 | 実データの PDF。W5b（W2b-2 の一覧） |
| OmstrAppTests/PrintPreviewTests.swift | 4 | W5a・W4 |
| OmstrAppTests/OmstrAppTests.swift | — | 1 を 45 に入れた。ほかは W3a-2 が振り分けた |
| ExportTests/ExportTests.swift の PageGeometryTests | 4 | W5a（割り当ての外） |

## Swift に無い確かめ

| テスト | ファイル | 中身 |
|---|---|---|
| `a_dash_starts_over_at_the_head_of_each_subpath` ほか 6 | core/crates/omstr-export/tests/marks.rs | 破線・閉じた破線・miter の限り・切り抜き・winding・紫の色 |
| `inserted_purple_splits_the_map_with_the_image_below_and_the_upper_purple_over_the_frame` ほか 3 | core/crates/omstr-export/tests/composer.rs | 差し込み・掛け合わせ・白のある差し込みの描く順を手で書いた列と比べる |
| `a_positive_angle_turns_the_lines_clockwise_from_map_up` ほか 3 | core/crates/omstr-export/tests/drawn_north_lines.rs | 磁北線の向き・方位・平行線の始めと終わり・切り抜き |
| `a_swatch_colour_rounds_each_component_to_a_byte_with_halves_away_from_zero` ほか 6 | core/crates/omstr-export/tests/loaded_underlay.rs | 見本の色・記号の一覧の欄・磁北線の選び方・色の表の分け方・白の掛け方 |
| `edge_spots_run_along_the_top_then_down_the_left_then_down_the_right_then_along_the_bottom` ほか 9 | core/crates/omstr-export/tests/class_label.rs | 辺の点の並び・stride の作り方・等しいときの選び・墨の格子の切り詰め・リレーのクラス・正準等価・札の書体 |
| `pieces_sort_by_tier_then_position_then_colour_table_place_then_original_order` ほか 9 | core/crates/omstr-export/tests/custom_painting.rs | 欠片の並びの鍵・外接矩形・当たり・文字の行・置き換えを記録しない書体・改行の分け方 |
| `the_detector_keeps_the_nine_defaults_of_the_swift_version`・`of_two_equally_heavy_directions_the_dominant_one_is_the_first` | core/crates/omstr-export/tests/north_line_detector.rs | 検出の既定の値と、等しいときの選び |
| `the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white` ほか 12 | core/crates/omstr-export/tests/canvas_scene.rs | 層の並び・段階ごとの濃さ・白の世代と変わった範囲・総覧・層の世代・磁北線の選び方・隠した場面の控え・鍵の正準等価・紙と交わらないとき・白と `lightensWhite` |
| `the_course_items_and_their_ink_match_the_swift_layout_and_core_graphics` ほか 7 | core/crates/omstr-export/tests/course_paint_golden.rs | ddcd252 から書き出した正解（`fixtures/course-paint/`）との比べ |
| `bending_a_leg_in_stage_three_lightens_the_white_until_the_release` ほか 3 | core/crates/omstr-edit/tests/document_canvas_reading.rs | `lightensWhite`・区間の輪郭・行の印 |

## 移さなかった関数と行き先

| Swift の関数 | 行き先 | 理由 |
|---|---|---|
| `CoursePDF.write`・`PrintedPage`・`PDFRaster` | W5a | PDF を書いて画像にする |
| `LabelBackground` の墨の格子（`InkGrid` を下絵の墨から作る所） | W5a | 鍵だけをこの段で移した |
| `TileCompositor` の描き手（タイルを描いて合わせる所、`drawMasked` の合成） | WC-2 | この段は層の値と白の掛け方の値までを作る |
| `WhiteTileReuse`（白のタイルの使い回し） | WC-2 | 画面の描き手 |
| `hiddenScene` の `Task.detached` | WC-2 | Rust は作る頼みを返し、作る関数（`build_hidden_scene`）を Worker から呼ぶ |
| `CanvasOverlay+MaskList`（行の印と区間の輪郭を描く） | WC-2 | 求め方（`selectedMaskOutline`・`maskRowPoints`）はこの段で移した |
| `movedGapEnds` を描く所 | WC-2 | 位置は W4b |
