# WC-2 のテストの書き写し

数えた元は `tmp/WC-2/methods-target.tsv` の 18 メソッド（PickableTests 4・CanvasPickPageTests 1・NoticeTagPlacementTests 2・WhiteTileReuseTests 3・CanvasUnmaskedPictureTests 1・OmstrAppTests 1・MapWindowTests 5・SplitUITests 1）。c066669 と ddcd252 で名前は同じ。

| 振り分け | 数 |
|---|---|
| 書き写した | 16 |
| 保留 | 2 |
| 不要 | 0 |
| 合計 | 18 |

## 書き写した

| 組 | メソッド | Swift のファイル | テスト名 | ファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|---|
| PickableTests | testHighlightsWhatTheSelectToolCanPickAndSaysWhatAClickDoes | OmstrAppTests/PickableTests.swift | `highlights_what_the_select_tool_can_pick_and_says_what_a_click_does` | core/crates/omstr-export/tests/canvas_hits.rs | c066669 | 状態の文（`canvasStatus`）と矢印の形（`canvasCursor`）の行は W4a。画面の点で光らせる物は `APointOnTheScreenPressesWhatTheSameMapPointPressesInRust`（web/tests/canvas-pick.spec.ts）で確かめた |
| PickableTests | testLegToolsAlsoPickTheStagesControlsAndPlacingToolsPickNothingOfOtherStages | OmstrAppTests/PickableTests.swift | `leg_tools_also_pick_the_stages_controls_and_placing_tools_pick_nothing_of_other_stages` | core/crates/omstr-export/tests/canvas_hits.rs | c066669（`.gap` を含む形） | 状態の文と矢印の形の行は W4a |
| CanvasPickPageTests | testPickingAWindowOnTheMapInStageFourOpensTheSheetPageAndStageTwoKeepsItsPage | OmstrAppTests/CanvasPickPageTests.swift | `picking_a_window_on_the_map_in_stage_four_opens_the_sheet_page_and_stage_two_keeps_its_page` | core/crates/omstr-edit/tests/document_canvas_pick_page.rs | c066669 | 無し。画面の点で札を押す所は `TheStageFlowOpensPlacesWhitensPressesATagAndShowsThePaper`（web/tests/canvas-overlay.spec.ts）と `APointOnTheScreenPressesWhatTheSameMapPointPressesInRust` |
| NoticeTagPlacementTests | testTheTagGoesRightTopThenLeftTopThenBelow | OmstrAppTests/NoticeTagPlacementTests.swift | `the_tag_goes_right_top_then_left_top_then_below` | core/crates/omstr-export/tests/notice_tag_placement.rs | c066669 | 無し |
| NoticeTagPlacementTests | testEachPlacementKeepsTheGapFromTheWindow | OmstrAppTests/NoticeTagPlacementTests.swift | `each_placement_keeps_the_gap_from_the_window` | core/crates/omstr-export/tests/notice_tag_placement.rs | c066669 | 無し |
| WhiteTileReuseTests | testMovingTheWhiteRebuildsOnlyTheTilesAroundTheChangeAndMatchesAFreshPicture | OmstrAppTests/WhiteTileReuseTests.swift | `MovingTheWhiteRebuildsOnlyAroundTheChangeAndMatchesAFreshPicture` | web/tests/canvas-white.spec.ts | c066669 | タイルの数は、描き直した画素の数（全体の半分未満）で見る |
| WhiteTileReuseTests | testAChangeMeasuredFromAnotherGenerationRebuildsEveryTile | OmstrAppTests/WhiteTileReuseTests.swift | `AChangeMeasuredFromAnotherGenerationRedrawsTheWholeWhite` | web/tests/canvas-white.spec.ts | c066669 | タイルの数は、白の全体を描き直したことで見る |
| WhiteTileReuseTests | testAChangedOpacityRebuildsEveryTile | OmstrAppTests/WhiteTileReuseTests.swift | `AChangedOpacityRedrawsTheWholeWhite` | web/tests/canvas-white.spec.ts | c066669 | タイルの数は、描き直した画素の数（画面の全部）で見る。新しく描いた絵との一致を足した（確かめの 14） |
| CanvasUnmaskedPictureTests | testUnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite | OmstrAppTests/CanvasUnmaskedPictureTests.swift | `UnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite` | web/tests/canvas-unmasked.spec.ts | ddcd252 で撮り直した 9 枚 | 文字の所は 8 画素/mm の絵で比べる（`TheTextOfTheFinePicturesMatchesSwift`） |
| OmstrAppTests | testDrawsTheCourseInPurpleOnTheGPUCanvas | OmstrAppTests/OmstrAppTests.swift | `DrawsTheCourseInPurpleOnTheGpuCanvas` | web/tests/canvas-white.spec.ts | c066669 | 無し |
| MapWindowTests | testTheMapShowsOnlyWindowsOfTheTopBarCourseWithTheirTags | OmstrAppTests/MapWindowTests.swift | `the_map_shows_only_windows_of_the_top_bar_course_with_their_tags` | core/crates/omstr-export/tests/canvas_tags.rs | c066669 | 無し |
| MapWindowTests | testWindowMarksAnswerOnlyTheSelectTool | OmstrAppTests/MapWindowTests.swift | `window_marks_answer_only_the_select_tool` | core/crates/omstr-export/tests/canvas_tags.rs | c066669 | 無し |
| MapWindowTests | testTheWindowTagWinsOverACourseControlUnderIt | OmstrAppTests/MapWindowTests.swift | `the_window_tag_wins_over_a_course_control_under_it` | core/crates/omstr-export/tests/canvas_tags.rs | c066669 | 札の矩形を写す行は、同じ札の矩形が二度とも同じことに替えた（Swift の矩形は macOS の書体の幅） |
| MapWindowTests | testThreeOverlappingTagsOfOneSheetBecomeOneAndTheSelectedTagStandsApart | OmstrAppTests/MapWindowTests.swift | `three_overlapping_tags_of_one_sheet_become_one_and_the_selected_tag_stands_apart` | core/crates/omstr-export/tests/canvas_tags.rs | c066669 | 無し（まとめ方と並びは c066669 の字句のまま） |
| MapWindowTests | testTwoOverlappingTagsStackInsteadOfMerging | OmstrAppTests/MapWindowTests.swift | `two_overlapping_tags_stack_instead_of_merging` | core/crates/omstr-export/tests/canvas_tags.rs | c066669 | 無し |
| SplitUITests | testTheCanvasTagMergesSplitsAtOnePlaceAndOpensTheCardOfTheYoungestRange | OmstrAppTests/SplitUITests.swift | `the_canvas_tag_merges_splits_at_one_place_and_opens_the_card_of_the_youngest_range` | core/crates/omstr-export/tests/canvas_tags.rs | c066669 | 無し |

