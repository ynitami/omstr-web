# W3b テストの書き写し

数えた元は、c066669 の割り当て 13 ファイルの 70 メソッドと、5c0f792 の `CourseLegOwnershipTests` の 6 メソッドの計 76（`tmp/W3b/methods-target.tsv`）。振り分けは、書き写した 70、上流が書き写した 6、保留 0 で、合わせて 76。ddcd252 にだけある ux4 の 3 は「不要（ux4）」に分けて、76 には数えない。

Rust のテストはどれも `core/crates/omstr-edit/tests/` にある。「期待の元」が「c066669 ＋ 4269adc」の物は、呼び方（コースを渡す）だけを 4269adc に合わせ、期待の値は c066669 のまま。ux4 のコミット（64e3e00・813bbde・6f0919a ほか）が変えた所は c066669 の期待のまま。`CourseLegOwnershipTests` は 5c0f792 が ux4 の上で書いたので、ux4 の関数の行を c066669 の同じ働きの関数に置き換えた（「外した行と引き取る段」の列）。

## 書き写した

| Swift のファイル | メソッド | Rust のテスト | Rust のファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|
| ControlCodeEditingTests.swift | testACodeIsTrimmedAndSharedByEveryCourseThatUsesTheControl | a_code_is_trimmed_and_shared_by_every_course_that_uses_the_control | control_code_editing.rs | c066669 | — |
| ControlCodeEditingTests.swift | testANewCodeSurvivesSavingAndReopening | a_new_code_survives_saving_and_reopening | control_code_editing.rs | c066669 | — |
| ControlCodeEditingTests.swift | testAnEmptyCodeOrOneUsedByAnotherControlIsRefusedWithAReason | an_empty_code_or_one_used_by_another_control_is_refused_with_a_reason | control_code_editing.rs | c066669 | — |
| ControlListTests.swift | testARepeatedControlGetsTheNumberOfEachVisit | a_repeated_control_gets_the_number_of_each_visit | control_list.rs | c066669 | — |
| ControlListTests.swift | testRowsGiveTheOrderCodeLegLengthAndDescriptionColumns | rows_give_the_order_code_leg_length_and_description_columns | control_list.rs | c066669 | — |
| ControlListTests.swift | testTheStartRowCarriesTheStartDistanceTheFinishRowTheFinishInstructionAndControlsTheirInstructionAfter | the_start_row_carries_the_start_distance_the_finish_row_the_finish_instruction_and_controls_their_instruction_after | control_list.rs | c066669 | — |
| CourseLegOwnershipTests.swift | testACourseThatStopsUsingAPairGetsItsShapeBackWhenItUsesThePairAgain | a_course_that_stops_using_a_pair_gets_its_shape_back_when_it_uses_the_pair_again | course_leg_ownership.rs | 5c0f792 | setUp の `cutLeg(span: 20...24)` は c066669 の `addGap(at: 22, length: 4)` に置き換えた |
| CourseLegOwnershipTests.swift | testAPairUsedForTheFirstTimeInACourseStartsStraight | a_pair_used_for_the_first_time_in_a_course_starts_straight | course_leg_ownership.rs | 5c0f792 | setUp の `cutLeg(span: 20...24)` は c066669 の `addGap(at: 22, length: 4)` に置き換えた |
| CourseLegOwnershipTests.swift | testDeletingAControlForgetsTheShapesOfItsPairsInEveryCourse | deleting_a_control_forgets_the_shapes_of_its_pairs_in_every_course | course_leg_ownership.rs | 5c0f792 | setUp の `cutLeg(span: 20...24)` は c066669 の `addGap(at: 22, length: 4)` に置き換えた |
| CourseLegOwnershipTests.swift | testDeletingACourseTakesItsShapesWithIt | deleting_a_course_takes_its_shapes_with_it | course_leg_ownership.rs | 5c0f792 | setUp の `cutLeg(span: 20...24)` は c066669 の `addGap(at: 22, length: 4)` に置き換えた |
| CourseLegOwnershipTests.swift | testEveryLegEditInOneCourseLeavesTheOtherCourseAlone | every_leg_edit_in_one_course_leaves_the_other_course_alone | course_leg_ownership.rs | 5c0f792 | setUp と "cut" の `cutLeg(span:)` は c066669 の `addGap(at:length:)`（中心 22・長さ 4、中心 62・長さ 4）に置き換えた。"remove a gap"（`removeLegGap`）は c066669 に同じ働きの関数が無いので外した（ux4。引き取る段なし） |
| CourseLegOwnershipTests.swift | testTwoCoursesSharingAForkKeepTheirOwnLegsInsideItButShareTheCircleGaps | two_courses_sharing_a_fork_keep_their_own_legs_inside_it_but_share_the_circle_gaps | course_leg_ownership.rs | 5c0f792 | `setCircleGaps` は c066669 に無いので、分岐の枝の `CourseControl.circle_gaps` を直に書いて前提を作った。`circleGaps(of:in:)` はコースの木の `CourseControl` から読む |
| CustomEditingTests.swift | testColorsAndSymbolsInUseCannotBeRemoved | colors_and_symbols_in_use_cannot_be_removed | custom_editing.rs | c066669 | — |
| CustomEditingTests.swift | testColorsKeepContiguousPositionsWithinTheirTierWhenMovedOrRemoved | colors_keep_contiguous_positions_within_their_tier_when_moved_or_removed | custom_editing.rs | c066669 | — |
| CustomEditingTests.swift | testSymbolsAndObjectsAreCheckedAgainstTheirKind | symbols_and_objects_are_checked_against_their_kind | custom_editing.rs | c066669 | — |
| DescriptionCellTests.swift | testAControlDescriptionGivesTheSixColumnsInOrder | a_control_description_gives_the_six_columns_in_order | description_cell.rs | c066669 | — |
| DescriptionCellTests.swift | testASymbolOfTheColumnIsDrawnAndNamedWithItsNumberInTheHelpAndLabel | a_symbol_of_the_column_is_drawn_and_named_with_its_number_in_the_help_and_label | description_cell.rs | c066669 | — |
| DescriptionCellTests.swift | testAValueThatIsNotASymbolOfTheColumnStaysText | a_value_that_is_not_a_symbol_of_the_column_stays_text | description_cell.rs | c066669 | — |
| DescriptionCellTests.swift | testAnEmptyColumnSaysSo | an_empty_column_says_so | description_cell.rs | c066669 | — |
| DescriptionCellTests.swift | testAnInstructionAddsItsLength | an_instruction_adds_its_length | description_cell.rs | c066669 | — |
| DescriptionEditingTests.swift | testADescriptionIsSharedByEveryCourseThatVisitsTheControl | a_description_is_shared_by_every_course_that_visits_the_control | description_editing.rs | c066669 | — |
| DescriptionEditingTests.swift | testCourseRowsAreKeptOnTheCourseControlAndOnTheCourse | course_rows_are_kept_on_the_course_control_and_on_the_course | description_editing.rs | c066669 | — |
| DescriptionEditingTests.swift | testThePlacementNeedsAPositiveCellSize | the_placement_needs_a_positive_cell_size | description_editing.rs | c066669 | — |
| DescriptionLinesTests.swift | testASizeSymbolInColumnFIsStoredAsASymbol | a_size_symbol_in_column_f_is_stored_as_a_symbol | description_lines.rs | c066669 | — |
| DescriptionLinesTests.swift | testASizeThatSpellsAnotherColumnsSymbolIdIsStoredAsText | a_size_that_spells_another_columns_symbol_id_is_stored_as_text | description_lines.rs | c066669 | — |
| DescriptionLinesTests.swift | testASymbolFromAnotherColumnStopsWithItsLine | a_symbol_from_another_column_stops_with_its_line | description_lines.rs | c066669 | — |
| DescriptionLinesTests.swift | testEveryStatementIsAppliedThroughTheEditingCommands | every_statement_is_applied_through_the_editing_commands | description_lines.rs | c066669 | — |
| DescriptionLinesTests.swift | testTheDistanceToTheStartTriangleGoesOnlyAfterTheStartThatOpensTheCourse | the_distance_to_the_start_triangle_goes_only_after_the_start_that_opens_the_course | description_lines.rs | c066669 | — |
| DescriptionLinesTests.swift | testUnknownCodesCoursesAndStatementsAreRefused | unknown_codes_courses_and_statements_are_refused | description_lines.rs | c066669 | — |
| LegPlusTests.swift | testASegmentShorterThan28PointsOutsideTheCirclesGetsNoPlus | a_segment_shorter_than28_points_outside_the_circles_gets_no_plus | leg_plus.rs | c066669 ＋ 4269adc | — |
| LegPlusTests.swift | testASegmentWhoseHandleLiesWithinThePlusReachGetsNoPlus | a_segment_whose_handle_lies_within_the_plus_reach_gets_no_plus | leg_plus.rs | c066669 ＋ 4269adc | — |
| LegPlusTests.swift | testAStraightLegHasOnePlusInTheMiddleOfWhatShowsOutsideTheCircles | a_straight_leg_has_one_plus_in_the_middle_of_what_shows_outside_the_circles | leg_plus.rs | c066669 ＋ 4269adc | — |
| LegPlusTests.swift | testEverySegmentOfABentLegGetsAPlusAwayFromItsBends | every_segment_of_a_bent_leg_gets_a_plus_away_from_its_bends | leg_plus.rs | c066669 ＋ 4269adc | — |
| LegPlusTests.swift | testNoPlusFallsInsideTheCircleOfAControlTheLegPassesBy | no_plus_falls_inside_the_circle_of_a_control_the_leg_passes_by | leg_plus.rs | c066669 ＋ 4269adc | — |
| LegPlusTests.swift | testZoomingOutDropsPlusesOnShortSegmentsAndKeepsOneOnTheLongestWhenAllWouldGo | zooming_out_drops_pluses_on_short_segments_and_keeps_one_on_the_longest_when_all_would_go | leg_plus.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testAGapNearTheEndOfALongerOldPathStaysInsideTheShorterNewOne | a_gap_near_the_end_of_a_longer_old_path_stays_inside_the_shorter_new_one | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testAPartOfALegMarkedBecomesTheWholeLegAndTheMeasureStays | a_part_of_a_leg_marked_becomes_the_whole_leg_and_the_measure_stays | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testAddingABendAtAPlusOrAnyPointOnTheLegKeepsItsShape | adding_a_bend_at_a_plus_or_any_point_on_the_leg_keeps_its_shape | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testBendingALegWithBendsAddsOneWhereItWasGrabbedAndKeepsTheRestSmooth | bending_a_leg_with_bends_adds_one_where_it_was_grabbed_and_keeps_the_rest_smooth | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testBendingALegWithoutBendsCurvesItLikeBefore | bending_a_leg_without_bends_curves_it_like_before | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testGapsMoveToTheNearestPlaceOnTheNewPathAndKeepTheirLength | gaps_move_to_the_nearest_place_on_the_new_path_and_keep_their_length | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testGapsThatLandOnTheSamePlaceBecomeOne | gaps_that_land_on_the_same_place_become_one | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testOtherCoursesOnTheSameLegFollowAndAreCountedButTheReverseLegDoesNot | other_courses_on_the_same_leg_follow_and_are_counted_but_the_reverse_leg_does_not | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegReplacementTests.swift | testPullingAStraightLegAddsABendWhereItWasGrabbedAndMovesIt | pulling_a_straight_leg_adds_a_bend_where_it_was_grabbed_and_moves_it | leg_replacement.rs | c066669 ＋ 4269adc | — |
| LegTraceTests.swift | testATraceThatBarelyLeavesTheCircleGivesNothing | a_trace_that_barely_leaves_the_circle_gives_nothing | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testEnteringTheEndCircleAndLeavingUsesTheFirstEntry | entering_the_end_circle_and_leaving_uses_the_first_entry | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testExactFitsHaveAtLeastAsManyBendsAsNormalAndNormalAsLoose | exact_fits_have_at_least_as_many_bends_as_normal_and_normal_as_loose | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testLeavingOrEnteringAtFortyFiveDegreesAddsAtMostOneBend | leaving_or_entering_at_forty_five_degrees_adds_at_most_one_bend | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testLeavingTheStartCircleTwiceUsesTheLastExit | leaving_the_start_circle_twice_uses_the_last_exit | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testReleasingOutsideTheEndCircleJoinsTheLastPointToTheCentre | releasing_outside_the_end_circle_joins_the_last_point_to_the_centre | leg_trace.rs | c066669 ＋ 4269adc | — |
| LegTraceTests.swift | testShakeAddsAtMostOneBendAndNoCorners | shake_adds_at_most_one_bend_and_no_corners | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testTheLegRunsFromCentreToCentre | the_leg_runs_from_centre_to_centre | leg_trace.rs | c066669 ＋ 4269adc | — |
| LegTraceTests.swift | testTheSameScreenShapeGivesTheSameBendsAtEveryZoom | the_same_screen_shape_gives_the_same_bends_at_every_zoom | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testTheShapeTableHoldsForEveryFit | the_shape_table_holds_for_every_fit | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testTheShapeTableHoldsForShakyTraces | the_shape_table_holds_for_shaky_traces | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testThinnedTracesKeepTheCornersAndTheirPlaces | thinned_traces_keep_the_corners_and_their_places | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testThreeFitsOfALongTraceFinishQuickly | three_fits_of_a_long_trace_finish_quickly | leg_trace.rs | c066669 | — |
| LegTraceTests.swift | testWigglingInsideTheCirclesChangesNothing | wiggling_inside_the_circles_changes_nothing | leg_trace.rs | c066669 | — |
| RecentDescriptionSymbolsTests.swift | testOnlyTheLastEightAreKept | only_the_last_eight_are_kept | recent_description_symbols.rs | c066669 | — |
| RecentDescriptionSymbolsTests.swift | testTheLastUsedComesFirstOnceAndOnlyInItsOwnColumn | the_last_used_comes_first_once_and_only_in_its_own_column | recent_description_symbols.rs | c066669 | — |
| RecordedTraceTests.swift | testARecordRoundTripsThroughJSONAndMovesItsPointsWithTheStartCircle | a_record_round_trips_through_json_and_moves_its_points_with_the_start_circle | recorded_trace.rs | c066669 | — |
| RecordedTraceTests.swift | testEveryRecordedTraceFitsWithinItsExpectedBendCount | every_recorded_trace_fits_within_its_expected_bend_count | recorded_trace.rs | c066669 | — |
| TraceTargetTests.swift | testACircleThatIsNotTheNextOneWinsOverTheNextOnesReach | a_circle_that_is_not_the_next_one_wins_over_the_next_ones_reach | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testAControlVisitedTwiceOffersBothOfItsNextLegs | a_control_visited_twice_offers_both_of_its_next_legs | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testOnlyTheShownBranchOfAForkIsACandidate | only_the_shown_branch_of_a_fork_is_a_candidate | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testOverlappingCirclesGoToTheOneWhoseCentreIsNearestForItsRadius | overlapping_circles_go_to_the_one_whose_centre_is_nearest_for_its_radius | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testPressingAControlInTheForkOverviewIsRefusedWithTheOverviewReason | pressing_a_control_in_the_fork_overview_is_refused_with_the_overview_reason | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testReleasingInTheCircleOfThePreviousControlOrTheStartChangesNothing | releasing_in_the_circle_of_the_previous_control_or_the_start_changes_nothing | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testReleasingInsideTheNextCircleOrWithinThreeRadiiPicksTheNextLeg | releasing_inside_the_next_circle_or_within_three_radii_picks_the_next_leg | trace_target.rs | c066669 | — |
| TraceTargetTests.swift | testTheFinishAControlOutsideTheCourseNoCourseAndTheOverviewRefuseToStart | the_finish_a_control_outside_the_course_no_course_and_the_overview_refuse_to_start | trace_target.rs | c066669 | — |

