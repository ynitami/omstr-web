# W3c 報告

## 引き継ぎ

W3c は区切り 3 まで終えた。ゴールプロンプトの完了条件 1〜12 を最後にもう一度確かめて通っている。引き継ぐ未了の作業は無く、W3c の続きは要らない。

W3c が `DocumentState` に足した物（どれも `core/crates/omstr-edit/src/document_state/`）:

| 置き場 | 中身 |
|---|---|
| `forks.rs` | 分岐の木の編集（`add_branch` ほか）、`ForkTreeCommand` の実行、`variation_rows`・`shown_variation_name`・`structure_rows`・`tree_control_menu`。`edit_forks` は文書が変わったときだけ知らせを `message` に入れる |
| `classes.rs` | クラスの編集と割り当ての行・断り（`EditError::Assignment`） |
| `settings.rs` | コースの設定の編集（`set_display` の `live` は `preview` で履歴に積まず、確定で一つにする） |
| `rule_set.rs` | 規則セットの知らせと `switch_rule_set` |
| `finding_rows.rs` | 所見の行・題・`go_to`。所見と知らせは引数で受け、`DocumentState` に欄を足していない |
| `menu.rs`・`later_stage.rs` | `MapMenuCommand::AddBranch` が `add_branch` を呼ぶ。`LaterWork::AddBranch` と `LaterStage::W3c` は消した |

次の段が使うときの注意は「次の段へ」に書いた。

## 持ち込み

- 追いついた Swift 版のコミット: ddcd252。移す正は「c066669 ＋ 4269adc のコースを取る形 ＋ 465f7ad・79cdb4a の CourseEditor の部分（`PaperNotices`・`EveryCourseNotices`・紙の行の鍵・`.printArea`）」。
- 入れたコミットの変更: 4269adc（コースを渡す形）、465f7ad（`noticesOfEveryCourse`、`PaperNotices`）、79cdb4a（`paperNotice` の鍵、`.printArea`・「印刷範囲を見る →」）。29bef2a は基準の地図の範囲に `Event::reference_map_extent` を使う形で入れた。
- 外したコミット: e2fc20d（`joiningLegs`）、652292d（マスクの文の変更。c066669 の字句「（window は R、コリドーは W/2 の内側）」のまま）。

## 完了条件

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1 テストが通り、上流を消していない | 全 crate のテストは通った（1172 通過・0 失敗・17 無視）。新しく無視された試験は 0、足した `#[ignore]` は 0。書き写す名前の一覧との照合も通った | `tmp/W3c/workspace-test.log`・`tmp/W3c/check-port.sh` |
| 2 書き写したテストが全部ある | 名前の照合で、一覧に無い名前は 0 | `tmp/W3c/check-port.sh` |
| 3 振り分けが漏れていない | 59＋3＋2 の 64。メソッドごとの出現回数は 1、保留の「引き取る段」の空欄は 0 | `tmp/W3c/check-port.sh` |
| 4 確かめの 1〜16 | 下の表 | 下の表 |
| 5 わざと壊す | 14 項目すべてで試験が落ち、戻したあとで通った。3 項目は初めて生き残ったので試験を強めてから落ちるのを確かめた。あとから足した試験にも 10 項目（下の表）を壊して落ちるのを確かめた | 下の表 |
| 6 上流を変えていない | W3a-1・W3a-2・W3b のテストの `-` 行は 0。`omstr-model/src` の消えた行は 0、足した行は 0 | `git diff 877a870` |
| 7 範囲 | 範囲の外の変更は無い。`core/Cargo.lock` の差は `omstr-rules`・`omstr-text` を `omstr-edit` の依存に足した 2 行だけ | `git diff 877a870 --name-only` |
| 8 `scripts/test.sh` | 通った（Playwright は 79 通過・4 スキップ、`すべて通った`）。区切り 3 の変更のあとで流した | `tmp/W3c/test-sh.log` |
| 9 告知の一覧 | 通った（`THIRD_PARTY_NOTICES.md に全部ある`） | `node scripts/third-party-list.mjs --check` |
| 10 参照用のコピー | `tmp/swift/c066669`・`tmp/swift/ddcd252` は `git status --short` が空 | — |
| 11 報告の見出し | この報告で満たす | — |
| 12 コミットされていない変更 | 報告のコミットで空にする（`tmp/` は無視） | `git status --short` |

### 確かめの 1〜16 の受け持ち

