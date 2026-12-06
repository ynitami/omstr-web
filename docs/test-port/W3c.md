# W3c テストの書き写し

数えた元は、ddcd252 の 64 メソッド（c066669 の 59 と、79cdb4a の `PaperNoticeTests` の 5）。振り分けは、書き写した 59、上流が書き写した 3、保留 2、不要（ux4） 0 で、合わせて 64。

Rust のテストはどれも `core/crates/omstr-edit/tests/` にある。「期待の元」が「c066669 ＋ 79cdb4a」の物は、c066669 の期待に 79cdb4a の行（紙の知らせの鍵）を足して写した。

## 書き写した

| Swift のファイル | クラス | メソッド | Rust のテスト | Rust のファイル | 期待の元 | 外した行と引き取る段 |
|---|---|---|---|---|---|---|
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testARelayClassGetsLegsSeededFromItsCourseAndCanGoBackToIndividual | a_relay_class_gets_legs_seeded_from_its_course_and_can_go_back_to_individual | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testDeletingAClassOrItsCourseLeavesTheRestAlone | deleting_a_class_or_its_course_leaves_the_rest_alone | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testDeletingAClassTakesItsTeamsAndCompetitorsWithIt | deleting_a_class_takes_its_teams_and_competitors_with_it | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testMovingATeamOrCompetitorRenumbersItAndDropsItsAssignment | moving_a_team_or_competitor_renumbers_it_and_drops_its_assignment | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testOneCourseCanCarrySeveralClassesAndEachClassHasOneCourse | one_course_can_carry_several_classes_and_each_class_has_one_course | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testRenamingTrimsTheNameAndRefusesEmptyOrDuplicateNames | renaming_trims_the_name_and_refuses_empty_or_duplicate_names | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testShorteningARelayDropsAssignmentsOfRemovedLegsAndGoingIndividualDropsTeams | shortening_a_relay_drops_assignments_of_removed_legs_and_going_individual_drops_teams | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testTeamAndCompetitorCountsGrowAndShrinkFromTheEnd | team_and_competitor_counts_grow_and_shrink_from_the_end | class_editing.rs | c066669 | なし |
| CourseEditorTests/ClassEditingTests.swift | ClassEditingTests | testUnknownClassesAndCoursesAreRefused | unknown_classes_and_courses_are_refused | class_editing.rs | c066669 | なし |
| CourseEditorTests/CourseChecksRuleSetTests.swift | CourseChecksRuleSetTests | testAnUnbundledRuleSetIsReportedInsteadOfSilentlyCheckingNothing | an_unbundled_rule_set_is_reported_instead_of_silently_checking_nothing | course_checks.rs | c066669 | なし |
| CourseEditorTests/CourseChecksRuleSetTests.swift | CourseChecksRuleSetTests | testTheIndividualForkWarningComesOnlyFromVersionTwo | the_individual_fork_warning_comes_only_from_version_two | course_checks.rs | c066669 | なし |
| OmstrAppTests/EveryCourseFindingsTests.swift | EveryCourseFindingsTests | testAnEditReplacesTheListWithTheEditedEvent | an_edit_replaces_the_list_with_the_edited_event | paper_notices.rs | c066669 | なし |
| OmstrAppTests/EveryCourseFindingsTests.swift | EveryCourseFindingsTests | testTheListCoversEveryCourseAndCountsASharedControlOnce | the_list_covers_every_course_and_counts_a_shared_control_once | paper_notices.rs | c066669 | なし |
| CourseEditorTests/FindingDestinationsTests.swift | FindingDestinationsTests | testAControlFindingGoesToStage2InTheCurrentCourseWhenThatCourseHasIt | a_control_finding_goes_to_stage_2_in_the_current_course_when_that_course_has_it | finding_stages.rs | c066669 | なし |
| CourseEditorTests/FindingDestinationsTests.swift | FindingDestinationsTests | testEachKindOfObjectHasItsOwnStageAndLabel | each_kind_of_object_has_its_own_stage_and_label | finding_stages.rs | c066669 | なし |
| CourseEditorTests/FindingStagesTests.swift | FindingStagesTests | testClassAndAssignmentFindingsGoToOutputAndTheRestToCourse | class_and_assignment_findings_go_to_output_and_the_rest_to_course | finding_stages.rs | c066669 ＋ 79cdb4a | なし |
| CourseEditorTests/FindingStagesTests.swift | FindingStagesTests | testEveryRuleRowAndEveryNoticeHasAStage | every_rule_row_and_every_notice_has_a_stage | finding_stages.rs | c066669 ＋ 79cdb4a | なし |
| CourseEditorTests/FindingStagesTests.swift | FindingStagesTests | testOnlyWarningsCountAndOnlyTheirOwnStage | only_warnings_count_and_only_their_own_stage | finding_stages.rs | c066669 | なし |
| CourseEditorTests/FindingStagesTests.swift | FindingStagesTests | testTheCourseStageIsCompleteWithoutWarningsAndWithAStartAndFinishInEveryCourse | the_course_stage_is_complete_without_warnings_and_with_a_start_and_finish_in_every_course | finding_stages.rs | c066669 | なし |
| CourseEditorTests/FindingStagesTests.swift | FindingStagesTests | testTheMapStageNeedsAReferenceMapAndLatitudeAndLongitude | the_map_stage_needs_a_reference_map_and_latitude_and_longitude | finding_stages.rs | c066669 | なし |
| CourseEditorTests/FindingStagesTests.swift | FindingStagesTests | testTheOutputStageIsCompleteWhenEveryClassHasACourse | the_output_stage_is_complete_when_every_class_has_a_course | finding_stages.rs | c066669 | なし |
| CourseEditorTests/FindingSummaryTests.swift | FindingSummaryTests | testACancelledCheckOfEveryCourseStopsInsteadOfFinishing | a_cancelled_check_of_every_course_stops_instead_of_finishing | course_checks.rs | c066669 | なし |
| CourseEditorTests/FindingSummaryTests.swift | FindingSummaryTests | testAForkCopyOfAControlMapsBackToTheControl | a_fork_copy_of_a_control_maps_back_to_the_control | course_checks.rs | c066669 | なし |
| CourseEditorTests/FindingSummaryTests.swift | FindingSummaryTests | testASharedLegThroughAForbiddenAreaCountsOnce | a_shared_leg_through_a_forbidden_area_counts_once | course_checks.rs | c066669 | なし |
| CourseEditorTests/FindingSummaryTests.swift | FindingSummaryTests | testAnEmptySharedDescriptionCountsOnceAndNamesBothCourses | an_empty_shared_description_counts_once_and_names_both_courses | course_checks.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testAControlBecomesALoopCentreAndBackAgain | a_control_becomes_a_loop_centre_and_back_again | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testAForkPutInTheCourseGetsControlsInEachBranchAndTwoVariations | a_fork_put_in_the_course_gets_controls_in_each_branch_and_two_variations | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testAForkRunTwiceInARelayLegIsAShapeNotice | a_fork_run_twice_in_a_relay_leg_is_a_shape_notice | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testBranchesCanBeAddedReorderedAndRemovedButNotTheLastOne | branches_can_be_added_reordered_and_removed_but_not_the_last_one | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testControlsInBranchesAreFoundByTheirRepeatedIDs | controls_in_branches_are_found_by_their_repeated_ids | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testNestingBeyondTheLimitIsReportedAtEditTime | nesting_beyond_the_limit_is_reported_at_edit_time | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testTheShownVariationFollowsTheChosenBranch | the_shown_variation_follows_the_chosen_branch | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testTheStructureListsBranchesUnderTheirForkWithLetters | the_structure_lists_branches_under_their_fork_with_letters | fork_editing_notices.rs | c066669 | なし |
| CourseEditorTests/ForkTreeTests.swift | ForkTreeTests | testABranchWithoutControlsIsShownAsTheLegItSkips | a_branch_without_controls_is_shown_as_the_leg_it_skips | fork_tree.rs | c066669 | なし |
| CourseEditorTests/ForkTreeTests.swift | ForkTreeTests | testALoopIsABoxThatCanBeUnmadeAndARepeatedForkShowsNoBranches | a_loop_is_a_box_that_can_be_unmade_and_a_repeated_fork_shows_no_branches | fork_tree.rs | c066669 | なし |
| CourseEditorTests/ForkTreeTests.swift | ForkTreeTests | testChoosingABranchKeepsWhatTheOtherForksShow | choosing_a_branch_keeps_what_the_other_forks_show | fork_tree.rs | c066669 | なし |
| CourseEditorTests/ForkTreeTests.swift | ForkTreeTests | testControlsOutsideTheCourseCanBeLeftOffTheViewAndThePick | controls_outside_the_course_can_be_left_off_the_view_and_the_pick | fork_tree.rs | c066669 | なし |
| CourseEditorTests/ForkTreeTests.swift | ForkTreeTests | testTheRepresentativeShowsTheOtherBranchAsLegsAndControlsThatCanBePressed | the_representative_shows_the_other_branch_as_legs_and_controls_that_can_be_pressed | fork_tree.rs | c066669 | なし |
| CourseEditorTests/ForkTreeTests.swift | ForkTreeTests | testTheTreeGroupsControlsAroundTheForkBoxWithBranchLengthsAndMenus | the_tree_groups_controls_around_the_fork_box_with_branch_lengths_and_menus | fork_tree.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testAChosenUnusedSymbolStopsDrawnLinesInTheWhiteAsTheExportDoes | a_chosen_unused_symbol_stops_drawn_lines_in_the_white_as_the_export_does | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testAnOmittingCourseIsNeverNoticed | an_omitting_course_is_never_noticed | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testHidingTheNorthLineSymbolEverywhereStopsTheUnderlayLineNotice | hiding_the_north_line_symbol_everywhere_stops_the_underlay_line_notice | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testNoSpacingOrTrueNorthWithoutGeoreferencingGivesNoDrawnLineNotice | no_spacing_or_true_north_without_georeferencing_gives_no_drawn_line_notice | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testNorthLineSymbolsThatTheMapDoesNotUseAreNotNoticed | north_line_symbols_that_the_map_does_not_use_are_not_noticed | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testOnlyTurnedWindowsAreNoticed | only_turned_windows_are_noticed | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testStageOneNeverDrawsTheOmittedLinesButTheHiddenSymbolToggleDoesInLaterStages | stage_one_never_draws_the_omitted_lines_but_the_hidden_symbol_toggle_does_in_later_stages | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testTheMessageAndTagSayTheNorthCanBeTold | the_message_and_tag_say_the_north_can_be_told | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testTheToggleIsOneEditThatCanBeUndone | the_toggle_is_one_edit_that_can_be_undone | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testUnknownOrNonOcadUnderlaysAloneAreNotNoticed | unknown_or_non_ocad_underlays_alone_are_not_noticed | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testUnreadUnderlaysGiveNoNorthLineNotice | unread_underlays_give_no_north_line_notice | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/NorthLineNoticeTests.swift | NorthLineNoticeTests | testWholeMapDrawnLinesAreNoticedWithoutUnderlayLines | whole_map_drawn_lines_are_noticed_without_underlay_lines | sheet_notices.rs | c066669 | なし |
| CourseEditorTests/PaperNoticeTests.swift | PaperNoticeTests | testACourseThatDoesNotFitA3LandscapeGetsOneNoticeThatLeadsToThePrintAreaPage | a_course_that_does_not_fit_a3_landscape_gets_one_notice_that_leads_to_the_print_area_page | paper_notices.rs | 79cdb4a | なし |
| CourseEditorTests/PaperNoticeTests.swift | PaperNoticeTests | testACourseThatFitsGetsNoNoticeAndALargerScaleCanMakeItFit | a_course_that_fits_gets_no_notice_and_a_larger_scale_can_make_it_fit | paper_notices.rs | 79cdb4a | なし |
| CourseEditorTests/PaperNoticeTests.swift | PaperNoticeTests | testAManualAreaLargerThanA3LandscapeGetsItsOwnMessage | a_manual_area_larger_than_a3_landscape_gets_its_own_message | paper_notices.rs | 79cdb4a | なし |
| CourseEditorTests/PaperNoticeTests.swift | PaperNoticeTests | testEveryCourseNoticesCarryThePaperNotices | every_course_notices_carry_the_paper_notices | paper_notices.rs | 79cdb4a | なし |
| CourseEditorTests/RelaySpecificationTests.swift | RelaySpecificationTests | testAMassStartLineBuildsAnIndividualCourseAndNumberedCompetitors | a_mass_start_line_builds_an_individual_course_and_numbered_competitors | relay_specification.rs | c066669 | なし |
| CourseEditorTests/RelaySpecificationTests.swift | RelaySpecificationTests | testASpecificationBuildsForksLoopsLegCoursesAndTeamsFromTheProjectControls | a_specification_builds_forks_loops_leg_courses_and_teams_from_the_project_controls | relay_specification.rs | c066669 | なし |
| CourseEditorTests/RelaySpecificationTests.swift | RelaySpecificationTests | testMassStartMistakesAreReportedWithTheirLine | mass_start_mistakes_are_reported_with_their_line | relay_specification.rs | c066669 | なし |
| CourseEditorTests/RelaySpecificationTests.swift | RelaySpecificationTests | testMistakesAreReportedWithTheirLine | mistakes_are_reported_with_their_line | relay_specification.rs | c066669 | なし |

