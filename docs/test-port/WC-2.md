# WC-2 のテストの書き写し

区切り 2 の時点の途中の一覧。振り分けの元は 18 メソッド（PickableTests 4・CanvasPickPageTests 1・NoticeTagPlacementTests 2・WhiteTileReuseTests 3・CanvasUnmaskedPictureTests 1・OmstrAppTests 1・MapWindowTests 5・SplitUITests 1）。区切り 3 で表を埋めて数を確定する。

| 振り分け | 数（区切り 2 の時点） |
|---|---|
| 書き写した | 3 |
| 区切り 3 で書き写す | 15 |
| 合計 | 18 |

## 書き写した

| 組 | メソッド | Swift のファイル | Web 版のテスト名 | Web 版のファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|---|
| CanvasUnmaskedPictureTests | testUnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite | OmstrAppTests/CanvasUnmaskedPictureTests.swift | `UnmaskedCanvasPicturesMatchThoseRecordedBeforeTheWhite` | web/tests/canvas-unmasked.spec.ts | ddcd252 で撮り直した 9 枚 | 文字の所は 8 画素/mm の絵で比べる（区切り 3） |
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
