# W3d の報告

## 引き継ぎ

終わった。区切り 1〜4 をコミットした。完了条件 1〜12 の結果は下の「完了条件」。

## 持ち込み

追いついた Swift 版のコミットは ddcd252。移す正は「c066669 ＋ 入れたコミットの W3d の部分」。ddcd252 の作業ツリーは ux4 を戻していないので、c066669 の形を元にし、入れたコミットの変更を `git -C tmp/swift/ddcd252 show <SHA> -- <パス>` で読んで手で足した。

入れたコミット:

| コミット | 入れた物 |
|---|---|
| aa482bc | `MaskRanges`・`MaskProblemSet`・`MaskEditError` の文（「始め」の形）・区間の断りの文と名前の付け方・MaskRangeTests と MaskEditingTests の 1 |
| 0d6c284 | 白のページの一覧の中核（行の選び、区間にする、`stageDidChange` の `clearMaskList`） |
| da7f754 | 区間の境のコントロールを外したときの形（`MaskEditing` の 2 行は W3a-1 が移し済み）と MaskEditingTests の 2 と期待の変更 1 |
| 4269adc | コースを取る形だけ（`MaskLines` の 5 行と呼び方） |
| 5c0f792 | `MaskLines` の 9 行（レッグはコースが持つ） |
| 79cdb4a | `emptyWindowCenter`（決めた紙の印刷範囲の中心）・`totalNotices` の 1 行（紙の知らせを数に足す。`total_notices` は紙の知らせを引数で受ける）・PaperNoticeTests の 1 |
| 7206ee1 | ⇧ クリックで近い端を動かす、取り消しのあとの選び直し（`maskSelectionAfterRevert`）、Esc の `maskRows` の段、`releaseClick` の `clearMaskList` |
| c801c8b | 残りの `sectionCardRefusal` と `applySectionCard` の形（`addMaskSectionOverLeg`・`moveMaskSectionEnd`、伸ばしたら白のページを開く） |
| 0badc35 | `+MaskKeys` のキーの規則、`deleteKeyPressed` の 2 行（Delete の行き先）、`+MaskList` の 4 行 |
| cd388ae | `+MaskNames` の `maskGuideText` の 6 行だけ |

外したコミット:

| コミット | 外した物と理由 |
|---|---|
| 652292d | 窓とコリドーの大きさを直径にする（WX）。期待は c066669 の `radius`・`R=`・「change R and W」の 120 |
| 4bd81a0 | ux4。SplitMenuTests の「円の切れ目をすべて消す」の 1 行 |
| 813bbde | ux4。レッグの形を写す |
| 7d2b7da | W5a。`editablePrintArea` の本体（`printedPage` を読む）は引数で受けた |
| 64e3e00・efbd005・6f0919a・a57163e・47d4cb8 | ux4・ux6。CanvasGestures に触る。移した腕は c066669 の形 |
| 入れたコミットの画面と道具の部分 | `MaskSectionList`・`MaskPanel`・`PageForm`・`CanvasOverlay+MaskList`・`MapCardView`・`WindowSnapshot`・`LaunchMode`、行へのスクロール、写しの旗（W4d・WC・開発の道具） |

## 完了条件

始めの時点は `tmp/W3d/start-sha`（0c4932d）。結果は区切り 4 のコミットの直前と直後に流した物。

| 条件 | 結果 |
|---|---|
| 1 | `cargo test --workspace --locked` が 0 で終わった（`tmp/W3d/cut4-cargo.log`）。二行目〜四行目は何も出さない。二行目で節の名前に頼ったのは下の「名前を替えた試験」の 4 つ |
| 2 | 下の取り出し方で、名前 116・表の行 116。全部が `tmp/W3d/listed.txt` にある。`#[ignore]` は増えていない |
| 3 | 四つの表の行は 116。二度ある物・無い物は無い。保留は 0 |
| 4 | 下の「確かめの受け持ち」 |
| 5 | 下の「わざと壊した確かめ」。18 項目すべて、壊すと落ち、戻すと通った |
| 6 | 一つ目は 0 で終わる。二つ目・三つ目は 0 行（`omstr-model/src` を変えていない）。始めの時点のテストの `-` 行は下 |
| 7 | 何も出さない。`core/Cargo.lock` の差は無い |
| 8 | `OMSTR_TEST_OUT="$PWD/tmp/W3d" scripts/test.sh` が 0 で終わった（cargo test、wasm32 のビルド、型検査、告知の一覧、配信のビルド、Playwright の 71 件と 79 件。流し直しは無し。`tmp/W3d/cut4-test.log`）。コミットのあとの `git status --short` は空 |
| 9 | `node scripts/third-party-list.mjs --check` が 0 で終わる |
| 10 | 二つのコピーの `status --short` は空。HEAD は c066669 と ddcd252 |
| 11 | 見出しの確かめは何も出さない |
| 12 | コミットのあとの `git status --short` は空。ブランチは `main` |

条件 2・3 を確かめたスクリプト（リポジトリの根で流す）:

```bash
section() { awk -v h="## $1" '$0==h{on=1;next} /^## /{on=0} on && /^\| / && !/^\|---/' docs/test-port/W3d.md | sed 1d; }
names=$( { section 書き写した; section 上流が書き写した; } | awk -F' \\| ' '{print $4}' )
rows=$( { section 書き写した; section 上流が書き写した; } | wc -l | tr -d ' ' )
count=$(printf '%s\n' "$names" | grep -c .)
echo "条件 2: 取り出した名前 $count・表の行 $rows"
[ "$count" -gt 0 ] && [ "$count" -eq "$rows" ] || echo "条件 2: 数が合わない"
printf '%s\n' "$names" | while read t; do grep -qx "$t" tmp/W3d/listed.txt || echo "条件 2: 無い $t"; done
methods=$( { section 書き写した | awk -F' \\| ' '{print $3}'; section 上流が書き写した | awk -F' \\| ' '{print $3}'; section 保留 | awk -F' \\| ' '{print $2}'; section 不要 | awk -F' \\| ' '{print $2}'; } )
total=$(printf '%s\n' "$methods" | grep -c .)
echo "条件 3: 四つの表の行 $total"
[ "$total" -eq 116 ] || echo "条件 3: 116 でない"
printf '%s\n' "$methods" | sort | uniq -d | sed 's/^/条件 3: 二度ある /'
cut -f2 tmp/W3d/methods-target.tsv | while read m; do printf '%s\n' "$methods" | grep -qx "$m" || echo "条件 3: 無い $m"; done
section 保留 | awk -F' \\| ' '$4=="" {print "条件 3: 引き取る段が空 " $2}'
```

