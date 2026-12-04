# W2c のテストの書き写し

W2c に割り当てた RulesTests の 3 ファイル・38 メソッドを振り分けた。38 を全部「書き写した」に載せ、「保留」と「不要」は無い。

Swift 版の参照は ddcd252。RulesTests.swift の 3 クラス（`RuleSetTests`・`CrossingCheckerTests`・`UnderlayFeatureTests`）は、ファイルの欄をどれも `RulesTests` にした。ForkingCheckerTests.swift の規則セットの版を確かめる 4 メソッドは、Swift と同じファイルの `tests/forking_checker.rs` に置いた。

上流の一覧で W2c を引き取り先にした三つの行（`docs/test-port/W1-1.md` の RulesTests の `c(_:_:)`、`docs/test-port/W2a-2.md` の ForkingCheckerTests、`docs/test-port/W2a-3.md` の RulesTests の `legs`）は、この一覧の書き写した行で全部引き取った。

id なしで作る物（CrossingCheckerTests の `Control`・`Course`・`CourseControl`・`SpecialSymbol`・`Leg`、ControlCheckerTests の event）は、Rust では固定の id で組む。ForkingCheckerTests の `ForkingEvent` は id を書いて作るので、同じ id のまま `tests/support/forking_event.rs` に写した。

Swift 版に無いテストとして、次を足した。

| Rust のテスト | ファイル | 中身 |
|---|---|---|
| `every_swift_underlay_feature_matches` | `tests/rules_golden.rs` | 合成の地図からの地物の取り出しと `OcadOutline.rings` の場面を Swift と比べる |
| `every_swift_finding_matches` | `tests/rules_golden.rs` | 交差・コントロール・分岐の検査の所見と、レッグの長さ・枝の長さを全部の場面で Swift と比べる |
| `the_bundled_rule_sets_match_swift` | `tests/rules_golden.rs` | 埋め込んだ規則セット・無い参照の文言・`newestBundled`・数の書き方を Swift と比べる |
| `bounds_overlap_the_way_core_graphics_judges_it` | `tests/crossing_checker.rs` | 外接矩形の重なりを CoreGraphics の半開の比べで判定する（辺が触れるだけ・幅 0・点・道と線の境） |
| `a_relay_whose_forks_cannot_be_catalogued_reports_the_models_reason` | `tests/forking_checker.rs` | 分岐の目録が作れない event（保存形式で表せないので正解に入らない）で、リレーの公平の所見がモデルの理由の文言になる |

## 書き写した（Rust のテスト名）