| # | 状態 | 受け持ち |
|---|---|---|
| 1 | 通った | grep の結果が始めの時点と同じ 0 行 |
| 2 | 通った | grep の結果が 0 行 |
| 3 | 通った | `tests/fork_nesting_limit.rs`・`tests/fork_editing_notices.rs`（`nesting_beyond_the_limit_is_reported_at_edit_time`） |
| 4 | 通った | `tmp/W3c/changed-methods.tsv` の 2 メソッドは `docs/test-port/W3c.md` に「c066669 ＋ 79cdb4a」で載せた |
| 5 | 通った | `DocumentState` に所見・知らせの欄を足していない（`grep -nE 'findings|notices' …/document_state/mod.rs` が何も出さない） |
| 6 | 通った | `tests/document_forks.rs`・`tests/document_wiring_w3c.rs` の取り消しの試験（分岐の木・クラス・設定・規則セット・特殊記号のコース・`set_display`） |
| 7 | 通った | `tests/document_wiring_w3c.rs`（`edit_forks` の知らせ、変わらない編集と断られた編集は `message` を変えない）、`tests/document_forks.rs` |
| 8 | 通った | `later_stage.rs` に `AddBranch`・`W3c` は残っていない。メニューの `AddBranch` は `adding_a_branch_from_the_map_menu_runs_and_one_undo_takes_it_back` が具体の値で確かめる |
| 9 | 通った | `tests/course_checks.rs`（`the_stop_question_is_asked_before_each_course_and_stopping_before_the_second_skips_its_findings`・`a_cancelled_check_of_every_course_stops_instead_of_finishing`）、`tests/paper_notices.rs`（`the_check_of_every_course_asks_before_each_course_and_twice_more`） |
| 10 | 通った | `tests/finding_stages.rs`（全部の鍵の段階）、`tests/destination_labels.rs`（`Target` 八つ × 今のコース・別のコース・コース無しの全部の文と、段階の番号・見つからないコースの `?`） |
| 11 | 通った | 知らせ・`ForkEditError`・分岐の木・`RelaySpecificationError`・規則セットの知らせの文は字句で固定した。`AssignmentRefusal` は `tests/assignment_refusal_texts.rs`（個人戦・リレーの断りの文、失敗の全文、複数の理由の改行つなぎ、コースが消えたクラス）。リレーの割り切れない分岐の文は omstr-model の `tests/forking.rs` が字句で固定している |
| 12 | 通った | 区切り 2 で上流の関数・テストを変えていない |
| 13 | 通った | 所見・段階のテストは比べる件数が 0 でないことを確かめている。知らせは出る側と出ない側を同じ文書の形で確かめている |
| 14 | 通った | `tests/exhaustive_names.rs` が `ForkEditError`・`EditError`・`ForkTreeCommand`・`FindingObject`・`FindingTarget`・`FindingStageKey`・`RuleSetNotice`・四つの `Kind`・`ForkingProblem` の全部の値を `_` の無い `match` で名指しし、Swift のソースの並びを写した一覧と比べる。Web で足した値（`NestedTooDeep` と `EditError` の包む物五つ）は別に数えて固定した |
| 15 | 通った | `tests/course_checks.rs` の `an_empty_shared_description_counts_once_and_names_both_courses` と `a_shared_leg_through_a_forbidden_area_counts_once`、`the_list_covers_every_course_and_counts_a_shared_control_once` |
| 16 | 通った | `tests/sheet_notices.rs` の `the_underlay_name_in_a_north_line_notice_is_the_last_path_component` |

### わざと壊した確かめ

