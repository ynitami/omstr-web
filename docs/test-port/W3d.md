# W3d のテストの書き写し

数えた元は `tmp/W3d/methods-target.tsv` の 116 メソッド。ddcd252 の割り当てたテストファイルの 113（c066669 の 99 と、ddcd252 にだけある 14）に、上流が W3d に回した 3（EscapeEntryTests の 1・MaskUndoTests の 1・PaperNoticeTests の 1）を足した数。

| 振り分け | 数 |
|---|---|
| 書き写した | 112 |
| 上流が書き写した | 4 |
| 保留 | 0 |
| 不要 | 0 |
| 合計 | 116 |

割り当ての外で読んだ OmstrAppTests は「確かめたほかのテストファイル」に 124 メソッドを書いた（116 とは別に数える）。上流が回した 5 は書き写し、ほかの 119 は書き写していない。

## 書き写した

| Swift のファイル | クラス | メソッド | Rust のテスト | Rust のファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|---|
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testEditsSurviveEveryKindOfCourseEditAndSaving | edits_survive_every_kind_of_course_edit_and_saving | mask_section_editing.rs | c066669 ＋ 4269adc | 652292d の「change D and W」・`diameter` の行は入れず、c066669 の「change R and W」・`radius` で書いた |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testEveryPartOfTheRandomChangesHasItsOwnTest | every_part_of_the_random_changes_has_its_own_test | mask_section_editing.rs | c066669 | Objective-C の実行時の型でテストの名前を数える行は、Rust の 4 つの部分の範囲を比べる形で代えた |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testInvalidSectionsAndValuesAreRefusedWithoutChangingTheEvent | invalid_sections_and_values_are_refused_without_changing_the_event | mask_section_editing.rs | c066669 | 652292d の `diameter` の行は入れず、c066669 の `radius` で書いた |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testMovingStartToOneOntoFourToSixOneEndAtATimeIsRefusedEitherWay | moving_start_to_one_onto_four_to_six_one_end_at_a_time_is_refused_either_way | mask_section_editing.rs | aa482bc | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testNoticesNameAddWhiteEditsThatCoverSectionsOrKeptAreasInEveryCourseSharingTheControl | notices_name_add_white_edits_that_cover_sections_or_kept_areas_in_every_course_sharing_the_control | mask_section_editing.rs | c066669 | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testRandomChangesMakeEveryKindOfChange | random_changes_make_every_kind_of_change | mask_section_editing.rs | c066669 | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testRandomEditsAndCourseChangesKeepTheEditListAndRegenerateTheWhitePart1 | random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part1 | mask_section_editing.rs | c066669（場面は Rust の乱数） | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testRandomEditsAndCourseChangesKeepTheEditListAndRegenerateTheWhitePart2 | random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part2 | mask_section_editing.rs | c066669（場面は Rust の乱数） | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testRandomEditsAndCourseChangesKeepTheEditListAndRegenerateTheWhitePart3 | random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part3 | mask_section_editing.rs | c066669（場面は Rust の乱数） | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testRandomEditsAndCourseChangesKeepTheEditListAndRegenerateTheWhitePart4 | random_edits_and_course_changes_keep_the_edit_list_and_regenerate_the_white_part4 | mask_section_editing.rs | c066669（場面は Rust の乱数） | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testRemovingABoundaryControlMovesTheBoundaryInwardAndDropsAnEmptiedSection | removing_a_boundary_control_moves_the_boundary_inward_and_drops_an_emptied_section | mask_section_editing.rs | c066669 ＋ da7f754 | なし |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testSectionsAndEditsAreAddedChangedReorderedToggledAndRemoved | sections_and_edits_are_added_changed_reordered_toggled_and_removed | mask_section_editing.rs | c066669 | なし |
| CourseEditorTests/MaskLinesTests.swift | MaskLinesTests | testMistakesNameTheirLine | mistakes_name_their_line | mask_lines.rs | c066669 | 652292d の `D=0` の行は入れず、c066669 の `R=0` で書いた |
| CourseEditorTests/MaskLinesTests.swift | MaskLinesTests | testNorthLineSymbolsApplyToEveryUnderlay | north_line_symbols_apply_to_every_underlay | mask_lines.rs | c066669 | なし |
| CourseEditorTests/MaskLinesTests.swift | MaskLinesTests | testStatementsBuildACourseWithSectionsEditsAndCourseChanges | statements_build_a_course_with_sections_edits_and_course_changes | mask_lines.rs | c066669 ＋ 4269adc | 652292d の `D=60`・`diameter` の行は入れず、c066669 の `R=`・`radius` で書いた |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testANewOverlapIsRefusedNamingTheChangedSectionInAnyCourse | a_new_overlap_is_refused_naming_the_changed_section_in_any_course | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testARangeCanBeAddedWhenFreeOneRowOrSharingABoundaryAndOtherwiseNamesTheFirstClashInCourseOrder | a_range_can_be_added_when_free_one_row_or_sharing_a_boundary_and_otherwise_names_the_first_clash_in_course_order | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testATroubledCourseTakesChangesThatAddNoProblem | a_troubled_course_takes_changes_that_add_no_problem | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testAnEndOfATroubledSectionMovesOnlyWhenTheResultIsClean | an_end_of_a_troubled_section_moves_only_when_the_result_is_clean | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testMovingAnEndStopsAtTheNearestNeighbourAndReportsIt | moving_an_end_stops_at_the_nearest_neighbour_and_reports_it | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testRangesCountForksAndLoopsAsElementsAndNeverStopOnThem | ranges_count_forks_and_loops_as_elements_and_never_stop_on_them | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testRemovingOneOfEachTwinPassesUntilTheCourseHasNoProblems | removing_one_of_each_twin_passes_until_the_course_has_no_problems | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testRemovingTheWideSectionOfThreeKeepsTheOldOverlapOfTheOtherTwo | removing_the_wide_section_of_three_keeps_the_old_overlap_of_the_other_two | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testShiftClickMovesTheStartAboveTheEndBelowAndTheNearerEndInside | shift_click_moves_the_start_above_the_end_below_and_the_nearer_end_inside | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testTheListMovesOneEndAndCarriesTheOtherWhenItOvertakesIt | the_list_moves_one_end_and_carries_the_other_when_it_overtakes_it | mask_range.rs | aa482bc | なし |
| CourseEditorTests/MaskRangeTests.swift | MaskRangeTests | testTheStartToOneAndTwoToThreeCaseMovesInTwoStepsAndShiftClickStops | the_start_to_one_and_two_to_three_case_moves_in_two_steps_and_shift_click_stops | mask_range.rs | aa482bc | なし |
| CourseEditorTests/PaperNoticeTests.swift | PaperNoticeTests | testAnEmptyWindowSitsInTheMiddleOfThePrintedArea | an_empty_window_sits_in_the_middle_of_the_printed_area | sheet_editing.rs | 79cdb4a | なし |
| CourseEditorTests/PrintAreaHandlesTests.swift | PrintAreaHandlesTests | testACornerMovesTwoSidesAndASideHandleMovesOne | a_corner_moves_two_sides_and_a_side_handle_moves_one | print_area_handles.rs | c066669 | なし |
| CourseEditorTests/PrintAreaHandlesTests.swift | PrintAreaHandlesTests | testAHandleCannotPullTheAreaSmallerThanTheMinimum | a_handle_cannot_pull_the_area_smaller_than_the_minimum | print_area_handles.rs | c066669 | なし |
| CourseEditorTests/PrintAreaHandlesTests.swift | PrintAreaHandlesTests | testAHandleWinsOverTheSideAndTheSideOverTheInside | a_handle_wins_over_the_side_and_the_side_over_the_inside | print_area_handles.rs | c066669 | なし |
| CourseEditorTests/PrintAreaHandlesTests.swift | PrintAreaHandlesTests | testMovingKeepsTheSize | moving_keeps_the_size | print_area_handles.rs | c066669 | なし |
| CourseEditorTests/PrintAreaHandlesTests.swift | PrintAreaHandlesTests | testThereAreHandlesOnTheFourCornersAndTheMiddleOfEachSide | there_are_handles_on_the_four_corners_and_the_middle_of_each_side | print_area_handles.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testAHandSetCircleKeepsItsHeightAndItsSymbolsInside | a_hand_set_circle_keeps_its_height_and_its_symbols_inside | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testANewWindowFitsTheSymbolsAsAnUnturnedCircleInTheFirstFreePlace | a_new_window_fits_the_symbols_as_an_unturned_circle_in_the_first_free_place | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testAWindowForACourseWithoutControlsStartsAsASixtyMillimetreHandSetCircleOnThePrintArea | a_window_for_a_course_without_controls_starts_as_a_sixty_millimetre_hand_set_circle_on_the_print_area | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testAWindowReachingPastTheReferenceMapIsNoticed | a_window_reaching_past_the_reference_map_is_noticed | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testAddingAWindowNeedsAChosenCourseWithoutForks | adding_a_window_needs_a_chosen_course_without_forks | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testChangingShapeOrCourseGoesBackToFittingTheSymbols | changing_shape_or_course_goes_back_to_fitting_the_symbols | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testDeletingACourseRemovesItsWindowsFromEverySheetButKeepsTheSheets | deleting_a_course_removes_its_windows_from_every_sheet_but_keeps_the_sheets | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testHandSetSizingStartsFromTheFittedFrameAndCannotShrinkBelowIt | hand_set_sizing_starts_from_the_fitted_frame_and_cannot_shrink_below_it | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testNewSheetsTakeTheFirstFreeDefaultNameOnALandscapeA4WithTitleAndNoCutLines | new_sheets_take_the_first_free_default_name_on_a_landscape_a4_with_title_and_no_cut_lines | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testOverlappingWindowsNameTheEarlierWindow | overlapping_windows_name_the_earlier_window | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testRenamingRefusesEmptyNamesAndNamesThatMakeTheSameFile | renaming_refuses_empty_names_and_names_that_make_the_same_file | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testTheTitleAndTheWindowBadgeCountForTheEdgeAndForOverlaps | the_title_and_the_window_badge_count_for_the_edge_and_for_overlaps | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testTurningAHandSetWindowOrForkingItsCourseLaterIsNoticedWithoutChangingTheWindow | turning_a_hand_set_window_or_forking_its_course_later_is_noticed_without_changing_the_window | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testTurningKeepsTheAngleBetweenZeroAndThreeHundredSixty | turning_keeps_the_angle_between_zero_and_three_hundred_sixty | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testWindowsCanBeReordered | windows_can_be_reordered | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetEditingTests.swift | SheetEditingTests | testWindowsTooCloseToThePaperEdgeAreNoticedButExactlyFiveMillimetresIsNot | windows_too_close_to_the_paper_edge_are_noticed_but_exactly_five_millimetres_is_not | sheet_editing.rs | c066669 | なし |
| CourseEditorTests/SheetPaperPressTests.swift | SheetPaperPressTests | testDraggingTheDialTurnsClockwiseAndSnapsToTheStep | dragging_the_dial_turns_clockwise_and_snaps_to_the_step | sheet_paper_press.rs | c066669 | なし |
| CourseEditorTests/SheetPaperPressTests.swift | SheetPaperPressTests | testTheDialWinsOverTheWindowOnlyWhenTheWindowIsSelected | the_dial_wins_over_the_window_only_when_the_window_is_selected | sheet_paper_press.rs | c066669 | なし |
| CourseEditorTests/SheetPaperPressTests.swift | SheetPaperPressTests | testTheLaterWindowWinsWhereWindowsOverlap | the_later_window_wins_where_windows_overlap | sheet_paper_press.rs | c066669 | なし |
| CourseEditorTests/SheetPaperPressTests.swift | SheetPaperPressTests | testTheNorthDialSitsBeyondTheOutlineInTheDirectionOfMapNorth | the_north_dial_sits_beyond_the_outline_in_the_direction_of_map_north | sheet_paper_press.rs | c066669 | なし |
| CourseEditorTests/SheetSpecificationTests.swift | SheetSpecificationTests | testAManualWindowGoesThroughTheSameMinimumAndCentreLimitsAsTheApp | a_manual_window_goes_through_the_same_minimum_and_centre_limits_as_the_app | specifications.rs | c066669 | なし |
| CourseEditorTests/SheetSpecificationTests.swift | SheetSpecificationTests | testAnUnknownCourseOrAClashingNameNamesTheSheetAndWindow | an_unknown_course_or_a_clashing_name_names_the_sheet_and_window | specifications.rs | c066669 | なし |
| CourseEditorTests/SheetSpecificationTests.swift | SheetSpecificationTests | testTheSheetsOfTheSpecificationReplaceTheProjectsSheetsInTheirOrder | the_sheets_of_the_specification_replace_the_projects_sheets_in_their_order | specifications.rs | c066669 | なし |
| CourseEditorTests/SheetSpecificationTests.swift | SheetSpecificationTests | testWindowsWithoutAPositionAreLaidOutWithoutOverlapping | windows_without_a_position_are_laid_out_without_overlapping | specifications.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testASplitCannotMoveOntoTheEndsOrOntoAnotherSplit | a_split_cannot_move_onto_the_ends_or_onto_another_split | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testASplitThatEndsUpLastIsDropped | a_split_that_ends_up_last_is_dropped | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testAWindowKeepsItsHandSetFrameWhenOnlyTheContentsOfItsRangeChange | a_window_keeps_its_hand_set_frame_when_only_the_contents_of_its_range_change | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testDeletingAControlWhoseVisitsAreBothSplitsPushesTheLaterOneFurtherOrDropsIt | deleting_a_control_whose_visits_are_both_splits_pushes_the_later_one_further_or_drops_it | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testForksAndSplitsRefuseEachOther | forks_and_splits_refuse_each_other | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testInsertingInsideARangeKeepsWindowsOnTheFirstPart | inserting_inside_a_range_keeps_windows_on_the_first_part | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testInsertingUsesTheDefaultMarkForTheKindAndContinuesTheNumbers | inserting_uses_the_default_mark_for_the_kind_and_continues_the_numbers | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testMovingASplitCarriesItsMarkNumberingAndWindows | moving_a_split_carries_its_mark_numbering_and_windows | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testRemovingASplitControlTogetherWithTheOneBeforeGivesTheSameResultInEitherOrder | removing_a_split_control_together_with_the_one_before_gives_the_same_result_in_either_order | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testRemovingASplitJoinsRangesAndMovesWindowsToTheJoinedRange | removing_a_split_joins_ranges_and_moves_windows_to_the_joined_range | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testReplacingAMapExchangeIsUndoneByOneMove | replacing_a_map_exchange_is_undone_by_one_move | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testWhereASplitCanGoIsDecidedByPositionNotKind | where_a_split_can_go_is_decided_by_position_not_kind | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitMenuTests | testTheSplitItemIsShownCheckedOrGreyedLikeTheCard | the_split_item_is_shown_checked_or_greyed_like_the_card | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitMenuTests | testTheSplitItemSitsJustAboveMakeFinishAndForkItemsAreGreyedOnASplitCourse | the_split_item_sits_just_above_make_finish_and_fork_items_are_greyed_on_a_split_course | split_ranges.rs | c066669 | 4bd81a0 の「円の切れ目をすべて消す」の行は入れず、c066669 の項目の並びで書いた |
| CourseEditorTests/SplitEditingTests.swift | SplitWindowTests | testANoticeForEachRangeNotOnAnySheetEvenWithAWholeCourseWindow | a_notice_for_each_range_not_on_any_sheet_even_with_a_whole_course_window | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitWindowTests | testArrangingPutsTheRangesNotOnAnySheetOnOneNewSheet | arranging_puts_the_ranges_not_on_any_sheet_on_one_new_sheet | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitWindowTests | testChangingTheCourseOfAWindowShowsTheWholeCourse | changing_the_course_of_a_window_shows_the_whole_course | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitWindowTests | testChoosingARangeFallsBackToFittingTheSymbols | choosing_a_range_falls_back_to_fitting_the_symbols | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitEditingTests.swift | SplitWindowTests | testTheNextWindowTakesTheFirstRangeNotOnAnySheetThenTheWholeCourse | the_next_window_takes_the_first_range_not_on_any_sheet_then_the_whole_course | split_ranges.rs | c066669 | なし |
| CourseEditorTests/SplitSpecificationTests.swift | SplitSpecificationTests | testARefusedSplitStopsWithItsCourseElementAndReasonAndChangesNothing | a_refused_split_stops_with_its_course_element_and_reason_and_changes_nothing | specifications.rs | c066669 | なし |
| CourseEditorTests/SplitSpecificationTests.swift | SplitSpecificationTests | testAWindowOfTheSheetSpecificationNamesItsSplitRangeByNumber | a_window_of_the_sheet_specification_names_its_split_range_by_number | specifications.rs | c066669 | なし |
| CourseEditorTests/SplitSpecificationTests.swift | SplitSpecificationTests | testSplitsGoInThroughTheEditingRulesWithTheirDefaults | splits_go_in_through_the_editing_rules_with_their_defaults | specifications.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testAGroupCheckHidesEverySymbolIncludingUnusedOnes | a_group_check_hides_every_symbol_including_unused_ones | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testAPartlyCheckedGroupShowsSomeAndItsCheckHidesTheRest | a_partly_checked_group_shows_some_and_its_check_hides_the_rest | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testAStoredCodeMissingFromTheMapGetsItsOwnRow | a_stored_code_missing_from_the_map_gets_its_own_row | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testAnOcadHiddenSymbolIsCountedButNeitherChosenNorPartOfTheState | an_ocad_hidden_symbol_is_counted_but_neither_chosen_nor_part_of_the_state | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testCopyingOverwritesTheChosenUnderlayAndLeavesTheWhiteContentAlone | copying_overwrites_the_chosen_underlay_and_leaves_the_white_content_alone | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testGroupsByHundredsWithNamesAndOutsideTheCategories | groups_by_hundreds_with_names_and_outside_the_categories | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testHidingNorthLinesOrSafetySymbolsGivesNotices | hiding_north_lines_or_safety_symbols_gives_notices | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testKeepOnlyAGroupHidesTheOtherCategoriesButKeepsNorthLinesAndOutsideTheCategories | keep_only_a_group_hides_the_other_categories_but_keeps_north_lines_and_outside_the_categories | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testKeepOnlyFallsBackToThe601SymbolsWhenNoNorthLinesAreChosen | keep_only_falls_back_to_the601_symbols_when_no_north_lines_are_chosen | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testRowsSpeakTheirStateAndTheWhiteColumnSaysWhenItHasNoEffect | rows_speak_their_state_and_the_white_column_says_when_it_has_no_effect | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testSearchMatchesCodePrefixAndNameAndTheGroupCheckOnlyTouchesVisibleRows | search_matches_code_prefix_and_name_and_the_group_check_only_touches_visible_rows | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testSummaries | summaries | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testTheStageWrapperDrawsEverythingOnStageOneAndWithTheToggle | the_stage_wrapper_draws_everything_on_stage_one_and_with_the_toggle | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testTheWhiteColumnRefusesACourseWithoutWhite | the_white_column_refuses_a_course_without_white | symbol_hiding_list.rs | c066669 | なし |
| CourseEditorTests/SymbolHidingListTests.swift | SymbolHidingListTests | testUnusedSymbolsAreHiddenUnlessAskedButStillCounted | unused_symbols_are_hidden_unless_asked_but_still_counted | symbol_hiding_list.rs | c066669 | なし |
| OmstrAppTests/EscapeEntryTests.swift | EscapeEntryTests | testEscapeClosesTheRowsASelectionOpenedButKeepsThePressedSheetRow | escape_closes_the_rows_a_selection_opened_but_keeps_the_pressed_sheet_row | document_w3d_upstream.rs | c066669 | なし |
| OmstrAppTests/MaskUndoTests.swift | MaskUndoTests | testTheModelListsNoticesForAddWhiteEditsOverTheSections | the_model_lists_notices_for_add_white_edits_over_the_sections | document_w3d_upstream.rs | c066669 | `AppHarness` で開く行は `DocumentState` を作る形にした。`app.undo()` は `undo()` にした |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testARowOpensTheSheetOnPaperAndLeavingThePageClosesItAndDropsTheWindow | a_row_opens_the_sheet_on_paper_and_leaving_the_page_closes_it_and_drops_the_window | sheet_state.rs | c066669 | `page == .sheets`・`sidebarPanels` の行（W4d）。開くページは `open_sheet_page` の戻り値で比べた |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testAddingAWindowNeedsAPlainCourseAndSelectsTheNewWindow | adding_a_window_needs_a_plain_course_and_selects_the_new_window | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testChangingTheSelectedWindowsCourseMovesTheTopCourseAlongAndUndoBringsItBack | changing_the_selected_windows_course_moves_the_top_course_along_and_undo_brings_it_back | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testDeletingTheOpenSheetClosesItAndUndoReopensItOnPaper | deleting_the_open_sheet_closes_it_and_undo_reopens_it_on_paper | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testFindingsKeepTheSheetOnPaperWithItsWindowAndNeitherStageNorTool | findings_keep_the_sheet_on_paper_with_its_window_and_neither_stage_nor_tool | sheet_state.rs | c066669 | `page == .findings` の行（W4d）。ページは `page_did_change` で知らせた |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testLeavingFindingsForAnotherStagePutsTheCanvasBackOnTheMap | leaving_findings_for_another_stage_puts_the_canvas_back_on_the_map | sheet_state.rs | c066669 | `page == .sheets` の行（W4d）。着くページは `change_stage` に渡した |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testMapKeepsThePageAndTheSelectedWindow | map_keeps_the_page_and_the_selected_window | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testPaperOpensTheFirstSheetWhenNoneWasOpenedAndIsRefusedWithoutSheets | paper_opens_the_first_sheet_when_none_was_opened_and_is_refused_without_sheets | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testReturningToOutputBringsBackTheSheetViewAndWindowUnlessTheCourseChanged | returning_to_output_brings_back_the_sheet_view_and_window_unless_the_course_changed | sheet_state.rs | c066669 | `page == .controls` の行（W4d）。段階の行き来は `change_stage` に行き先のページを渡した |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testRowsAndTheCourseWindowsLineNameThePaperWindowsAndThisCourse | rows_and_the_course_windows_line_name_the_paper_windows_and_this_course | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testSelectingAWindowSwitchesTheCourseAndChangingTheCourseDropsTheWindow | selecting_a_window_switches_the_course_and_changing_the_course_drops_the_window | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testSheetNoticesAreCountedInTheTopBarAndListedBeforeWarningsAndLeadToPaper | sheet_notices_are_counted_in_the_top_bar_and_listed_before_warnings_and_lead_to_paper | sheet_state.rs | c066669 | `waitForChecks` の行（W4a。知らせは `sheet_notices` で求めて引数で渡した） |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testTheSheetsPageShowsTheSheetsEvenWithoutACourse | the_sheets_page_shows_the_sheets_even_without_a_course | sheet_state.rs | c066669 | `showsEmptyCoursePage`・`sidebarPanels` の行（W4d）。ページは `page_did_change` で知らせた |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testTheToolIsRememberedPerViewAndFallsBackToSelectWhereItsDockLacksIt | the_tool_is_remembered_per_view_and_falls_back_to_select_where_its_dock_lacks_it | sheet_state.rs | c066669 | `dockSlots` の行は `PAPER_DOCK_TOOLS` と `tool_fits` で比べた（ドックの口の並びそのものは W4d） |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testUndoingADeleteOutsideOutputStaysInTheStageAndOpensTheSheetOnReturn | undoing_a_delete_outside_output_stays_in_the_stage_and_opens_the_sheet_on_return | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testUndoingAddSheetClosesTheSheetItOpened | undoing_add_sheet_closes_the_sheet_it_opened | sheet_state.rs | c066669 | なし |
| OmstrAppTests/SheetStateTests.swift | SheetStateTests | testWithoutNoticesTheTopBarShowsOnlyWarnings | without_notices_the_top_bar_shows_only_warnings | sheet_state.rs | c066669 | `waitForChecks` の行（W4a。全コースの検査の所見は空の一覧で渡した） |