## 上流が書き写した

| Swift のファイル | メソッド | Rust のテスト | Rust のファイル | 書き写した段 |
|---|---|---|---|---|
| LegHandleTests.swift | testAStraightLegHasNoHandlesUntilOneIsPulledOut | a_straight_leg_has_no_handles_until_one_is_pulled_out | leg_handles.rs | W3a-1 |
| LegHandleTests.swift | testBreakingTheLinkMovesOnlyTheDraggedHandle | breaking_the_link_moves_only_the_dragged_handle | leg_handles.rs | W3a-1 |
| LegHandleTests.swift | testDraggingOneHandleOfASmoothBendTurnsTheOtherAndKeepsItsLength | dragging_one_handle_of_a_smooth_bend_turns_the_other_and_keeps_its_length | leg_handles.rs | W3a-1 |
| LegHandleTests.swift | testMakingABendSmoothGivesItOppositeHandlesAndCornerTakesThemBack | making_a_bend_smooth_gives_it_opposite_handles_and_corner_takes_them_back | leg_handles.rs | W3a-1 |
| LegHandleTests.swift | testMovingABendOrAControlCarriesItsHandles | moving_a_bend_or_a_control_carries_its_handles | leg_handles.rs | W3a-1 |
| LegHandleTests.swift | testRetractingAHandleBringsItBackToItsAnchor | retracting_a_handle_brings_it_back_to_its_anchor | leg_handles.rs | W3a-1 |