## 保留

| 組 | メソッド | 理由 | 引き取る段 |
|---|---|---|---|
| PickableTests | testTheCurveToolTracesFromAControlAndOpensItsCardOnAClick | 引く操作と状態の文が中心。なぞりの規則は W3b が移した | W4a |
| PickableTests | testControlsOnTheForkBranchesBelongToTheCourseAndTheShownOnesCanBeMoved | 引く操作と状態の文が中心。他の分岐のコントロールが光る行は `APointOnTheScreenPressesWhatTheSameMapPointPressesInRust` の「分岐のあるコースの置いたコントロール」で確かめた | W4a |

## 不要

無し。

## 不要（ux4）

無し。c066669 と ddcd252 の割り当てたメソッドの名前が同じで、ux4 が足したメソッドも消したメソッドも無い（`LC_ALL=C comm -3 tmp/WC-2/methods-c066669.tsv tmp/WC-2/methods-ddcd252.tsv` が空）。

## WC-1 から引き取った行

`tmp/WC-2/white-rows.txt` の 3 行。

| CanvasWhitePictureTests のメソッド | 行 | テスト名 | ファイル | 引き取る段 |
|---|---|---|---|---|
| testTheCanvasWhitensLikeThePDFInsideAndOutsideTheWhite | 画面の画素の行 | `CanvasScenesMatchSwiftOutsideTheText`（白の場面 `white-corridor-*`・`white-window-*`）・`TheWhiteFactorsFollowTheFormulaInsideOutsideAndOnTheEdge` | web/tests/canvas-scenes.spec.ts・web/tests/canvas-white.spec.ts | PDF と比べる部分は W5a |
| testAForkedCourseShowsTheChosenVariationsWhiteAndItsOverviewShowsNone | 画面の画素の行 | `CanvasScenesMatchSwiftOutsideTheText`（`white-variation-RA`） | web/tests/canvas-scenes.spec.ts | 無し |
| testChangingTheWhiteNeverRedrawsTheUnderlayTiles | タイルを数える行 | `ChangingTheWhiteNeverRebuildsTheUnderlayTriangles` | web/tests/canvas-white.spec.ts | 無し |