出力は次の二行だけだった。

```text
条件 2: 取り出した名前 116・表の行 116
条件 3: 四つの表の行 116
```

### 確かめの受け持ち

| 確かめ | 受け持つテストかコマンドの出力 |
|---|---|
| 1 ux4・ux6 の名前 | `git grep -cE` の数は始めの時点 0・今 0 |
| 2 入れなかったコミットの物 | 始めの時点 33・今 50。増えた 17 行は下の「確かめ 2 で増えた行」。どれも c066669 にある形 |
| 3 白の規則 | `mask_range.rs` の 11 と `comparing_the_first_partner_values_would_refuse_removing_the_wide_section`（集合で比べる。値で比べると落ちる）・`mask_troubles_list_every_problem_in_the_order_of_the_sections`、`mask_section_editing.rs` の `moving_start_to_one_onto_four_to_six_one_end_at_a_time_is_refused_either_way` |
| 4 期待の元 | `tmp/W3d/changed-methods.tsv` の 6 メソッドは全部 `docs/test-port/W3d.md` にあり、期待の元の列は空でない。652292d・4bd81a0 の行を入れていないのは `edits_survive_every_kind_of_course_edit_and_saving`・`invalid_sections_and_values_are_refused_without_changing_the_event`・`removing_a_boundary_control_moves_the_boundary_inward_and_drops_an_emptied_section`・`statements_build_a_course_with_sections_edits_and_course_changes`・`mistakes_name_their_line`・`the_split_item_sits_just_above_make_finish_and_fork_items_are_greyed_on_a_split_course` |
| 5 つながり | `DocumentState` の構造体に `pub` の欄は無い。`grep -nE 'findings\|notices' …/document_state/mod.rs` と、ページの欄の `awk … \| grep` は何も出さない。状態の型のファイルの `pub` の欄は、戻り値と引数の値の型（`ToolMemoryKey`・`OutputPlace`・`MaskRowSelection`・`MaskNote`・`MaskListRow`・`DescriptionPage`・`SplitPrintTarget`・`PaperPress`・`PaperMenuItem` など）だけ |
| 6 取り消し | `document_undo_w3d.rs` の `every_white_edit_undoes_in_one_step_under_the_swift_name`・`every_sheet_and_window_edit_undoes_in_one_step_under_the_swift_name`・`every_split_edit_undoes_in_one_step_under_the_swift_name`・`every_symbol_hiding_and_north_line_edit_undoes_in_one_step_under_the_swift_name`・`the_description_table_and_the_print_area_undo_in_one_step_under_the_swift_name`・`map_drags_preview_without_history_and_commit_one_step_on_release`・`paper_drags_preview_without_history_and_commit_one_step_on_release` |
| 7 取り消しのあとの選び直し | `undoing_a_sheet_edit_reopens_the_sheet_and_follows_the_selected_windows_course`・`undoing_on_the_white_page_selects_the_section_the_undo_brought_back`・`undoing_on_another_page_lets_go_of_a_section_the_undo_took_away`・`undoing_on_the_white_page_keeps_a_selected_section_the_undo_changed`・`undoing_on_the_white_page_selects_the_first_changed_section_in_course_order`（`document_undo_w3d.rs`） |
| 8 腕の置き換え | `later_stage.rs` への grep は何も出さない。腕ごとのテスト: `click_select_window_opens_the_sheets_page_and_selects_the_window`・`finishing_pending_points_with_each_tool`（手修正の多角形）・`releasing_each_gesture`（円）・`starting_a_move_on_a_window_a_print_area_or_the_description_table`・`starting_a_reshape_on_a_window_edge_or_a_print_handle`（`document_press.rs`）、`in_the_white_stage_a_leg_click_adds_a_section_and_then_offers_to_extend_it`（`document_card.rs`）、`the_toggle_split_menu_item_puts_in_and_takes_out_a_split`（`document_wiring_w3d.rs`）。W3a-2 の残りの 5 項目は `releasing_a_press_on_the_map_clears_the_mask_rows_and_the_mask_note`・`changing_the_stage_clears_the_mask_rows_and_the_mask_note`・`an_empty_press_in_the_output_stage_lets_go_of_the_selected_window`・`starting_a_reshape_on_a_window_edge_or_a_print_handle`（横か縦か）・`a_print_area_handle_reaches_two_and_a_half_times_the_pick_tolerance`・`a_map_window_handle_reaches_three_and_a_half_times_the_pick_tolerance` |
| 9 紙とつまみの当たり | `print_area_handles.rs` の全部、`sheet_paper_press.rs` の `the_dial_wins_over_the_window_only_when_the_window_is_selected`・`the_dial_comes_before_the_title_and_the_badge_belongs_to_its_window`・`the_title_counts_from_its_low_edges_but_not_its_high_edges_and_only_when_drawn`・`the_later_window_wins_where_windows_overlap`・`dragging_the_dial_turns_clockwise_and_snaps_to_the_step`・`the_dial_reads_straight_down_as_half_a_turn_and_rounds_halves_away_from_zero` |
| 10 文の書式 | `mask_lines.rs` の全部、`specifications.rs` の `split_specifications_go_through_the_course_names_in_canonical_order`・`split_specifications_find_courses_under_canonical_equivalence_and_count_elements_with_forks`・`sheet_specifications_skip_unknown_keys_find_courses_under_canonical_equivalence_and_refuse_fractional_ranges` |
| 11 文の字句 | `mask_edit_errors_read_as_the_swift_texts`、`every_sheet_edit_error_has_its_swift_message`、`every_split_arrange_refusal_has_its_swift_reason`、`value_texts_w3d.rs` の 5、`the_white_list_sentences_read_as_the_swift_source`（`maskGuideText`・`changeSentence`・`sectionCardRefusal`・`maskRefusal`・名前の付け方・`maskTroubleNotices`）、`the_paper_menu_and_the_arrange_title_read_as_the_swift_source`、`sheet_state.rs` の `rows_and_the_course_windows_line_name_the_paper_windows_and_this_course`・`adding_a_window_needs_a_plain_course_and_selects_the_new_window`、操作の名前は確かめ 6 のテスト。`SymbolHidingSummary` は `symbol_hiding_list.rs`、分割の行と札の文と `MaskShapeKind` の文は W3a-1・W3b のテスト（`split_ranges.rs`・`tool_list.rs`） |
| 12 上流 | 完了条件 5・6 |
| 13 空の比べ | 一覧と知らせの試験は件数を確かめる行を置いた（例 `value_texts_w3d.rs` の `swift.len()`、`the_white_list_sentences_read_as_the_swift_source` の `sentences.len()`、`the_model_lists_notices_for_add_white_edits_over_the_sections` の 3 種）。断る確かめは通る側も確かめた（`section_card_refusal` の `AddSection` は `None`、`mask_refusal` の `NoSuchSection` は `None`） |
| 14 全部の値を名指し | 文を持つ型: `MaskEditError`（`mask_edit_errors_read_as_the_swift_texts`）・`SheetEditError`（`every_sheet_edit_error_has_its_swift_message`）・`PaperPressTarget`（`every_paper_press_target_is_named`）・`PrintAreaHandle` の八つ（`every_handle_is_hit_at_its_own_place_and_at_exactly_the_radius`）・`SplitRefusal`（W3a-1 の `exhaustive_names.rs`）・`SplitArrangeRefusal`（`every_split_arrange_refusal_has_its_swift_reason`）・`SymbolHidingNotice` の `Kind`・`HidingColumn`・`SymbolGroupKind`・`HiddenSymbolsBadge`・`DescriptionCorner`（`value_texts_w3d.rs`）・`MaskTrouble`（`mask_troubles_list_every_problem_in_the_order_of_the_sections` と、文は `the_white_list_sentences_read_as_the_swift_source`）。文も段階も行き先も持たない型（`MaskShiftClick`・`MaskRangeMove`・`PaperMenuCommand`・`SymbolHidingError`（Swift に文が無い）・`HidingCheck`・`GroupCheck`・`MaskListKey`）は名指しの一覧を置いていない。どの関数も `_` を使わない `match` |
| 15 正準等価と字句 | コース名とコントロールの番号: `mask_lines.rs` の `course_names_and_control_codes_match_under_canonical_equivalence`、`specifications.rs` の 2。記号の番号: `search_and_codes_match_under_canonical_equivalence_and_ignore_case_in_names`。シート名と U+200B: `renaming_trims_newlines_and_zero_width_spaces_and_compares_names_under_canonical_equivalence` |
| 16 状態の分け方 | `document_wiring_w3d.rs` の `changing_the_course_clears_the_mask_rows_the_mask_note_and_the_selected_window`・`releasing_a_press_on_the_map_clears_the_mask_rows_and_the_mask_note`・`changing_the_stage_clears_the_mask_rows_and_the_mask_note`・`an_empty_press_in_the_output_stage_lets_go_of_the_selected_window`・`opening_a_print_target_from_the_splits_page_moves_to_the_output_stage_on_paper_with_the_window_selected`・`showing_the_sheets_of_stage_four_from_the_splits_page_moves_to_the_output_stage_without_opening_a_sheet`・`going_to_a_white_notice_selects_the_hand_edit_and_going_to_a_sheet_notice_opens_the_sheet_on_paper`、`sheet_state.rs` の 17（ページを返す値） |