## 保留

無い。

## 不要（ux4）

ddcd252 にだけあり、c066669 の同じ働きのメソッドを ux4 のコミットが名前と期待ごと書き換えた物。76 には数えない。c066669 の元のメソッドは「書き写した」にある。

| Swift のファイル | メソッド（ddcd252） | 書き換えたコミット | c066669 の元のメソッド |
|---|---|---|---|
| LegReplacementTests.swift | testOtherCoursesOnTheSamePairAreFoundButNotOnTheReversePair | 813bbde（形の写し） | testOtherCoursesOnTheSameLegFollowAndAreCountedButTheReverseLegDoesNot |
| LegReplacementTests.swift | testPullingALegWithBendsAddsOneWhereItWasGrabbedAndKeepsTheRestSmooth | 6f0919a（なぞり直し） | testBendingALegWithBendsAddsOneWhereItWasGrabbedAndKeepsTheRestSmooth |
| TraceTargetTests.swift | testPressingAControlOrALineInTheForkOverviewIsRefusedWithTheOverviewReason | 6f0919a（なぞり直し） | testPressingAControlInTheForkOverviewIsRefusedWithTheOverviewReason |

## 確かめたほかのテストファイル

### 割り当ての外の OmstrAppTests

c066669 の 7 ファイルの 50 メソッド。76 とは別に数える。

