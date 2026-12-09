# WC-2 のテストの書き写し

区切り 3 の時点の途中の一覧。振り分けの元は 18 メソッド（PickableTests 4・CanvasPickPageTests 1・NoticeTagPlacementTests 2・WhiteTileReuseTests 3・CanvasUnmaskedPictureTests 1・OmstrAppTests 1・MapWindowTests 5・SplitUITests 1）。区切り 4 で表を埋めて数を確定する。

| 振り分け | 数（区切り 3 の時点） |
|---|---|
| 書き写した | 7 |
| 区切り 4 で書き写す（重ね描きの物） | 11 |
| 合計 | 18 |

## 書き写した

| 組 | メソッド | Swift のファイル | Web 版のテスト名 | Web 版のファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|---|
| CanvasUnmaskedPictureTests | testUnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite | OmstrAppTests/CanvasUnmaskedPictureTests.swift | `UnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite` | web/tests/canvas-unmasked.spec.ts | ddcd252 で撮り直した 9 枚 | 文字の所は 8 画素/mm の絵で比べる（区切り 3） |
| WhiteTileReuseTests | testMovingTheWhiteRebuildsOnlyTheTilesAroundTheChangeAndMatchesAFreshPicture | OmstrAppTests/WhiteTileReuseTests.swift | `MovingTheWhiteRebuildsOnlyAroundTheChangeAndMatchesAFreshPicture` | web/tests/canvas-white.spec.ts | c066669 | タイルの数は、描き直した画素の数（全体の半分未満）で見る |
| WhiteTileReuseTests | testAChangeMeasuredFromAnotherGenerationRebuildsEveryTile | OmstrAppTests/WhiteTileReuseTests.swift | `AChangeMeasuredFromAnotherGenerationRedrawsTheWholeWhite` | web/tests/canvas-white.spec.ts | c066669 | 無し |
| WhiteTileReuseTests | testAChangedOpacityRebuildsEveryTile | OmstrAppTests/WhiteTileReuseTests.swift | `AChangedOpacityRedrawsTheWholeWhite` | web/tests/canvas-white.spec.ts | c066669 | タイルの数は、描き直した画素の数（画面の全部）で見る。新しく描いた絵との一致を足した（確かめの 14） |
| OmstrAppTests | testDrawsTheCourseInPurpleOnTheGPUCanvas | OmstrAppTests/OmstrAppTests.swift | `DrawsTheCourseInPurpleOnTheGpuCanvas` | web/tests/canvas-white.spec.ts | c066669 | 無し |
| NoticeTagPlacementTests | testTheTagGoesRightTopThenLeftTopThenBelow・testEachPlacementKeepsTheGapFromTheWindow | OmstrAppTests/NoticeTagPlacementTests.swift | `the_tag_goes_right_top_then_left_top_then_below`・`each_placement_keeps_the_gap_from_the_window` | core/crates/omstr-export/tests/notice_tag_placement.rs | c066669 | 無し |

## 区切り 2 で足した確かめのテスト

| 確かめ | テスト | ファイル |
|---|---|---|
| 2・19 | `APointOnTheScreenPressesWhatTheSameMapPointPressesInRust` | web/tests/canvas-pick.spec.ts |
| 20 | `TheControlIsPickedWithinFourPointsOfItsRimAt3PointsPerMm`・`…At12PointsPerMm` | web/tests/canvas-pick.spec.ts |
| 3 | `TheSameScreenPointPressesTheSameThingWhateverTheDevicePixelRatio`・`TheVisibleCanvasDrawsAtPointsPerMmTimesTheDevicePixelRatio` | web/tests/canvas-pick.spec.ts |
| 35 | `TheSplitTagLightsItsControlOnlyBecauseTheHitsAreFilledIn` | web/tests/canvas-pick.spec.ts |
| 4 | `NormalAndMultiplyMixPremultipliedSrgbColoursAsComputedByHand` | web/tests/canvas-compositor.spec.ts |
| 5 | `ALayersOpacityAppliesOnceToTheWholeLayer` | web/tests/canvas-compositor.spec.ts |
| 29 | `DrawingTheSameSceneTwiceGivesTheSamePixels` | web/tests/canvas-compositor.spec.ts |
| 11 | `TheInsertedPurpleSitsBetweenTheTwoBandsOfTheUnderlay` | web/tests/canvas-compositor.spec.ts |
| 9 | `a_number_with_overlapping_outlines_is_triangulated_by_the_winding_rule`・`every_number_glyph_is_triangulated_to_its_winding_area` | core/crates/omstr-wasm/tests/mark_mesh.rs |

## 区切り 3 で足した確かめのテスト

| 確かめ | テスト | ファイル |
|---|---|---|
| 6・8 | `TheWhiteFactorsFollowTheFormulaInsideOutsideAndOnTheEdge` | web/tests/canvas-white.spec.ts |
| 7 | `TheWhiteIsFilledByTheWindingRule`、`two_overlapping_white_edits_are_filled_by_the_winding_rule`・`the_white_of_a_window_course_with_curved_holes_is_triangulated_where_the_white_is` | web/tests/canvas-white.spec.ts、core/crates/omstr-wasm/tests/white_triangles.rs |
| 13 | `ChangingTheWhiteNeverRebuildsTheUnderlayTriangles`（CanvasWhitePictureTests の「白を変えても下絵を描き直さない」の流れ） | web/tests/canvas-white.spec.ts |
| 14 | WhiteTileReuseTests の三つ（上の表） | web/tests/canvas-white.spec.ts |
| 15 | `BendingAtStageThreeLightensTheWhiteUntilPressUp` | web/tests/canvas-white.spec.ts |
| 16 | `ChangingThePurpleSettingRebuildsTheLoadedUnderlay` | web/tests/canvas-white.spec.ts |
| 17 | `TheOcadUnderlayDisplayFollowsTheAdjustmentFormula` | web/tests/canvas-white.spec.ts |
| 30 | `HiddenScenesAndOcadScenesAreBuiltInThrowawayWorkers` | web/tests/canvas-white.spec.ts |
| 31 | `JapaneseFontsAreLoadedOnlyWhenTheLayersNeedThem` | web/tests/canvas-white.spec.ts |
| 12・24・28 | `CanvasScenesMatchSwiftOutsideTheText` | web/tests/canvas-scenes.spec.ts |
| 25 | `TheTextOfTheFinePicturesMatchesSwift` | web/tests/canvas-scenes.spec.ts |
