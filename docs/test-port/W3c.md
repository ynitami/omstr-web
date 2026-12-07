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
| OmstrAppTests.swift | testOpensConvertedSubjectCoursesAndChecksThem | 保留（持ち主の実データ `OMSTR_SUBJECT_PROJECT` を使うので、実データで確かめられる段まで。検査の件数は W4a 以降、IOF XML の書き出しの部分は W5b） |
| OmstrAppTests.swift | testPlacesSpecialSymbolsAndSetsPrintScaleClimbAndArea（外した行） | 書き写した: places_special_symbols_and_sets_print_scale_climb_and_area_settings |
| StageTests.swift | testTheRailCountsWarningsOfEveryCourseOnceAndTicksFinishedStages | 書き写した: the_rail_counts_warnings_of_every_course_once_and_ticks_finished_stages |
| DescriptionFieldTests.swift | testARowWithoutAFeatureCarriesTheWarning | 書き写した: a_row_without_a_feature_carries_the_warning |
| FindingMarkerTests.swift | testMarksTheMapOnlyWhereALegMeetsAFeature | W4（描画）。`findingMarkers`（脚の指摘だけが位置を持つ絞り込み）は状態だが、どの段にも移っていない。W4 が関数ごと移して Rust で書き写す。規則の部分は omstr-rules が受け持つ |
| FindingsNavigationTests.swift | testTheTopBarOpensTheFindingsPageInEveryStageWithoutLeavingIt | W4a（ページの開閉） |
| FindingsNavigationTests.swift | testAControlFindingSaysWhereItGoesAndSelectsTheControlInStage2 | 書き写した: every_finding_target_goes_to_its_stage_course_card_and_focus（移動・選択・カード）、a_control_finding_goes_to_stage_2_in_the_current_course_when_that_course_has_it（現在のコースを優先）、finding_titles_and_row_headings_read_as_swift_wrote_them（見出し・コース欄）、every_target_reads_as_swift_wrote_it_in_the_current_course_in_another_course_and_with_no_course（ラベル） |
| FindingsNavigationTests.swift | testAFindingOfAnotherCourseNamesThatCourseAndSwitchesToIt | 書き写した: going_to_a_finding_in_another_course_switches_the_course_before_entering_the_stage |
| FindingsNavigationTests.swift | testAForkFindingOpensTheTreeAtThatFork | 書き写した（`focused_fork` の部分）: every_finding_target_goes_to_its_stage_course_card_and_focus。木を開く画面は W4a |
| FindingsNavigationTests.swift | testARelayClassFindingPicksThatClassInTheAssignmentPanel | 書き写した: every_finding_target_goes_to_its_stage_course_card_and_focus（段階と戻り値の `assignment_class`）、a_relay_class_finding_without_a_course_picks_the_class_and_leaves_the_current_course_and_goes_to_output（コースが替わらないこと）。パネルは W4a |
| FindingsNavigationTests.swift | testAWhiteNoticeGoesToStage3AndSelectsTheHandEdit | 書き写した（段階と戻り値の `mask_edit`）: every_finding_target_goes_to_its_stage_course_card_and_focus。手修正の選択は W3d |
| ForkEditingUITests.swift | testClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolidWhileTheOtherIsDashedAndFaint | W4（描画の部分。画素の alpha）。状態の部分は fork_editing_notices.rs（`structure_rows` の深さ）、fork_tree.rs（他の枝の表示）、document_fork_panels.rs の showing_a_variation_or_the_overview_names_the_variation_and_clears_the_placement_marks と pressing_a_branch_makes_it_the_placement_and_the_representative_and_the_next_control_goes_into_it。`controlListNote` は `DocumentModel+ControlList` の物で W3c の外 |
| ForkEditingUITests.swift | testEveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen | 書き写した: every_fork_tree_edit_changes_the_document_carries_its_swift_name_and_is_undone_by_one_undo（名前と取り消し）、every_fork_edit_redoes_in_order_and_the_edited_document_survives_a_write_and_read（連続した取り消し・やり直し・編集後の文書の書き読み） |
| ForkEditingUITests.swift | testACyclicEditIsRefusedWithAReasonAndAnEmptyLoopBranchIsNotedAtOnce | 書き写した: a_cyclic_edit_is_refused_with_a_reason_and_an_empty_loop_branch_is_noted_at_once（自分自身を含む挿入の断りと「空の枝」の知らせ）。a_refused_edit_leaves_the_message_alone は断りの後で文書が変わらないことの別の確かめ |
| ForkEditingUITests.swift | testDeletingAControlInsideABranchTakesItOutOfThatBranch | 書き写した: deleting_a_control_inside_a_branch_takes_it_out_of_that_branch_and_undo_brings_it_back（`delete_selection` は W3a-2 の関数。枝の中の物が外れることを W3c で確かめた） |
| ForkEditingUITests.swift | testARelayClassGetsLegsAndTeamAssignmentsWithReasonsWhenImpossible | 書き写した（状態の部分）: a_forked_relay_gets_legs_and_team_rows_with_reasons_when_impossible_and_one_undo_goes_back_a_step、a_relay_class_without_a_leg_course_or_without_teams_is_refused_and_several_reasons_are_joined_by_newlines。PDF は W5a、IOF の書き出しは W5b |
| ForkEditingUITests.swift | testAMassStartClassAssignsCompetitorsAndWritesAMapForEachUsedVariation | 書き写した（状態の部分）: a_mass_start_class_spreads_competitors_over_the_variations_and_one_can_move_to_a_class_of_its_kind（行の名前・バリエーション・`destinations`・`move_entrant`）。PDF は W5a、IOF の書き出しは W5b |
| ForkEditingUITests.swift | testTheSidebarShowsTheForkPanelsForAForkedCourseAndTheyDraw | W4（画面） |
| ForkTreeWindowTests.swift | testPressingABranchMakesItThePlacementAndTheRepresentative | 書き写した: pressing_a_branch_makes_it_the_placement_and_the_representative_and_the_next_control_goes_into_it。`tree-placement-B` の識別子は W4a |
| ForkTreeWindowTests.swift | testPressingAnEmptyBranchMakesItThePlacementSoTheNextControlStartsIt | 書き写した: pressing_an_empty_branch_makes_it_the_placement_so_the_next_control_starts_it。識別子は W4a |
| ForkTreeWindowTests.swift | testEveryButtonAndMenuOfTheOldForkPanelsCanStillBeReached | 書き写した（状態の部分）: the_tree_menu_of_a_control_offers_the_old_panels_commands_and_appending_a_fork_goes_last（`tree_control_menu` の項目名・`run_fork_tree_command`・`append_fork`・`place_into_course`）、every_fork_tree_edit_changes_the_document_carries_its_swift_name_and_is_undone_by_one_undo。識別子の存在と `forkAddActions`（`ForkPanels.swift` の行の作り）は W4b |
| ForkTreeWindowTests.swift | testAForkThatOnlyAnotherCourseHasGoesAfterThePlacement | 書き写した: a_fork_only_another_course_has_goes_after_the_placement_or_before_the_end |
| ForkTreeWindowTests.swift | testTheSettingForControlsOutsideTheCourseLivesOnTheControlsPageOnly | W4（画面。ページごとの面の組み合わせ）。`DocumentState` の切り替えは W4 が `set_shows_pool_controls` を移すとき書き写す。`CourseView` 側は fork_tree.rs の `pool_controls` |
| ForkTreeWindowTests.swift | testTheWhitePageSaysTheOverviewHasNoWhiteOnItsFirstLine | W4（画面） |
| ForkTreeWindowTests.swift | testTheBranchLengthNoticeIsShownUnderTheTree | 書き写した（行の中身）: the_branch_length_notice_lines_are_the_messages_of_the_branch_length_rule。表示は W4 |
| NoticeTagPlacementTests.swift | testTheTagGoesRightTopThenLeftTopThenBelow | W4（`Canvas/NoticeTagPlacement.swift` は幾何だけの純関数で、W3c の外。W4 が関数ごと移して表をそのまま書き写す） |
| NoticeTagPlacementTests.swift | testEachPlacementKeepsTheGapFromTheWindow | W4（同上） |
| RuleSetNoticeTests.swift | testAVersionOneProjectStaysOnVersionOneAndIsToldAboutVersionTwo | 書き写した: switching_the_rule_set_is_one_undoable_edit_named_after_the_version、rule_set_notice_texts_read_as_swift_wrote_them（`Newer` の値・文・札・閉じられること）。v1 の検査に relay-・fork-branch-length が出ないのは course_checks.rs（the_individual_fork_warning_comes_only_from_version_two）。`dismissRuleSetNotice`・`shownRuleSetNotice`・`message` が nil のことは W4a（表示の状態） |
| RuleSetNoticeTests.swift | testSwitchingToVersionTwoIsUndoableAndKeptOnReopen | 書き写した: switching_the_rule_set_is_one_undoable_edit_named_after_the_version（名前と取り消し）。開き直しは omstr-model の書き読み（規則セットの参照を保つ） |
| RuleSetNoticeTests.swift | testAProjectNamingAnUnbundledRuleSetSaysSoOnOpen | 書き写した: rule_set_notice_texts_read_as_swift_wrote_them（`Missing` の文・札・閉じられないこと）、course_checks.rs の an_unbundled_rule_set_is_reported_instead_of_silently_checking_nothing（検査が空）。`message` が nil のことと閉じる動作は W4a |
| RuleSetNoticeTests.swift | testANewProjectUsesVersionTwoAndHasNoNotice | 書き写した: a_new_project_uses_version_two_and_has_no_rule_set_notice |
| SheetAndClassPagesTests.swift | testTheSheetPlusAddsAnOpenSheetAndOnlyTheOpenRowShowsItsSettings | W3d・W4（シート） |
| SheetAndClassPagesTests.swift | testTheWindowMenuMovesAndRemovesWithTheEndsDisabledAndTheSelectedWindowIsAForm | W3d・W4（窓） |
| SheetAndClassPagesTests.swift | testOneClassRowOpensAtATimeWithItsRelayLegsAndItIsTheAssignmentClass | W4a（開いたクラスは表示の状態） |
| SheetAndClassPagesTests.swift | testATeamIsOneAssignmentRowWithItsLegsJoinedAndItsMenuChangesTheClass | 書き写した（状態の部分）: a_forked_relay_gets_legs_and_team_rows_with_reasons_when_impossible_and_one_undo_goes_back_a_step（`assignment_entries` が走ごとのバリエーションを「・」で繋ぐ）、a_mass_start_class_spreads_competitors_over_the_variations_and_one_can_move_to_a_class_of_its_kind（`destinations`・`move_entrant`）。メニューの項目名は W4（`ForkPanels.swift`） |
| SheetAndClassPagesTests.swift | testTheAssignmentRefusalIsOneLineUnderTheBuildButton | W4（枠の位置と高さの画面）。拒否理由の字句は assignment_refusal_texts.rs・an_unassignable_class_is_refused_with_its_reasons_and_leaves_the_document_alone |
| NorthLineOmissionUITests.swift | testThePageToggleReachesTheSavedFileAndUndoesInOneStep | 書き写した（文書側の切り替え）: the_toggle_is_one_edit_that_can_be_undone。取り消しの名前「磁北線を描かない」と 1 手は `DocumentModel+NorthLines` の `perform` の物で、計画では W5b。W5b が移すときに書き写す。書き読みは W2 の north_line_format.rs |
| NorthLineOmissionUITests.swift | testWithoutACourseThePageHasNoCourseBoxAndNoSharedHeading | W4（画面） |
| NorthLineOmissionUITests.swift | testTheOmittedRowsNameTheNorthLineSymbolsOfEachOcadUnderlay | W5b（`DocumentModel+NorthLines` の `omittedNorthLineRows` の文の組み立て。OCAD の下絵の記号の説明が要るので WU の後）。`NorthLineOmission::name` の端は the_underlay_name_in_a_north_line_notice_is_the_last_path_component |
| NorthLineOmissionUITests.swift | testTheWindowFieldShowsTheNoticeAndTheButtonTurnsItIntoTheOmittingLine | W5b・W4（`changedWindowsText`・`omittingWindowText`・`northLineNotice(of:)` の文の組み立ては `DocumentModel+NorthLines`＝W5b。窓の欄の画面は W4） |
| NorthLineOmissionUITests.swift | testTheChangedWindowsTextIsOneRunOrSkipsAndNamesOtherSheets | W5b（`DocumentModel+NorthLines` の文の組み立て。文書だけで決まるので W5b が Rust でそのまま書き写す） |
| NorthLineOmissionUITests.swift | testTypingAnAngleThenPressingTheButtonStillUndoesTheToggleInOneStep | W4（入力欄） |
| NorthLineOmissionUITests.swift | testTheNorthLinePageLinkGoesToStageThreeWithTheWindowCourse | W4a（ページの移動） |
| NorthLineOmissionUITests.swift | testTheNoticeLeavesEveryListAtOnceAndComesBackAfterTheCheck | W3d（`shownSheetNotices` の絞り込みと `totalNotices`＝`DocumentModel+Sheets`）。通知の関数側は sheet_notices.rs の an_omitting_course_is_never_noticed。一覧の「磁北線あり」の行は W3c の `finding_rows` に通知を渡して確かめられる。検査を裏で回すことは W4a |
| PageFormUITests.swift | testTheUnderlayRowMenuRemovesTheUnderlayAndUndoPutsItBack | W4（メニュー）。`removeUnderlay`（`perform("下絵を外す")`）の名前と取り消しは W3c の関数ではない。下絵を扱う段（WU）か W3a-2 が移すときに書き写す |
| PageFormUITests.swift | testDeletingTheCourseLivesInTheHeaderMenuOfTheCourseSettingsPageOnly | 書き写した（操作）: course_setting_edits_carry_swift_names_and_are_undone_by_one_undo。メニューの置き場は W4 |
| PageFormUITests.swift | testTheLengthExplanationOpensFromItsInfoButtonAndClosesWhenThePageChanges | W4（画面） |
| PageFormUITests.swift | testTheCourseSettingsRowsGoThroughTheFormRowWithTheClimbInANarrowNumberField | W4（欄の幅と左端の揃いだけを見る画面。操作は無い） |
| PageFormUITests.swift | testEveryPageKeepsItsRowsInsideThePageColumn | W4（画面） |
| PageFormUITests.swift | testAFormInsideAnOpenedRowNarrowsItsLabelColumnToItsLongestLabel | W4（画面） |
| PageFormUITests.swift | testALabelLongerThanThePageColumnStillWrapsInsideIt | W4（画面） |