| Swift のファイル | メソッド | 扱い |
|---|---|---|
| CardCodeEditingTests.swift | testANewCodeIsSavedReopenedAndWrittenToIOFXML | 書き写した: a_new_code_is_saved_reopened_and_written_to_iofxml（document_code.rs）。IOF XML への書き出しの行は W5b |
| CardCodeEditingTests.swift | testAnEmptyOrTakenCodeIsRefusedWithTheReasonAndChangesNothing | 書き写した: an_empty_or_taken_code_is_refused_with_the_reason_and_changes_nothing（document_code.rs）。断りの印の有無（identifiers）は W4b |
| CardCodeEditingTests.swift | testTheCodeIsChangedOnTheCardForEveryCourseAndCanBeUndone | 書き写した: the_code_is_changed_on_the_card_for_every_course_and_can_be_undone（document_code.rs）。カードの欄の文字と共有の印の有無（identifiers）は W4b |
| ControlListPanelTests.swift | testAForkedCourseListsTheShownVariationAndMeasuresIt | 書き写した: a_forked_course_lists_the_shown_variation_and_measures_it（document_control_list.rs）。controlListNote の行は W5a（shownVariationTitle は DocumentModel+Print）、model.length を比べる 2 行は W4b（DocumentModel.length が Rust の DocumentState に無い） |
| ControlListPanelTests.swift | testClickingARowSelectsThatControlAndBringsItIntoView | 書き写した: clicking_a_row_selects_that_control_and_brings_it_into_view（document_control_list.rs）。canvas の setViewport と、選んだ行のコントロールへ画面の中心が動く行（onFocus）は W4b |
| ControlListPanelTests.swift | testPickingAControlOnTheMapMarksItsRow | 書き写した: picking_a_control_on_the_map_marks_its_row（document_control_list.rs）。canvas の setViewport（6 pt/mm）は HARNESS_TOLERANCE で当たりの幅として渡した |
| ControlListPanelTests.swift | testTheSelectedRowStandsOutFromTheOthers | W4b（ControlListRowView を描いた画素の比べ） |
| CustomObjectUITests.swift | testCustomLayersReachTheCanvasAtTheirTierWithoutWhiteAndFollowTheCourse | WC（描く層の並び）。belowUnderlayNotice は the_below_underlay_notice_adds_the_paper_white_only_for_pdf_or_image_underlays（document_custom.rs）、保存と開き直しは W4a |
| CustomObjectUITests.swift | testSymbolsArePlacedMovedReshapedAndDeletedOnTheMapWithUndo | 書き写した: symbols_are_placed_moved_reshaped_and_deleted_on_the_map_with_undo（document_custom.rs）。オブジェクトの当たり（customPainting.hit）は WC なので押す点の当たりを LaterStageHits で渡した。ページを開く行（show）は W4b |
| CustomObjectUITests.swift | testTheCustomPageShowsTheTextToPlaceOnlyWithTheTextToolThenTheSelectedObjectAndTheReplacedFont | 書き写した: the_custom_page_shows_the_text_to_place_only_with_the_text_tool_then_the_selected_object_and_the_replaced_font（document_custom.rs）。ページの欄の有無と字形の置き換えの表示は W4b |
| DescriptionFieldTests.swift | testARowWithoutAFeatureCarriesTheWarning | W3c（controlsMissingDescription は検査の findings と findingsOfEveryCourse から作る。Rust の DocumentState に検査の結果が無い）。行の警告の印は W4b |
| DescriptionFieldTests.swift | testChoosingFromTheGridFillsTheFieldClosesTheGridAndUndoesRedoesAndSaves | 書き写した: choosing_from_the_grid_fills_the_field_closes_the_grid_and_undoes_redoes_and_saves（document_descriptions.rs）。格子（DescriptionFieldGrid）を出して「description-symbol-1.7」を押す 2 行は、格子が呼ぶ chooseDescriptionSymbol に置き換えた。格子の表示と記号の識別子は W4b |
| DescriptionFieldTests.swift | testDeleteEmptiesTheSelectedFieldInsteadOfTakingTheControlOutOfTheCourse | 書き写した: delete_empties_the_selected_field_instead_of_taking_the_control_out_of_the_course（document_descriptions.rs）。Delete キーは delete_key_pressed、Esc は cancel_on_escape で呼んだ。キーの割り当て（deleteSelectedWindow を先に試す部分を含む）は W4b |
| DescriptionFieldTests.swift | testTheCardCellsShowTheSymbolsOfTheControl | 書き写した: the_card_cells_show_the_symbols_of_the_control（document_descriptions.rs）。落とした行は無い |
| DescriptionFieldTests.swift | testTheFinishInstructionIsChosenInTheCourseSettings | 書き写した: the_finish_instruction_is_chosen_in_the_course_settings（document_descriptions.rs）。FinishInstructionGrid を出して「description-symbol-16.2」を押す 2 行は、格子が呼ぶ chooseFinishInstruction に置き換えた。格子の表示と識別子は W4b |
| DescriptionFieldTests.swift | testTheInstructionAfterAControlIsChosenFromItsWideSymbolsAndKeepsItsLength | 書き写した: the_instruction_after_a_control_is_chosen_from_its_wide_symbols_and_keeps_its_length（document_descriptions.rs）。格子を出して「description-symbol-15.2」を押す 2 行は chooseDescriptionSymbol に置き換えた。格子の表示と識別子は W4b |
| DescriptionFieldTests.swift | testWithAFieldSelectedTheArrowMovesOnAndEscapeClosesTheGridThenTheCardThenMovesTheAnchorToTheEnd | 書き写した: with_a_field_selected_the_arrow_moves_on_and_escape_closes_the_grid_then_the_card_then_moves_the_anchor_to_the_end（document_descriptions.rs）。下矢印は show_adjacent_control(1)、Esc は cancel_on_escape で呼んだ。キーの割り当て（nudgeSelectedWindow を先に試す部分を含む）は W4b |
| DescriptionPanelTests.swift | testAChosenSymbolGoesIntoItsColumnAndIsUndoable | 書き写した: a_chosen_symbol_goes_into_its_column_and_is_undoable（document_descriptions.rs）。descriptionSheet の行（controlRows）を比べる 2 行は W5a（DescriptionSheet は Export） |
| DescriptionPanelTests.swift | testPlacingTheTableInACornerPutsItInsideTheMarginOfThePrintedPage | W5a（placeDescriptions は printedPage の紙の寸法と DescriptionSheet の大きさから位置を決め、PDF への書き出しも確かめる。Rust の DocumentState に placeDescriptions・printedPage が無い） |
| DescriptionPanelTests.swift | testTheStartThatOpensTheCourseTakesTheDistanceToTheStartTriangle | 書き写した: the_start_that_opens_the_course_takes_the_distance_to_the_start_triangle（document_descriptions.rs）。descriptionSheet の行でスタートの前に指示の行があることを確かめる 3 行は W5a（DescriptionSheet は Export） |
| DescriptionPanelTests.swift | testTheTableFollowsTheCourseOrder | W5a（期待はすべて descriptionSheet の行。DescriptionSheet は Export） |
| LegTraceUITests.swift | testAKeptTraceIsDroppedByPressesElsewhereEscapeToolChangesAndUndo | 書き写した: a_kept_trace_is_dropped_by_presses_elsewhere_escape_tool_changes_and_undo（document_trace.rs）。Esc は cancel_on_escape で呼んだ。キーの割り当ては W4b |
| LegTraceUITests.swift | testAPlusSitsOnEverySegmentOfTheSelectedLegAndStaysWhileABendIsSelected | 書き写した: a_plus_sits_on_every_segment_of_the_selected_leg_and_stays_while_a_bend_is_selected（document_trace.rs）。落とした行は無い（＋の数は状態の leg_pluses で数えた） |
| LegTraceUITests.swift | testASmallDragInsideTheCircleOpensTheControlsCard | 書き写した: a_small_drag_inside_the_circle_opens_the_controls_card（document_trace.rs）。落とした行は無い |
| LegTraceUITests.swift | testAZoomedOutLegStillShowsAPlus | 書き写した: a_zoomed_out_leg_still_shows_a_plus（document_trace.rs）。canvas.setViewport（0.6 点/mm）と settle の 2 行は、0.6 点/mm の 1 点あたりの地図の長さを leg_pluses に渡す形に置き換えた。画面の拡大縮小は W4b |
| LegTraceUITests.swift | testAddBendHereOnAZoomedOutLegKeepsItsShape | 書き写した: add_bend_here_on_a_zoomed_out_leg_keeps_its_shape（document_trace.rs）。canvas.setViewport（0.6 点/mm）と settle の 2 行は W4b（map_menu と run_menu は縮尺を受け取らない） |
| LegTraceUITests.swift | testAnEmptyClickWithTheCurveToolClosesTheTraceCardAndThenAsksForALeg | 書き写した: an_empty_click_with_the_curve_tool_closes_the_trace_card_and_then_asks_for_a_leg（document_trace.rs）。clickUnderTheCard は地図の上の click に置き換えた（カードの下の押しを地図へ通すのは W4b） |
| LegTraceUITests.swift | testBendsOfAnUnselectedLegAreHiddenAndAClickThereSelectsTheLeg | 書き写した: bends_of_an_unselected_leg_are_hidden_and_a_click_there_selects_the_leg（document_trace.rs）。Esc キー（app.key(53)）は cancel_on_escape で呼んだ。キーの割り当ては W4b |
| LegTraceUITests.swift | testClickingAPlusInsertsABendWithoutChangingTheShapeAndADoubleClickDoesNotTurnItSmooth | 書き写した: clicking_a_plus_inserts_a_bend_without_changing_the_shape_and_a_double_click_does_not_turn_it_smooth（document_trace.rs）。落とした行は無い（clickCount: 2 は PressInput の clicks(2) で渡した） |
| LegTraceUITests.swift | testDraggingAPlusAddsABendWithTheSelectAndTheCurveTools | 書き写した: dragging_a_plus_adds_a_bend_with_the_select_and_the_curve_tools（document_trace.rs）。落とした行は無い |
| LegTraceUITests.swift | testDraggingFromAControlInTheForkOverviewWithTheCurveToolSaysToPickAVariation | 書き写した: dragging_from_a_control_in_the_fork_overview_with_the_curve_tool_says_to_pick_a_variation（document_trace.rs）。model.open は App::with に置き換え、PrintPreviewTests.forkedEventWithPrintArea はファイルの中で組んだ。canvas.setViewport の行は W4b |
| LegTraceUITests.swift | testEdgeScrollingStartsWithin24PointsOfTheVisibleEdge | W4b（EdgeScroll.step は画面の座標で送りの量を決める画面の計算） |
| LegTraceUITests.swift | testEscapeStopsATraceWithoutChangesAndThenClosesOnlyTheCard | 書き写した: escape_stops_a_trace_without_changes_and_then_closes_only_the_card（document_trace.rs）。Esc は cancel_on_escape、leftMouseUp と settle は press_up に置き換えた。キーとマウスの読み取りは W4b |
| LegTraceUITests.swift | testHoveringAControlWithTheCurveToolSaysWhatADragDoes | W4b（ホバーの行 hoverNote と地図の凡例 canvasLegend。Rust の状態に無い） |
| LegTraceUITests.swift | testMovedGapsStayMarkedUntilTheLegIsSelectedAgain | 書き写した: moved_gaps_stay_marked_until_the_leg_is_selected_again（document_trace.rs）。movedGapEnds の数（2）の 3 行は、moved_gap_legs がそのレッグだけで、そのレッグの切れ目が 1 つ（端が 2 つ）であることに置き換えた。印の端が新しい道の上にあることの行は、印を描く WC（Rust の状態に movedGapEnds は無い）。clickUnderTheCard は click に置き換えた（W4b） |
| LegTraceUITests.swift | testOptionDraggingAControlWithTheCurveToolDuplicatesIt | 書き写した: option_dragging_a_control_with_the_curve_tool_duplicates_it（document_trace.rs）。Option キーは PressModifiers::OPTION の入力で渡した。キーの読み取りは W4b |
| LegTraceUITests.swift | testReleasingFarAwayKeepsTheTraceAndDraggingFromItsEndContinuesIt | 書き写した: releasing_far_away_keeps_the_trace_and_dragging_from_its_end_continues_it（document_trace.rs）。canvas.setViewport と settle の 2 行は W4b（画面の移動） |
| LegTraceUITests.swift | testReleasingInAnotherCircleOrStartingAtTheFinishLeavesTheCourseAsItWas | 書き写した: releasing_in_another_circle_or_starting_at_the_finish_leaves_the_course_as_it_was（document_trace.rs）。落とした行は無い |
| LegTraceUITests.swift | testTheCardSaysWhenOtherCoursesShareTheTracedLeg | 書き写した: the_card_says_when_other_courses_share_the_traced_leg（document_trace.rs）。app.settle（画面の描き直しを待つ行）は W4b |
| LegTraceUITests.swift | testTheChosenToleranceIsUsedForTheNextTrace | 書き写した: the_chosen_tolerance_is_used_for_the_next_trace（document_trace.rs）。落とした行は無い |
| LegTraceUITests.swift | testTheCurveToolBendsALegWithBendsWhereItIsGrabbed | 書き写した: the_curve_tool_bends_a_leg_with_bends_where_it_is_grabbed（document_trace.rs）。落とした行は無い |
| LegTraceUITests.swift | testTheTraceCardKeepsClearOfTheEndCircleAndTheNextLeg | W4b（なぞったカードの位置と、カードが隠さない範囲 traceKeepsVisible。MapArea の配置の確かめで、Rust の状態に traceKeepsVisible は無い） |
| LegTraceUITests.swift | testTracingNearTheEdgeOfTheVisibleMapScrollsTheMap | W4b（なぞる間に見えている範囲の端で地図を送る。canvas の unobstructedBounds・scrollTraceAlongEdge・centre の確かめ） |
| LegTraceUITests.swift | testTracingTheNextLegKeepsTheOneTracedBefore | 書き写した: tracing_the_next_leg_keeps_the_one_traced_before（document_trace.rs）。落とした行は無い |
| LegTraceUITests.swift | testTracingToTheNextCircleReplacesTheLegAndTheCardChangesHowCloselyItFollows | 書き写した: tracing_to_the_next_circle_replaces_the_leg_and_the_card_changes_how_closely_it_follows（document_trace.rs）。canvas.setViewport と settle の 2 行は W4b（画面の移動）。dragUnderTheCard は地図の上の drag に置き換えた（カードの下の押しを地図へ通すのは W4b）。model.event.legs の比較はコースごとの legs の比較にした |
| TraceRecordingUITests.swift | testAFolderThatCannotBeWrittenSaysSoAndStillTracesTheLeg | 移さない（跡の書き出し） |
| TraceRecordingUITests.swift | testEachTraceIsRecordedAsJSONWithItsCirclesZoomAndPointsButNothingOfTheMap | 移さない（跡の書き出し） |
| TraceRecordingUITests.swift | testPouringARecordIntoALegMovesItToTheLegsStartAndChoosesTheTolerance | 書き写した: pouring_a_record_into_a_leg_moves_it_to_the_legs_start_and_chooses_the_tolerance（document_trace.rs）。recordedAt の Date() は RecordedAt::from_seconds_since_1970(0.0) にした。落とした行は無い |
| TraceRecordingUITests.swift | testShowingALegInTheWhiteStageOpensTheSectionCard | 書き写した: showing_a_leg_in_the_white_stage_opens_the_section_card（document_trace.rs）。落とした行は無い |
| TraceRecordingUITests.swift | testWithoutAFolderNothingIsRecorded | 移さない（跡の書き出し） |