## 上流が書き写した

| Swift のファイル | クラス | メソッド | Rust のテスト | Rust のファイル | 書き写した段 |
|---|---|---|---|---|---|
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testASectionLeftWithOneControlIsDroppedWhileAOneControlSectionStays | a_section_left_with_one_control_is_dropped_while_a_one_control_section_stays | mask_editing.rs | W3a-1（`docs/test-port/W3a-1.md`） |
| CourseEditorTests/MaskEditingTests.swift | MaskEditingTests | testSectionsSharingABoundaryDropOnlyTheOneLeftWithOneControl | sections_sharing_a_boundary_drop_only_the_one_left_with_one_control | mask_editing.rs | W3a-1（`docs/test-port/W3a-1.md`） |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testTakingASplitControlOffTheCourseMovesTheSplitToANeighbour | taking_a_split_control_off_the_course_moves_the_split_to_a_neighbour | split_editing.rs | W3a-1（`docs/test-port/W3a-1.md`） |
| CourseEditorTests/SplitEditingTests.swift | SplitEditingTests | testTakingOffAndDeletingCarryWindowsAndDropOnlyWhenNothingCanTakeTheSplit | taking_off_and_deleting_carry_windows_and_drop_only_when_nothing_can_take_the_split | split_editing.rs | W3a-1（`docs/test-port/W3a-1.md`） |