### 確かめ 2 で増えた行

`git diff "$START" HEAD -- core/crates/omstr-edit | grep -E '^\+' | grep -E '<確かめ 2 の式>'` の 17 行。

| 行 | 中身 | 外したコミットの物でない理由 |
|---|---|---|
| `let diameter = …hypot… * 2.0;`・`SheetSize::new(diameter, diameter)`（地図の窓の縁と紙の上の縁、2 か所で 4 行） | 円の窓の縁を引いたときの大きさ | c066669 の `+MapWindows.swift` 226 行と `+PaperPress.swift` 99 行の `let diameter` そのまま。652292d の区間の直径とは無関係 |
| `let diameter = fitted.width + 2.0 * offset.x.hypot(offset.y);`・`SheetSize::new(diameter, diameter)` | 手で決める円の大きさの始まり | c066669 の `SheetEditing.swift` 264 行 |
| `editable_print_area` の 11 行 | 印刷範囲のつまみを引ける矩形を受ける欄と関数 | c066669 の `MapPress+PrintArea.swift` 9 行の `editablePrintArea`。7d2b7da が変えた本体（`page.frame`）は移さず、矩形を `LaterStageHits` の引数で受ける |

### わざと壊した確かめ

壊し方は `/private/tmp/claude-501/s/021868407687/scratchpad/breaks.py` で一つずつ当て、受け持つテストのファイルだけを流し、元に戻して流し直した。壊した変更はコミットしていない。結果の一覧は `tmp/W3d/breaks-summary.tsv`。

