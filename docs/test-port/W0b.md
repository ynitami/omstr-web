# W0b のテストの書き写し

割り当てた GeometryTests の五つのファイル（36 メソッド）を `core/crates/omstr-path/tests/` に書き写した。許容は Swift 版の値のまま。保留と不要は無い。

## 書き写した（Rust のテスト名）

| Swift のファイル | Swift のメソッド | Rust のテスト名 | Rust のファイル | 書き写し方 |
|---|---|---|---|---|
| RegionCorrectnessTests | tangentCirclesKeepBothDiscs | `tangent_circles_keep_both_discs` | `tests/region_correctness.rs` | CoreGraphics で塗った面積の代わりに、走査線で数えた面積（1 単位あたり 40 行の走査線で、x は交点を解析で求める）を使う。許容の 1% はそのまま。RegionCorrectness の 16 件すべて同じ |
| RegionCorrectnessTests | ringOfTangentCirclesLeavesTheMiddleUncovered | `ring_of_tangent_circles_leaves_the_middle_uncovered` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | ringOfSlightlyOverlappingCirclesEnclosesOneHole | `ring_of_slightly_overlapping_circles_encloses_one_hole` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | nearlyOverlappingCirclesMergeIntoOne | `nearly_overlapping_circles_merge_into_one` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | coincidentCirclesCountOnce | `coincident_circles_count_once` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | nearlyTangentCirclesStaySeparate | `nearly_tangent_circles_stay_separate` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | selfIntersectingLegEnclosesTheLoop | `self_intersecting_leg_encloses_the_loop` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | crossingZigzagLegEnclosesTheTriangle | `crossing_zigzag_leg_encloses_the_triangle` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | doglegReturningOnItselfIsOneCapsule | `dogleg_returning_on_itself_is_one_capsule` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | acuteDoglegLeavesNoSliver | `acute_dogleg_leaves_no_sliver` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | curvedLegKeepsItsWidthAlongTheBezier | `curved_leg_keeps_its_width_along_the_bezier` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | legsThroughTheSamePointFormOneCross | `legs_through_the_same_point_form_one_cross` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | legsThroughAControlCircleUnionWithTheWindow | `legs_through_a_control_circle_union_with_the_window` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | maskHasOneHolePerSeparateWindow | `mask_has_one_hole_per_separate_window` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | maskKeepsTheIslandInsideALoopedLeg | `mask_keeps_the_island_inside_a_looped_leg` | `tests/region_correctness.rs` |  |
| RegionCorrectnessTests | pairwiseUnionAgreesWithSingleNormalisation | `pairwise_union_agrees_with_single_normalisation` | `tests/region_correctness.rs` |  |
| SegmentedPathTests | testStraightLengthIsTheDistanceBetweenEnds | `straight_length_is_the_distance_between_ends` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testBezierLengthMatchesTheArcItApproximates | `bezier_length_matches_the_arc_it_approximates` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testTrimmingKeepsTheRequestedArcLengthOnACurve | `trimming_keeps_the_requested_arc_length_on_a_curve` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testLeavingAndEnteringCirclesAtTheEndsOfAStraightLeg | `leaving_and_entering_circles_at_the_ends_of_a_straight_leg` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testLeavingACircleAlongACurve | `leaving_a_circle_along_a_curve` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testInsideRangesGiveTheChordThroughACircle | `inside_ranges_give_the_chord_through_a_circle` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testRemovingGapsSplitsTheLeg | `removing_gaps_splits_the_leg` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testIntersectionsBetweenCrossingLegs | `intersections_between_crossing_legs` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testCGPathRoundTrip | `path_round_trip` | `tests/segmented_path.rs` | CGPath の代わりに `Path` との往復で確かめる |
| SegmentedPathTests | testOverlappingCirclesCutEachOtherSymmetrically | `overlapping_circles_cut_each_other_symmetrically` | `tests/segmented_path.rs` |  |
| SegmentedPathTests | testVisibleArcsWrapAroundZero | `visible_arcs_wrap_around_zero` | `tests/segmented_path.rs` |  |
| FillDifferenceTests | testTheSamePathHasNoDifference | `the_same_path_has_no_difference` | `tests/fill_difference.rs` |  |
| FillDifferenceTests | testMovingOneHoleBoundsOnlyThatHoleBeforeAndAfter | `moving_one_hole_bounds_only_that_hole_before_and_after` | `tests/fill_difference.rs` | 保留にしてよいとされたメソッド。選んだ部品で通るので書き写した |
| FillDifferenceTests | testAnOpenSubpathIsComparedWithTheLineThatClosesItsFill | `an_open_subpath_is_compared_with_the_line_that_closes_its_fill` | `tests/fill_difference.rs` |  |
| FillDifferenceTests | testEveryPointOutsideTheBoundsIsFilledAlikeAfterRandomMoves | `every_point_outside_the_bounds_is_filled_alike_after_random_moves` | `tests/fill_difference.rs` | Swift の乱数の代わりに、種を固定した SplitMix64 で同じ性質を確かめる |
| RegistrationTests | testTwoPointsRecoverRotationScaleAndShift | `two_points_recover_rotation_scale_and_shift` | `tests/registration.rs` |  |
| RegistrationTests | testMorePointsAverageTheErrorAndReportResiduals | `more_points_average_the_error_and_report_residuals` | `tests/registration.rs` |  |
| RegistrationTests | testOnePointOrCoincidentPointsAreNotEnough | `one_point_or_coincident_points_are_not_enough` | `tests/registration.rs` |  |
| LoopAreaTests | testTheAreaOfCurvedAndStraightLoopsMatchesTheirShapes | `the_area_of_curved_and_straight_loops_matches_their_shapes` | `tests/loop_area.rs` |  |
| LoopAreaTests | testOnlyClosedLoopsSmallerThanTheLimitAreDropped | `only_closed_loops_smaller_than_the_limit_are_dropped` | `tests/loop_area.rs` |  |