### 上流の一覧で W3b を引き取り先にした行

`grep -n "W3b" docs/test-port/*.md` の全部の行（65 行）。表の名前は Swift のテストファイルか関数。

| 上流の行 | 物 | 扱い |
|---|---|---|
| W0b.md:64 | LegReplacementTests の testOtherCoursesOnTheSameLegFollowAndAreCountedButTheReverseLegDoesNot | 引き取った。other_courses_on_the_same_leg_follow_and_are_counted_but_the_reverse_leg_does_not（leg_replacement.rs）。レッグの形の比べは support の `farthest` |
| W0b.md:75 | LegCourseFixture の二つのレッグの離れ方 | 引き取った。`tests/support/mod.rs` の `farthest`（60 の標本）と `LegCourseFixture::circles`・`pluses` |
| W0b.md:76 | LegHandleTests・LegTraceTests のレッグの曲線と長さ | 引き取った。LegHandleTests は W3a-1 が書き写し済み、LegTraceTests は leg_trace.rs |
| W2a-3.md:53 | CourseLegOwnershipTests | 引き取った。course_leg_ownership.rs の 6 本 |
| W2a-3.md:59 | LegCourseFixture | 引き取った（W0b.md:75 と同じ） |
| W2a-3.md:60 | LegHandleTests | W3a-1 が書き写し済み（「上流が書き写した」） |
| W2a-3.md:62 | LegPlusTests | 引き取った。leg_plus.rs |
| W2a-3.md:63 | LegReplacementTests | 引き取った。leg_replacement.rs |
| W2a-3.md:67 | LegTraceTests | 引き取った。leg_trace.rs |
| W2a-3.md:69 | TraceTargetTests | 引き取った。trace_target.rs |
| W2b-1.md:92 | CourseEditorTests | W3b の割り当てに無い。W3a-1 が書き写し済み（`docs/test-port/W3a-1.md`） |
| W2b-2.md:98 | CourseEditorTests | W3b の割り当てに無い。W3a-1 が書き写し済み（`docs/test-port/W3a-1.md`） |
| W2b-1.md:93 | CourseLegOwnershipTests | 引き取った（W2a-3.md:53 と同じ） |
| W2b-2.md:99 | CourseLegOwnershipTests | 引き取った（W2a-3.md:53 と同じ） |
| W2b-1.md:97 | LegCourseFixture | 引き取った（W0b.md:75 と同じ） |
| W2b-2.md:103 | LegCourseFixture | 引き取った（W0b.md:75 と同じ） |
| W2b-1.md:98 | LegHandleTests | W3a-1 が書き写し済み |
| W2b-2.md:104 | LegHandleTests | W3a-1 が書き写し済み |
| W2b-1.md:99 | LegJoiningTests | 不要（ux6。確認 8） |
| W2b-2.md:105 | LegJoiningTests | 不要（ux6。確認 8） |
| W2b-1.md:100 | LegPlusTests | 引き取った（leg_plus.rs） |
| W2b-2.md:106 | LegPlusTests | 引き取った（leg_plus.rs） |
| W2b-1.md:101 | LegReplacementTests | 引き取った（leg_replacement.rs。c066669 の期待） |
| W2b-2.md:107 | LegReplacementTests | 引き取った（leg_replacement.rs。c066669 の期待） |
| W2b-1.md:102 | LegSectionTraceTests | 不要（ux6。確認 8） |
| W2b-2.md:108 | LegSectionTraceTests | 不要（ux6。確認 8） |
| W2b-1.md:103 | LegShapeCopyTests | 不要（ux6。確認 8） |
| W2b-2.md:109 | LegShapeCopyTests | 不要（ux6。確認 8） |
| W2b-1.md:104 | LegSplittingTests | 不要（ux6。確認 8） |
| W2b-2.md:110 | LegSplittingTests | 不要（ux6。確認 8） |
| W2b-1.md:105 | LegTraceTests | 引き取った（leg_trace.rs） |
| W2b-2.md:111 | LegTraceTests | 引き取った（leg_trace.rs） |
| W2a-1.md:177 | ControlCodeEditingTests | 引き取った。control_code_editing.rs |
| W2a-1.md:178 | ControlListTests | 引き取った。control_list.rs |
| W2a-1.md:179 | DescriptionCellTests | 引き取った。description_cell.rs |
| W2a-1.md:181 | RecentDescriptionSymbolsTests | 引き取った。recent_description_symbols.rs |
| W3a-1.md:142 | EventEditing の nextCode・addControl・insert の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:143 | EventEditing の moveControl・carryHandles の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:144 | EventEditing の removeFromCourse の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:145 | EventEditing の deleteControl の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:146 | EventEditing の setNumberOffset の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:147 | EventEditing のコースの編集 の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:148 | EventEditing の特別な記号 の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:149 | EventEditing の updateUnderlay・register の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:150 | LegEditing の曲げ点と曲線 の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:151 | LegEditing の隙間・マーク・長さ の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:152 | LegHandles の残り | 引き取った。残りの関数は無かった（W3a-1 が全部移していた） |
| W3a-1.md:153 | LegPlus（型と reachPoints だけ）の残り | 引き取った。`leg_pluses`・`insideRanges`・`longestVisibleRun` は W3a-1 が移していた。テストは leg_plus.rs |
| W3a-1.md:154 | LegTrace（ControlCircle だけ）の残り | 引き取った。leg_trace.rs に移した |
| W3a-1.md:164 | FinishConversion の残り | 引き取った。残りの関数は無かった |
| W3a-1.md:196 | LegReplacementTests（`legPath`） | 引き取った（leg_replacement.rs） |
| W3a-2.md:16 | `setSpecialSymbolCourses` | W3c（`+Settings` は W3c のファイル） |
| W3a-2.md:38 | testRegistersLatitudeAndLongitudeByClickingThePointAndPastingItsCoordinates | W4a（登録のクリックは W4a） |
| W3a-2.md:61 | `LaterWork` の `placeCustomObject` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:62 | `LaterWork` の `removeCustomObject` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:63 | `LaterWork` の `moveCustomObject` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:64 | `LaterWork` の `moveCustomObjectVertex` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:65 | `LaterWork` の `startTrace` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:66 | `LaterWork` の `continueTrace` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:67 | `LaterWork` の `clearDescriptionField` の腕 | 引き取った。本物の実行にし、`LaterWork` から消した |
| W3a-2.md:105 | `overviewTraceRefusal` の残り | 引き取った（なぞりの残りは trace_target.rs と document_state/trace.rs） |
| W3a-2.md:106 | `moveCustomObject`・`moveCustomObjectVertex` | 引き取った（document_state/gestures.rs） |
| W3a-2.md:107 | `codeRefusal`・`setCode` | 引き取った（control_code.rs・document_state/code.rs） |
| W3a-2.md:108 | `codeSharingNote` | 引き取った（document_state/code.rs） |
| W3a-2.md:109 | `legMetres`・`coursesUsingPoolControl` | 引き取った（document_state/code.rs） |