| 項目 | 壊し方 | 壊したとき落ちたテスト | 戻したとき |
|---|---|---|---|
| 1 | `maskProblemsAdded` を問題の集合でなく `mask_section_problems` の値で比べる（値で新しい物があれば断る） | `removing_the_wide_section_of_three_keeps_the_old_overlap_of_the_other_two`・`comparing_the_first_partner_values_would_refuse_removing_the_wide_section`・`a_new_overlap_is_refused_naming_the_changed_section_in_any_course` | 通った |
| 2 | `endToMove` で等しいとき始めを動かす（`<` を `<=`） | `shift_click_moves_the_start_above_the_end_below_and_the_nearer_end_inside` | 通った |
| 3 | `movingEnd` で一行ずつ戻らずすぐ断る（後退の繰り返しを 0 回） | `ranges_count_forks_and_loops_as_elements_and_never_stop_on_them`・`moving_an_end_stops_at_the_nearest_neighbour_and_reports_it`・`the_list_moves_one_end_and_carries_the_other_when_it_overtakes_it`・`the_start_to_one_and_two_to_three_case_moves_in_two_steps_and_shift_click_stops` | 通った |
| 4 | `freePosition` の外接の矩形を原点の大きさ 0 の矩形から `union` で始める | `a_second_window_steps_right_by_two_millimetres_until_it_no_longer_overlaps` | 通った |
| 5 | `freePosition` で見出しとの重なりを見ない | `a_title_on_the_clearance_corner_pushes_the_first_free_place_off_it` | 通った |
| 6 | `emptyWindowCenter` を c066669 の形（印刷範囲か基準の地図の範囲の中心）に戻す | `an_empty_window_of_a_course_without_a_print_area_centres_on_its_finish_circles_not_on_the_map` | 通った |
| 7 | `PrintAreaHit.hit` で左の辺より先に右の辺を見る | `each_side_is_hit_within_the_tolerance_and_the_left_is_looked_at_before_the_right` | 通った |
| 8 | `SheetDial.degrees` の `atan2` の二つの引数を入れ替える | `dragging_the_dial_turns_clockwise_and_snaps_to_the_step`・`the_dial_reads_straight_down_as_half_a_turn_and_rounds_halves_away_from_zero` | 通った |
| 9 | `MaskLines` の `option.split("=")` で空の部分を捨てない | `a_point_swift_would_read_past_its_parts_is_a_mistake_on_its_line`・`splitting_drops_empty_parts_and_non_numbers_like_swift` | 通った |
| 10 | `MaskLines` で語をタブでも区切る | `a_tab_does_not_separate_words_and_full_width_spaces_around_a_line_are_trimmed` | 通った |
| 11 | `SplitSpecification.apply` の鍵を並べずに回す | `split_specifications_go_through_the_course_names_in_canonical_order` | 通った |
| 12 | 「白で隠す」の列で、全体で隠している記号を `chosen` にする | `a_group_check_hides_every_symbol_including_unused_ones`・`rows_speak_their_state_and_the_white_column_says_when_it_has_no_effect`・`the_white_column_shows_codes_hidden_everywhere_as_implied_not_chosen` | 通った |
| 13 | `copySymbolHiding` で白の無いコースにも「白で隠す」を写す | `copying_overwrites_the_chosen_underlay_and_leaves_the_white_content_alone`・`copying_to_a_course_without_white_leaves_its_white_column_empty` | 通った |
| 14 | `sheetsDidRevert` で戻ったシートを開かない | `undoing_a_sheet_edit_reopens_the_sheet_and_follows_the_selected_windows_course` | 通った |
| 15 | `tool_fits` で紙の上でも全部の道具を許す | `the_tool_is_remembered_per_view_and_falls_back_to_select_where_its_dock_lacks_it` | 通った |
| 16 | メニューの `ToggleSplit` を何もしない形に戻す | `opening_a_print_target_from_the_splits_page_moves_to_the_output_stage_on_paper_with_the_window_selected`・`showing_the_sheets_of_stage_four_from_the_splits_page_moves_to_the_output_stage_without_opening_a_sheet`・`the_toggle_split_menu_item_puts_in_and_takes_out_a_split` | 通った |
| 17 | `cancelOnEscape` から `maskRows` の段を抜く | `escape_closes_the_card_first_then_the_mask_rows` | 通った |
| 18 | コース名の比べをバイト列で比べる（`swift_text.rs` の正準等価の比べ） | `course_names_and_control_codes_match_under_canonical_equivalence` | 通った |

区切り 4 で足した場面: 1・5・6 は区切り 3 までのテストでは落ちなかった。1 は壊し方を「値で比べて新しい物があれば断る」に直すと 3 件が落ちた。5 は見出しを描かないシートでしか置き場を確かめていなかったので、見出しを置き場の角へ動かす `a_title_on_the_clearance_corner_pushes_the_first_free_place_off_it` を足した。6 は c066669 の形と 79cdb4a の形が、印刷範囲のあるコースでも空のコースでも同じ中心になるので、印刷範囲が無くゴールだけがあるコース（自動の紙はゴールの円の中心。手で計算した値と 1e-9 の許しで比べる）を確かめる `an_empty_window_of_a_course_without_a_print_area_centres_on_its_finish_circles_not_on_the_map` を足した。

### 始めの時点のテストを変えた所

`git diff "$START" HEAD -- core/crates/omstr-edit/tests` の `-` 行（ファイルの見出しの行を除く）。