| 壊した所 | 結果 | 落ちた試験 |
|---|---|---|
| 入れ子の上限の比べを >= にする | 落ちた | `insert_existing_fork_passes_at_exactly_the_deepest_nesting_and_refuses_one_more_leaving_the_event_alone`・`insert_fork_passes_at_exactly_the_deepest_nesting_and_refuses_one_more_leaving_the_event_alone` |
| paperNotice(printAreaDoesNotFitA3) の段階を course にする | 落ちた | `class_and_assignment_findings_go_to_output_and_the_rest_to_course` |
| label の control の動詞を見るにする | 落ちた | `a_control_finding_goes_to_stage_2_in_the_current_course_when_that_course_has_it` |
| merged の鍵から対象を抜く | 落ちた | `finding_titles_and_row_headings_read_as_swift_wrote_them` |
| findings_of_every_course が止める答えを無視する | 落ちた | `a_cancelled_check_of_every_course_stops_instead_of_finishing`・`the_stop_question_is_asked_before_each_course_and_stopping_before_the_second_skips_its_findings` |
| shows_north_lines の回していない窓の確かめを抜く | 落ちた | `only_turned_windows_are_noticed` |
| PaperNotice の kind の選び方を逆にする | 落ちた | `a_course_that_does_not_fit_a3_landscape_gets_one_notice_that_leads_to_the_print_area_page`・`a_manual_area_larger_than_a3_landscape_gets_its_own_message` |
| set_special_symbol_courses の向きを逆にする | 落ちた | `places_special_symbols_and_sets_print_scale_climb_and_area_settings` |
| edit_forks が変わらなくても message を入れ直す | 落ちた | `a_refused_edit_leaves_the_message_alone` |
| メニューの AddBranch を何もしない形に戻す | 落ちた | `adding_a_branch_from_the_map_menu_runs_and_one_undo_takes_it_back` |
| クラス名の重なりをバイト列で比べる | 落ちた | `class_names_equal_under_canonical_equivalence_are_the_same_name_and_the_input_is_kept_as_typed` |
| set_display の live で preview を呼ばない | 落ちた | `a_live_display_change_previews_only_that_underlay_without_a_history_step_and_commits_as_one` |
| lies_within の円を inset_by の結果で判定する | 落ちた | `a_circle_wider_than_the_map_is_outside_even_when_its_centre_is_inside` |
| RelaySpecification.parse で語をタブでも区切る | 落ちた | `a_tab_does_not_separate_words_but_a_full_width_space_around_a_comment_is_trimmed` |

あとから足した試験に対して壊した項目:

| 壊した所 | 結果 | 落ちた試験 |
|---|---|---|
| シートの知らせで `Forked` の条件を逆にする | 落ちた | `a_window_on_a_forked_course_is_noticed_as_forked_and_one_on_a_plain_course_is_not`・`a_window_too_small_for_the_course_symbols_is_noticed_and_a_large_enough_one_is_not` |
| `SymbolsDoNotFit` の条件を逆にする | 落ちた | 同上の二つ |
| マスクの `WhitensKeptClearArea` の判定を見える領域に替える | 落ちた | `each_mask_notice_kind_comes_from_a_white_edit_that_reaches_only_its_own_place` |
| 分割範囲の知らせの絞り込みを逆にする | 落ちた | `a_split_range_without_a_window_of_its_own_is_noticed_even_beside_a_whole_course_window` |
| 「割り当てを見る →」の矢印を落とす | 落ちた | `every_target_reads_as_swift_wrote_it_in_the_current_course_in_another_course_and_with_no_course` |
| 割り当ての断りの理由のつなぎを改行から読点に替える | 落ちた | `a_relay_class_without_a_leg_course_or_without_teams_is_refused_and_several_reasons_are_joined_by_newlines` |
| `is_placement` を常に偽にする | 落ちた | `pressing_a_branch_makes_it_the_placement_and_the_representative_and_the_next_control_goes_into_it`・`pressing_an_empty_branch_makes_it_the_placement_so_the_next_control_starts_it` |
| `representative_label_text` の「代表」を落とす | 落ちた | `pressing_a_branch_makes_it_the_placement_and_the_representative_and_the_next_control_goes_into_it` |
| `insert_existing_fork_at_placement` が置き場所を無視してコース末尾に入れる | 落ちた | `a_fork_only_another_course_has_goes_after_the_placement_or_before_the_end` |
| `move_entrant` を何もしない形にする | 落ちた | `a_mass_start_class_spreads_competitors_over_the_variations_and_one_can_move_to_a_class_of_its_kind` |

確かめ役の指摘のあとに足した試験に対して壊した項目:

| 壊した所 | 結果 | 落ちた試験 |
|---|---|---|
| 重なりの判定を「相手の占める形が空でない」にする | 落ちた | `two_windows_that_do_not_touch_give_no_overlap_notice_and_touching_ones_do` |
| `fork_edit_notices` の重なり除きを常に真にする | 落ちた | `a_notice_two_relay_legs_both_raise_is_in_the_message_once` |
| 周回の入れ子の上限を `NESTING_DEPTH + 2` に緩める | 落ちた | `loops_nest_five_deep_and_the_sixth_level_is_refused_with_its_line` |
| 円の窓の判定が高さを見ない（`if width < 0.0` だけ） | 落ちた | `a_circle_window_is_outside_the_map_when_only_its_width_or_only_its_height_sticks_out` |
| 「競技者のクラスを変える」を別の字句にする | 落ちた | `class_and_rule_set_edits_are_named_exactly_as_swift_names_them` |

