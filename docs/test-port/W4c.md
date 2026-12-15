# W4c のテストと流れの振り分け

計画の W4c（分岐の編集、リレーの割り当て、クラス、検査の結果の案内）の一覧。上流が W4c に回した行と、この段に割り当てた七つのテストファイルのメソッドを、ちょうど一度ずつ振り分ける。照合は `web/tests/support/testPortCheckW4c.mjs` が行う。

## 元と取り出す規則

| 元 | 取り出す規則 | 数 |
|---|---|---|
| 入力の 1: `docs/test-port/W4a-1.md` | 「上流の一覧の行」「ux の行」などの表で、行き先の列が `W4c` の行 | 34（上流の一覧の行 14・ux の行 20） |
| 入力の 2: `docs/test-port/W4b-1.md` | 「後の段」で段が `W4c` の行 | 33 |
| 入力の 2: `docs/test-port/W4a-2.md`・`W4b-2.md` | 「後の段」で段が `W4c` の行 | 0 |
| 入力の 3: 上流の一覧 | `docs/test-port/` の W4a-1・W4a-2・W4b-1・W4b-2・W4c 以外のファイルで、見出しが「扱い」「行き先」「引き取る段」のどれかの列に `W4c` を含む表の行。入力の 1・2 の鍵と同じ行は一度だけ数える | 6 |
| 入力の 4: ddcd252 の七つのファイル | EveryCourseFindingsTests・FindingMarkerTests・FindingsNavigationTests・ForkEditingUITests・ForkTreeWindowTests・RuleSetNoticeTests・SheetAndClassPagesTests の `func test` の全部 | 33（3・1・6・7・7・4・5） |

入力の 4 のメソッドのうち、入力の 1〜3 の行の文（W4a-1・W4b-1 の行の文と、鍵が上流の一覧の行ならその行の文）が名前を出す物は「1 の行に出るメソッド」に行の鍵と並べ、その行の行き先に従う。名前を出さない物は、メソッドの鍵のまま流れ・上流で済み・後の段に置いた。

司令塔の数え（34・33・0・6・33）と合った。

## 行き先ごとの数

| 行き先 | 数 |
|---|---|
| この段の流れ | 83 |
| 書き写した | 0 |
| 上流で済み | 5 |
| 後の段 | 4 |
| 不要 | 0 |
| 1 の行に出るメソッド | 14 |

「残り」の列は、その流れが見ない部分を後の段に回す行き先。

## この段の流れ