```text
-use omstr_edit::later_stage::LaterStage;
-fn in_the_white_stage_a_leg_click_offers_to_add_a_section_and_then_to_extend_it() {
-    let later = app.model.apply_section_card();
-    assert_eq!(later.later().map(|call| call.stage()), Some(LaterStage::W3d));
-use omstr_edit::later_stage::{LaterStage, LaterWork, Outcome};
-use omstr_model::course_mask::MaskEditOperation;
-    CustomColor, CustomColorID, CustomGeometry, CustomObjectID, CustomSymbol, CustomSymbolID, CustomSymbolKind, LayerOrder, LayerTier, LineDash,
-use omstr_model::primitives::MapPoint;
-use omstr_model::sheet::{SheetID, SheetWindowID};
-use support::{point, App, Forked, HARNESS_TOLERANCE};
-fn click_select_window_is_left_to_a_later_stage() {
-    press.window = Some(MapWindowHit { sheet: SheetID::new("s"), window: SheetWindowID::new("w") });
-    assert_eq!(outcome.later().map(|call| call.work), Some(LaterWork::SelectWindowOnMap));
-    assert_eq!(later_stage(&outcome), Some(LaterStage::W3d));
-            Tool::MaskEdit(_, MaskShapeKind::Polygon) => assert_eq!(later_stage(&outcome), Some(LaterStage::W3d), "{tool:?}"),
-        if outcome.later().is_some() {
-            assert_eq!(app.model.event(), &before, "{tool:?}");
-        }
-fn starting_a_move_on_later_stage_objects_is_left_to_a_later_stage() {
-    let cases = [
-        (PressTarget::WindowCenter, LaterWork::StartMapWindowDrag),
-        (PressTarget::PrintFrame, LaterWork::StartPrintAreaEdit),
-        (PressTarget::DescriptionTable, LaterWork::StartDescriptionMove),
-    ];
-    for (target, work) in cases {
-        let mut app = built();
-        app.model.set_tool(Tool::Select);
-        let before = app.model.event().clone();
-        let mut press = pending(point(20.0, -50.0), target, None);
-        press.window = Some(MapWindowHit { sheet: SheetID::new("s"), window: SheetWindowID::new("w") });
-        press.print_area_hit = Some(PrintAreaHit::Inside);
-        press.custom_object = Some(CustomObjectID::new("o"));
-        let gesture = app.model.start_gesture_for(PressAction::Move, &press);
-        let Gesture::Later(call) = gesture else { panic!("{target:?} {gesture:?}") };
-        assert_eq!(call.work, work);
-        assert_eq!(app.model.event(), &before);
-        assert_eq!(app.model.released(Gesture::Later(call)).later().map(|call| call.work), Some(work));
-}
-#[test]
-fn starting_a_reshape_on_later_stage_objects_is_left_to_a_later_stage() {
-    let cases = [
-        (PressTarget::WindowEdge, LaterWork::StartMapWindowDrag),
-        (PressTarget::PrintHandle, LaterWork::StartPrintAreaEdit),
-    ];
-    for (target, work) in cases {
-        let mut app = built();
-        app.model.set_tool(Tool::Select);
-        let mut press = pending(point(20.0, -50.0), target, None);
-        press.window = Some(MapWindowHit { sheet: SheetID::new("s"), window: SheetWindowID::new("w") });
-        press.print_area_hit = Some(PrintAreaHit::Handle(0));
-        press.custom_object = Some(CustomObjectID::new("o"));
-        press.custom_vertex = Some(1);
-        let Gesture::Later(call) = app.model.start_gesture_for(PressAction::Reshape, &press) else { panic!("{target:?}") };
-        assert_eq!(call.work, work);
-        assert_eq!(call.stage(), work.stage());
-    }
-    assert_eq!(later_stage(&outcome), Some(LaterStage::W3d));
```

どれも次のどれかに当たる。ほかの期待の値は変えていない。

- `LaterWork` の期待の置き換え: `click_select_window_is_left_to_a_later_stage`・`starting_a_move_on_later_stage_objects_is_left_to_a_later_stage`・`starting_a_reshape_on_later_stage_objects_is_left_to_a_later_stage`・`in_the_white_stage_a_leg_click_offers_to_add_a_section_and_then_to_extend_it` の本体（名前を替えた）、`finishing_pending_points_with_each_tool` のマスクの多角形の腕と `outcome.later()` の分岐、`releasing_each_gesture` の円の腕の `LaterStage::W3d` の行、それに伴う `use` の行。
- 呼び方の変更: `PrintAreaHit::Handle(0)` を `PrintAreaHit::Handle(PrintAreaHandle::new(Side::Low, Side::Low))` に（Swift の `PrintAreaHit.handle(PrintAreaHandle)` の形）、`MapWindowHit` に `horizontal_edge` を足した形。`use` の行の並びの変更。
- `go_to` に足した期待: `document_wiring_w3d.rs` に置いた（始めの時点のファイルは変えていない）。

## 名前を替えた試験

click_select_window_is_left_to_a_later_stage	click_select_window_opens_the_sheets_page_and_selects_the_window	`SelectWindowOnMap` を後の段に回す期待から、W3d が窓を選んで「シート」のページを開く期待に替えた
starting_a_move_on_later_stage_objects_is_left_to_a_later_stage	starting_a_move_on_a_window_a_print_area_or_the_description_table	`StartMapWindowDrag`・`StartPrintAreaEdit`・`StartDescriptionMove` を後の段に回す期待から、W3d が窓の中心・印刷範囲・定義表を動かす期待に替えた
starting_a_reshape_on_later_stage_objects_is_left_to_a_later_stage	starting_a_reshape_on_a_window_edge_or_a_print_handle	`StartMapWindowDrag`・`StartPrintAreaEdit` を後の段に回す期待から、W3d が窓の縁と印刷範囲のつまみを引く期待に替えた
in_the_white_stage_a_leg_click_offers_to_add_a_section_and_then_to_extend_it	in_the_white_stage_a_leg_click_adds_a_section_and_then_offers_to_extend_it	`ApplySectionCard` を後の段に回す期待から、W3d が区間を足して白のページを開く期待に替えた

`finishing_pending_points_with_each_tool` と `releasing_each_gesture` は名前を替えず、マスクの多角形と円の腕の期待だけを本物の実行に替えた。

## Swift 版と Web 版の対応

### 型と関数

`omstr-edit` に足したモジュールと、受け持つ Swift のファイル:

| Rust（`core/crates/omstr-edit/src/`） | Swift（c066669 か ddcd252 の `Sources/CourseEditor/`） |
|---|---|
| `mask_problems.rs` | `MaskProblemSet`（aa482bc） |
| `mask_ranges.rs`（足した） | `MaskRanges` の残り（aa482bc） |
| `mask_editing.rs`（書き直した。`keep_mask_sections_on_course` は W3a-1 のまま） | `MaskEditing` |
| `mask_lines.rs`・`swift_text.rs` | `MaskLines`（4269adc・5c0f792 の形、652292d の `D=` は無し）と、Swift の字句の補助 |
| `symbol_hiding_list.rs`・`symbol_hiding_editing.rs` | `SymbolHidingList`・`SymbolHidingEditing` の残り |
| `print_area_handles.rs` | `PrintAreaHandles`（`map_press::PrintAreaHit` は再輸出にした） |
| `sheet_editing.rs` | `SheetEditing`（`emptyWindowCenter` は 79cdb4a の形） |
| `sheet_paper_press.rs` | `SheetPaperPress` |
| `sheet_specification.rs` | `SheetSpecification` |
| `split_editing.rs`（足した。W3a-1 の関数は変えていない） | `SplitEditing` の残り |
| `split_windows.rs` | `SplitWindows` の残り（知らせは W3c の `split_notices.rs`） |
| `split_specification.rs` | `SplitSpecification` |