### 全テスト

`cargo test --manifest-path core/Cargo.toml --workspace --locked -j 5 -- --test-threads=5` は 0 で終わった（1172 通過・0 失敗・17 無視。無視の 17 は始めの時点と同じ）。出力は `tmp/W3c/workspace-test.log`。

## Swift 版と Web 版の対応

| Swift | Rust（`core/crates/omstr-edit/src/`） |
|---|---|
| `ForkEditing` の残り・`ForkEditError` | `fork_editing.rs`（`add_branch`・`remove_branch`・`move_branch`・`unmake_loop`・`fork_edit_notices` ほか） |
| `ForkTree` | `fork_tree.rs`（`fork_tree`）。`variation(of:keeping:through:)` は W3a-1 の `variation_keeping` を使う |
| `CourseStructure` の `structureRows`・`branchMarkers` | `course_structure.rs` |
| `RelaySpecification` | `relay_specification.rs`（`parse`・`build`） |
| `ClassEditing` | `class_editing.rs` |
| `CourseChecks` | `course_checks.rs` |
| `FindingSummary` | `finding_summary.rs`（止める問いは `should_stop` 引数、止めたら `Err(Cancelled)`） |
| `FindingStages` | `finding_stages.rs` |
| `FindingDestinations` | `finding_destinations.rs` |
| `MaskNotices`・`SheetNotices`・`SplitWindows` の知らせ | `mask_notices.rs`・`sheet_notices.rs`・`split_notices.rs` |
| `DrawnNorthLineRules.shownCourse`・`setOmitsNorthLines` | `north_line_rules.rs` |
| `PaperNotices`・`EveryCourseNotices` | `paper_notices.rs`・`every_course_notices.rs` |

| `DocumentModel+Forks`・`+Classes`・`+Settings`・`+RuleSet`・`+Stage`・`+Descriptions` | `document_state/forks.rs`・`classes.rs`・`settings.rs`・`rule_set.rs`・`finding_rows.rs`・`card.rs` |

Rust に移さなかった関数と行き先は `docs/test-port/W3c.md` の表のとおり。

## ux4 を外した所

範囲のテストファイルに触る ux4 のコミットは無い。e2fc20d の `joiningLegs` は入れておらず、`remove_element` は c066669 の形のまま。652292d のマスクの文の変更は入れていない。

## 推奨案で決めたことと、採らなかった案

| 決めたこと | 採らなかった案 | 理由 |
|---|---|---|
| 分岐の挿入は文書を複製して入れ子の深さを確かめ、通ってから差し替える | 入れてから戻す | 断ったときに文書が変わらないことを構造で保つため |
| 全コースの検査の止め方は `should_stop` 引数 | 大域の旗 | 文書を二つ開く形で取り違えが起きる |
| `notices_of_every_course` は各コースの前と、所見のあと、知らせのあとに聞く（N＋2 回） | 最後に一度だけ聞く | Swift と同じ位置で止められる |
| マスクの知らせの「面があるか」は外接の矩形の幅と高さを 0.05 と比べる | `Path::has_area` | Swift のとおり |
| `lies_within` の円は、縮めた幅か高さが負なら外と判定 | `Rect::inset_by` の裏返し | CG の null の矩形のとおり |
| `RelaySpecification::build` が基準の分岐を消す順は、入れ子の外から | Swift の順 | 入れ子の分岐があるときだけ違う。結果の文書は同じになる形にした |
| `NorthLineOmission::name` の空の道のりは `""` のまま | Swift の今のフォルダ名 | 環境で変わるため（テストで固定） |
| 所見と知らせは `DocumentState` の欄にせず、関数の引数で受ける | 欄に持つ | 検査に下絵の地物が要り、読み込むのが W4a のため |
| クラスの割り当ての断りは `EditError::Assignment` を足して返す | 文字列のまま返す | 呼ぶ側が断りの種類で分けられるようにするため（既存の型への足しだけで、既存の値は変えていない） |
| 入れ子の上限は `ForkCatalog::nesting_depth()` と `DEEPEST_FORK_NESTING` の比べ（`NestedTooDeep`）で持つ。Swift の 4 段の知らせと周回の 5 段の断りは別に残す | 一つの上限にまとめる | 三つの数の意味が違うため |

## 計画への追記