## 上流が書き写した

| Swift のファイル | クラス | メソッド | Rust のテスト | Rust のファイル | 写した段 |
|---|---|---|---|---|---|
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testIndirectCyclesThroughAnotherForkAreRefusedToo | indirect_cycles_through_another_fork_are_refused_too | fork_editing.rs | W3a-1 |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testPuttingAForkInsideItsOwnBranchIsRefusedAndLeavesTheEventAlone | putting_a_fork_inside_its_own_branch_is_refused_and_leaves_the_event_alone | fork_editing.rs | W3a-1 |
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testRemovingTheLastUseOfAForkDropsItFromTheEvent | removing_the_last_use_of_a_fork_drops_it_from_the_event | fork_editing.rs | W3a-1 |

## 保留

| クラス | メソッド | 理由 | 引き取る段 |
|---|---|---|---|
| EveryCourseFindingsTests | testClosingTheDocumentStopsItsCheckOfEveryCourse | 文書を閉じる流れが中心で、裏で回す検査は Worker が受け持つ | W4a |
| PaperNoticeTests | testAnEmptyWindowSitsInTheMiddleOfThePrintedArea | SheetEditing の emptyWindowCenter を使う。移した関数だけでは通せない | W3d |

## 不要（ux4）

空。範囲のテストファイルに触る ux4 のコミットが無く、c066669 の 59 メソッドは ddcd252 に全部ある。