書き写したテスト（`core/crates/omstr-edit/tests/`）:

| Swift のテストファイル | Rust のテストファイル | 書き写した数 | 備考 |
|---|---|---|---|
| MaskEditingTests（14） | `mask_section_editing.rs` | 12 | 上流が書き写した 2 は `mask_editing.rs`（W3a-1）。`testEveryPartOfTheRandomChangesHasItsOwnTest` は Rust の場面の分け方を確かめる形に置き換えた |
| MaskRangeTests（11） | `mask_range.rs` | 11 | |
| MaskLinesTests（3） | `mask_lines.rs` | 3 | |
| SymbolHidingListTests（15） | `symbol_hiding_list.rs` | 15 | |
| PrintAreaHandlesTests（5） | `print_area_handles.rs` | 5 | |
| SheetEditingTests（16） | `sheet_editing.rs` | 16 | |
| SheetPaperPressTests（4） | `sheet_paper_press.rs` | 4 | |
| SheetSpecificationTests（4） | `specifications.rs` | 4 | |
| SplitSpecificationTests（3） | `specifications.rs` | 3 | |
| SplitEditingTests・SplitWindowTests・SplitMenuTests（21） | `split_ranges.rs` | 19 | 上流が書き写した 2 は `split_editing.rs`（W3a-1） |
| PaperNoticeTests の 1（79cdb4a） | `sheet_editing.rs` の `an_empty_window_sits_in_the_middle_of_the_printed_area` | 1 | |

どのテスト名も、Swift の名前から `test` を除いた snake_case。各ファイルに Swift に無い確かめを足してある（この報告の「完了条件」の確かめの表）。

`core/crates/omstr-edit/src/document_state/` に足したモジュール:

| Rust | Swift（c066669 か ddcd252 の `Sources/OmstrApp/Model/`） |
|---|---|
| `pages.rs` | `+Pages` の `open(page:)`・`pageDidChange`・`isOnSheetPage`（ページは TypeScript が持ち、Rust は `SidebarPage` を引数で受け、開くページを `PageRequest` で返す） |
| `sheets.rs` | `+Sheets`（`openSheetPage`・`selectWindow`・`sheetsDidRevert`・`rememberOutputPlace`・`restoreOutputPlace`・`reconcileSheetState`、シートと窓の編集の包み） |
| `mask_list.rs` | `+Mask`・`+MaskTools`・`+MaskList`・`+MaskKeys`・`+MaskNames`（ddcd252） |
| `map_windows.rs` | `+MapWindows` の規則の部分・`MapPress+PrintArea`・定義表の置き場 |
| `splits.rs` | `+Splits`・`+SplitWindows` |
| `paper_press.rs` | `+PaperPress` |
| `symbol_hiding.rs` | `+SymbolHiding` |
| `sheet_rows.rs` | `Sidebar/SheetPanels.swift` の `sheetActions`・`windowActions`・`sheetRowSummary`・`courseWindowsLine`・`degreesText`・`addWindowTitle`（レビューでは W4d としていたが、SheetStateTests が文を比べるので移した） |

計画の表の外のファイルからの細かい対応と、Rust に移さなかった関数の行き先は `docs/test-port/W3d.md` の「移したほかのファイルの関数」「移さなかった関数と行き先」。

### `DocumentState` に足した欄

| 欄 | Swift の欄 |
|---|---|
| `tool_memory` | `toolMemory`（段階と紙か地図ごとの道具の覚え） |
| `open_sheet_id`・`canvas_mode`・`selected_window`・`selects_title`・`last_opened_sheet_id` | `+Sheets` の同名の欄 |
| `output_place` | `outputPlace` |
| `course_change_keeps_window` | `courseChangeKeepsWindow` |
| `mask_rows`・`mask_note`・`mask_end_click`・`mask_return_row` | `+MaskList`・`+MaskKeys` の `maskRows`・`maskNote`・`maskEndClick`・`maskReturnRow` |
| `selected_mask_edit` | `selectedMaskEdit` |
| `draws_hidden_symbols` | `drawsHiddenSymbols` |

サイドバーのページ（`page`・`lastPages`）は欄に持たず、TypeScript が持つ。

### ページを返す関数

| 関数 | 返す値 |
|---|---|
| `open_sheet_page` | 出力の段階なら `Open(Sheets)`。段階を 4 に移したときも `Open(Sheets)` |
| `show_paper_view`・`show_paper` | 開いたシートのページ（`Open(Sheets)`）か `None` |
| `select_window` | 窓を選んでシートを開いたとき、ページが「シート」でなければ `Open(Sheets)` |
| `select_window_on_map` | 同上（地図のまま） |
| `add_sheet`・`add_window`（二つ目の値）・`paper_clicked` | 足したシートか窓を開くページ |
| `arrange_unplaced_split_ranges` | 新しいシートを紙で開く `Open(Sheets)` |
| `open_print_target`・`show_sheets_of_stage_four` | 段階 4 に移して `Open(Sheets)` か `Open(PrintArea)` |
| `undo_on`・`redo_on` | 取り消せたら `Some(ページ)`。出力の段階でシートが戻れば `Open(Sheets)`、ほかの段階なら `RememberLast(Output, Sheets)` |
| `change_stage`・`page_did_change` | ページを引数で受ける（返さない） |

## ux4 を外した所

