# W3c 報告

## 引き継ぎ

W3c は区切り 2 までで止めた（ゴールプロンプトの「打ち切りの線」）。区切り 1・区切り 2 はコミット済みで、区切り 3 は着手していない。区切りの途中では止めていない。

区切り 3 の残り（どれも `core/crates/omstr-edit`。この順で進めると前の物の上に載る）:

| # | 残り | Swift の元 | 置き場の案 |
|---|---|---|---|
| 1 | `edit_forks` に `fork_edit_notices` の知らせ（文書が変わったときだけ `message` を `Info` か空にする）を足す。`insert_existing_fork`・`unmake_loop`・`add_branch`・`remove_branch`・`move_branch`・`remove_element`・`append_fork`・`insert_existing_fork_at_placement`・`other_forks`・`variation_rows`・`shown_variation_name`・`show_variation`・`is_placement`・`is_shown_branch`・`run`（`ForkTreeCommand`）・`open_from_tree`・`tree_control_menu`・`representative_code`・`representative_label_text`・`branch_length_notices`（所見は引数） | `DocumentModel+Forks.swift` | `document_state/forks.rs`（新規）と `card.rs` の `edit_forks` |
| 2 | `LaterWork::AddBranch` と `LaterStage::W3c` を消し、`run_menu_command` の `MapMenuCommand::AddBranch` から `add_branch` を呼ぶ。「枝の数が 1 つ増え、取り消し一回で戻る」テストと、`every_press_action_arm_has_a_click_test` の一覧の書き換え | `DocumentModel+MapMenu.swift` の `run(_:on:)` | `document_state/menu.rs`・`later_stage.rs` |
| 3 | クラスの編集と行（`Entrant`・`AssignmentRow`・`AssignmentEntry`・`AssignmentRefusal` ほか） | `DocumentModel+Classes.swift` | `document_state/classes.rs`（新規） |
| 4 | コースの設定の編集（`set_display` の `live`、`set_lower_purple_position`、`set_purple_blend`、`rename_course`、`delete_course`、`set_print_scale`、`set_climb`、`clear_print_area`、`edit_selected_leg`、`set_special_symbol_courses`、`finding_title`）と、`places_special_symbols_and_sets_print_scale_climb_and_area_settings` | `DocumentModel+Settings.swift` | `document_state/settings.rs`（新規） |
| 5 | 規則セット（`RuleSetNotice` の `text`・`dot_label`・`can_be_dismissed`、`rule_set_notice`、`switch_rule_set`） | `DocumentModel+RuleSet.swift` | `document_state/rule_set.rs`（新規） |
| 6 | 所見の部分（`progress_of` を呼ぶ `progress`、`total_warnings`、`findings_button_title`、`title_of`、`courses_title_of`、`finding_rows`（紙の行を含む）、`mask_edit_title`、`FindingRow`、`go_to`（コース → 段階 → カード・`focused_fork` の順。戻り値で地図の点とページを返す））と `controls_missing_description`。所見と知らせは引数で受け、`DocumentState` に欄を足さない | `DocumentModel+Stage.swift`・`+Descriptions.swift` | `document_state/finding_rows.rs`（新規） |
| 7 | 取り消しのテスト（分岐の木・クラス・設定・`switch_rule_set`・`set_special_symbol_courses`）、`set_display` の流れ、`edit_forks` の知らせのテスト、文の字句のテスト（確かめの 11・14） | 完了条件 4 の 6・7・11・14 | `tests/document_*.rs` |
| 8 | 割り当ての外の OmstrAppTests の振り分けと、上流が回した 4 メソッド（`DescriptionFieldTests.testARowWithoutAFeatureCarriesTheWarning`・`StageTests` のレール・`testCreatesRenamesAssigns…KeepsThemOnReopen`・`testOpensConvertedSubjectCoursesAndChecksThem`=保留 W4a） | 手順の「テストの振り分け」 | `docs/test-port/W3c.md` の「確かめたほかのテストファイル」 |
| 9 | わざと壊す 13 項目の実行、完了条件 1 の名前の照合、2・3 のスクリプト、`OMSTR_TEST_OUT="$PWD/tmp/W3c" scripts/test.sh`、報告の仕上げ | 完了条件 5・8 | — |

## 持ち込み