## 確かめたほかのテストファイル

`c066669/Tests/OmstrAppTests/` の W3c が移す振る舞いを確かめる物。扱いは、書き写した Rust のテスト名か、引き取る段。メソッドの名前と本文の見出しから振り分け、窓・パネル・ページの開閉・地図の位置・描画が中心の物は W4 と書いた。

| Swift のファイル | メソッド | 扱い |
|---|---|---|
| OmstrAppTests.swift | testCreatesRenamesAssignsAndDeletesClassesWithUndoAndKeepsThemOnReopen | 書き写した: creates_renames_assigns_and_deletes_classes_with_undo_and_keeps_them_on_reopen（開き直しは `ProjectFormat` の書き読み） |
| OmstrAppTests.swift | testOpensConvertedSubjectCoursesAndChecksThem | 保留（W4a 以降。持ち主の実データ `OMSTR_SUBJECT_PROJECT` を使うため使わない） |
| OmstrAppTests.swift | testPlacesSpecialSymbolsAndSetsPrintScaleClimbAndArea（外した行） | 書き写した: places_special_symbols_and_sets_print_scale_climb_and_area_settings |
| StageTests.swift | testTheRailCountsWarningsOfEveryCourseOnceAndTicksFinishedStages | 書き写した: the_rail_counts_warnings_of_every_course_once_and_ticks_finished_stages |
| DescriptionFieldTests.swift | testARowWithoutAFeatureCarriesTheWarning | 書き写した: a_row_without_a_feature_carries_the_warning |
| FindingMarkerTests.swift | testMarksTheMapOnlyWhereALegMeetsAFeature | W4（地図の印の描画が中心） |
| FindingsNavigationTests.swift | testTheTopBarOpensTheFindingsPageInEveryStageWithoutLeavingIt | W4a（ページの開閉） |
| FindingsNavigationTests.swift | testAControlFindingSaysWhereItGoesAndSelectsTheControlInStage2 | 書き写した: every_finding_target_goes_to_its_stage_course_card_and_focus、each_kind_of_object_has_its_own_stage_and_label |
| FindingsNavigationTests.swift | testAFindingOfAnotherCourseNamesThatCourseAndSwitchesToIt | 書き写した: going_to_a_finding_in_another_course_switches_the_course_before_entering_the_stage |
| FindingsNavigationTests.swift | testAForkFindingOpensTheTreeAtThatFork | 書き写した（`focused_fork` の部分）: every_finding_target_goes_to_its_stage_course_card_and_focus。木を開く画面は W4a |
| FindingsNavigationTests.swift | testARelayClassFindingPicksThatClassInTheAssignmentPanel | 書き写した（段階と戻り値の `assignment_class`）: every_finding_target_goes_to_its_stage_course_card_and_focus。パネルは W4a |
| FindingsNavigationTests.swift | testAWhiteNoticeGoesToStage3AndSelectsTheHandEdit | 書き写した（段階と戻り値の `mask_edit`）: every_finding_target_goes_to_its_stage_course_card_and_focus。手修正の選択は W3d |
| ForkEditingUITests.swift | testClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolidWhileTheOtherIsDashedAndFaint | W4（描画が中心。枝への置き方は W3a-2 が書き写した） |
| ForkEditingUITests.swift | testEveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen | 書き写した（取り消し）: every_fork_tree_edit_changes_the_document_carries_its_swift_name_and_is_undone_by_one_undo。開き直しは fork_nesting_limit.rs の書き読み |
| ForkEditingUITests.swift | testACyclicEditIsRefusedWithAReasonAndAnEmptyLoopBranchIsNotedAtOnce | 書き写した: a_refused_edit_leaves_the_message_alone、an_edit_that_changes_the_document_sets_the_notice_message_and_a_later_clean_edit_clears_it |
| ForkEditingUITests.swift | testDeletingAControlInsideABranchTakesItOutOfThatBranch | W3a-2 が書き写した範囲（`delete_selection`）。W3c は変えていない |
| ForkEditingUITests.swift | testARelayClassGetsLegsAndTeamAssignmentsWithReasonsWhenImpossible | 書き写した: an_unassignable_class_is_refused_with_its_reasons_and_leaves_the_document_alone、building_assignments_creates_entrants_and_one_undo_removes_them |
| ForkEditingUITests.swift | testAMassStartClassAssignsCompetitorsAndWritesAMapForEachUsedVariation | W5a（割り当ての PDF）。割り当ての部分は building_assignments_creates_entrants_and_one_undo_removes_them |
| ForkEditingUITests.swift | testTheSidebarShowsTheForkPanelsForAForkedCourseAndTheyDraw | W4（画面） |
| ForkTreeWindowTests.swift | testPressingABranchMakesItThePlacementAndTheRepresentative | W4a（`is_placement`・`representative_label_text` は移した） |
| ForkTreeWindowTests.swift | testPressingAnEmptyBranchMakesItThePlacementSoTheNextControlStartsIt | W4a（同上） |
| ForkTreeWindowTests.swift | testEveryButtonAndMenuOfTheOldForkPanelsCanStillBeReached | W4（画面）。命令の実行は every_fork_tree_edit_changes_the_document_carries_its_swift_name_and_is_undone_by_one_undo |
| ForkTreeWindowTests.swift | testAForkThatOnlyAnotherCourseHasGoesAfterThePlacement | W4a（`other_forks`・`insert_existing_fork_at_placement` は移した。テストは区切り後の残り） |
| ForkTreeWindowTests.swift | testTheSettingForControlsOutsideTheCourseLivesOnTheControlsPageOnly | W4（画面） |
| ForkTreeWindowTests.swift | testTheWhitePageSaysTheOverviewHasNoWhiteOnItsFirstLine | W4（画面） |
| ForkTreeWindowTests.swift | testTheBranchLengthNoticeIsShownUnderTheTree | 書き写した（行の中身）: the_branch_length_notice_lines_are_the_messages_of_the_branch_length_rule。表示は W4 |
| NoticeTagPlacementTests.swift | testTheTagGoesRightTopThenLeftTopThenBelow | W4（札の置き場所） |
| NoticeTagPlacementTests.swift | testEachPlacementKeepsTheGapFromTheWindow | W4（札の置き場所） |
| RuleSetNoticeTests.swift | testAVersionOneProjectStaysOnVersionOneAndIsToldAboutVersionTwo | 書き写した: switching_the_rule_set_is_one_undoable_edit_named_after_the_version、rule_set_notice_texts_read_as_swift_wrote_them |
| RuleSetNoticeTests.swift | testSwitchingToVersionTwoIsUndoableAndKeptOnReopen | 書き写した: switching_the_rule_set_is_one_undoable_edit_named_after_the_version（開き直しは書き読みの round trip で W4a が確かめる） |
| RuleSetNoticeTests.swift | testAProjectNamingAnUnbundledRuleSetSaysSoOnOpen | 書き写した: rule_set_notice_texts_read_as_swift_wrote_them |
| RuleSetNoticeTests.swift | testANewProjectUsesVersionTwoAndHasNoNotice | 書き写した: a_new_project_uses_version_two_and_has_no_rule_set_notice |
| SheetAndClassPagesTests.swift | testTheSheetPlusAddsAnOpenSheetAndOnlyTheOpenRowShowsItsSettings | W3d・W4（シート） |
| SheetAndClassPagesTests.swift | testTheWindowMenuMovesAndRemovesWithTheEndsDisabledAndTheSelectedWindowIsAForm | W3d・W4（窓） |
| SheetAndClassPagesTests.swift | testOneClassRowOpensAtATimeWithItsRelayLegsAndItIsTheAssignmentClass | W4a（開いたクラスは表示の状態） |
| SheetAndClassPagesTests.swift | testATeamIsOneAssignmentRowWithItsLegsJoinedAndItsMenuChangesTheClass | 書き写した（行の組み立て）: building_assignments_creates_entrants_and_one_undo_removes_them、every_class_edit_carries_its_swift_name_and_is_undone_by_one_undo。メニューは W4 |
| SheetAndClassPagesTests.swift | testTheAssignmentRefusalIsOneLineUnderTheBuildButton | 書き写した: an_unassignable_class_is_refused_with_its_reasons_and_leaves_the_document_alone。表示は W4 |
| NorthLineOmissionUITests.swift | testThePageToggleReachesTheSavedFileAndUndoesInOneStep | 書き写した: the_toggle_is_one_edit_that_can_be_undone（書き読みは W4a） |
| NorthLineOmissionUITests.swift | testWithoutACourseThePageHasNoCourseBoxAndNoSharedHeading | W4（画面） |
| NorthLineOmissionUITests.swift | testTheOmittedRowsNameTheNorthLineSymbolsOfEachOcadUnderlay | W4（画面。`NorthLineOmission::name` の端は the_underlay_name_in_a_north_line_notice_is_the_last_path_component） |
| NorthLineOmissionUITests.swift | testTheWindowFieldShowsTheNoticeAndTheButtonTurnsItIntoTheOmittingLine | W3d・W4（窓の欄） |
| NorthLineOmissionUITests.swift | testTheChangedWindowsTextIsOneRunOrSkipsAndNamesOtherSheets | W3d・W4（文の組み立ては窓の欄） |
| NorthLineOmissionUITests.swift | testTypingAnAngleThenPressingTheButtonStillUndoesTheToggleInOneStep | W4（入力欄） |
| NorthLineOmissionUITests.swift | testTheNorthLinePageLinkGoesToStageThreeWithTheWindowCourse | W4a（ページの移動） |
| NorthLineOmissionUITests.swift | testTheNoticeLeavesEveryListAtOnceAndComesBackAfterTheCheck | W4a（検査の裏の回し方） |
| PageFormUITests.swift | testTheUnderlayRowMenuRemovesTheUnderlayAndUndoPutsItBack | W4（画面） |
| PageFormUITests.swift | testDeletingTheCourseLivesInTheHeaderMenuOfTheCourseSettingsPageOnly | 書き写した（操作）: course_setting_edits_carry_swift_names_and_are_undone_by_one_undo。メニューの置き場は W4 |
| PageFormUITests.swift | testTheLengthExplanationOpensFromItsInfoButtonAndClosesWhenThePageChanges | W4（画面） |
| PageFormUITests.swift | testTheCourseSettingsRowsGoThroughTheFormRowWithTheClimbInANarrowNumberField | 書き写した（操作）: course_setting_edits_carry_swift_names_and_are_undone_by_one_undo。欄の作りは W4 |
| PageFormUITests.swift | testEveryPageKeepsItsRowsInsideThePageColumn | W4（画面） |
| PageFormUITests.swift | testAFormInsideAnOpenedRowNarrowsItsLabelColumnToItsLongestLabel | W4（画面） |
| PageFormUITests.swift | testALabelLongerThanThePageColumnStillWrapsInsideIt | W4（画面） |

