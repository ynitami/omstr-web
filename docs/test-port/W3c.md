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
| CourseEditorTests/FindingDestinationsTests.swift | FindingDestinationsTests | testAControlFindingGoesToStage2InTheCurrentCourseWhenThatCourseHasIt | a_control_finding_goes_to_stage2_in_the_current_course_when_that_course_has_it | finding_stages.rs | c066669 | なし |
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
| CourseEditorTests/ForkEditingTests.swift | ForkEditingTests | testControlsInBranchesAreFoundByTheirRepeatedIDs | controls_in_branches_are_found_by_their_repeated_i_ds | fork_editing_notices.rs | c066669 | なし |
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

区切り 3 で行う。区切り 2 の時点では未着手（`docs/reports/W3c.md` の「引き継ぎ」に残りを書いた）。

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

Swift のテストが確かめていない `Kind`: `SheetNotice.Kind` の `outsideMap`・`paperEdge`・`overlap`（NorthLineNoticeTests は `northLines` だけ）。`symbolsDoNotFit`・`forked`、`MaskNotice.Kind` の三つ、`SplitNotice.Kind.notOnAnySheet` の「出る・出ない」の具体の文書による確かめは、区切り 3 の残りに入れる（文の字句は上のテストで固定した）。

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

`DocumentModel+Stage`・`+Descriptions`・`+Forks`・`+Classes`・`+Settings`・`+RuleSet` の関数は区切り 3 の残り。

## 移さなかった関数と行き先

| 関数 | 行き先 |
|---|---|
| emptyWindowCenter | W3d |
| 全コースの検査を裏で回すこと | W4a |
| DocumentModel+Forks・+Classes・+Settings・+RuleSet・+Stage の所見の部分・controlsMissingDescription | W3c の区切り 3（未着手。引き継ぎに書いた） |