| 流れの名前 | Playwright のテスト名 | spec のファイル | 元の行の鍵 | 見る物 | 残り |
|---|---|---|---|---|---|
| 検査のページ | TheFindingsPageGroupsWarningsAndNoticesWithTheirCoursesAndDestinations | web/tests/editor-findings-rows.spec.ts | docs/test-port/W3c.md:92、ux1:242、ux3:417、docs/test-port/W2c.md:88 |  |  |
| 検査のページ | TheFindingsPageSaysWhenNothingIsFoundOrTheCheckIsRunning | web/tests/editor-findings-rows.spec.ts | ux3:30 |  |  |
| 検査のページ | ASplitRangeOnNoSheetIsANoticeRowAndIsCounted | web/tests/editor-findings-rows.spec.ts |  | 確かめの 11（Swift に無い流れ）。分割の知らせの行が出て、帯と目次の注意の数が 1 増える |  |
| 検査のページ | SwitchingTheCourseRenamesTheDestinationsAndMovesTheMarkers | web/tests/editor-findings-rows.spec.ts |  | 確かめの 12（Swift に無い流れ）。コースを替えると行き先の名前と印が今のコースで作り直される |  |
| 所見から行き先へ | AControlFindingSaysWhereItGoesAndSelectsTheControlInStage2 | web/tests/editor-findings-go.spec.ts | FindingsNavigationTests.testAControlFindingSaysWhereItGoesAndSelectsTheControlInStage2、ux1:785 |  |  |
| 所見から行き先へ | ALegFindingSelectsTheLegAndBringsItIntoView | web/tests/editor-findings-go.spec.ts | ux1:786 |  |  |
| 所見から行き先へ | AFindingOfAnotherCourseNamesThatCourseAndSwitchesToIt | web/tests/editor-findings-go.spec.ts | FindingsNavigationTests.testAFindingOfAnotherCourseNamesThatCourseAndSwitchesToIt |  |  |
| 所見から行き先へ | AForkFindingOpensTheTreeAtThatFork | web/tests/editor-findings-go.spec.ts | docs/test-port/W3c.md:105、ux1:787 |  |  |
| 所見から行き先へ | ARelayClassFindingPicksThatClassInTheAssignmentPanel | web/tests/editor-findings-go.spec.ts | docs/test-port/W3c.md:106、ux1:788 |  |  |
| 所見から行き先へ | AWhiteNoticeGoesToStage3AndSelectsTheHandEdit | web/tests/editor-findings-go.spec.ts | FindingsNavigationTests.testAWhiteNoticeGoesToStage3AndSelectsTheHandEdit、ux1:789 |  | 残り: 白のページの選んだ手修正の行は W4d |
| 地図の所見の印 | MarksTheMapOnlyWhereALegMeetsAFeature | web/tests/editor-finding-markers.spec.ts | docs/test-port/W3c.md:101、docs/test-port/W3c.md:261、docs/test-port/W2c.md:87、docs/test-port/WC-2.md:130 |  |  |
| 規則セット | AVersionOneProjectStaysOnVersionOneAndIsToldAboutVersionTwo | web/tests/editor-rule-set.spec.ts | docs/test-port/W3c.md:124、ux3:216、docs/test-port/W2a-1.md:206 |  |  |
| 規則セット | SwitchingToVersionTwoIsUndoableAndKeptOnReopen | web/tests/editor-rule-set.spec.ts | RuleSetNoticeTests.testSwitchingToVersionTwoIsUndoableAndKeptOnReopen、docs/test-port/W2c.md:94 |  |  |
| 規則セット | AProjectNamingAnUnbundledRuleSetSaysSoOnOpen | web/tests/editor-rule-set.spec.ts | docs/test-port/W3c.md:126、ux3:217 |  |  |
| 規則セット | ANewProjectUsesVersionTwoAndHasNoNotice | web/tests/editor-rule-set.spec.ts | RuleSetNoticeTests.testANewProjectUsesVersionTwoAndHasNoNotice、ux3:215 |  |  |
| 規則セット | ClosingTheRuleSetNoticeLeavesTheDocumentAndComesBackOnReopen | web/tests/editor-rule-set.spec.ts | docs/test-port/W3c.md:265 |  |  |
| 分岐と周回 | ClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolid | web/tests/editor-forks.spec.ts | docs/test-port/W3c.md:108、ux1:229 |  |  |
| 分岐と周回 | EveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen | web/tests/editor-forks.spec.ts | ForkEditingUITests.testEveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen、ux1:228、ux1:662、ux1:663 |  |  |
| 分岐と周回 | ACyclicEditIsRefusedWithAReasonAndAnEmptyLoopBranchIsNotedAtOnce | web/tests/editor-forks.spec.ts | ForkEditingUITests.testACyclicEditIsRefusedWithAReasonAndAnEmptyLoopBranchIsNotedAtOnce、ux3:205、ux1:664 |  |  |
| 分岐と周回 | DeletingAControlInsideABranchTakesItOutOfThatBranch | web/tests/editor-forks.spec.ts | ForkEditingUITests.testDeletingAControlInsideABranchTakesItOutOfThatBranch |  |  |
| 分岐と周回 | TheSidebarShowsTheForkPanelsForAForkedCourseAndTheyDraw | web/tests/editor-forks.spec.ts | docs/test-port/W3c.md:114、ux3:107、docs/test-port/W2a-2.md:93 |  |  |
| 分岐と周回 | PressingABranchMakesItThePlacementAndTheRepresentative | web/tests/editor-forks.spec.ts | docs/test-port/W3c.md:115、ux1:634、ux1:665、ux3:388 |  |  |
| 分岐と周回 | PressingAnEmptyBranchMakesItThePlacementSoTheNextControlStartsIt | web/tests/editor-forks.spec.ts | docs/test-port/W3c.md:116、ux1:669 |  |  |
| 分岐と周回 | EveryButtonAndMenuOfTheOldForkPanelsCanStillBeReached | web/tests/editor-forks.spec.ts | docs/test-port/W3c.md:117、ux1:635、ux1:636、ux1:637 |  |  |
| 分岐と周回 | TheBranchMenuMovesAndRemovesBranchesAndThePlusMenuInsertsForks | web/tests/editor-forks.spec.ts | ux1:666、ux1:667、ux3:124、ux3:386 |  |  |
| 分岐と周回 | AForkThatOnlyAnotherCourseHasGoesAfterThePlacement | web/tests/editor-forks.spec.ts | ForkTreeWindowTests.testAForkThatOnlyAnotherCourseHasGoesAfterThePlacement、ux1:668、docs/test-port/W3c.md:260、docs/test-port/W2a-2.md:94 |  |  |
| 分岐と周回 | TheBranchLengthNoticeIsShownUnderTheTree | web/tests/editor-forks.spec.ts | docs/test-port/W3c.md:121、ux3:387 |  |  |
| 分岐と周回 | TheCourseDisplaySwitchesBetweenTheOverviewAndAVariation | web/tests/editor-forks.spec.ts | ux1:230、ux1:670、ux3:389、docs/test-port/W3b.md:118 |  |  |
| 分岐と周回 | ATreeControlOpensItsCardAndItsMenuOffersTheMapCommands | web/tests/editor-forks.spec.ts | ux1:638、docs/test-port/W2c.md:89、docs/test-port/WC-2.md:80 |  |  |
| クラスと割り当て | OneClassRowOpensAtATimeWithItsRelayLegsAndItIsTheAssignmentClass | web/tests/editor-classes.spec.ts | docs/test-port/W3c.md:130、ux1:240、ux3:414、ux3:415 |  |  |
| クラスと割り当て | ATeamIsOneAssignmentRowWithItsLegsJoinedAndItsMenuChangesTheClass | web/tests/editor-classes.spec.ts | docs/test-port/W3c.md:131、ux1:241、ux3:416、ux3:133 |  | 残り: 割り当ての書き出し（地図 PDF・IOF XML）の行は W5a・W5b |
| クラスと割り当て | TheAssignmentRefusalIsOneLineUnderTheBuildButton | web/tests/editor-classes.spec.ts | docs/test-port/W3c.md:132、ux3:197 |  |  |
| クラスと割り当て | ARelayClassGetsLegsAndTeamAssignmentsWithReasonsWhenImpossible | web/tests/editor-classes.spec.ts | ForkEditingUITests.testARelayClassGetsLegsAndTeamAssignmentsWithReasonsWhenImpossible |  |  |
| クラスと割り当て | AMassStartClassAssignsCompetitorsOverTheVariations | web/tests/editor-classes.spec.ts | ForkEditingUITests.testAMassStartClassAssignsCompetitorsAndWritesAMapForEachUsedVariation |  | 残り: バリエーションごとの地図 PDF は W5a |
| クラスと割り当て | AClassIsAddedRenamedOnCommitGivenACourseAndDeletedWithUndo | web/tests/editor-classes.spec.ts | ux3:117、ux3:241 |  |  |