W3d のファイル（`MaskEditingUITests`・`MaskUndoTests`・`SheetStateTests`・`SplitUITests`・`SplitWindowUITests`）は、W3c の関数を呼ぶ行を `grep -nE 'addBranch|setDisplay|progress\(of|findingRows|go\(to|switchRuleSet|setSpecialSymbolCourses|buildAssignments' ` で見て、無ければ扱いを書かない。`MaskEditingUITests.swift` の `findingRows` を呼ぶ行（有れば）は W3d が `go_to` と `finding_rows` を使う。

`ForkEditingTests` の `testNestingBeyondTheLimitIsReportedAtEditTime` ほか知らせの期待に加え、W3d のテストファイルの知らせの期待（`SheetEditingTests` の `testAWindowReachingPastTheReferenceMapIsNoticed`・`testOverlappingWindowsNameTheEarlierWindow`、`MaskEditingTests` の知らせ、`SplitEditingTests` の `testANoticeForEachRangeNotOnAnySheet…`）は、この段では次のものだけを確かめた: 地図の外（`a_window_that_leaves_the_reference_map_is_noticed_as_outside`、`a_circle_wider_than_the_map_is_outside_even_when_its_centre_is_inside`）、窓の重なり（`two_windows_on_the_same_spot_overlap_and_name_each_other`）、紙の縁。残りは W3d が確かめる。