- X を ddcd252 にし、移す正を「c066669 ＋ 4269adc のコースを取る形 ＋ 465f7ad・79cdb4a の CourseEditor の部分 ＋ 79cdb4a の `findingRows` の紙の行と `go(to:)` の `.printArea` の腕」にした。
- Swift 版と違えた規則:
  - 編集で入れ子が 100 段を超える分岐を断る。断る関数は `insert_fork`・`insert_existing_fork`・`RelaySpecification::build`。文は「分岐の入れ子が 100 段を超えるので、この操作はできません」（`ForkEditError::NestedTooDeep`）。理由は、読む側が 100 段で断るので、編集で作れると保存した文書を読み直せなくなるため。
  - 全コースの検査を止める問いを引数で受ける。理由は、Rust に `Task` が無く、大域の旗は取り違えを招くため。
  - 所見と知らせを `DocumentState` に持たない。理由は、検査に下絵の地物が要り、読み込むのが W4a のため。
  - `NorthLineOmission::name` の空の道のりは `""`。
  - 周回を 24 段以上重ねた文書は、serde_json の再帰の上限で読み直せない（`loops_nested_more_than_swifts_own_limit_are_written_but_the_json_reader_gives_up_before_thirty`）。上限は足していない。Swift の周回の上限は 5 段なので、実際の編集では起きない。W2d の読み側に上限を足すかは次に `omstr-model` に触る段で決める。
- 知らせの型と計算（`MaskNotice`・`SheetNotice`・`SplitNotice`）を W3c で移した（計画の W3d の行のファイルの一部）。
- 「ux4 と混ざって持ち込めなかった変更」の候補は無い。

## 次の段へ

- W3c の続きは無い。`LaterWork` と `LaterStage` から `AddBranch`・`W3c` が消えたので、`LaterStage` を `match` する段は W3c の腕が無い前提で書く。クリックのテスト `every_press_action_arm_has_a_click_test` は変えずに通る。
- `go_to` は `FindingArrival`（地図の点・割り当てのクラス・マスクの編集）を返す。画面の側（W4a・W4c）はこれを使ってスクロールとカードの開きを行う。段階は Control・Leg・Fork・SplitRanges が Course、MaskEdit が WhiteAndSpecial、RelayClass・SheetWindow・PrintArea が Output。
- W4c（分岐・リレー・クラス・検査の結果の案内）: `variation_rows`・`shown_variation_name`・`structure_rows`・`tree_control_menu` は表示用に移した。画面の状態（開閉・選び）は持たせていない。
- W3d: 移した知らせの関数を引き継ぐときは、`SheetNoticeContext`（フォント・見出しの測り・記号の一覧）を引数で渡す形になっている。`emptyWindowCenter` と `PaperNoticeTests.testAnEmptyWindowSitsInTheMiddleOfThePrintedArea`（保留）。W3d のテストファイルの知らせの期待は受け持ちを W3d のままにし、この段で確かめた物と残りを名前で分ける（`docs/test-port/W3c.md` の同名の節にも同じ表がある）。

  | メソッド | この段で確かめた期待 | W3d に残る物 |
  |---|---|---|
  | `SheetEditingTests.testAWindowReachingPastTheReferenceMapIsNoticed` | 円の窓の「地図の外」（範囲 250・直径 300、縦か横の片方だけ、中心だけが中） | `addWindow`・`resizeWindow` を通す部分 |
  | `SheetEditingTests.testOverlappingWindowsNameTheEarlierWindow` | 後の窓が先の窓の番号を名指す、離れた窓は出ない | 窓を足す・動かす編集 |
  | `SheetEditingTests.testTheTitleAndTheWindowBadgeCountForTheEdgeAndForOverlaps` | 窓の紙の縁 | 見出しの縁・見出しとの重なり、バッジの数え方 |
  | `SheetEditingTests.testTurningAHandSetWindowOrForkingItsCourseLaterIsNoticedWithoutChangingTheWindow` | 分岐のあるコースの窓の知らせ、記号が入らない窓 | 手で置いた窓を回す・後で分岐させる編集の流れ |
  | `SheetEditingTests.testANewWindowFitsTheSymbolsAsAnUnturnedCircleInTheFirstFreePlace` | なし | 全部 |
  | `SheetEditingTests.testDeletingACourseRemovesItsWindowsFromEverySheetButKeepsTheSheets` | なし | 全部 |
  | `SheetSpecificationTests.testWindowsWithoutAPositionAreLaidOutWithoutOverlapping` | なし | 全部 |
  | `SplitEditingTests.testANoticeForEachRangeNotOnAnySheetEvenWithAWholeCourseWindow` | 範囲ごとの知らせ、コース全体の窓だけでは足りないこと | 窓を足して知らせが消える編集の流れ |
  | `MaskEditingTests.testNoticesNameAddWhiteEditsThatCoverSectionsOrKeptAreasInEveryCourseSharingTheControl` | 三つの `Kind` が出る・出ない | コントロールを共有する複数のコースそれぞれの知らせ、手修正を足す編集 |