| Swift のファイル | Swift のメソッド | Rust のテスト名 | Rust のファイル | 書き写し方 |
|---|---|---|---|---|
| ControlCheckerTests | testACodeBelow31IsAWarning | `a_code_below_31_is_a_warning` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testACodeThatReadsAsAnotherNumberUpsideDownIsANotice | `a_code_that_reads_as_another_number_upside_down_is_a_notice` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testAControlVisitedTwiceIsReportedOnce | `a_control_visited_twice_is_reported_once` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testAControlWithoutADescriptionIsAWarningButTheStartIsNotAsked | `a_control_without_a_description_is_a_warning_but_the_start_is_not_asked` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testADescriptionWithoutAFeatureInColumnDIsStillMissing | `a_description_without_a_feature_in_column_d_is_still_missing` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testADuplicateCodeIsAWarningOnBothControls | `a_duplicate_code_is_a_warning_on_both_controls` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testAMissingOrNonNumericCodeIsAWarning | `a_missing_or_non_numeric_code_is_a_warning` | `tests/control_checker.rs` | 固定の id で組む |
| ControlCheckerTests | testCodesFrom31UpThatReadTheSameUpsideDownPassWithoutFindings | `codes_from_31_up_that_read_the_same_upside_down_pass_without_findings` | `tests/control_checker.rs` | 固定の id で組む |
| ForkingCheckerTests | testAFairlyAssignedRelayHasNoFindings | `a_fairly_assigned_relay_has_no_findings` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testAForkOnAnIndividualCourseIsAWarningButALoopIsNot | `a_fork_on_an_individual_course_is_a_warning_but_a_loop_is_not` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testARelayWithTeamsButNoAssignmentsIsReported | `a_relay_with_teams_but_no_assignments_is_reported` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testAShapeViolationIsReportedAsFairnessAndTheModelStillRefusesToAssign | `a_shape_violation_is_reported_as_fairness_and_the_model_still_refuses_to_assign` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testATeamRunningOneBranchTwiceIsAFairnessWarning | `a_team_running_one_branch_twice_is_a_fairness_warning` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testAnAssignmentLeftOverAfterTheLegsChangedBreaksTheLegOrder | `an_assignment_left_over_after_the_legs_changed_breaks_the_leg_order` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testAnIndivisibleForkIsAFairnessWarningWithTheModelsReason | `an_indivisible_fork_is_a_fairness_warning_with_the_models_reason` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testBothVersionsOfTheCourseChecksAreBundled | `both_versions_of_the_course_checks_are_bundled` | `tests/forking_checker.rs` | そのまま |
| ForkingCheckerTests | testBranchesOfVeryDifferentLengthAreANotice | `branches_of_very_different_length_are_a_notice` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testTheBranchLengthRunsFromTheControlBeforeTheForkToTheControlAfterIt | `the_branch_length_runs_from_the_control_before_the_fork_to_the_control_after_it` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testTheBranchLengthThresholdNeedsBothTheRatioAndTheMinimumDifference | `the_branch_length_threshold_needs_both_the_ratio_and_the_minimum_difference` | `tests/forking_checker.rs` | そのまま |
| ForkingCheckerTests | testTheLastLegMustEndWithControlsEveryoneRuns | `the_last_leg_must_end_with_controls_everyone_runs` | `tests/forking_checker.rs` | `ForkingEvent` を `tests/support/forking_event.rs` に写して組む |
| ForkingCheckerTests | testTheNewestBundledVersionIsOfferedOnlyToOlderReferencesOfTheSameRuleSet | `the_newest_bundled_version_is_offered_only_to_older_references_of_the_same_rule_set` | `tests/forking_checker.rs` | そのまま |
| ForkingCheckerTests | testVersionOneHasNoForkingChecker | `version_one_has_no_forking_checker` | `tests/forking_checker.rs` | そのまま |
| ForkingCheckerTests | testVersionTwoKeepsEveryRowOfVersionOneAndAddsTheForkingRows | `version_two_keeps_every_row_of_version_one_and_adds_the_forking_rows` | `tests/forking_checker.rs` | そのまま |
| RulesTests | testABentLegIsJudgedByTheLineItIsMeasuredAlong | `a_bent_leg_is_judged_by_the_line_it_is_measured_along` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testAControlStandingOnTheFeatureIsNotACrossing | `a_control_standing_on_the_feature_is_not_a_crossing` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testAHoleInTheAreaIsNotInside | `a_hole_in_the_area_is_not_inside` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testALegThroughAnAreaThatShallNotBeEnteredIsAWarning | `a_leg_through_an_area_that_shall_not_be_entered_is_a_warning` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testAStraightLegOverAnImpassableCliffAsksForADetour | `a_straight_leg_over_an_impassable_cliff_asks_for_a_detour` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testAnOutOfBoundsAreaShownOnTheCourseIsAWarning | `an_out_of_bounds_area_shown_on_the_course_is_a_warning` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testAnOutOfBoundsRouteMayBeCrossedAtRightAnglesOnly | `an_out_of_bounds_route_may_be_crossed_at_right_angles_only` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testAnUnknownVersionIsReported | `an_unknown_version_is_reported` | `tests/rule_set.rs` | そのまま |
| RulesTests | testCurvesAreFlattenedThroughTheirEndPoints | `curves_are_flattened_through_their_end_points` | `tests/underlay_features.rs` | `OcadCoordinate::from_hundredths` で座標を組む |
| RulesTests | testEachCourseIsJudgedByItsOwnShapeOfTheLeg | `each_course_is_judged_by_its_own_shape_of_the_leg` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testFeaturesOutsideTheRuleAreIgnored | `features_outside_the_rule_are_ignored` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testHolesStartNewRings | `holes_start_new_rings` | `tests/underlay_features.rs` | `OcadCoordinate::from_hundredths` で座標を組む |
| RulesTests | testOutOfBoundsBoundaryCountsOnlyOnCoursesThatShowIt | `out_of_bounds_boundary_counts_only_on_courses_that_show_it` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testRunningAlongAnOutOfBoundsRouteIsAWarning | `running_along_an_out_of_bounds_route_is_a_warning` | `tests/crossing_checker.rs` | `Control`・`Course`・`SpecialSymbol`・`Leg` を固定の id で組む |
| RulesTests | testTheEventDefaultRuleSetIsBundledWithItsSources | `the_event_default_rule_set_is_bundled_with_its_sources` | `tests/rule_set.rs` | そのまま |