## Swift に無い確かめ

| Rust のテスト | Rust のファイル | 確かめること |
|---|---|---|
| a_crlf_line_ending_counts_as_two_lines_so_the_reported_line_number_doubles | relay_specification.rs | CRLF を二行に数え、エラーの行番号もそれで数える |
| a_tab_does_not_separate_words_but_a_full_width_space_around_a_comment_is_trimmed | relay_specification.rs | タブは語を区切らず、`#` の前の全角空白 U+3000 を除く |
| control_codes_and_names_match_under_canonical_equivalence | relay_specification.rs | NFD の番号で NFC のコントロールを引ける |
| ids_come_from_the_names_exactly_as_swift_builds_them | relay_specification.rs | 分岐・枝・周回・コースのコントロール・コース・クラスの id の値 |
| class_names_equal_under_canonical_equivalence_are_the_same_name_and_the_input_is_kept_as_typed | class_editing.rs | 正準等価な名前を同じ名前として断り、保存する名前は入力のまま |
| insert_fork_passes_at_exactly_the_deepest_nesting_and_refuses_one_more_leaving_the_event_alone | fork_nesting_limit.rs | 100 段は通り 101 段は断り、文書は変わらない |
| insert_existing_fork_passes_at_exactly_the_deepest_nesting_and_refuses_one_more_leaving_the_event_alone | fork_nesting_limit.rs | 同上（既にある分岐を入れる） |
| a_specification_builds_a_chain_of_exactly_the_deepest_nesting_and_refuses_one_more | fork_nesting_limit.rs | `build` の 100 段と 101 段 |
| making_a_loop_does_not_change_the_nesting_depth | fork_nesting_limit.rs | `make_loop` が深さを変えない |
| a_document_with_forks_nested_exactly_the_deepest_depth_is_written_and_read_back | fork_nesting_limit.rs | 100 段の文書を書いて読み直せる |
| reading_refuses_one_more_level_than_editing_allows | fork_nesting_limit.rs | 読む側の数え方と編集の数え方が同じ |
| loops_nested_more_than_swifts_own_limit_are_written_but_the_json_reader_gives_up_before_thirty | fork_nesting_limit.rs | 周回の深い入れ子は 24 段以上で読み直せない（記録のみ） |
| the_stop_question_is_asked_before_each_course_and_stopping_before_the_second_skips_its_findings | course_checks.rs | 止める問いの回数と、二つ目のコースの所見を作らないこと |
| the_check_of_every_course_asks_before_each_course_and_twice_more | paper_notices.rs | `notices_of_every_course` は N＋2 回聞く |
| the_notice_kind_lists_hold_every_kind_in_swifts_order | finding_stages.rs | 四つの `Kind` の一覧が Swift の並び |
| a_paper_notice_leads_to_the_print_area_page | finding_stages.rs | 紙の知らせの行き先と「印刷範囲を見る →」 |
| a_window_near_the_paper_edge_is_noticed_and_one_in_the_middle_is_not | sheet_notices.rs | 紙の縁の知らせ（Swift の NorthLineNoticeTests は確かめない `Kind`） |
| two_windows_on_the_same_spot_overlap_and_name_each_other | sheet_notices.rs | 重なりの知らせと相手の窓（同上） |
| a_window_that_leaves_the_reference_map_is_noticed_as_outside | sheet_notices.rs | 地図の外の知らせ（同上） |
| the_underlay_name_in_a_north_line_notice_is_the_last_path_component | sheet_notices.rs | `NorthLineOmission::name` の `"/"`・`"maps/a.ocd/"`・`"//"`・空 |
| mask_and_split_notice_messages_read_as_swift_wrote_them | sheet_notices.rs | マスクと分割の知らせの文の字句 |
| a_circle_wider_than_the_map_is_outside_even_when_its_centre_is_inside | sheet_notices.rs | 縮めた幅が負になる円は外と判定する（CG の null の矩形） |
| every_fork_tree_edit_changes_the_document_carries_its_swift_name_and_is_undone_by_one_undo | document_forks.rs | 分岐の木の各編集の名前と、取り消し一回で戻ること |
| adding_a_branch_from_the_map_menu_runs_and_one_undo_takes_it_back | document_forks.rs | メニューの `AddBranch` が本物の `add_branch` を呼び、枝の数と id の並びが具体の値で変わり、取り消し一回で戻る |
| an_edit_that_changes_the_document_sets_the_notice_message_and_a_later_clean_edit_clears_it | document_forks.rs | `edit_forks` の知らせ（変わったときだけ、無ければ空に、重ならない） |
| a_refused_edit_leaves_the_message_alone | document_forks.rs | 断られた編集は取り消しの数も知らせも変えない |
| a_forked_course_lists_its_variations_and_its_structure_and_an_unforked_one_lists_no_variations | document_forks.rs | `variation_rows`・`structure_rows` の並びと、枝のないコースが空になること |
| every_class_edit_carries_its_swift_name_and_is_undone_by_one_undo | document_wiring_w3c.rs | クラスの各編集の名前と取り消し |
| course_setting_edits_carry_swift_names_and_are_undone_by_one_undo | document_wiring_w3c.rs | コースの設定の各編集の名前と取り消し |
| underlay_settings_are_one_undoable_edit_each | document_wiring_w3c.rs | 下絵の設定の各編集の名前と取り消し |
| a_live_display_change_previews_only_that_underlay_without_a_history_step_and_commits_as_one | document_wiring_w3c.rs | `set_display` の live は履歴を積まず、ほかの下絵を変えず、確定で一段積む |
| switching_the_rule_set_is_one_undoable_edit_named_after_the_version | document_wiring_w3c.rs | 規則セットの切り替えの名前と取り消し |
| rule_set_notice_texts_read_as_swift_wrote_them | document_wiring_w3c.rs | `RuleSetNotice` の文・札・閉じられるか |
| finding_titles_and_row_headings_read_as_swift_wrote_them | document_wiring_w3c.rs | 所見の題・コースの題・行の見出し・ボタンの題（違う対象は別の行） |
| rows_come_in_the_order_rules_masks_sheets_splits_papers_and_notices_count_on_the_button | document_wiring_w3c.rs | 行の並び（紙の行を含む）と注意の数 |
| every_finding_target_goes_to_its_stage_course_card_and_focus | document_wiring_w3c.rs | `go_to` の八つの行き先の段階・コース・カード・`focused_fork`・戻り値 |
| every_target_has_its_label_for_the_same_course_and_for_another_course | document_wiring_w3c.rs | `FindingDestination::label` の八つの `Target` × 同じ・違うコース |