## 書き写した

| Rust のテスト名 | ファイル | 元の行の鍵 | 見る物 |
|---|---|---|---|

## 上流で済み

| 鍵 | 上流の行 | 理由 |
|---|---|---|
| EveryCourseFindingsTests.testTheListCoversEveryCourseAndCountsASharedControlOnce | docs/test-port/W3c.md:23 | W3c が Rust に書き写した。全コースの検査の数え方は画面を持たない |
| EveryCourseFindingsTests.testAnEditReplacesTheListWithTheEditedEvent | docs/test-port/W4a-1.md:70 | W4a-1 の流れが見た |
| EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse | docs/test-port/W4a-1.md:71 | W4a-1 の流れが見た |
| FindingsNavigationTests.testTheTopBarOpensTheFindingsPageInEveryStageWithoutLeavingIt | docs/test-port/W4a-2.md:37 | W4a-2 の流れが見た（所見のページの入口） |
| ForkTreeWindowTests.testTheSettingForControlsOutsideTheCourseLivesOnTheControlsPageOnly | docs/test-port/W4b-1.md:57 | W4b-1 の流れが見た（コントロールのページの設定） |

## 後の段

| 鍵 | 段 | 理由 |
|---|---|---|
| docs/test-port/W3c.md:97 | W5b | 持ち主の実データ（`OMSTR_SUBJECT_PROJECT`）で変換したコースの検査の件数を見るテスト。実データを CI で流せないので、IOF XML の書き出しの部分と一緒に実データを扱う W5b で見る。検査のページの行の作りはこの段の流れが合成の計画で見る |
| ForkTreeWindowTests.testTheWhitePageSaysTheOverviewHasNoWhiteOnItsFirstLine | W4d | 白のページの概観の文。白のページの中身は W4d |
| SheetAndClassPagesTests.testTheSheetPlusAddsAnOpenSheetAndOnlyTheOpenRowShowsItsSettings | W4d | シートのページの行。規則は W3d が書き写した。ページは W4d |
| SheetAndClassPagesTests.testTheWindowMenuMovesAndRemovesWithTheEndsDisabledAndTheSelectedWindowIsAForm | W4d | シートの窓のメニュー。規則は W3d が書き写した。ページは W4d |