W3d のファイル（`MaskEditingUITests`・`MaskUndoTests`・`SheetStateTests`・`SplitUITests`・`SplitWindowUITests`）は、W3c の関数を呼ぶ行を `grep -nE 'addBranch|setDisplay|progress\(of|findingRows|go\(to|switchRuleSet|setSpecialSymbolCourses|buildAssignments' ` で見て、無ければ扱いを書かない。`MaskEditingUITests.swift` の `findingRows` を呼ぶ行（有れば）は W3d が `go_to` と `finding_rows` を使う。

`ForkEditingTests` の `testNestingBeyondTheLimitIsReportedAtEditTime` ほか知らせの期待に加え、W3d のテストファイルの知らせの期待（`SheetEditingTests` の `testAWindowReachingPastTheReferenceMapIsNoticed`・`testOverlappingWindowsNameTheEarlierWindow`、`MaskEditingTests` の知らせ、`SplitEditingTests` の `testANoticeForEachRangeNotOnAnySheet…`）は、この段では次のものだけを確かめた: 地図の外（`a_window_that_leaves_the_reference_map_is_noticed_as_outside`、`a_circle_wider_than_the_map_is_outside_even_when_its_centre_is_inside`）、窓の重なり（`two_windows_on_the_same_spot_overlap_and_name_each_other`）、紙の縁。残りは W3d が確かめる。