## 移したほかのファイルの関数

割り当ての CourseEditor のファイルのほかに、文書の状態へつなぐために移した関数。W3a-1 が移したファイル（`LegEditing`・`LegHandles`・`LegPlus`・`EventEditing`・`FinishConversion`）の残りは無かった（`LegPlus` の `insideRanges`・`longestVisibleRun` も W3a-1 が `leg_pluses` と一緒に移していた）。

| 移植元のファイル | 関数 | Rust の関数 | 通すテスト |
|---|---|---|---|
| DocumentModel+Card.swift | `setCode`・`codeSharingNote`・`legMetres`・`coursesUsingPoolControl` | `document_state/code.rs` の同名 | document_code.rs |
| DocumentModel+Card.swift | `cardSubject` の `.trace` | `document_state/card.rs` の `card_subject`（なぞったレッグを主にする） | document_trace.rs |
| DocumentModel+Status.swift | `cancelOnEscape` のなぞりの途中・残したなぞり・定義の欄・なぞりのカード・カスタムのオブジェクトの段 | `document_state/escape.rs`（W3a-2 の段の並びに本物の状態を入れた） | document_w3b_wiring.rs の escape_* の五つ |
| MapPress.swift | `beginPress` の `customObjectVertex` | `document_state/press.rs` の `begin_press_quietly` が `custom_object_vertex` を呼ぶ | document_custom.rs |
| MapPress.swift | `placeWithTool` の `.custom` | `document_state/press.rs` の `place_with_tool`（置いたあと `finish_one_shot`） | document_press.rs・document_w3b_wiring.rs |
| MapPress.swift | `startGesture` の `.trace`・`.continueTrace`、`startMove` のカスタムのオブジェクト、`startReshape` のカスタムの頂点 | `document_state/gestures.rs` の `start_gesture_for`・`start_move`・`start_reshape` | document_custom.rs・document_w3b_wiring.rs・document_trace.rs |
| CanvasGestures.swift | `dragged`・`released` の `.trace`・`.customMove`・`.customVertex` | `document_state/gestures.rs` の `dragged`・`release_gesture`（`Gesture::Trace`・`CustomMove`・`CustomVertex`） | document_custom.rs・document_trace.rs |
| DocumentModel.swift | `finishPendingSymbol` のカスタム、`deleteSelection` のカスタムのオブジェクト | `document_state/press.rs` の `finish_pending_symbol`、`document_state/card.rs` の `delete_selection` | document_custom.rs・document_press.rs |
| DocumentModel.swift | `courseID`・`selection`・`card` の `didSet` の `movedGapLegs`・`traced` | `document_state/mod.rs` の `set_course_id`・`set_selection`・`set_card` | document_trace.rs |
| DocumentModel+Stage.swift | `stageDidChange` の `movedGapLegs` | `document_state/stage.rs` の `stage_did_change` | document_trace.rs |
| DocumentModel+Splits.swift | `endLabel` | `document_state/trace.rs` の `end_label` | document_trace.rs |
| DocumentModel+Descriptions.swift | 編集の部分（`descriptionTarget` から `showAdjacentControl` まで）と `deleteKeyPressed` | `document_state/descriptions.rs`、`document_state/card.rs` の `delete_key_pressed` | document_descriptions.rs・document_w3b_texts.rs |
| DocumentModel+ControlList.swift | `controlList`・`isControlListRowSelected`・`select`・`insertionLocation`・`insertionAnchorPoint`・`insertsBeforeFirstRow`・`insertsAfterRow` | `document_state/control_list.rs`（`select` は `select_control_list_row`） | document_control_list.rs |
| DocumentModel+Custom.swift | `belowUnderlayNotice`・色と記号とオブジェクトの編集・`placeCustomObject`・`customObjectVertex`・`defaultCustomText` | `document_state/custom.rs` | document_custom.rs・document_w3b_texts.rs |
| DocumentModel+Trace.swift | `startTrace` から `traceNotices` まで（下の「移さなかった関数と行き先」を除く） | `document_state/trace.rs` | document_trace.rs・document_w3b_wiring.rs |