## 保留

無し。

| Swift のファイル | メソッド | 理由 | 引き取る段 |
|---|---|---|---|

## 不要

無し。`testEveryPartOfTheRandomChangesHasItsOwnTest` は Rust の場面の分け方を確かめる形で「書き写した」に入れた。

| Swift のファイル | メソッド | 理由 |
|---|---|---|

## 不要（ux4）

無し。範囲のテストファイルには、ux4 のコミットが足したメソッドも消したメソッドも無く、4bd81a0 は SplitMenuTests の期待の 1 行を変えただけだった。

## 確かめたほかのテストファイル

ddcd252 の `Tests/OmstrAppTests/` の割り当ての外の 16 ファイル（119 メソッド。ゴールプロンプトの数え方の通り、MaskUndoTests と EscapeEntryTests は割り当てた 1 ずつを除く）と、上流が W3d に回した 5 メソッド。優先 B（割り当ての外のモデルの検査の書き写し）は、優先 A の確かめとわざと壊す確かめに文脈を回すため削った。「近い確かめ」は、同じ規則をこの段の別のテストが確かめている物で、Swift のメソッドの書き写しではない。

| Swift のファイル（ddcd252 の `Tests/OmstrAppTests/`） | メソッド | 中身 | 扱い | 引き取る段 |
|---|---|---|---|---|
| SheetAndClassPagesTests.swift | testTheSheetPlusAddsAnOpenSheetAndOnlyTheOpenRowShowsItsSettings | 上流が W3d に回した物（優先 A） | 書き写した: `the_sheet_plus_adds_an_open_sheet_and_only_the_open_row_shows_its_settings`（`document_w3d_upstream.rs`）。パネルの開閉と `PressableWindow` の行は W4d | — |
| SheetAndClassPagesTests.swift | testTheWindowMenuMovesAndRemovesWithTheEndsDisabledAndTheSelectedWindowIsAForm | 上流が W3d に回した物（優先 A） | 書き写した: `the_window_menu_moves_and_removes_with_the_ends_disabled_and_the_selected_window_is_a_form`（`document_w3d_upstream.rs`）。選んだ窓の欄がフォームになる行（パネル）は W4d | — |
| DescriptionPanelTests.swift | testPlacingTheTableInACornerPutsItInsideTheMarginOfThePrintedPage | 上流が W3d に回した物（優先 A） | 書き写した: `placing_the_table_in_a_corner_puts_it_inside_the_margin_of_the_printed_page`（`document_w3d_upstream.rs`）。`DescriptionSheet`・`printedPage` から紙と変換を作る所は W5a（テストでは引数で渡した） | — |
| FindingsNavigationTests.swift | testAWhiteNoticeGoesToStage3AndSelectsTheHandEdit | 上流が W3d に回した物（優先 A） | 書き写した: `a_white_notice_goes_to_stage_3_and_selects_the_hand_edit`（`document_w3d_upstream.rs`）。手修正の選びの分だけ。ページの行は W3c の `go_to` の試験が持つ | — |
| NorthLineOmissionUITests.swift | testTheNoticeLeavesEveryListAtOnceAndComesBackAfterTheCheck | 上流が W3d に回した物（優先 A） | 書き写した: `the_notice_leaves_every_list_at_once_and_comes_back_after_the_check`（`document_w3d_upstream.rs`）。`waitForChecks`（裏の検査）は W4a。知らせは `sheet_notices` で求めて渡した | — |
| MaskEditingUITests.swift | testRowsChosenWithClickAndShiftClickBecomeASectionThatOneUndoRemoves | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskEditingUITests.swift | testAnyRowOfASectionSelectsItAndAClashingRangeCannotBeShown | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskEditingUITests.swift | testThePanelChangesTheRangeShapeAndSizeAndNamesTheSectionWhenRefusing | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskEditingUITests.swift | testTheFourHandEditsAreDrawnOnTheMapWithTheMouse | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskEditingUITests.swift | testMovingAControlRegeneratesTheWhiteAndKeepsTheEditsAndTheyAreSavedAndReopened | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskEditingUITests.swift | testNorthLineChoicesAndDrawnNorthLinesReachTheCanvasLayers | 描いた層が中心 | 書き写していない | WC |
| MaskShiftClickUITests.swift | testShiftClickWidensAndNarrowsTheSelectedSectionAndOneUndoReturnsIt | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskShiftClickUITests.swift | testShiftClickStopsAtTheNeighbourAndSaysWhatToDoInstead | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskShiftClickUITests.swift | testClickingAnEndRowThenAnOuterRowOffersTheRowsInstead | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskShiftClickUITests.swift | testTheOfferAfterAChangeElsewhereOnlySelectsTheRows | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskShiftClickUITests.swift | testARefusedMoveStillOffersTheRowsWithoutUndoing | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskShiftClickUITests.swift | testUndoSelectsTheSectionItChangedAndKeepsTheSelectionWhenNoSectionChanged | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskShiftClickUITests.swift | testTheNoteGoesAwayOnEscapeAMapPressOrAnotherCourse | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `releasing_a_press_on_the_map_clears_the_mask_rows_and_the_mask_note`・`changing_the_course_clears_the_mask_rows_the_mask_note_and_the_selected_window`（`document_wiring_w3d.rs`） | W4d |
| MaskListKeysUITests.swift | testArrowsMoveAndExtendTheRowsAndSkipForkRows | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskListKeysUITests.swift | testArrowsFromASectionStartRowsJustOutsideIt | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskListKeysUITests.swift | testReturnSelectsTheSectionOfTheRowsAndCyclesOnASharedRow | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskListKeysUITests.swift | testDeleteRemovesTheSelectedSectionFromTheListOrAnEmptyMap | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskListKeysUITests.swift | testTheMapRingsTheChosenRowsAndOutlinesTheSelectedSection | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskListKeysUITests.swift | testRevealingARowScrollsTheListBoxJustFarEnoughToShowIt | パネルが中心 | 書き写していない | W4d |
| MaskSectionCardTests.swift | testExtendingIntoTheNextSectionStopsWithoutChangingAnything | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskSectionCardTests.swift | testExtendingWritesOneChangeAndSaysSoInThePanel | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `in_the_white_stage_a_leg_click_adds_a_section_and_then_offers_to_extend_it`（`document_card.rs`） | W4d |
| MaskSectionCardTests.swift | testALegInsideAnySectionCannotTakeANewSectionAndNamesIt | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskSectionCardTests.swift | testALegThatLeavesTheMainLineCannotTakeOrExtendASection | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskWordingTests.swift | testTheInfoAndTheGuidesSayWhatTheDesignSays | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskWordingTests.swift | testATroubledCourseNamesTheSectionsAboveTheListWithoutAskingToRemoveThemByHand | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskWordingTests.swift | testShiftClickOnAReversedSectionAndACarriedClashSayHowToGoOn | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskWordingTests.swift | testTheRowMenuSelectsOrRemovesEachSectionOfTheRowAndShowsTheChosenRows | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MaskUndoTests.swift | testCourseEditsUndoWithoutTouchingTheEditListAndEachMaskEditUndoesOnItsOwn | 地図を押す形の文書の状態の検査 | W3a-2 が書き写した `course_edits_undo_without_touching_the_edit_list`（`document_course_state.rs`）。W3a-2 が外した手修正の取り消しの行は `every_white_edit_undoes_in_one_step_under_the_swift_name`（`document_undo_w3d.rs`）が引き取った | — |
| MaskUndoTests.swift | testTheModelListsNoticesForAddWhiteEditsOverTheSections | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| EscapeEntryTests.swift | testEscapeClosesTheInfoFirstThenFollowsTheOrderOfItsOrigin | 文書の状態の検査 | 書き写していない（優先 B は削った）。W3a-2 が W4a に振り分けた（情報の窓は TypeScript の状態） | W4a |
| EscapeEntryTests.swift | testEscapeClosesTheRowsASelectionOpenedButKeepsThePressedSheetRow | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| EscapeEntryTests.swift | testEscapeClosesTheMaskSectionRowAtTheStepThatClearsTheSelection | 文書の状態の検査 | W3a-2 が書き写した `escape_closes_the_mask_section_row_at_the_step_that_clears_the_selection`（`document_escape.rs`） | — |
| WhiteAndSpecialPagesTests.swift | testTheCourseRowsBecomeASectionFromThePanelButtonsAndThePanelMenuRemovesIt | パネルが中心 | 書き写していない | W4d |
| WhiteAndSpecialPagesTests.swift | testTheEditPlusMenuOffersEveryOperationAndShapeAndPicksTheDrawingTool | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| WhiteAndSpecialPagesTests.swift | testTheEditRowMenuMovesUpAndDownAndRemovesWithTheEndsDisabled | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| WhiteAndSpecialPagesTests.swift | testTheWhiteOpacityAndKeepClearExplanationsOpenFromTheirInfoButtons | パネルが中心 | 書き写していない | W4d |
| WhiteAndSpecialPagesTests.swift | testTheHidingNoteIsTheMapSymbolsPageHeaderInfoAndNoOtherPageHasOne | パネルが中心 | 書き写していない | W4d |
| WhiteAndSpecialPagesTests.swift | testTheSymbolHidingMenuCopiesAndClearsOnlyWhenSomethingIsHidden | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| WhiteAndSpecialPagesTests.swift | testTheCustomColorMenuMovesWithinItsTierAndRemoves | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| WhiteAndSpecialPagesTests.swift | testTheNorthLinePageSplitsThisCourseFromTheSharedSettings | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testCheckingASymbolOnThePageReachesTheCanvasAndTheSavedFileAndUndoesInOneStep | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testTheWhiteColumnIsPressableOnlyWhileTheWhiteShowsTheReducedMap | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testTheWhiteBoxSwitchesWhatTheWhiteShowsAndExplainsIt | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testACourseWithoutMaskSectionsHasNoWhiteColumnAndNoWhiteSwitch | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testAProjectWithOnlyAnImageUnderlaySaysOnlyOcadUnderlaysCanBeChosen | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testHidingASafetySymbolIsAWarningOnTheFirstLineAndTheWhiteSaysHowOcadPaintsIt | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testTheNorthLinePageSaysAnImageUnderlayKeepsItsNorthLines | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testCopyingToAnotherCourseOverwritesItsHiddenSymbols | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testDrawingHiddenSymbolsShowsANoticeOnBothBoxesWithoutChangingTheFile | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testTheMapSymbolsPageNeedsAChosenCourse | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testTheBadgeCountsTheUsedSymbolsHiddenOnTheScreenAndSwitchesDrawingEverything | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| MapSymbolsPanelTests.swift | testTheBadgeRisesAboveTheDockOnlyWhenItWouldOverlapIt | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testTheTreeKeysMoveOpenCloseSwitchColumnsAndCheck | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testSpaceDoesNothingWhereTheCheckCannotBePressed | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testRealKeysReachTheTreeAfterACheckIsPressed | パネルが中心 | 書き写していない | W4d |
| MapSymbolsPanelTests.swift | testFindInTheEditMenuMovesToTheSearchFieldOnlyOnTheMapSymbolsPage | パネルが中心 | 書き写していない | W4d |
| SymbolHidingCanvasTests.swift | testChangingTheHiddenSymbolsRedrawsTheUnderlayAndOnlyTheStagesThatHideUseThem | 描いた層が中心 | 書き写していない | WC |
| SymbolHidingCanvasTests.swift | testAnUnderlayWithoutNorthLinesStillGetsTheReducedMapLayer | 描いた層が中心 | 書き写していない | WC |
| SymbolHidingCanvasTests.swift | testHidingEveryNorthLineSymbolStillCountsAsAnUnderlayWithNorthLines | 描いた層が中心 | 書き写していない | WC |
| MapWindowTests.swift | testTheMapShowsOnlyWindowsOfTheTopBarCourseWithTheirTags | 文書の状態の検査 | 書き写していない（優先 B は削った） | WC-2（W4d から引き取った） |
| MapWindowTests.swift | testPressingTheWindowLineOpensTheSheetAndSelectsTheWindowOnTheMap | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `click_select_window_opens_the_sheets_page_and_selects_the_window`（`document_press.rs`） | W4d |
| MapWindowTests.swift | testWindowMarksAnswerOnlyTheSelectTool | 文書の状態の検査 | 書き写していない（優先 B は削った） | WC-2（W4d から引き取った） |
| MapWindowTests.swift | testTheWindowTagWinsOverACourseControlUnderIt | 文書の状態の検査 | 書き写していない（優先 B は削った） | WC-2（W4d から引き取った） |
| MapWindowTests.swift | testTheCentreOfASelectedManualWindowWinsOverTheCourseAndMovesWhatTheWindowShows | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `starting_a_move_on_a_window_a_print_area_or_the_description_table`（`document_press.rs`）・`map_drags_preview_without_history_and_commit_one_step_on_release`（`document_undo_w3d.rs`） | W4d |
| MapWindowTests.swift | testDraggingTheEdgeOfASelectedManualWindowOnTheMapResizesIt | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `starting_a_reshape_on_a_window_edge_or_a_print_handle`（`document_press.rs`）・`a_map_window_handle_reaches_three_and_a_half_times_the_pick_tolerance`（`document_wiring_w3d.rs`） | W4d |
| MapWindowTests.swift | testThreeOverlappingTagsOfOneSheetBecomeOneAndTheSelectedTagStandsApart | 文書の状態の検査 | 書き写していない（優先 B は削った） | WC-2（W4d から引き取った） |
| MapWindowTests.swift | testTwoOverlappingTagsStackInsteadOfMerging | 文書の状態の検査 | 書き写していない（優先 B は削った） | WC-2（W4d から引き取った） |
| MapWindowTests.swift | testTheRightClickMenuOnPaperDeletesTurnsNorthUpAndSwitchesSizing | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testTheDockOnPaperHoldsSelectAndWindowAndTheMapDockDoesNot | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `the_tool_is_remembered_per_view_and_falls_back_to_select_where_its_dock_lacks_it`（`sheet_state.rs`） | W4d |
| PaperViewTests.swift | testDraggingAWindowSelectsItMovesItAndUndoesAsOneStep | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `paper_drags_preview_without_history_and_commit_one_step_on_release`（`document_undo_w3d.rs`） | W4d |
| PaperViewTests.swift | testDraggingTheNorthDialTurnsTheSelectedWindowAndShiftSnapsTo15Degrees | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `dragging_the_dial_turns_clockwise_and_snaps_to_the_step`（`sheet_paper_press.rs`） | W4d |
| PaperViewTests.swift | testDraggingTheEmptyPaperPansAndDropsTheSelection | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testTheWindowToolAddsAWindowOfTheTopCourseWhereThePaperIsClicked | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testArrowsNudgeDeleteRemovesAndEscapeDropsTheSelectionThenTheTool | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testNudgingDoesNothingOnTheMapView | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testTheHintAndLegendFollowThePaperView | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testThePaperPictureIsBuiltInTheBackgroundAndKeyedByTheSheet | 紙の絵が中心 | 書き写していない | W5a |
| PaperViewTests.swift | testOtherToolKeysDoNothingOnPaper | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PaperViewTests.swift | testAWindowPushedOffThePaperCanBeSelectedAndDraggedBack | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testDraggingAHandleResizesTheAreaAndUndoPutsItBack | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `starting_a_reshape_on_a_window_edge_or_a_print_handle`（`document_press.rs`）・`the_description_table_and_the_print_area_undo_in_one_step_under_the_swift_name`（`document_undo_w3d.rs`） | W4d |
| PrintAreaWindowTests.swift | testDraggingTheSideBetweenHandlesMovesThatSide | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testDraggingInsideMovesTheWholeAreaEvenOverTheCourse | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testDraggingFromOutsideDrawsANewArea | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testClickingAHandleSaysToDrag | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testAnAutomaticAreaBecomesTheCoursesOwnWhenAHandleIsDraggedButInsideItANewAreaIsDrawn | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testOtherToolsDoNotSeeTheHandles | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testTheTableIsDrawnWhereThePaperHasItAndDraggingItMovesItsTopLeft | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `starting_a_move_on_a_window_a_print_area_or_the_description_table`（`document_press.rs`） | W4d |
| PrintAreaWindowTests.swift | testTheSelectToolAlsoDragsTheTableInStageFourButClicksDoNothing | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testAMovedTableShowsTheFreeCornerAndReplacingKeepsItsPositionWithTheNewCellSize | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintAreaWindowTests.swift | testTheTableCoversTheCourseBelowIt | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testTheCardCheckboxSplitsTheCourseReachesTheSavedFileAndOneUndoRemovesIt | パネルが中心 | 書き写していない | W4d |
| SplitUITests.swift | testTheCheckboxIsMissingOnTheStartTheFinishAndAllControlsAndGreyAtTheOpenEndsOfACourse | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testARepeatedControlNamesItsOrderAndARepeatedMapExchangeNamesItsSecondVisitInTheCardTitle | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testAMapExchangeThatIsNotSplitTellsTheSetterItPrintsOnOneSheet | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testForksAndSplitsGreyEachOtherOutWithTheirReasons | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testTheOutlineRowOpensTheSplitsPageAndAForkedCourseOnlyPointsToTheForksPage | パネルが中心 | 書き写していない | W4d |
| SplitUITests.swift | testAForkedCourseShowsOnlyTheReasonAndTheWayToTheForksPageOnTheSplitsPage | パネルが中心 | 書き写していない | W4d |
| SplitUITests.swift | testThePageChangesTheStartMarkAndNumberingIntoTheSavedFile | パネルが中心 | 書き写していない | W4d |
| SplitUITests.swift | testStoppingASplitOnThePageMovesItsWindowsToTheWholeCourse | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testPrintTargetsNameTheSheetAndWindowOrSayTheRangeIsOnNoSheet | パネルが中心 | 書き写していない。近い確かめ: `opening_a_print_target_from_the_splits_page_moves_to_the_output_stage_on_paper_with_the_window_selected`（`document_wiring_w3d.rs`） | W4d |
| SplitUITests.swift | testARangeOnNoSheetIsANoticeInTheFindingsAndTheTopBarAndLeadsToThePage | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitUITests.swift | testTheMoveButtonMovesTheSplitAndItsWindowFollows | パネルが中心 | 書き写していない | W4d |
| SplitUITests.swift | testTheMapMenuItemChecksAndSplitsTheCourse | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `the_toggle_split_menu_item_puts_in_and_takes_out_a_split`（`document_wiring_w3d.rs`） | W4d |
| SplitUITests.swift | testTheControlListShowsTheDividerUnderTheSplitRowAndTheInsertionMarkBelowIt | パネルが中心 | 書き写していない | W4d |
| SplitUITests.swift | testTheCanvasTagMergesSplitsAtOnePlaceAndOpensTheCardOfTheYoungestRange | 文書の状態の検査 | 書き写していない（優先 B は削った） | WC-2（W4d から引き取った） |
| SplitWindowUITests.swift | testChoosingARangeInTheWindowFieldChangesItAndGoesBackToFitting | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitWindowUITests.swift | testACourseWithoutSplitsOffersOnlyTheWholeCourseAndTheFieldIsGrey | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitWindowUITests.swift | testTheWindowListTitleTagsAndCourseLineNameTheSplitRange | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitWindowUITests.swift | testAddWindowNamesAndAddsTheYoungestUnplacedRangeThenTheWholeCourse | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `adding_a_window_needs_a_plain_course_and_selects_the_new_window`（`sheet_state.rs`。`add_window_title` の字句） | W4d |
| SplitWindowUITests.swift | testTheNoticeGoesAwayWhenEveryRangeHasAWindow | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| SplitWindowUITests.swift | testArrangingTheUnplacedRangesMakesOneSheetOpenInThePaperViewAndOneUndoRemovesIt | 文書の状態の検査 | 書き写していない（優先 B は削った） | W4d |
| PrintPaperTests.swift | testTheAutomaticFrameStartsFromTheDecidedAreaAndAPaperSizedAreaKeepsItsPaper | 文書の状態の検査 | 書き写していない（優先 B は削った） | W5a |
| PrintPaperTests.swift | testPullingTheAutomaticFrameInKeepsThePaperAndPullingItOutTakesTheSmallestPaperThatHoldsIt | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W5a |
| PrintPaperTests.swift | testThePaperNameFollowsTheHandleBeforeItIsReleased | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W5a |
| PrintPaperTests.swift | testThePanelNamesEveryPaperAndWarnsWhenNothingHoldsTheCourse | 文書の状態の検査 | 書き写していない（優先 B は削った） | W5a |
| PrintPaperTests.swift | testAManualAreaLargerThanA3KeepsItsFrameAndHandlesAndDarkensWhatIsNotPrinted | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W5a |
| PrintPaperTests.swift | testTheScreenTheWhiteThePdfAndTheOcadSettingPrintTheSameArea | PDF の書き出しが中心 | 書き写していない | W5a |
| PrintPaperTests.swift | testDraggingAControlKeepsTheAutomaticPaperUntilItIsReleased | 地図を押す形の文書の状態の検査 | 書き写していない（優先 B は削った） | W5a |
| PrintPaperTests.swift | testACourseThatDoesNotFitA3IsANoticeThatOpensThePrintAreaPage | 文書の状態の検査 | 書き写していない（優先 B は削った）。近い確かめ: `a_course_that_does_not_fit_a3_adds_one_to_the_total_notices`（`document_wiring_w3d.rs`。79cdb4a の `totalNotices` の 1 行） | W5a |

