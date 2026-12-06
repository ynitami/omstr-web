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
| 1 テストが通り、上流を消していない | 全 crate のテストは通った（1140 通過・0 失敗・17 無視）。新しく無視された試験は 0、足した `#[ignore]` は 0。書き写す名前の一覧との照合も通った | `tmp/W3c/workspace-test.log`・`tmp/W3c/check-port.sh` |
| 2 書き写したテストが全部ある | 名前の照合で、一覧に無い名前は 0 | `tmp/W3c/check-port.sh` |
| 3 振り分けが漏れていない | 59＋3＋2 の 64。メソッドごとの出現回数は 1、保留の「引き取る段」の空欄は 0 | `tmp/W3c/check-port.sh` |
| 4 確かめの 1〜16 | 下の表 | 下の表 |
| 5 わざと壊す | 14 項目すべてで試験が落ち、戻したあとで通った。3 項目は初めて生き残ったので試験を強めてから落ちるのを確かめた | 下の表 |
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
| 10 | 通った | `tests/finding_stages.rs`、`tests/sheet_notices.rs`、`tests/document_wiring_w3c.rs`（`go_to` の段階・カード・`focused_fork`・戻り値） |
| 11 | 一部 | 知らせの文・`ForkEditError`・分岐の木・`RelaySpecificationError`・規則セットの知らせの文は字句で固定した。`AssignmentRefusal` の全文と題の一部は、名前の比べだけで文の字句までは固定していない |
| 12 | 通った | 区切り 2 で上流の関数・テストを変えていない |
| 13 | 通った | 所見・段階のテストは比べる件数が 0 でないことを確かめている。知らせは出る側と出ない側を同じ文書の形で確かめている |
| 14 | 一部 | 全部の値を名指しする `match` は `stage_of_*_kind` に置いた。`ForkTreeCommand`・`FindingObject` は使う側の `match` で全部の値を書いたが、Swift のソースの並びとの一覧の比べは置いていない |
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

### 全テスト

`cargo test --manifest-path core/Cargo.toml --workspace --locked -j 5 -- --test-threads=5` は 0 で終わった（1140 通過・0 失敗・17 無視。無視の 17 は始めの時点と同じ）。出力は `tmp/W3c/workspace-test.log`。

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
- `go_to` は `FindingArrival`（地図の点・割り当てのクラス・マスクの編集）を返す。画面の側（W4a・W4b）はこれを使ってスクロールとカードの開きを行う。段階は Control・Leg・Fork・SplitRanges が Course、MaskEdit が WhiteAndSpecial、RelayClass・SheetWindow・PrintArea が Output。
- W4b: `variation_rows`・`shown_variation_name`・`structure_rows`・`tree_control_menu` は表示用に移した。画面の状態（開閉・選び）は持たせていない。
- W3d: 移した知らせの関数を引き継ぐときは、`SheetNoticeContext`（フォント・見出しの測り・記号の一覧）を引数で渡す形になっている。`emptyWindowCenter` と `PaperNoticeTests.testAnEmptyWindowSitsInTheMiddleOfThePrintedArea`（保留）。W3d のテストファイルの知らせの期待は W3d のまま。
- W4a: 全コースの検査を Worker で回すときは `notices_of_every_course` を呼び、`should_stop` で止める。`EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse` は W4a。
- 次に `omstr-rules` に触る段: W2c の確かめの minor。

## 未検証

| 項目 | 理由・埋めるのに要る物 |
|---|---|
| 知らせの `Kind` ごとの「出る・出ない」の具体の文書による確かめ | `symbolsDoNotFit`・`forked`、マスクの三つ、分割の `notOnAnySheet` の出る側・出ない側が残る。文の字句は固定済み |
| `FindingDestination::label` の八つの `Target` × 同じ・違うコース | 一部のみ |
| 確かめの 11・14 の残り | 上の表のとおり。`AssignmentRefusal` の全文、`ForkTreeCommand`・`FindingObject` の Swift の並びとの比べ |
| 割り当ての外の OmstrAppTests の振り分け | メソッド名と本体の読み流しで行った。全メソッドの本体を一つずつ読んではいない |
| 画面での確かめ | W3c は画面を持たない（Rust のみ）。画面からの呼び出しは W4a・W4b |

## テストの書き写し

`docs/test-port/W3c.md` のとおり。64 メソッドのうち、書き写した 59、上流が書き写した 3、保留 2（`PaperNoticeTests.testAnEmptyWindowSitsInTheMiddleOfThePrintedArea`＝W3d、`EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse`＝W4a）、不要（ux4）0。

## コミット

| コミット | 内容 |
|---|---|
| 7e32400 | 分岐の木・クラス・リレー指定の編集（区切り 1） |
| 8758e9a | 全コースの検査・所見の段階と行き先・知らせ（区切り 2） |
| 03d1e3b | 分岐・クラス・設定・規則セット・所見の行を `DocumentState` に配線（区切り 3） |
| 90fb537 | 区切り 2 までの進み具合の記録 |
| （この報告のコミット） | 残りの 4 関数、強めた試験、`docs/test-port/W3c.md`・`docs/reports/W3c.md` |