- 4bd81a0: SplitMenuTests の `testTheSplitItemSitsJustAboveMakeFinishAndForkItemsAreGreyedOnASplitCourse` は、c066669 の項目の並び（「円の切れ目をすべて消す」が無い）で書き写した（`split_ranges.rs` の同名のテスト）。
- 813bbde: レッグの形を写すメニューは移していない。`+Splits` の `endLabel` は W3b が c066669 の形で移し済み。
- CanvasGestures に触る ux4・ux6 のコミット（64e3e00・efbd005・6f0919a・a57163e・47d4cb8）: 印刷範囲・定義表・地図の窓の引き方は c066669 の `MapPress.swift` の `startMove`・`startReshape`・`released` の形で移した。
- 652292d: 区間の大きさは c066669 の `radius`・`R=` のまま。テストの期待も同じ。
- 7d2b7da: `editablePrintArea` の本体は移さず、印刷範囲の矩形を引数で受けた（W5a）。

## 推奨案で決めたことと、採らなかった案

- 白・記号を隠す・`MaskLines` の誤りは、`EditError` に値を足さず、それを包む型（`MaskEditError`・`SymbolHidingError`・`MaskLinesError`）にした。W3c の全部の値を名指しするテストの一覧を変えないため。
- シートと窓の編集は `SheetEditError` を返す。分け目の編集は Swift が `EditError` と `SplitRefusal` の両方を投げるので、既にある `EditError::Split` で返す。分割範囲を並べる編集は `SplitArrangeError`（断りかシートの誤り）。
- 窓の配置と見出しを測る物は、W3c の `SheetNoticeContext` を `SheetContext` という別名で受ける。同じ三つ（書体・見出しの測り・記号の一覧）を別の型にすると、呼ぶ側が二つ作ることになるため。採らなかった案: 編集の関数ごとに三つを別の引数で受ける案（引数が増え、知らせと編集で渡す物がずれうる）。
- `SheetSpecification`・`SplitSpecification` の JSON は serde で読み、知らないキーは読み飛ばす。整数の欄の `2.0` は断る（W2a-1 の `10000.0` と同じ扱い）。
- 乱数の場面は Rust の SplitMix64 で作り、Swift と同じ不変条件を確かめる（Swift の `random(in:using:)` の並びは合わせられない）。
- ページの受け渡し: ページを読む関数は `SidebarPage` を引数で受け、ページを開く関数は `PageRequest::{Open, RememberLast}` を返す。W3c の `go_to` と同じ形。採らなかった案: ページを `DocumentState` の欄に持つ案（計画の「画面の状態の持ち主」に反する）。
- `LaterStageHits` の形: 地図の窓のつまみと線、印刷範囲の当たり、定義表の当たりは入力のまま受け、`DocumentState` が `map_window_handle_hit`・`map_window_line_hit`・`print_area_hit`・`hits_description_table` を出して TypeScript が埋める。採らなかった案: `begin_press` の中で計算する案（紙の寸法と定義表の大きさが W5a の物で、引数が増える）。
- 紙と地図の当たりの受け方: 許し（`PICK_TOLERANCE_POINTS` = 4）に Swift の倍率（印刷範囲のつまみ 10/4、地図の窓のつまみ 14/4、北の目盛り 10 と 14 点、縁 6 点）を掛ける。
- Esc の `maskRows` の段は、`selectedMaskSection` と同じ段で消す。二つは互いを消すので、段を分けても振る舞いは同じ。
- シートの行の文（`sheetRowSummary` など）は、SheetStateTests の期待を弱めないため、W4d に回さずこの段で移した。
- 割り当ての外の OmstrAppTests の書き写し（優先 B）は削った。上流が回した 5 は書き写した。優先 A の確かめ（わざと壊す 18 項目で足りない場面を足すこと、文の字句の試験）に文脈を回した。

## 計画への追記

- 追いつく Swift 版を ddcd252 にし、移す正を「c066669 ＋ 入れたコミットの W3d の部分」にした。
- Swift 版と違えた規則:
  - `SheetSpecification` の「分割範囲が無い」の誤りの `sheet` に、Swift は分割範囲の番号を入れる（`if let number = window.range` が引数を隠す）。Rust はシートの番号を入れる（`a_missing_split_range_names_the_sheet_by_its_own_number_not_the_range_number`）。誤りの文が利用者に違うシートを指さないため。
  - `MaskLines`: Swift が止まる所（`":1,2"` のように配列の外を読む、`Int(Double)` が有限でない値や範囲の外の値で止まる）は、止めずにその行の誤りにした。16 進の浮動小数（`0x1p3`）は Swift のとおり読む。
  - JSON の整数の欄の小数の形（`"range": 2.0`・`"at": 2.0`）は断る。Swift の JSONDecoder は読むかもしれないが、W2a-1 の `10000.0` と同じく、Swift 版が書かない形なので断ってテストで固定した。
  - `SplitSpecification` の JSON の鍵が正準等価で同じ二つ（NFC と NFD）のとき、Swift の辞書は一つにまとめ、Rust の `HashMap` は二つに分ける。Swift 版が書かない形なので合わせていない。
- 計画の表の外のファイル（`+Mask`・`+MaskList`・`+MaskKeys`・`+MaskNames`・`+Splits`・`+SplitWindows`・`+PaperPress`・`+MapWindows` の規則の部分・`MapPress+PrintArea`）は区切り 3 で移す。MaskRangeTests を割り当てに足した（区切り 1 で書き写した）。
- `localizedCaseInsensitiveContains` の言語の設定: 記号の名前の検索は、正準化したうえで `omstr_model::text::lowercased`（言語に寄らない小文字化）で比べる。Swift は利用者の言語の設定に従うが、Web 版は端末の言語で結果が変わらないようにした（`search_and_codes_match_under_canonical_equivalence_and_ignore_case_in_names`）。
- `Sidebar/SheetPanels.swift` の `sheetActions`・`windowActions`・`sheetRowSummary`・`courseWindowsLine`・`addWindowTitle` もこの段で移した（`document_state/sheet_rows.rs`）。
- 「ux4 と混ざって持ち込めなかった変更」の候補: 無い。