- W4a: 全コースの検査を Worker で回すときは `notices_of_every_course` を呼び、`should_stop` で止める。`EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse` は W4a。
- 次に `omstr-rules` に触る段: W2c の確かめの minor。

## 未検証

| 項目 | 理由・埋めるのに要る物 |
|---|---|
| 画面での確かめ | W3c は画面を持たない（Rust のみ）。画面からの呼び出しは W4a・W4c |
| 知らせの `Kind` のうち `outsideMap`・`paperEdge`・`overlap`・`northLines` の出る・出ない | `outsideMap`・`paperEdge`・`northLines` は `sheet_notices.rs`、`overlap` の出ない側は `notice_kinds.rs` が確かめている。見出しに付く知らせ（見出しの縁・見出しとの重なり）は W3d に残る。`forked`・`symbolsDoNotFit`・マスクの三つ・`notOnAnySheet` は `notice_kinds.rs` で埋めた |
| 割り当ての断りの `notAnIndividualClass`・`notARelayClass` の文 | クラスの種類で計画を選ぶので `DocumentState` からは起こせない。文そのものは omstr-model が持つ |
| `fork_add_actions`・`findingMarkers`・`removeUnderlay` の取り消し・`DocumentModel+NorthLines` の文 | W3c の関数ではないので移していない。行き先は `docs/test-port/W3c.md` の「移さなかった関数と行き先」 |

## テストの書き写し

`docs/test-port/W3c.md` のとおり。64 メソッドのうち、書き写した 59、上流が書き写した 3、保留 2（`PaperNoticeTests.testAnEmptyWindowSitsInTheMiddleOfThePrintedArea`＝W3d、`EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse`＝W4a）、不要（ux4）0。

割り当ての外の OmstrAppTests（9 ファイル 48 メソッド）と上流が回した 4 メソッドは、本体を一つずつ読み直した。読み直しで、移したのにテストが無かった関数（枝の置き場・他の分岐・木のメニュー・分岐の追加・競技者の移動・割り当ての行）と、書き写したと書いたのに本体の期待を確かめていなかった 5 行を見つけ、`tests/document_fork_panels.rs` ほかで埋めて、表の扱いを直した。`DocumentModel+NorthLines` の文の組み立ては計画で W5b の担当なので、W3d・W4 と書いていた所を W5b に直した。

## コミット

| コミット | 内容 | 変えたファイル（`core/crates/omstr-edit/` の下） |
|---|---|---|
| 7e32400 | 分岐の木・クラス・リレー指定の編集（区切り 1） | 区切り 1 の `src/` と `tests/` |
| 8758e9a | 全コースの検査・所見の段階と行き先・知らせ（区切り 2） | 区切り 2 の `src/` と `tests/`、`core/Cargo.lock` |
| 90fb537 | 区切り 2 までの進み具合の記録 | `docs/reports/W3c.md`・`docs/test-port/W3c.md` |
| 03d1e3b | 分岐・クラス・設定・規則セット・所見の行を `DocumentState` に配線（区切り 3） | `src/document_state/{card,classes,finding_rows,forks,menu,mod,rule_set,settings}.rs`、`src/event_editing.rs`、`src/later_stage.rs`、`tests/document_forks.rs`、`tests/document_wiring_w3c.rs` |
| 9b6a820 | 残りの 4 関数と強めた試験、最初の報告 | `src/document_state/forks.rs`、`tests/document_forks.rs`、`tests/document_wiring_w3c.rs`、`tests/sheet_notices.rs`、`docs/` の二つ |
| 42be1a2 | 知らせの `Kind`・行き先の文・割り当ての断り・全部の値の名指し・枝の置き場と割り当ての行の試験 | `tests/{notice_kinds,destination_labels,assignment_refusal_texts,exhaustive_names,document_fork_panels}.rs`、`docs/` の二つ |
| （この報告のコミット） | 確かめ役の指摘（`overlap` の出ない側・円の窓の縦横・通知の重なり除き・周回 5 段の断り）と軽い直し | `tests/{notice_kinds,document_forks,relay_specification,document_fork_panels}.rs`、`docs/` の二つ |