## Swift に無い確かめ

この段で足したテストのうち、Swift のメソッドを書き写した物でない物。黙って誤らないための確かめと、W3a-2 の残りを埋めた所を受け持つ。

| Rust のファイル | Rust のテスト |
|---|---|
| document_undo_w3d.rs | every_white_edit_undoes_in_one_step_under_the_swift_name |
| document_undo_w3d.rs | every_sheet_and_window_edit_undoes_in_one_step_under_the_swift_name |
| document_undo_w3d.rs | every_split_edit_undoes_in_one_step_under_the_swift_name |
| document_undo_w3d.rs | every_symbol_hiding_and_north_line_edit_undoes_in_one_step_under_the_swift_name |
| document_undo_w3d.rs | the_description_table_and_the_print_area_undo_in_one_step_under_the_swift_name |
| document_undo_w3d.rs | map_drags_preview_without_history_and_commit_one_step_on_release |
| document_undo_w3d.rs | paper_drags_preview_without_history_and_commit_one_step_on_release |
| document_undo_w3d.rs | undoing_a_sheet_edit_reopens_the_sheet_and_follows_the_selected_windows_course |
| document_undo_w3d.rs | undoing_on_the_white_page_selects_the_section_the_undo_brought_back |
| document_undo_w3d.rs | undoing_on_another_page_lets_go_of_a_section_the_undo_took_away |
| document_undo_w3d.rs | undoing_on_the_white_page_keeps_a_selected_section_the_undo_changed |
| document_undo_w3d.rs | undoing_on_the_white_page_selects_the_first_changed_section_in_course_order |
| document_wiring_w3d.rs | releasing_a_press_on_the_map_clears_the_mask_rows_and_the_mask_note |
| document_wiring_w3d.rs | changing_the_stage_clears_the_mask_rows_and_the_mask_note |
| document_wiring_w3d.rs | changing_the_course_clears_the_mask_rows_the_mask_note_and_the_selected_window |
| document_wiring_w3d.rs | an_empty_press_in_the_output_stage_lets_go_of_the_selected_window |
| document_wiring_w3d.rs | a_print_area_handle_reaches_two_and_a_half_times_the_pick_tolerance |
| document_wiring_w3d.rs | a_map_window_handle_reaches_three_and_a_half_times_the_pick_tolerance |
| document_wiring_w3d.rs | the_toggle_split_menu_item_puts_in_and_takes_out_a_split |
| document_wiring_w3d.rs | opening_a_print_target_from_the_splits_page_moves_to_the_output_stage_on_paper_with_the_window_selected |
| document_wiring_w3d.rs | showing_the_sheets_of_stage_four_from_the_splits_page_moves_to_the_output_stage_without_opening_a_sheet |
| document_wiring_w3d.rs | going_to_a_white_notice_selects_the_hand_edit_and_going_to_a_sheet_notice_opens_the_sheet_on_paper |
| document_wiring_w3d.rs | escape_closes_the_card_first_then_the_mask_rows |
| document_wiring_w3d.rs | the_white_list_sentences_read_as_the_swift_source |
| document_wiring_w3d.rs | the_paper_menu_and_the_arrange_title_read_as_the_swift_source |
| document_wiring_w3d.rs | a_course_that_does_not_fit_a3_adds_one_to_the_total_notices |
| mask_lines.rs | errors_from_editing_read_like_swifts_interpolation_and_the_operations_are_sorted |
| mask_lines.rs | a_crlf_ending_counts_as_two_lines_and_other_unicode_newlines_split_lines_too |
| mask_lines.rs | a_tab_does_not_separate_words_and_full_width_spaces_around_a_line_are_trimmed |
| mask_lines.rs | splitting_drops_empty_parts_and_non_numbers_like_swift |
| mask_lines.rs | a_point_swift_would_read_past_its_parts_is_a_mistake_on_its_line |
| mask_lines.rs | numbers_are_read_as_swift_reads_doubles_including_hexadecimal |
| mask_lines.rs | positions_that_are_not_finite_or_too_large_are_mistakes_and_fractions_are_cut_toward_zero |
| mask_lines.rs | section_positions_count_only_the_controls_of_the_course |
| mask_lines.rs | course_names_and_control_codes_match_under_canonical_equivalence |
| mask_range.rs | comparing_the_first_partner_values_would_refuse_removing_the_wide_section |
| mask_range.rs | mask_troubles_list_every_problem_in_the_order_of_the_sections |
| mask_section_editing.rs | mask_edit_errors_read_as_the_swift_texts |
| print_area_handles.rs | the_handles_run_row_by_row_from_the_low_side_without_the_centre |
| print_area_handles.rs | every_handle_is_hit_at_its_own_place_and_at_exactly_the_radius |
| print_area_handles.rs | a_point_as_near_two_handles_takes_the_earlier_one_in_the_list |
| print_area_handles.rs | each_side_is_hit_within_the_tolerance_and_the_left_is_looked_at_before_the_right |
| sheet_editing.rs | renaming_trims_newlines_and_zero_width_spaces_and_compares_names_under_canonical_equivalence |
| sheet_editing.rs | resizing_and_moving_the_map_centre_of_a_fitted_window_change_nothing |
| sheet_editing.rs | an_empty_window_without_a_print_area_or_a_map_sits_at_the_origin |
| sheet_editing.rs | touching_outlines_do_not_overlap_and_crossing_ones_do |
| sheet_editing.rs | the_first_free_place_on_an_empty_sheet_without_a_title_touches_the_clearance_corner |
| sheet_editing.rs | a_second_window_steps_right_by_two_millimetres_until_it_no_longer_overlaps |
| sheet_editing.rs | a_window_that_fits_nowhere_goes_to_the_middle_of_the_paper |
| sheet_editing.rs | the_title_and_the_badge_keep_a_new_window_away |
| sheet_editing.rs | a_sheet_with_cut_lines_places_by_the_cut_line_outline |
| sheet_editing.rs | every_sheet_edit_error_has_its_swift_message |
| sheet_editing.rs | edits_name_a_missing_sheet_or_window |
| sheet_editing.rs | an_empty_window_of_a_course_without_a_print_area_centres_on_its_finish_circles_not_on_the_map |
| sheet_editing.rs | a_title_on_the_clearance_corner_pushes_the_first_free_place_off_it |
| sheet_paper_press.rs | the_dial_reads_straight_down_as_half_a_turn_and_rounds_halves_away_from_zero |
| sheet_paper_press.rs | a_rectangle_dial_reaches_by_the_nearer_side |
| sheet_paper_press.rs | the_title_counts_from_its_low_edges_but_not_its_high_edges_and_only_when_drawn |
| sheet_paper_press.rs | the_dial_comes_before_the_title_and_the_badge_belongs_to_its_window |
| sheet_paper_press.rs | every_paper_press_target_is_named |
| specifications.rs | a_failed_sheet_specification_leaves_the_project_as_it_was |
| specifications.rs | sheet_specifications_skip_unknown_keys_find_courses_under_canonical_equivalence_and_refuse_fractional_ranges |
| specifications.rs | a_missing_split_range_names_the_sheet_by_its_own_number_not_the_range_number |
| specifications.rs | split_specifications_go_through_the_course_names_in_canonical_order |
| specifications.rs | split_specifications_find_courses_under_canonical_equivalence_and_count_elements_with_forks |
| split_ranges.rs | removing_a_control_that_is_not_a_split_is_refused |
| split_ranges.rs | taking_a_split_control_off_the_course_moves_the_split_to_a_neighbour_through_insert_split |
| split_ranges.rs | adding_a_window_for_each_range_clears_the_notices |
| split_ranges.rs | every_split_arrange_refusal_has_its_swift_reason |
| symbol_hiding_list.rs | copying_to_a_course_without_white_leaves_its_white_column_empty |
| symbol_hiding_list.rs | the_white_column_shows_codes_hidden_everywhere_as_implied_not_chosen |
| symbol_hiding_list.rs | search_and_codes_match_under_canonical_equivalence_and_ignore_case_in_names |
| value_texts_w3d.rs | every_hiding_column_has_the_title_of_the_swift_source |
| value_texts_w3d.rs | every_symbol_group_has_the_title_of_the_swift_source |
| value_texts_w3d.rs | every_hidden_symbols_badge_has_the_text_of_the_swift_source |
| value_texts_w3d.rs | every_description_corner_has_the_title_of_the_swift_source |
| value_texts_w3d.rs | every_symbol_hiding_notice_has_the_message_of_the_swift_source |
| document_press.rs | click_select_window_opens_the_sheets_page_and_selects_the_window（W3a-2 の試験の名前を替えた物） |
| document_card.rs | in_the_white_stage_a_leg_click_adds_a_section_and_then_offers_to_extend_it（W3a-2 の試験の名前を替えた物） |
| document_press.rs | starting_a_move_on_a_window_a_print_area_or_the_description_table（W3a-2 の試験の名前を替えた物） |
| document_press.rs | starting_a_reshape_on_a_window_edge_or_a_print_handle（W3a-2 の試験の名前を替えた物） |