## 次の段へ

- W4d: wasm の口に出す関数（白のページの一覧と行の選び、シートと窓、紙の上の押し方、分割、記号を隠す一覧、シートの行の文）。ページを返す戻り値（`PageRequest`）を受けてページを開くこと。行へのスクロール（`revealMaskRow`）、窓の札の並べ方と当たり（`mapWindowTags`・`mapWindowTagHit`）、`northLineOptions`、`rangeChoices`・`symbolHidingActions`。割り当ての外の OmstrAppTests のうち W4d と書いた物（`docs/test-port/W3d.md`）。
- W4a: 全コースの検査の結果（マスク・シート・分割・紙の知らせ）を `total_notices`・`shown_sheet_notices` に渡すこと（`waitForChecks`・`isCheckingEveryCourse`）。情報の窓の Esc の段。
- WC: 区間の輪郭と行の印（`selectedMaskOutline`・`maskRowPoints`・`CanvasOverlay+MaskList`）、隠した記号の場面、白の描き分け。SymbolHidingCanvasTests と北の線の層の試験。
- W5a: `printedPage`・`DescriptionSheet` から印刷範囲と定義表の矩形と紙の寸法を作り、この段の関数（`editable_print_area`・`place_description_table` の `DescriptionPage`）に渡すこと。7d2b7da の形。紙の絵。PrintPaperTests。
- W5b: `+NorthLines` の文と行。`set_omits_north_lines` の `perform` はこの段で `paper_press.rs` に置いた。
- WX: 652292d の窓とコリドーの大きさ（`MaskSection` の `radius` を直径にする所と、この段のテストの期待の `R=`・`radius`）。
- 次に `omstr-model` に触る段: `WindowOutline` は Swift の定義どおりだった。違いは見つけていない。
- 範囲の外で見つけたこと: 無い。

## 未検証

| 項目 | 理由・埋めるのに要る物 |
|---|---|
| 見出しの大きさに寄る窓の位置 | 見出しは Rust の同梱の書体で測るので Swift（CoreText）より短い（計画の WT-1）。見出しを描くシートの `freePosition` の具体の座標は Swift と比べていない。性質（重ならない・左にある・上下の順・見出しにかからない）だけを確かめた |
| SheetEditingTests の見出しに付く知らせ | `the_title_and_the_window_badge_count_for_the_edge_and_for_overlaps` は Swift と同じ値で通った。見出しの大きさの違いが効く位置では比べていない |
| 割り当ての外の OmstrAppTests のモデルの検査 | 優先 B を削ったので書き写していない。`docs/test-port/W3d.md` の「確かめたほかのテストファイル」に引き取る段を書いた。近い確かめがある物はそこに名前を書いた |

## テストの書き写し

`docs/test-port/W3d.md`。116 メソッドのうち、書き写した 112、上流が書き写した 4、保留 0、不要 0。不要（ux4）は空。割り当ての外の OmstrAppTests は 124 メソッドを読み、上流が回した 5 を書き写した（`document_w3d_upstream.rs`）。ほかの 119 は引き取る段を書いた（W4d 103・W5a 9・WC 4・W4a 1・W3a-2 が書き写し済み 2）。Swift に無い確かめは 81。

## コミット

| 件名 | 変更ファイル |
|---|---|
| W3d part 1: mask ranges and problems, mask editing, MaskLines, symbol hiding, print area handles | `core/crates/omstr-edit/src/` の `lib.rs`・`map_press.rs`・`mask_editing.rs`・`mask_ranges.rs`・`mask_lines.rs`・`mask_problems.rs`・`print_area_handles.rs`・`swift_text.rs`・`symbol_hiding_editing.rs`・`symbol_hiding_list.rs`、`tests/` の `document_press.rs`・`mask_lines.rs`・`mask_range.rs`・`mask_section_editing.rs`・`mask_support/mod.rs`・`print_area_handles.rs`・`symbol_hiding_list.rs` |
| W3d part 2: sheets and windows, paper press, sheet and split specifications, split editing | `core/crates/omstr-edit/src/` の `lib.rs`・`sheet_editing.rs`・`sheet_paper_press.rs`・`sheet_specification.rs`・`split_editing.rs`・`split_specification.rs`・`split_windows.rs`、`tests/` の `sheet_editing.rs`・`sheet_paper_press.rs`・`specifications.rs`・`split_ranges.rs` |
| W3d: report after part 2 | `docs/reports/W3d.md` |
| W3d part 3: document state wiring, LaterWork replaced, sheet state | `core/crates/omstr-edit/src/` の `later_stage.rs`・`map_press.rs`・`sheet_editing.rs`・`document_state/` の `card.rs`・`escape.rs`・`finding_rows.rs`・`gestures.rs`・`map_windows.rs`・`mask_list.rs`・`menu.rs`・`mod.rs`・`pages.rs`・`paper_press.rs`・`press.rs`・`sheets.rs`・`splits.rs`・`stage.rs`・`symbol_hiding.rs`、`tests/` の `document_card.rs`・`document_press.rs`・`document_undo_w3d.rs`・`document_w3d_upstream.rs`・`document_wiring_w3d.rs`・`sheet_state.rs`・`support/mod.rs`、`docs/reports/W3d.md` |
| W3d part 4: sheet row texts, upstream tests, value texts, test port and report | `core/crates/omstr-edit/src/document_state/` の `mod.rs`・`sheet_rows.rs`、`tests/` の `document_w3d_upstream.rs`・`document_wiring_w3d.rs`・`sheet_editing.rs`・`sheet_state.rs`・`value_texts_w3d.rs`、`docs/test-port/W3d.md`、`docs/reports/W3d.md` |
| W3d: count paper notices, widen the mask reselect tests | `core/crates/omstr-edit/src/document_state/sheets.rs`、`tests/` の `document_w3d_upstream.rs`・`document_wiring_w3d.rs`・`document_undo_w3d.rs`・`sheet_editing.rs`、`docs/test-port/W3d.md`、`docs/reports/W3d.md` |