Swift のテストが確かめていない `Kind`（NorthLineNoticeTests などの割り当てのテストの範囲で）: `SheetNotice.Kind` の `symbolsDoNotFit`・`forked`、`MaskNotice.Kind` の三つ、`SplitNotice.Kind.notOnAnySheet`。出る文書と出ない文書の具体の値による確かめは `outsideMap`・`paperEdge`・`overlap` までで、残りは「未検証」に書いた（文の字句は固定した）。

## 移したほかのファイルの関数

| Swift のファイル | 関数 | Rust | 段 |
|---|---|---|---|
| MaskNotices.swift | MaskNotice・maskNotices | mask_notices.rs | W3c |
| SheetNotices.swift | SheetNotice・sheetNotices・showsNorthLines・liesWithin | sheet_notices.rs | W3c |
| SplitWindows.swift | SplitNotice・placedSplitRanges・splitNotices | split_notices.rs | W3c |
| SymbolHidingEditing.swift | DrawnNorthLineRules.shownCourse・setOmitsNorthLines | north_line_rules.rs | W3c |
| CourseStructure.swift | structureRows・branchMarkers | course_structure.rs | W3c |
| PaperNotices.swift | PaperNotice・paperNotices | paper_notices.rs | W3c |
| EveryCourseNotices.swift | noticesOfEveryCourse | every_course_notices.rs | W3c |
| DocumentModel+Forks.swift | insertExistingFork・unmakeLoop・addBranch・removeBranch・moveBranch・removeElement・appendFork・insertExistingForkAtPlacement・run・forkTree・otherForks・branchLengthNotices・openFromTree・showVariation・isPlacement・isShownBranch・representativeCode・representativeLabelText・editForks の知らせ・variationRows・shownVariationName・structureRows・treeControlMenu | document_state/forks.rs・card.rs | W3c |
| DocumentModel+Classes.swift | addClass・renameClass・deleteClass・assignClass・setRelayLegCount・setRelayLeg・move・destinations・entrantCount・assignmentRefusalReasons・buildAssignments・assignmentRows・assignmentEntries・coursesOfClass | document_state/classes.rs | W3c |
| DocumentModel+Settings.swift | supportedPrintScales・setDisplay・setLowerPurplePosition・setPurpleBlend・renameCourse・deleteCourse・setPrintScale・setClimb・clearPrintArea・editSelectedLeg・setSpecialSymbolCourses・findingTitle | document_state/settings.rs | W3c |
| DocumentModel+RuleSet.swift | RuleSetNotice・ruleSetNotice・switchRuleSet | document_state/rule_set.rs | W3c |
| DocumentModel+Stage.swift | progress・totalWarnings・findingsButtonTitle・title・coursesTitle・findingRows・maskEditTitle・FindingRow・go(to:) | document_state/finding_rows.rs | W3c |
| DocumentModel+Descriptions.swift | controlsMissingDescription | document_state/finding_rows.rs | W3c |

W3a-2 が一覧に書かずに移した `+Forks` の関数は、`insertFork`・`makeLoop`・`placeInto`・`placeIntoCourse`・`insertionTargetTitle`・`isInsertingAtEnd`（`document_state/card.rs`）。

## 移さなかった関数と行き先

| 関数 | 行き先 |
|---|---|
| emptyWindowCenter | W3d |
| 全コースの検査を裏で回すこと | W4a |
| assignmentSheets・writeAssignmentPDF・exportAssignmentPDF | W5a |
| assignmentClassID・dismissRuleSetNotice・shownRuleSetNotice・fileName(of:) | W4a（表示の状態か、まだ画面が要る物） |