## 移したほかのファイルの関数

計画の表の外のファイル（どれも c066669 の `Sources/OmstrApp/Model/`、`+MaskList`・`+MaskKeys`・`+MaskNames` は ddcd252）から移した物。どれも、ページの開閉を戻り値（`PageRequest`）に、ページを読む所を引数にした。

| Swift | Rust（`core/crates/omstr-edit/src/document_state/`） |
|---|---|
| `+Mask`・`+MaskTools`（区間と手修正の編集の包み、`selectedMaskSection`・`selectedMaskEdit`、`maskEventDidChange`、`maskSelectionAfterRevert`） | `mask_list.rs` |
| `+MaskList`・`+MaskKeys`・`+MaskNames`（行の選び、`clickMaskRow`、`moveMaskRows`、`returnInMaskList`、`deleteSelectedMaskSection`、`maskNote`・`maskRowsName`・`maskRowsClash`、`maskRowActions`、`maskTroubleNotices`、`maskGuideText`） | `mask_list.rs` |
| `+SymbolHiding`（記号を隠す編集、白の中身、隠した記号の札、写すと消す） | `symbol_hiding.rs` |
| `+Splits`・`+SplitWindows`（分け目の編集、`splitToggle`、`printTargets`・`openPrintTarget`、`setRange`、`windowName`・`nextWindowRangeNumber`、`arrangeUnplacedSplitRanges`） | `splits.rs` |
| `+Sheets`（`openSheetPage`・`selectWindow`・`showPaperView`・`showMapView`・`sheetsDidRevert`・`rememberOutputPlace`・`restoreOutputPlace`・`reconcileSheetState`、シートと窓の編集の包み） | `sheets.rs` |
| `Sidebar/SheetPanels.swift` の `sheetActions`・`windowActions`・`sheetRowSummary`・`courseWindowsLine`・`degreesText`・`addWindowTitle` | `sheet_rows.rs` |
| `+PaperPress`（紙の上の押し方、`nudgeSelectedWindow`・`deleteSelectedWindow`・`escapeOnPaper`、`paperMenu`、`setOmitsNorthLines` の置き場） | `paper_press.rs` |
| `+MapWindows` の規則の部分（`MapWindowHit`・`selectWindowOnMap`・`startMapWindowDrag`）・`MapPress+PrintArea`（`printAreaHit`・`startPrintAreaEdit`）・定義表の置き場（`placeDescriptions`・`startDescriptionMove`） | `map_windows.rs` |
| `+Pages` の `open(page:)`・`pageDidChange`・`isOnSheetPage` | `pages.rs` |
| `MapPress.swift` の `releaseClick` の `clearMaskList`、`.closeCard, .deselect` の段階 4 の窓の外し、`perform(_:click:)`・`released`・`startMove`・`startReshape` の W3d の腕 | `press.rs`・`gestures.rs`・`card.rs` |
| `DocumentModel+Stage.swift` の `stageDidChange` の `clearMaskList`、`toolFits` の紙の道具 | `stage.rs` |
| `DocumentModel+MapMenu.swift` の `run(_:on:)` の `.toggleSplit` | `menu.rs` |
| `cancelOnEscape` の `maskRows` の段（7206ee1） | `escape.rs` |