## 確かめたほかのテストファイル

上流の一覧で WC か WC-2 を引き取り先にした行（`grep -nE '\bWC(-2)?\b' docs/test-port/*.md` の WC-1・WC-2 の外の行）:

| 一覧の行 | 中身 | 扱い |
|---|---|---|
| W0b.md 66 | WhiteTileReuseTests の白の変わった範囲 | 割り当ての中。書き写した（上の表） |
| W0b.md 79 | CanvasWhitePictureTests の白の面の演算 | WC-1 が書き写した。画面の画素は上の「WC-1 から引き取った行」 |
| W1-2.md 3・43・44 | NorthLineDetectorTests の 2 | WC-1 が書き写した |
| W2a-1.md 200 | `CanvasPictures`（テストの部品） | メソッドは無い。画面の基準 PNG の書き出し（`GoldenCanvasUnmaskedTests`・`GoldenCanvasScenesTests`）が使った |
| W2b-1.md・W2b-2.md の「W3a・WC で c066669 の期待で書き写す」の 5 行ずつ | `legPath` を使うファイル | この段の割り当てには無い。この段が書き写した PickableTests も c066669 の期待で書いた |
| W3a-2.md 46 | testDrawsTheCourseInPurpleOnTheGPUCanvas | 割り当ての中。書き写した |
| W3b.md 122 | testCustomLayersReachTheCanvasAtTheirTierWithoutWhiteAndFollowTheCourse | WC-1 が書き写した |
| W3b.md 149・266 | `movedGapEnds` を描く | 描く関数を移した（`canvas_overlay` の `moved-gap`。位置は引数で受け、求めるのは W4b） |
| W3b.md 267 | `customPainting` | WC-1 が移した。選んだカスタムの枠と頂点を描く（`custom-bounds`・`custom-vertex`） |
| W3d.md 175・226〜228 | MaskEditingUITests の 1、SymbolHidingCanvasTests の 3 | WC-1 が書き写した |
| W3d.md 404 | `CanvasOverlay+MaskList` | 描く関数を移した（`mask-outline`・`mask-row`）。行の印の半径は `the_rings_of_the_chosen_mask_rows_are_seven_points_outside_the_circle` |

ほかに、この段が移す振る舞いを使う c066669 のテストファイル（`grep -lE 'canvas\.overlay|CanvasOverlay|TileCompositor|NoticeTagPlacement|mapWindowTags|splitTags|splitTagHit|mapWindowTagHit|hovered|\.hover\b|pickTolerancePoints|CanvasPictures\.capture'` が出した 11 のうち、割り当ての外の物）。数は 18 とは別。

| ファイル | メソッドの数 | 扱い |
|---|---|---|
| ForkEditingUITests.swift | 7 | 重ね描きを読むのは testTheSidebarShowsTheForkPanelsForAForkedCourseAndTheyDraw の 1（他の分岐を描く所）。他の分岐の題の箱の位置は `the_other_branch_title_sits_three_points_right_of_its_circle_and_three_tenths_of_a_radius_up`。パネルと残りの 6 は W2b・W4a |
| LegHandleUITests.swift | 4 | 取っ手に `hover` が当たる行は W4b（取っ手を描くのは W4b）。ほかは W3a・W4b |
| LegTraceUITests.swift | 24 | `hover` を使うのは testHoveringAControlWithTheCurveToolSaysWhatADragDoes（状態の文。W4a）。＋は W4b、なぞりの点の描き方は `trace_dots_are_five_points_apart_and_carry_the_rest_round_a_corner`。testMovedGapsStayMarkedUntilTheLegIsSelectedAgain は W3b が書き写した |
| PrintPreviewTests.swift | 4 | testTheOverviewIsReadOnly の `hover` の行（全体図では光らない、分岐を選ぶと光る）は W4a（マウスの動きで `hover_target` を呼ぶ時）。紙の札と PDF は W5a |
| MapWindowTests.swift | 9 | 5 は割り当ての中。testPressingTheWindowLineOpensTheSheetAndSelectsTheWindowOnTheMap・testTheCentreOfASelectedManualWindowWinsOverTheCourseAndMovesWhatTheWindowShows・testDraggingTheEdgeOfASelectedManualWindowOnTheMapResizesIt・testTheRightClickMenuOnPaperDeletesTurnsNorthUpAndSwitchesSizing は W3d が振り分けた（W3d・W4d） |
| SplitUITests.swift | 15 | 1 は割り当ての中。残りの 14 は W3c が振り分けた |
| CanvasWhitePictureTests.swift | 3 | WC-1 が書き写し、画面の画素の行を上の「WC-1 から引き取った行」で受けた |