- 追いついた Swift 版のコミット: ddcd252。移す正は「c066669 ＋ 4269adc のコースを取る形 ＋ 465f7ad・79cdb4a の CourseEditor の部分（`PaperNotices`・`EveryCourseNotices`・紙の行の鍵・`.printArea`）」。
- 入れたコミットの変更: 4269adc（コースを渡す形）、465f7ad（`noticesOfEveryCourse`、`PaperNotices`）、79cdb4a（`paperNotice` の鍵、`.printArea`・「印刷範囲を見る →」）。29bef2a は基準の地図の範囲に `Event::reference_map_extent` を使う形で入れた。
- 外したコミット: e2fc20d（`joiningLegs`）、652292d（マスクの文の変更。c066669 の字句「（window は R、コリドーは W/2 の内側）」のまま）。

## 完了条件

区切り 2 で確かめた物と、区切り 3 に回した物を分ける。

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1 テストが通り、上流を消していない | 全 crate のテストは通った（1115 通過・0 失敗・17 無視）。新しく無視された試験は 0、足した `#[ignore]` は 0。名前の照合は区切り 3 で行う | `tmp/W3c/workspace-test.log` |
| 2 書き写したテストが全部ある | 区切り 3 で行う（表は `docs/test-port/W3c.md`） | — |
| 3 振り分けが漏れていない | 59＋3＋2 の 64。スクリプトでの照合は区切り 3 | `docs/test-port/W3c.md` |
| 4 確かめの 1〜16 | 下の表。未了は区切り 3 | 下の表 |
| 5 わざと壊す | 未実施（区切り 3） | — |
| 6 上流を変えていない | 一つ目は 0 で終わった。二つ目（`omstr-model/src` の消えた行）は 0 行、三つ目（既存ファイルへ足した行）は 0 行。W3a-1・W3a-2・W3b のテストの `-` 行は 0 | `tmp/W3c/removed-lines.txt`・`tmp/W3c/model-added-lines.txt` |
| 7 範囲 | 範囲の外の変更は無い。`core/Cargo.lock` の差は `omstr-rules`・`omstr-text` を `omstr-edit` の依存に足した 2 行だけ | `git diff --name-only` |
| 8 `scripts/test.sh` | 区切り 2 の時点で通った（Playwright は 79 通過・4 スキップ、`すべて通った`）。区切り 3 のあとで流し直す | `tmp/W3c/test-sh.log` |
| 9 告知の一覧 | 通った（`THIRD_PARTY_NOTICES.md に全部ある`） | `node scripts/third-party-list.mjs --check` |
| 10 参照用のコピー | 読むだけで、変えていない | — |
| 11 報告の見出し | この報告で満たす | — |
| 12 コミットされていない変更 | 報告のコミットで空にする | — |

### 確かめの 1〜16 の受け持ち

| # | 状態 | 受け持ち |
|---|---|---|
| 1 | 通った | grep の結果が始めの時点と同じ 0 行 |
| 2 | 通った | grep の結果が 0 行 |
| 3 | 通った | `tests/fork_nesting_limit.rs`・`tests/fork_editing_notices.rs`（`nesting_beyond_the_limit_is_reported_at_edit_time`） |
| 4 | 区切り 3 | `tmp/W3c/changed-methods.tsv` の 2 メソッドは `docs/test-port/W3c.md` に「c066669 ＋ 79cdb4a」で載せた |
| 5 | 一部 | `DocumentState` に所見・知らせの欄を足していない（`grep -nE 'findings|notices' …/document_state/mod.rs` が何も出さない）。W3c が足す状態の欄は無い |
| 6 | 区切り 3 | — |
| 7 | 区切り 3 | — |
| 8 | 区切り 3 | `AddBranch`・`W3c` が `later_stage.rs` に残っている |
| 9 | 通った | `tests/course_checks.rs`（`the_stop_question_is_asked_before_each_course_and_stopping_before_the_second_skips_its_findings`・`a_cancelled_check_of_every_course_stops_instead_of_finishing`）、`tests/paper_notices.rs`（`the_check_of_every_course_asks_before_each_course_and_twice_more`） |
| 10 | 通った | `tests/finding_stages.rs`（`every_rule_row_and_every_notice_has_a_stage`・`class_and_assignment_findings_go_to_output_and_the_rest_to_course`・`each_kind_of_object_has_its_own_stage_and_label`）。`FindingDestination::label` の全分かれ道（`Target` 八つ × 同じ・違う）は一部だけ。残りは区切り 3 |
| 11 | 一部 | 知らせの文（`sheet_notices.rs` の `mask_and_split_notice_messages_read_as_swift_wrote_them` ほか）、`ForkEditError` の文（`fork_edit_errors_read_as_in_c066669`）。分岐の木・`RelaySpecificationError` の文は区切り 1 のテスト。残りの文（`RuleSetNotice`・`AssignmentRefusal`・題）は区切り 3 |
| 12 | 通った | 区切り 2 で上流の関数・テストを変えていない |
| 13 | 通った | 所見・段階のテストは比べる件数が 0 でないことを確かめている。知らせは出る側と出ない側を同じ文書の形で確かめている |
| 14 | 一部 | 全部の値を名指しする `match` は `stage_of_*_kind` に置いた。Swift のソースの並びを写した一覧との比べは、`tests/finding_stages.rs` の `the_notice_kind_lists_hold_every_kind_in_swifts_order` と段階の表の期待。`ForkTreeCommand`・`FindingObject` などの比べは区切り 3 |
| 15 | 通った | `tests/course_checks.rs` の `an_empty_shared_description_counts_once_and_names_both_courses` と `a_shared_leg_through_a_forbidden_area_counts_once`、`the_list_covers_every_course_and_counts_a_shared_control_once` |
| 16 | 通った | `tests/sheet_notices.rs` の `the_underlay_name_in_a_north_line_notice_is_the_last_path_component` |