### W3d のファイルの CourseEditorTests（`c066669/Tests/CourseEditorTests/`）のうち知らせを確かめる物

受け持ちは W3d のまま。この段で期待を確かめた物と、W3d に残る物を名前で分ける。

| ファイル | メソッド | この段で確かめた期待（Rust のテスト） | W3d に残る物 |
|---|---|---|---|
| SheetEditingTests | testAWindowReachingPastTheReferenceMapIsNoticed | 範囲 250 の地図に直径 300 の円の窓で「地図の外」が出る、片方だけはみ出す場合、中心だけが中の場合（notice_kinds.rs の a_circle_window_is_outside_the_map_when_only_its_width_or_only_its_height_sticks_out、sheet_notices.rs の a_circle_wider_than_the_map_is_outside_even_when_its_centre_is_inside） | `addWindow`・`resizeWindow` を通す部分 |
| SheetEditingTests | testOverlappingWindowsNameTheEarlierWindow | 重なる二つで後の窓が先の窓の番号を名指しする、離れた窓は出ない（sheet_notices.rs の two_windows_on_the_same_spot_overlap_and_name_each_other、notice_kinds.rs の two_windows_that_do_not_touch_give_no_overlap_notice_and_touching_ones_do） | 窓を足す・動かす編集 |
| SheetEditingTests | testTheTitleAndTheWindowBadgeCountForTheEdgeAndForOverlaps | 窓の紙の縁の知らせ（sheet_notices.rs の a_window_near_the_paper_edge_is_noticed_and_one_in_the_middle_is_not） | 見出しの縁・見出しとの重なり（`SheetNoticeSubject::Title`）の期待と、窓のバッジの数え方 |
| SheetEditingTests | testTurningAHandSetWindowOrForkingItsCourseLaterIsNoticedWithoutChangingTheWindow | 分岐のあるコースの窓の知らせ（notice_kinds.rs の a_window_on_a_forked_course_is_noticed_as_forked_and_one_on_a_plain_course_is_not）、記号が入らない窓（a_window_too_small_for_the_course_symbols_is_noticed_and_a_large_enough_one_is_not） | 手で置いた窓を回す・後でコースを分岐させる編集の流れ |
| SheetEditingTests | testANewWindowFitsTheSymbolsAsAnUnturnedCircleInTheFirstFreePlace | なし | 全部（`addWindow` の配置が中心） |
| SheetEditingTests | testDeletingACourseRemovesItsWindowsFromEverySheetButKeepsTheSheets | なし | 全部（`deleteCourse` の編集が中心） |
| SheetSpecificationTests | testWindowsWithoutAPositionAreLaidOutWithoutOverlapping | なし | 全部（窓の配置の生成） |
| SplitEditingTests | testANoticeForEachRangeNotOnAnySheetEvenWithAWholeCourseWindow | 範囲ごとの知らせ、コース全体の窓だけでは足りないこと（notice_kinds.rs の a_split_range_without_a_window_of_its_own_is_noticed_even_beside_a_whole_course_window） | 窓を足して知らせが消える編集の流れ |
| MaskEditingTests | testNoticesNameAddWhiteEditsThatCoverSectionsOrKeptAreasInEveryCourseSharingTheControl | 三つの `Kind` が一つずつ出る・出ない（notice_kinds.rs の each_mask_notice_kind_comes_from_a_white_edit_that_reaches_only_its_own_place、a_white_edit_away_from_the_course_a_disabled_one_and_other_operations_give_no_mask_notice） | コントロールを共有する複数のコースそれぞれに知らせが出ること、手修正を足す編集 |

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
| a_window_on_a_forked_course_is_noticed_as_forked_and_one_on_a_plain_course_is_not | notice_kinds.rs | `forked` の知らせが出る文書（分岐のあるコースの窓）と出ない文書。Swift は確かめない `Kind` |
| a_window_too_small_for_the_course_symbols_is_noticed_and_a_large_enough_one_is_not | notice_kinds.rs | `symbolsDoNotFit` が出る文書（手動の枠が小さい窓）と出ない文書。Swift は確かめない `Kind` |
| each_mask_notice_kind_comes_from_a_white_edit_that_reaches_only_its_own_place | notice_kinds.rs | マスクの知らせ三つが、それぞれ自分の場所だけに届く白の手修正で一つずつ出ること（コントロールの位置・見える領域・守る距離の内側） |
| a_white_edit_away_from_the_course_a_disabled_one_and_other_operations_give_no_mask_notice | notice_kinds.rs | マスクの知らせが出ない文書（離れた白・無効の手修正・白を足す以外の操作・手修正の無いマスク・マスクの無いコース） |
| a_circle_window_is_outside_the_map_when_only_its_width_or_only_its_height_sticks_out | notice_kinds.rs | 円の窓で縦か横の片方だけがはみ出す場合と、はみ出さない場合（範囲 250 の地図・直径 300 ほか） |
| two_windows_that_do_not_touch_give_no_overlap_notice_and_touching_ones_do | notice_kinds.rs | `overlap` が出ない側（離した二つの窓） |
| a_notice_two_relay_legs_both_raise_is_in_the_message_once | document_forks.rs | 同じ名前の二つの走が共有する分岐の知らせが `message` に一度だけ入ること（字句そのまま） |
| loops_nest_five_deep_and_the_sixth_level_is_refused_with_its_line | relay_specification.rs | 周回は 5 段まで組め、6 段目で行番号つきの `loops nest too deeply` |
| class_and_rule_set_edits_are_named_exactly_as_swift_names_them | document_fork_panels.rs | 「クラスを足す」「競技者のクラスを変える」「チームのクラスを変える」「規則セットを v2 に切り替える」の字句 |
| a_leg_finding_goes_to_stage_two_opens_the_leg_card_and_returns_its_point | document_fork_panels.rs | `go_to` の `Leg` の腕（段階 2・選択・カード・`focus`） |
| a_split_range_without_a_window_of_its_own_is_noticed_even_beside_a_whole_course_window | notice_kinds.rs | `notOnAnySheet` の出る・出ない（窓の無い範囲、コース全体の窓だけ、範囲ごとの窓） |
| every_target_reads_as_swift_wrote_it_in_the_current_course_in_another_course_and_with_no_course | destination_labels.rs | `FindingDestination::label` の八つの `Target` × 今のコース・別のコース・コース無しの全部の文を字句と比べる |
| the_stage_number_and_an_unknown_course_name_come_into_the_label | destination_labels.rs | 段階の番号 1〜4 と、見つからないコースの `?` |
| an_individual_class_without_a_course_or_without_competitors_is_refused_in_swifts_words | assignment_refusal_texts.rs | 個人戦の割り当ての断りの文（コース無し・競技者無し）と、操作が失敗したときの全文 |
| a_relay_class_without_a_leg_course_or_without_teams_is_refused_and_several_reasons_are_joined_by_newlines | assignment_refusal_texts.rs | リレーの断りの文（走のコース無し・チーム無し）と、理由が複数のときの改行つなぎ |
| a_class_whose_course_is_gone_is_refused_as_having_no_such_course | assignment_refusal_texts.rs | コースが消えたクラスの断りの文 |
| fork_edit_error_names_every_case_of_swifts_list_and_the_one_added_for_nesting | exhaustive_names.rs | `ForkEditError` の全部の値を `_` の無い `match` で名指しし、Swift のソースの並びを写した一覧と比べる（Web で足した `NestedTooDeep` は別に数える） |
| edit_error_names_every_case_of_swifts_list_and_the_ones_that_wrap_other_errors | exhaustive_names.rs | `EditError` の全部の値と Swift の一覧との比べ（他の誤りを包む物は別に数える） |
| fork_tree_command_and_finding_object_name_every_case_of_swifts_list | exhaustive_names.rs | `ForkTreeCommand`・`FindingObject` の全部の値の比べ |
| destination_targets_and_stage_keys_name_every_case_of_swifts_list | exhaustive_names.rs | `FindingTarget`・`FindingStageKey` の全部の値の比べ（79cdb4a の `printArea`・`paperNotice` を含む） |
| notice_kinds_rule_set_notices_and_forking_problems_name_every_case_of_swifts_list | exhaustive_names.rs | マスク・シート・分割・紙の `Kind`、`RuleSetNotice`、`ForkingProblem` の全部の値の比べ |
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
| forkAddActions（`ForkPanels.swift` の行の作り。`append_fork`・`other_forks` は移した） | W4b |
| findingMarkers（脚の指摘だけが位置を持つ絞り込み） | W4（地図の印と一緒に） |
| removeUnderlay の取り消し | WU か W3a-2 |
| changedWindowsText・omittingWindowText・northLineNotice(of:)・omittedNorthLineRows・setOmitsNorthLines の `perform`（`DocumentModel+NorthLines`） | W5b |
| assignmentSheets・writeAssignmentPDF・exportAssignmentPDF | W5a |
| assignmentClassID・dismissRuleSetNotice・shownRuleSetNotice・fileName(of:) | W4a（表示の状態か、まだ画面が要る物） |