## 不要

| 鍵 | 理由 |
|---|---|

## 1 の行に出るメソッド

| 鍵 | 行の鍵 |
|---|---|
| FindingMarkerTests.testMarksTheMapOnlyWhereALegMeetsAFeature | docs/test-port/W3c.md:101 |
| FindingsNavigationTests.testAForkFindingOpensTheTreeAtThatFork | docs/test-port/W3c.md:105 |
| FindingsNavigationTests.testARelayClassFindingPicksThatClassInTheAssignmentPanel | docs/test-port/W3c.md:106 |
| ForkEditingUITests.testClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolidWhileTheOtherIsDashedAndFaint | docs/test-port/W3c.md:108 |
| ForkEditingUITests.testTheSidebarShowsTheForkPanelsForAForkedCourseAndTheyDraw | docs/test-port/W3c.md:114 |
| ForkTreeWindowTests.testPressingABranchMakesItThePlacementAndTheRepresentative | docs/test-port/W3c.md:115 |
| ForkTreeWindowTests.testPressingAnEmptyBranchMakesItThePlacementSoTheNextControlStartsIt | docs/test-port/W3c.md:116 |
| ForkTreeWindowTests.testEveryButtonAndMenuOfTheOldForkPanelsCanStillBeReached | docs/test-port/W3c.md:117 |
| ForkTreeWindowTests.testTheBranchLengthNoticeIsShownUnderTheTree | docs/test-port/W3c.md:121 |
| RuleSetNoticeTests.testAVersionOneProjectStaysOnVersionOneAndIsToldAboutVersionTwo | docs/test-port/W3c.md:124 |
| RuleSetNoticeTests.testAProjectNamingAnUnbundledRuleSetSaysSoOnOpen | docs/test-port/W3c.md:126 |
| SheetAndClassPagesTests.testOneClassRowOpensAtATimeWithItsRelayLegsAndItIsTheAssignmentClass | docs/test-port/W3c.md:130 |
| SheetAndClassPagesTests.testATeamIsOneAssignmentRowWithItsLegsJoinedAndItsMenuChangesTheClass | docs/test-port/W3c.md:131 |
| SheetAndClassPagesTests.testTheAssignmentRefusalIsOneLineUnderTheBuildButton | docs/test-port/W3c.md:132 |

## ほかのファイルから足したメソッド

段の表に挙げていないファイルで、分岐の木・クラスと割り当て・規則セット・所見の案内に触れるメソッド。鍵の照合の外に置き、鍵が ddcd252 の `func test` に実在することだけを照合する。

| 鍵 | 振り分け | 行き先 | 理由 |
|---|---|---|---|
| SplitUITests.testARangeOnNoSheetIsANoticeInTheFindingsAndTheTopBarAndLeadsToThePage | この段の流れ | web/tests/editor-findings-rows.spec.ts の ASplitRangeOnNoSheetIsANoticeRowAndIsCounted | 分割の知らせが所見の行・上の帯・目次の数に出ることを見る（確かめの 11）。移った先の分割範囲のページの中身は W4d（docs/test-port/W3d.md:270） |
| OmstrAppTests.testCreatesRenamesAssignsAndDeletesClassesWithUndoAndKeepsThemOnReopen | 上流で済み | docs/test-port/W3c.md:96 | W3c が書き写した。画面のクラスの行は AClassIsAddedRenamedOnCommitGivenACourseAndDeletedWithUndo が見る |
| MapMenuWindowTests.testControlClickOpensTheSameMenuAndANewForkGoesAfterThePressedControl | 上流で済み | docs/test-port/W4a-1.md:35 | 地図のメニューから分岐を足す流れは W4a-1 が見た。木のメニューは ATreeControlOpensItsCardAndItsMenuOffersTheMapCommands が見る |
| PickableTests.testControlsOnTheForkBranchesBelongToTheCourseAndTheShownOnesCanBeMoved | 上流で済み | docs/test-port/W4a-1.md:31 | ほかの枝のコントロールを押す規則は W4a-1 が見た。押すと変化が替わる描き分けは ClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolid が見る |
| ForkedIOFExportTests.testTheExportMenuWritesEveryVariationAndTheSavedTeamAssignments | 後の段 W5b | ― | IOF XML の書き出し（ゴールプロンプトの割り当てから外したファイル） |
| PrintPreviewTests.testAForkedCourseSaysTheScreenShowsOneVariationWhileThePDFShowsTheOverview | 後の段 W5a | ― | 印刷の下見の文。分岐したコースの PDF は W5a |