## Swift に無い確かめ

| 確かめ | テスト | ファイル |
|---|---|---|
| 2・19 | `APointOnTheScreenPressesWhatTheSameMapPointPressesInRust` | web/tests/canvas-pick.spec.ts |
| 2（重ね描きの画面の座標） | `TheMapWindowTagIsDrawnOnTheTopSideOfItsFrameOnTheScreen`・`ThePaperViewPutsARightTopNoticeTagBesideTheTopRightOfItsWindow` | web/tests/canvas-overlay.spec.ts |
| 3 | `TheSameScreenPointPressesTheSameThingWhateverTheDevicePixelRatio`・`TheVisibleCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio`・`TheOverlayCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio` | web/tests/canvas-pick.spec.ts・web/tests/canvas-overlay.spec.ts |
| 4 | `NormalAndMultiplyMixPremultipliedSrgbColoursAsComputedByHand` | web/tests/canvas-compositor.spec.ts |
| 5 | `ALayersOpacityAppliesOnceToTheWholeLayer` | web/tests/canvas-compositor.spec.ts |
| 6・8 | `TheWhiteFactorsFollowTheFormulaInsideOutsideAndOnTheEdge` | web/tests/canvas-white.spec.ts |
| 7 | `TheWhiteIsFilledByTheWindingRule`、`two_overlapping_white_edits_are_filled_by_the_winding_rule`・`the_white_of_a_window_course_with_curved_holes_is_triangulated_where_the_white_is` | web/tests/canvas-white.spec.ts、core/crates/omstr-wasm/tests/white_triangles.rs |
| 9 | `a_number_with_overlapping_outlines_is_triangulated_by_the_winding_rule`・`every_number_glyph_is_triangulated_to_its_winding_area` | core/crates/omstr-wasm/tests/mark_mesh.rs |
| 11 | `TheInsertedPurpleSitsBetweenTheTwoBandsOfTheUnderlay` | web/tests/canvas-compositor.spec.ts |
| 12・24・28 | `CanvasScenesMatchSwiftOutsideTheText` | web/tests/canvas-scenes.spec.ts |
| 13 | `ChangingTheWhiteNeverRebuildsTheUnderlayTriangles` | web/tests/canvas-white.spec.ts |
| 15 | `BendingAtStageThreeLightensTheWhiteUntilPressUp` | web/tests/canvas-white.spec.ts |
| 16 | `ChangingThePurpleSettingRebuildsTheLoadedUnderlay` | web/tests/canvas-white.spec.ts |
| 17 | `TheOcadUnderlayDisplayFollowsTheAdjustmentFormula` | web/tests/canvas-white.spec.ts |
| 20 | `TheControlIsPickedWithinFourPointsOfItsRimAt3PointsPerMm`・`…At12PointsPerMm`、`a_press_reaches_a_control_within_four_points_of_its_circle_at_any_zoom` | web/tests/canvas-pick.spec.ts、core/crates/omstr-export/tests/canvas_hits.rs |
| 21 | `a_tag_answers_on_its_low_edges_and_not_on_its_high_edges`・`rectangles_that_only_share_an_edge_neither_merge_nor_stack`・`a_tag_is_its_text_plus_eight_by_two_points_divided_by_the_points_per_millimetre` | core/crates/omstr-export/tests/canvas_tags.rs |
| 21（札の比べ (a)・(b)） | `map_window_tags_with_swifts_text_sizes_for_the_shown_texts_match_swift`・`map_window_tags_measured_with_the_bundled_fonts_keep_swifts_texts_within_the_width_share`・`split_tags_with_swifts_text_sizes_match_swift_and_the_bundled_fonts_stay_within_the_width_share`・`paper_notice_tags_with_swifts_text_sizes_land_where_swift_put_them` | core/crates/omstr-export/tests/canvas_tag_goldens.rs |
| 22 | `windows_of_another_course_neither_show_tags_nor_answer_a_press`・`only_the_selected_window_of_the_open_sheet_stands_apart_and_closing_the_sheet_merges_it_back` | core/crates/omstr-export/tests/canvas_tags.rs |
| 23 | `the_other_branch_title_sits_three_points_right_of_its_circle_and_three_tenths_of_a_radius_up`・`the_shade_leaves_the_printed_part_open_and_the_frame_goes_round_the_whole_print_area`・`the_rings_of_the_chosen_mask_rows_are_seven_points_outside_the_circle`・`trace_dots_are_five_points_apart_and_carry_the_rest_round_a_corner`・`a_split_tag_points_away_from_the_number_and_lacking_one_down_to_the_right` | core/crates/omstr-export/tests/canvas_overlay.rs・canvas_tags.rs |
| 25 | `TheTextOfTheFinePicturesMatchesSwift` | web/tests/canvas-scenes.spec.ts |
| 29 | `DrawingTheSameSceneTwiceGivesTheSamePixels` | web/tests/canvas-compositor.spec.ts |
| 30 | `HiddenScenesAndOcadScenesAreBuiltInThrowawayWorkers` | web/tests/canvas-white.spec.ts |
| 31 | `JapaneseFontsAreLoadedOnlyWhenTheLayersNeedThem` | web/tests/canvas-white.spec.ts |
| 33 | `the_print_area_answers_on_the_drawn_frame_and_not_on_the_edge_of_the_printed_part` | core/crates/omstr-export/tests/canvas_hits.rs |
| 34 | `the_print_shade_shows_in_every_stage_with_a_print_area_and_not_for_a_course_without_one` | core/crates/omstr-export/tests/canvas_overlay.rs |
| 35 | `hovering_a_split_tag_lights_its_control_and_a_window_tag_over_a_control_lights_nothing`、`TheSplitTagLightsItsControlOnlyBecauseTheHitsAreFilledIn` | core/crates/omstr-export/tests/canvas_hits.rs、web/tests/canvas-pick.spec.ts |
| 文書の id | `ReopeningASavedDocumentNeverReusesTheIdsOfWhatWasAddedBefore` | web/tests/canvas-session.spec.ts |
| 段の流れ | `TheStageFlowOpensPlacesWhitensPressesATagAndShowsThePaper`（写しは `tmp/WC-2/screens/<browser>-<n>-*.png`） | web/tests/canvas-overlay.spec.ts |

## 移さなかった関数と行き先

| Swift の関数 | 行き先 | 理由 |
|---|---|---|
| `drawLegPlus`・`drawHandles`・`hoverPlus`・`drawHover` の `.handle` | W4b | 取っ手と＋ |
| `drawManualWindowHandles`・`drawSelectedWindowHandles`・`drawPrintAreaHandles` | W4d | 取っ手と回す丸 |
| `drawRepresentativeLabel`・`drawDescriptionTableOutline`・`printedPage` の `drawOverMap`・`paperImage`・紙の影 | W5a | 紙の札・定義表・紙の絵 |
| `marqueeDraft`・`printAreaDraft`・`maskShapeDraft`・`canvasStatus`・`canvasCursor`・`EdgeScroll` | W4a | 引く操作と画面 |
| `selectsTitle` の題の枠 | W4d | 題を選ぶ操作 |
| `findingMarkers` の位置 | W4c | 描く関数だけ移した |
| `movedGapEnds` の位置 | W4b | 描く関数だけ移した |
| `drawCuts`・`brokenSelection`・`CanvasOverlay+Cut`・`drawSectionEnds`（6f0919a） | 移さない | ux4 |