## 保留（理由と引き取る段）

無し。

## 不要（理由）

無し。

## 確かめたほかのテストファイル

ゴールプロンプトの「確かめる物」のコマンドが出した 22 ファイル。この段の範囲（規則セット・地物の取り出し・三つの検査・`ForkMeasures` に足した関数）を使う所と、引き取る段を書く。上流の一覧に同じファイルの行がある物は、同じ扱いにした。この段で書き写した物は無い。

| Swift のファイル | この段の範囲を使う所 | 扱い |
|---|---|---|
| CourseChecksRuleSetTests | 規則セットの版を変える編集と、その後の所見の `ruleID` | W3c（計画の W3c の表） |
| FindingDestinationsTests | `RuleFinding`・`FindingSubject` から所見の行き先を決める | W3c（計画の W3c の表） |
| FindingStagesTests | `RuleFinding` を段階ごとに分ける | W3c（計画の W3c の表） |
| FindingSummaryTests | `findingsOfEveryCourse` と `MapFeature` で所見をまとめる | W3c（計画の W3c の表） |
| GapEditingTests | `courseControlsInTree` | ux4 なので持ち込まない |
| SplitEditingTests | `FindingDestination`（分割範囲の編集の中で所見の行き先を使う） | W3d（計画の W3d の表） |
| ProjectFormatTests | `RuleSet` の参照の版の読み書き（検査は使わない） | W2a-1 が扱った。規則セットの版を残す移行は `omstr-model` の `tests/project_format.rs` にある |
| CutCircleUITests | `courseControlsInTree` | ux4 なので持ち込まない |
| EveryCourseFindingsTests | `findingsOfEveryCourse` の `ruleID`（画面を使わない） | W3c（計画の W3c の表） |
| FindingMarkerTests | `findingMarkers` の `ruleID`（地図の上の所見の印） | W4c が Playwright の流れに対応づける |
| FindingsNavigationTests | `FindingDestination`・`findingRows`（所見の一覧から移る画面） | W4c が Playwright の流れに対応づける |
| ForkTreeWindowTests | `courseControlsInTree`（分岐の木の窓） | W4c が Playwright の流れに対応づける（W2a-2 の一覧と同じ）。関数はこの段で `omstr-model` に足し、`every_swift_finding_matches` の分岐の場面で通る |
| MaskEditingUITests | `findingRows`（マスクの編集の画面で所見の行を数える） | W4 が Playwright で置き換える |
| NorthLineOmissionUITests | `findingRows`（磁北線の画面で所見の行を数える） | W4 が Playwright で置き換える（W2b-2 の一覧と同じ） |
| OmstrAppTests | `ruleID`（取り消しの後の所見） | W3a と W4 が振り分ける（W2b-2 の一覧と同じ） |
| PrintPaperTests | `findingRows`（用紙の画面で所見の行を数える） | W4a〜W4d（W2b-2 の一覧と同じ） |
| RuleSetNoticeTests | `RuleSet` の版の知らせと `ruleID` | W4 が Playwright で置き換える（W2a-1 の一覧と同じ）。`newest_bundled` はこの段で写し、`the_newest_bundled_version_is_offered_only_to_older_references_of_the_same_rule_set` で通る |
| SheetStateTests | `findingRows`（シートの状態の中の所見の行） | W3d（計画の W3d の表） |
| SidebarPageTests | `FindingDestination`（サイドバーのページ） | W4a〜W4d（W2b-2 の一覧と同じ） |
| SplitUITests | `findingRows`（分割範囲の画面） | W4 が Playwright で置き換える（W2b-2 の一覧と同じ） |
| SplitWindowUITests | `findingRows`（分割範囲の窓の画面） | W4a〜W4d（W2b-2 の一覧と同じ） |
| StageTests | `findingsOfEveryCourse` の `ruleID`（段階の切り替え） | W3a（計画の W3a の表） |