## 移さなかった関数と行き先

| Swift | 行き先 | 理由 |
|---|---|---|
| `mapWindowTags`・`mapWindowTagHit`（札の並べ方と当たり） | W4d | 画面の字の大きさに頼る |
| `revealMaskRow`・`maskListScrollTarget`（行へのスクロール） | W4d | 0badc35・cd388ae のスクロールの部分。画面の状態 |
| `selectedMaskOutline`・`maskRowPoints`・`CanvasOverlay+MaskList` | WC | 描き方 |
| `northLineOptions`・`+NorthLines` の文と行 | W4d・W5b | 画面の選択肢と北の線の文 |
| `printedPage`・`DescriptionSheet`・`editablePrintArea`（7d2b7da） | W5a | 紙の寸法と定義表の大きさは引数で受けた |
| `paperImage`・`requestPaperPicture` | W5a | 紙の絵 |
| `sizeText(of:)`・`millimetresText`・`addWindowHelp`・`canvasStatus`・`canvasLegend` | W4d | 画面の文 |
| `isCheckingEveryCourse`・`paperNoticesOfEveryCourse`（裏の検査） | W4a | 全コースの検査を裏で回す |
| `rangeChoices`（窓の分割範囲の選択肢）・`symbolHidingActions`（行のメニュー） | W4d | 画面の選択肢とメニュー。規則の `set_range`・`copy_symbol_hiding`・`clear_symbol_hiding` は移した |
| `sidebarPanels`・`showsEmptyCoursePage`・`page`・`dockSlots` | W4d | ページとパネルは TypeScript が持つ |