### 全テスト

`cargo test --manifest-path core/Cargo.toml --workspace --locked -j 5 -- --test-threads=5` は 0 で終わった（1115 通過・0 失敗・17 無視。無視の 17 は始めの時点と同じ）。出力は `tmp/W3c/workspace-test.log`。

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

Rust に移さなかった関数と行き先は `docs/test-port/W3c.md` の表のとおり。`DocumentModel` の拡張の関数は区切り 3 に回した。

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

- W3c の区切り 3: 上の「引き継ぎ」の表。
- W3d: 移した知らせの関数を引き継ぐときは、`SheetNoticeContext`（フォント・見出しの測り・記号の一覧）を引数で渡す形になっている。`emptyWindowCenter` と `PaperNoticeTests.testAnEmptyWindowSitsInTheMiddleOfThePrintedArea`（保留）。W3d のテストファイルの知らせの期待（`SheetEditingTests` の `testAWindowReachingPastTheReferenceMapIsNoticed` ほか）は、区切り 3 で確かめる分を W3c が受け持ち、残りは W3d のまま。
- W4a: 全コースの検査を Worker で回すときは `notices_of_every_course` を呼び、`should_stop` で止める。`EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse` は W4a。
- 次に `omstr-rules` に触る段: W2c の確かめの minor。

## 未検証

| 項目 | 理由・埋めるのに要る物 |
|---|---|
| 区切り 3 の全部 | 打ち切りの線で止めた。上の「引き継ぎ」 |
| わざと壊す 13 項目 | 区切り 3 で行う |
| 区切り 3 のあとの `scripts/test.sh` の流し直し | 区切り 2 の時点では通った。区切り 3 の変更の後は未実施 |
| 知らせの `Kind` ごとの「出る・出ない」の具体の文書による確かめ | `symbolsDoNotFit`・`forked`、マスクの三つ、分割の一つが残る。文の字句は固定済み |
| `FindingDestination::label` の八つの `Target` × 同じ・違うコース | 一部のみ |

## テストの書き写し

`docs/test-port/W3c.md` のとおり。64 メソッドのうち、書き写した 59、上流が書き写した 3、保留 2（`PaperNoticeTests.testAnEmptyWindowSitsInTheMiddleOfThePrintedArea`＝W3d、`EveryCourseFindingsTests.testClosingTheDocumentStopsItsCheckOfEveryCourse`＝W4a）、不要（ux4）0。

## コミット

| コミット | 内容 |
|---|---|
| 7e32400 | 分岐の木・クラス・リレー指定の編集（区切り 1） |
| 8758e9a | 全コースの検査・所見の段階と行き先・知らせ（区切り 2） |
| （この報告のコミット） | `docs/test-port/W3c.md`・`docs/reports/W3c.md` |