## 移さなかった関数と行き先

| 移植元のファイル | 関数 | 行き先 |
|---|---|---|
| DocumentModel+Trace.swift | `record(_:)`・`traceRecordFolder`・`traceNotRecorded` | 移さない（開発者がなぞりを集める道具。跡の JSON の読み書きは `trace_record.rs` に移した） |
| DocumentModel+Trace.swift | `traceKeepsVisible`・`legKeepsVisible`・`corridorHalfWidth`・`endCircleRim`・`nextLegPath`・`keptSamples` | W4b（カードの位置の材料） |
| DocumentModel+Trace.swift | `movedGapEnds` | W4b（動いた隙間の印の位置。描くのは WC） |
| DocumentModel+Custom.swift | `customPainting` | WC |
| DocumentModel+Card.swift | `cardKeepsVisible`・`cardKeepsVisibleFirst` | W4b |
| DocumentModel+ControlList.swift | `controlListNote`（`shownVariationTitle` に頼る） | W5a |
| DocumentModel+Descriptions.swift | `placeDescriptions(_:cell:)`・`descriptionTopLeft`・`placedDescriptionCorner`・`DescriptionCorner` | W3d |
| DocumentModel+Descriptions.swift | `descriptionSheet`・`descriptionTableNote` | W5a |
| DocumentModel+Descriptions.swift | `controlsMissingDescription` | W3c |
| DocumentModel+Settings.swift | `setSpecialSymbolCourses`（W3a-2 の一覧は W3b としていた） | W3c |
| DocumentModel+Georeference.swift | 緯度経度の登録のクリック | W4a |
| （状態の口） | wasm に出す関数（なぞり・許容の選び直し・カスタム・定義の欄・コードの変更・一覧）、選んだ許容を端末に覚えること | W4a |