テストの補助（`tests/support/`）には、Swift 版のテストの補助 `RegionMeasure`（輪郭の面積・成分・穴）と `DistanceFieldOracle`（距離の場で求めた正しい面積）を書き写した。

## 保留（理由と引き取る段）

無い。保留にしてよいとされた testMovingOneHoleBoundsOnlyThatHoleBeforeAndAfter も、選んだ部品（clipper2-rust）で変わらない輪郭が同じ点列で出るので、書き写して通した。

## 不要（理由）

無い。

## ほかのターゲットにある Geometry の振る舞いのメソッド

GeometryTests の外で `import Geometry` するテストのファイルのうち、Geometry の型か演算を直に呼ぶメソッドの一覧。この段では書き写さず、それぞれのファイルを割り当てた段が書き写す。

| 引き取る段 | Swift のファイル | メソッド | 使う Geometry の振る舞い |
|---|---|---|---|
| W2b | CourseModelTests/CourseLayoutTests.swift | testAutoNumberAvoidsTheOutgoingLeg | SegmentedPath（レッグの長さと点） |
| W2b | CourseModelTests/CourseLayoutTests.swift | testAMarkedSpanBetweenBendsIsDashedAndTheRestIsACourseLine | SegmentedPath（曲げ点の間を切り出す） |
| W3b | CourseEditorTests/LegReplacementTests.swift | testOtherCoursesOnTheSameLegFollowAndAreCountedButTheReverseLegDoesNot | SegmentedPath（レッグの形の比較） |
| W3a〜d のうち EventEditing を受け持つ段 | CourseEditorTests/CourseEditorTests.swift | EventEditingTests.testSpecialSymbolsCanBeLimitedToCoursesAndMoved | SegmentedPath（記号の位置） |
| WC | OmstrAppTests/WhiteTileReuseTests.swift | testMovingTheWhiteRebuildsOnlyTheTilesAroundTheChangeAndMatchesAFreshPicture | 対称差（白の変わった範囲） |

テストのメソッドの本体ではなく補助の関数や型で Geometry を呼ぶファイルと、ほかのモジュールを通して Geometry の結果に頼るファイルは次の通り。メソッドの単位では振り分けていない。

| 引き取る段 | Swift のファイル | 頼る振る舞い |
|---|---|---|
| W2b | CourseModelTests/CorridorEdgeShapeTests.swift | 補助で Region の和と円を呼ぶ。コリドーの輪郭化 |
| W2b | CourseModelTests/MaskCaseGenerator.swift（補助） | レッグを SegmentedPath で持つ。マスクの面の演算 |
| W3d | CourseEditorTests/MaskCaseGenerator.swift（補助） | 上と同じ内容の写し。MaskEditingTests が使う |
| W3b | CourseEditorTests/LegCourseFixture.swift（補助） | SegmentedPath に二つのレッグの離れ方を測る拡張を足す。LegReplacementTests・LegPlusTests・TraceTargetTests・PickOrderTests が使う |
| W3b | CourseEditorTests/LegHandleTests.swift・LegTraceTests.swift | レッグの曲線と長さ |
| W5a・W5b（ExportTests の振り分けで決まる） | ExportTests/SubjectMaskTests.swift | 補助で Region の円を呼ぶ。マスクの面の演算 |
| W5a・W5b（ExportTests の振り分けで決まる） | ExportTests/MaskedPictureTests.swift | マスクの面の演算と線の切り取り |
| WC | OmstrAppTests/CanvasWhitePictureTests.swift | 白の面の演算 |

`import Geometry` はあるが Geometry に頼らないファイル: FindingSummaryTests、SplitRangeSheetTests、WhiteAndSpecialPagesTests、EscapeEntryTests。
