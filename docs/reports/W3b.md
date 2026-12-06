# W3b 報告

## 引き継ぎ

完了条件 5 の壊し方のうち「`cancelOnEscape` の定義の欄の段となぞりのカードの段の順を入れ替える」を除いて終わった。この壊し方は振る舞いを変えないので落ちるテストを作れず、壊し方を替えるかどうかの判断を待っている（「未検証」）。

## 持ち込み

- 追いついた Swift 版のコミットは ddcd252。上流の W3a の記録も ddcd252 で、上流の取り込みは無い。
- 移す正は「c066669 ＋ 4269adc のコースを取る形 ＋ 5c0f792」。4269adc は、レッグを読む・変える関数と割り当てたテストの呼び方に、どのコースのレッグかを渡す形だけを入れた。5c0f792 は W3a-1 が移したレッグをコースごとに持つ形と、`CourseLegOwnershipTests` の 6 メソッドを入れた。
- 外した ux4 のコミット: 64e3e00、813bbde、efbd005、6f0919a、a57163e、47d4cb8。
- 外した ux4 でないコミット: 0badc35（`deleteKeyPressed` の 2 行。白のページの区間の一覧で W3d）、e2fc20d（ux6 の `LegJoining`。コントロールを消したときに両側の曲線をつなぐ）。

## 完了条件

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| 1. Rust のテストと上流のテスト | 通った | `cargo test --manifest-path core/Cargo.toml --workspace --locked -j 5 -- --test-threads=5` が 0（ `tmp/W3b/cond1-test.txt`）。始めの時点のテストの名前で `listed.txt` に無いのは、下の「消した行と W3a-2 のテストの呼び方」に挙げた改名の 1 本だけ。新しい `#[ignore]` は無い |
| 2. 書き写したテストが全部ある | 通った | 下の「振り分けの確かめのスクリプト」の [2] が何も出さない。`#[ignore]` は無い |
| 3. 振り分けが漏れていない | 通った | 同じスクリプトの [3] が何も出さず、表の行は 76、「不要（ux4）」は 3、保留は 0 |
| 4. 確かめの 1〜16 | 通った | 下の表 |
| 5. わざと壊すと落ちる | 10 のうち 9 が落ちた | 下の表。「`cancelOnEscape` の定義の欄の段となぞりのカードの段の順を入れ替える」は、二つの段が同時に成り立たないので、入れ替えても振る舞いが変わらず、落ちるテストを作れない（「未検証」に書いた）。壊した変更はコミットしていない |
| 6. 上流を変えていない | 通った | 一つ目の `git diff --quiet` が 0。`omstr-model/src` の消した行は 0（`omstr-model/src` は変えていない）。W3a-2 のテストの `-` 行は下の「消した行と W3a-2 のテストの呼び方」に全部挙げた |
| 7. 変えたファイルが許した範囲 | 通った | grep が何も出さない。`core/Cargo.lock` の差は `omstr-edit` の依存の 3 行（`serde`・`serde_json`・`unicode-normalization`。どれも始めの時点の `Cargo.lock` に同じ版である） |
| 8. 全テストのスクリプト | 通った | `OMSTR_TEST_OUT="$PWD/tmp/W3b" scripts/test.sh` が 0（Playwright は 71 と 79 が通った。`tmp/W3b/cond8-test.txt`）、そのあと `git status --short` が空 |
| 9. 告知の一覧 | 通った | `node scripts/third-party-list.mjs --check` が 0 |
| 10. 参照用のコピー | 通った | 二つとも `status --short` が空で、HEAD が c066669 と ddcd252 |
| 11. 報告の見出し | 通った | 見出しの grep が何も出さない |
| 12. 残った変更とブランチ | 通った | `git status --short` が空（`tmp/` を除く）、ブランチは `main` |

### 確かめの 1〜16 の受け持ち

| 確かめ | 受け持つテストかコマンド |
|---|---|
| 1. ux4・ux6 の名前が無い | 二つの grep が `core/crates/omstr-edit` で始めの時点も HEAD も 0 件（`git grep -c` の和が 0 と 0）。増えた行は無い |
| 2. 外したコミットの物が無い | grep が始めの時点も HEAD も 0 件 |
| 3. なぞりの当てはめが Swift と同じ | `trace_fits_swift.rs` の every_exported_trace_fits_like_swift_at_every_tolerance（書き出したなぞり 291、当てはめのある 289 を loose・normal・exact で 289 ずつ比べた。座標と最大のずれの差は 0。比べた数が 0 でないことを確かめる行がある）、split_mix_64_gives_the_numbers_swift_gave_for_every_seed（11 の種の始めの 64 個） |
| 4. 期待の元 | スクリプトの [4] が何も出さない。changed-methods の 13 は全部表にあり、期待の元は c066669 か「c066669 ＋ 4269adc」か 5c0f792（`CourseLegOwnershipTests`）。ddcd252 を期待の元にした行は 0 |
| 5. つながりを飛ばせない | 状態の型のファイル（`document_state/` の `mod.rs`・`trace.rs`・`custom.rs`・`descriptions.rs`・`control_list.rs`）で欄に `pub` が無く、`&mut` を返す口と `_raw`・`_unchecked` の口も無い（W3a-2 の確かめの 5 の grep。出るのは値の型 `TraceDraft`・`TracedLeg`・`TraceNotices`・`DescriptionTarget` の欄だけ）。`document_trace.rs` の changing_the_shown_course_drops_the_kept_trace_and_the_moved_gap_marks、changing_the_stage_drops_the_moved_gap_marks、selecting_a_leg_again_drops_only_its_moved_gap_mark、a_card_other_than_the_trace_card_drops_the_traced_leg |
| 6. 取り消し | `document_trace.rs` の a_trace_is_one_undo_step_that_choosing_a_tolerance_reshapes_in_place（normal で 4 区間、exact で 5 区間、区間の端の座標を 0.01 mm で比べる。取り消すとなぞる前の文書・カード無し・残したなぞり無し、やり直すと exact の形）。`document_w3b_texts.rs` の each_custom_edit_undoes_in_one_step_under_its_swift_name、each_description_edit_undoes_in_one_step_under_its_swift_name（どれも取り消す前に文書が変わったことと、操作の名前を Swift の字句で確かめる） |
| 7. Esc の順 | `document_w3b_wiring.rs` の escape_while_tracing_drops_only_the_trace_in_progress、escape_with_a_kept_trace_drops_it_and_its_note_only、escape_with_a_description_field_drops_only_the_field、escape_on_the_trace_card_closes_it_and_forgets_the_traced_leg_only、escape_with_only_a_custom_object_selected_deselects_it_only（押す前に `escape_step()` がその段であることを確かめ、後の段の状態を全部入れて、押したあとの状態がその段の分だけ違うことを比べる） |
| 8. 腕の置き換え | `grep -nE 'PlaceCustomObject\|RemoveCustomObject\|MoveCustomObject\|StartTrace\|ContinueTrace\|ClearDescriptionField' core/crates/omstr-edit/src/later_stage.rs` が何も出さない。押す・離す・引く・Delete キーからの呼び出し: `document_press.rs` の place_with_each_tool_places_waits_or_is_left_to_a_later_stage と finishing_pending_points_with_each_tool の Custom の腕（置いた位置と件数）、trace_drags_start_a_trace_and_continue_only_a_kept_one。`document_custom.rs` の symbols_are_placed_moved_reshaped_and_deleted_on_the_map_with_undo（動かした位置・頂点の位置・Delete で消えた件数）。`document_descriptions.rs` の delete_empties_the_selected_field_instead_of_taking_the_control_out_of_the_course、`document_w3b_texts.rs` の a_pool_control_field_is_emptied_by_delete_and_closed_by_escape（欄の値）。`document_w3b_wiring.rs` の continuing_a_kept_trace_from_its_end_finishes_the_leg、a_trace_released_on_another_circle_asks_for_the_next_one_and_keeps_the_document、starting_a_trace_on_an_empty_spot_notes_the_refusal |
| 9. 一度だけの道具 | `document_w3b_wiring.rs` の a_one_shot_custom_point_returns_to_the_previous_tool_unless_pinned、a_custom_line_finished_with_return_clears_its_points_and_keeps_its_tool。`document_custom.rs` の placing_a_point_ends_the_one_shot_tool_and_an_empty_draft_places_the_default_text |
| 10. コードの変更 | `control_code_editing.rs` の an_empty_code_or_one_used_by_another_control_is_refused_with_a_reason、a_code_drops_surrounding_newlines_and_zero_width_spaces_like_swift（U+200B）、a_canonically_equivalent_code_counts_as_used（U+304C と U+304B U+3099）、a_new_code_survives_saving_and_reopening（`project_format`）。`document_code.rs` の the_code_is_changed_on_the_card_for_every_course_and_can_be_undone、an_empty_or_taken_code_is_refused_with_the_reason_and_changes_nothing、the_sharing_note_is_absent_when_no_other_course_uses_the_control。`setDimensions` の U+200B は `document_w3b_texts.rs` の each_description_edit_undoes_in_one_step_under_its_swift_name |
| 11. 文の字句 | `document_trace.rs` の the_trace_card_texts_match_the_swift_wording、the_trace_refusals_match_the_swift_wording。`document_w3b_wiring.rs` の a_trace_released_on_another_circle_asks_for_the_next_one_and_keeps_the_document（`TRACE_NEEDS_NEXT_CIRCLE`）。`custom_editing.rs` の every_layer_tier_has_the_label_of_the_swift_source、every_custom_symbol_shape_has_the_label_hint_and_minimum_of_the_swift_source、every_custom_edit_error_has_the_description_of_the_swift_source。`document_custom.rs` の the_below_underlay_notice_adds_the_paper_white_only_for_pdf_or_image_underlays。`description_cell.rs` の欄と指示の文。`document_w3b_texts.rs` の操作の名前と既定の名前。`document_code.rs` の `codeSharingNote` |
| 12. 上流を変えていない | 完了条件 6・7 |
| 13. 空の比べにしない | 取り消しのテストは取り消す前に文書が変わったことを確かめる（`assert_ne!`）。なぞりの突き合わせは比べた数が 0 でないことを確かめる |
| 14. 全部の値を名指しする | `trace_fits_swift.rs` の trace_tolerance_points_titles_and_order_match_swift（許容）、`custom_editing.rs` の `LayerTier`・`CustomSymbolShape`・`TextAlignment`・`CustomEditError` の 4 本、`description_cell.rs` の every_column_has_the_cell_title_of_the_swift_source、`control_list.rs` の every_kind_has_the_list_name_of_the_swift_source。比べる一覧は Swift のソースの並びを写した |
| 15. 定義の欄の選択 | `document_w3b_texts.rs` の a_pool_control_field_is_emptied_by_delete_and_closed_by_escape、the_instruction_field_of_the_finish_is_not_a_selected_field |
| 16. カスタムの既定値 | `document_w3b_texts.rs` の custom_defaults_are_the_swift_numbers_and_names。`document_custom.rs` の a_vertex_is_grabbed_within_one_and_a_half_tolerances_of_the_selected_path（1.5 倍の内と外） |

### わざと壊した確かめ

結果は `tmp/W3b/mutations.txt` と `tmp/W3b/notes-trace.md`。壊すたびに `cargo test -p omstr-edit --features testing` を流し、元に戻した。

| 壊し方 | 落ちたテスト |
|---|---|
| `best_split` の比べの向きを逆にする | every_exported_trace_fits_like_swift_at_every_tolerance、trace_fits_index_gives_each_tolerance_its_own_fit、shake_adds_at_most_one_bend_and_no_corners、the_shape_table_holds_for_shaky_traces、thinned_traces_keep_the_corners_and_their_places |
| 折れの閾値を 40° から 42° にする | a_forty_one_degree_fold_is_a_corner_and_a_thirty_nine_degree_fold_is_not、every_exported_trace_fits_like_swift_at_every_tolerance |
| SplitMix64 の 0x9E37_79B9_7F4A_7C15 を …7C16 にする | split_mix_64_gives_the_numbers_swift_gave_for_every_seed |
| `choose_trace_tolerance` を `perform` にする | a_trace_is_one_undo_step_that_choosing_a_tolerance_reshapes_in_place、tracing_to_the_next_circle_replaces_the_leg_and_the_card_changes_how_closely_it_follows |
| 取り消しでなぞりのカードを閉じない | undo_closes_the_trace_card_and_drops_the_kept_trace、a_trace_is_one_undo_step_that_choosing_a_tolerance_reshapes_in_place、tracing_to_the_next_circle_replaces_the_leg_and_the_card_changes_how_closely_it_follows |
| コースを替えても `moved_gap_legs` を消さない | changing_the_shown_course_drops_the_kept_trace_and_the_moved_gap_marks |
| カスタムを置いたあと `finish_one_shot` を呼ばない | a_one_shot_custom_point_returns_to_the_previous_tool_unless_pinned、placing_a_point_ends_the_one_shot_tool_and_an_empty_draft_places_the_default_text、a_point_tool_goes_back_after_one_placement_unless_pinned |
| Esc の定義の欄の段となぞりのカードの段を入れ替える | 落ちない。定義の欄の段はカードが選択のカードのときだけ（`selected_description_field`、Swift の `selectedDescriptionField` も `card == .selection`）、なぞりのカードの段はカードがなぞりのカードのときだけ成り立つので、どの状態でも入れ替えの前後で同じ段を選ぶ |
| `code_refusal` で使われているコードを断らない | an_empty_code_or_one_used_by_another_control_is_refused_with_a_reason、a_canonically_equivalent_code_counts_as_used、an_empty_or_taken_code_is_refused_with_the_reason_and_changes_nothing |
| `replace_leg_shape` がほかのコースの同じレッグも書き換える | every_leg_edit_in_one_course_leaves_the_other_course_alone（`course_leg_ownership.rs`） |

### 振り分けの確かめのスクリプト

`tmp/W3b/check-port.sh` に置いた。表の行を `| ` と英字で始まる行から取り、[2] は 4 列目（Rust のテスト名。複数は「・」で分ける）を `grep -qx` で `listed.txt` と照らす。[3] は 2・3 列目（Swift のファイルとメソッド）を `methods-target.tsv` と照らし、出た数が 1 でない物を出す。[4] は `changed-methods.tsv` のメソッドが表にあり、期待の元の列が空でないことを確かめる。

```sh
doc=docs/test-port/W3b.md
section() { awk -v h="## $1" '$0==h{f=1;next} /^## /{f=0} f && /^\| [A-Za-z]/' "$doc" | grep -v '^| Swift のファイル'; }
echo "[2] 表の Rust のテストで listed.txt に無い物"
{ section 書き写した; section 上流が書き写した; } | awk -F'|' '{print $4}' | tr '・' '\n' | tr -d ' ' | grep -v '^$' | while read t; do grep -qx "$t" tmp/W3b/listed.txt || echo "$t"; done
echo "[3] 三つの表にちょうど一度ない対象のメソッド"
{ section 書き写した; section 上流が書き写した; section 保留; } | awk -F'|' '{gsub(/ /,"",$2); gsub(/\.swift/,"",$2); gsub(/ /,"",$3); print $2"\t"$3}' > tmp/W3b/port-methods.txt
while IFS="$(printf '\t')" read f m; do n=$(grep -cx "$f	$m" tmp/W3b/port-methods.txt); [ "$n" = 1 ] || echo "$f $m $n"; done < tmp/W3b/methods-target.tsv
echo "rows=$(wc -l < tmp/W3b/port-methods.txt)"
section 保留 | awk -F'|' '{gsub(/ /,"",$5); if ($5=="") print "保留の段が空: "$3}'
section '不要（ux4）' | wc -l | xargs echo "ux4="
echo "[4] changed-methods の期待の元"
while IFS="$(printf '\t')" read f m c; do row=$({ section 書き写した; section 上流が書き写した; } | grep -F "| $m |"); [ -n "$row" ] || { echo "無い: $m"; continue; }; echo "$row" | awk -F'|' -v m="$m" '{o=$6; gsub(/ /,"",o); if (NF>=7 && o=="") print "期待の元が空: " m}'; done < tmp/W3b/changed-methods.tsv
echo "[ddcd252 を期待の元にした行]"; section 書き写した | awk -F'|' '{print $6}' | grep -c ddcd252
```

### 消した行と W3a-2 のテストの呼び方

`omstr-model/src` の消した行は 0。`core/crates/omstr-edit/tests` の始めの時点のファイルへの `-` 行は 29 で、全部 W3b の `LaterWork` の期待の置き換えか、仮の型を本物の型にした呼び方の変更。

| ファイル | `-` 行 | 理由 |
|---|---|---|
| `document_escape.rs` | `use omstr_edit::later_stage::{RegistrationSession, TraceDraft};`、`set_kept_trace_for_test(Some(TraceDraft { points: … }))`、`set_tracing_for_test(Some(TraceDraft { points: … }))` | W3a-2 の仮の `TraceDraft`（点の列だけ）を消し、本物の `document_state::trace::TraceDraft` を作る補助 `draft()` に替えた。Esc の期待は変えていない |
| `document_undo.rs` | `use omstr_edit::later_stage::{TraceDraft, TracedLeg};`、`use omstr_edit::map_press::{MapCard, PageMessage};`、`use omstr_model::event::{ControlKind, CourseControlID, Event};`、`use support::{point, state, two_courses};`、`set_card_for_test(Some(MapCard::Trace))`、`set_traced_for_test(Some(TracedLeg { from: …, to: … }))`、`set_kept_trace_for_test(Some(TraceDraft { points: … }))` | undo_closes_the_trace_card_and_drops_the_kept_trace の準備を、仮の値を入れる形から、曲線の道具で本物のなぞりを引く形に替えた。期待（取り消すとカードが閉じ、残したなぞりが消える）は変えていない |
| `document_press.rs` | `use omstr_model::custom_objects::{CustomObjectID, CustomSymbolID};` | `with_tool` が道具の記号を文書に足すようになり、import の並びが変わった |
| `document_press.rs` | place_with_each_tool_places_waits_or_is_left_to_a_later_stage の `Tool::Custom(_, _) => { assert_eq!(later_stage(&outcome), Some(LaterStage::W3b) …); assert_eq!(app.model.event(), &before);` | `LaterWork` の期待の置き換え。点と文字は押した点に一つ置き、線と面は置かないことを確かめる |
| `document_press.rs` | finishing_pending_points_with_each_tool の `Tool::Custom(_, _) => assert_eq!(later_stage(&outcome), Some(LaterStage::W3b) …)` | `LaterWork` の期待の置き換え。点と文字は始めの点、線は開いた道、面は閉じた道を一つ置き、置きかけの点が空になることを確かめる |
| `document_press.rs` | starting_a_move_on_later_stage_objects_is_left_to_a_later_stage の `(PressTarget::CustomObject, LaterWork::MoveCustomObject)`、starting_a_reshape_on_later_stage_objects_is_left_to_a_later_stage の `(PressTarget::CustomVertex, LaterWork::MoveCustomObjectVertex)` | W3b が実行するので後の段の表から除いた。実行は `document_custom.rs` の symbols_are_placed_moved_reshaped_and_deleted_on_the_map_with_undo が確かめる |
| `document_press.rs` | `fn trace_drags_are_left_to_w3b()` とその本体 12 行 | 改名した（下） |

改名したテスト（完了条件 1 の二行目で報告に名前を書いて残す物）:

| 元の名前 | 新しい名前 | 理由 |
|---|---|---|
| trace_drags_are_left_to_w3b | trace_drags_start_a_trace_and_continue_only_a_kept_one | W3b の `LaterWork`（`StartTrace`・`ContinueTrace`）を期待していた。なぞりを始めると途中のなぞりが入り、続けるのは残したなぞりがあるときだけで、無ければ地図を動かす形を確かめる |

## Swift 版と Web 版の対応

### 割り当ての CourseEditor のファイル

| Swift（c066669） | Rust（`core/crates/omstr-edit/src`） |
|---|---|
| `ControlCodeEditing`（`codeRefusal`・`CodeRefusal.reason`・`normalizedCode`・`setCode`） | `control_code.rs` |
| `ControlList`（`ControlListRow`・`controlList`・`allControlsList`・種類の名前） | `control_list.rs` |
| `LegReplacement`（`replaceLegShape`・`coursesUsingLeg`・`LegReplacement` の切れ目とマークの数） | `leg_replacement.rs` |
| `TracePreparation`・`TraceCurveFit` | `trace_preparation.rs`・`trace_curve_fit.rs`（内部の型は `pub(crate)`） |
| `LegTrace`（`TraceTolerance`・`fitted`・`TraceFit`・`TraceBend`・`TraceFits`） | `leg_trace.rs` |
| `TraceTarget`（`CourseLeg`・`TraceStart`・`TraceRelease`・`traceStart`・`traceCircle`・`traceRelease`） | `trace_target.rs`（W3a-1 の `TraceStartRefusal`・`overviewTraceRefusal` の形は変えていない） |
| `TraceRecord`（`BendCountRange`・日時・JSON の読み書き・`traceBetween`） | `trace_record.rs`（`RecordedAt`） |
| `DescriptionEditing`・`DescriptionCell`・`DescriptionLines`・`RecentDescriptionSymbols` | `description_editing.rs`・`description_cell.rs`・`description_lines.rs`・`recent_description_symbols.rs` |
| `CustomEditing`（色・記号・オブジェクトの足す・変える・消す、断り、`LayerTier.label`・`TextAlignment.label`） | `custom_editing.rs`（外の型への拡張は `CustomLayersReading`・`CustomSymbolKindReading`・`CustomGeometryReading` の trait） |

### 文書の状態につないだ所

`docs/test-port/W3b.md` の「移したほかのファイルの関数」の表に、移植元の関数・Rust の関数・通すテストを一行ずつ挙げた。要点は次のとおり。

| Swift（c066669） | Rust（`document_state/`） |
|---|---|
| `DocumentModel` の欄 `customTextDraft`・`recentDescriptionSymbols`・`movedGapLegs` と、なぞりの許容（Swift の static） | `mod.rs` の非公開の欄 `custom_text_draft`・`recent_description_symbols`・`moved_gap_legs`・`trace_tolerance`。許容は `DocumentState::with_trace_tolerance` で受ける |
| `DocumentModel+Trace` | `trace.rs`（`TraceDraft`・`TracedLeg`・`TraceNotices`、なぞりの流れ、`apply_trace`・`pour_trace`・`choose_trace_tolerance`、文） |
| `DocumentModel+Custom` | `custom.rs` |
| `DocumentModel+Descriptions` の編集の部分と `deleteKeyPressed` | `descriptions.rs`、`card.rs` の `delete_key_pressed` |
| `DocumentModel+ControlList` | `control_list.rs` |
| `DocumentModel+Card` の `setCode`・`codeSharingNote`・`legMetres`・`coursesUsingPoolControl`、`cardSubject` の `.trace` | `code.rs`、`card.rs` |
| `MapPress`・`CanvasGestures` のなぞり・カスタムの腕 | `press.rs`・`gestures.rs`、`map_press.rs` の `Gesture::Trace`・`CustomMove`・`CustomVertex` |
| `courseID`・`selection`・`card` の `didSet` と `stageDidChange` の `movedGapLegs`・`traced` | `mod.rs` の `set_course_id`・`set_selection`・`set_card`、`stage.rs` の `stage_did_change` |

W3a-2 の `LaterWork` の W3b の七つの腕（`PlaceCustomObject`・`RemoveCustomObject`・`MoveCustomObject`・`MoveCustomObjectVertex`・`StartTrace`・`ContinueTrace`・`ClearDescriptionField`）と `LaterStage::W3b` を消し、上の関数を直接呼ぶ形にした。

### Rust に移さなかった関数と行き先

| 移植元のファイル | 関数 | 行き先 |
|---|---|---|
| DocumentModel+Trace.swift | `record(_:)`・`traceRecordFolder`・`traceNotRecorded` | 移さない（開発者がなぞりを集める道具） |
| DocumentModel+Trace.swift | `traceKeepsVisible`・`legKeepsVisible`・`corridorHalfWidth`・`endCircleRim`・`nextLegPath`・`keptSamples`・`movedGapEnds` | W4b |
| DocumentModel+Custom.swift | `customPainting` | WC |
| DocumentModel+Card.swift | `cardKeepsVisible`・`cardKeepsVisibleFirst` | W4b |
| DocumentModel+ControlList.swift | `controlListNote` | W5a |
| DocumentModel+Descriptions.swift | `placeDescriptions(_:cell:)`・`descriptionTopLeft`・`placedDescriptionCorner` | W3d |
| DocumentModel+Descriptions.swift | `descriptionSheet`・`descriptionTableNote` | W5a |
| DocumentModel+Descriptions.swift | `controlsMissingDescription` | W3c |
| DocumentModel+Settings.swift | `setSpecialSymbolCourses` | W3c |
| DocumentModel+Georeference.swift | 緯度経度の登録のクリック | W4a |

## ux4 を外した所

| ファイル | ddcd252 にあって入れなかった物 |
|---|---|
| `LegReplacement.swift` | `LegReplacement` から `otherCourses` を外し、呼ぶ側で数える形（813bbde）。Rust は c066669 のまま `other_courses` を持つ |
| `TraceRecord.swift` | 一部だけなぞり直す区間 `section`（6f0919a） |
| `TraceTarget.swift` | 分岐の概観で線を押しても断る `overviewHitsLine`（6f0919a） |
| `DocumentModel+Trace.swift` | 区間のなぞり直し（6f0919a）、形を写す申し出の `reshaping`（47d4cb8）、札から「ほかに N コースでも使用」を外した所（813bbde）、はさみの持ち主の印（64e3e00・efbd005） |
| `DocumentModel+Card.swift` | `editLegShape`（47d4cb8）、白の段階でコントロールを動かさない知らせ（4bd81a0） |
| `MapPress.swift`・`CanvasGestures.swift` | はさみの道具と線への差し込み（efbd005・a57163e・47d4cb8）、なぞり直し（6f0919a）、レッグを引いて切る（64e3e00・4bd81a0） |
| `LegReplacementTests.swift`・`TraceTargetTests.swift` | ux4 が名前と期待ごと書き換えた 3 メソッド（`docs/test-port/W3b.md` の「不要（ux4）」） |

`CourseLegOwnershipTests`（`course_leg_ownership.rs`）は 5c0f792 が ux4 の上で書いたので、ux4 の関数を c066669 の同じ働きの関数に置き換えた。

| ddcd252 の呼び方 | 置き換え |
|---|---|
| `cutLeg(from:to:in:span: 20...24)` | `addGap(from:to:at:length:)` で中心 22・長さ 4 の隙間 |
| `setCircleGaps` | 確かめの前提を作るだけの行なので、`omstr-model` の値を直接書いて作った |
| `removeLegGap` | その行を外した（c066669 に同じ働きの関数が無い） |

## 推奨案で決めたことと、採らなかった案

- なぞりの状態の型: 途中のなぞりと残したなぞりは同じ `TraceDraft`（押した所・始めの判定・始めの円・点の列・1 pt の地図の長さ・指している先とその札）、なぞった結果は `TracedLeg`（なぞる前の文書と三つの許容の当てはめを持ち、許容の選び直しは前の文書から作り直す）にした。採らなかった案: 選び直しを取り消しの履歴から戻して作る案。履歴の形に縛られ、選び直しが段を積まない決まりと混ざる。
- 選んだ許容の持ち方: 文書の状態の非公開の欄にし、`with_trace_tolerance` で始めの値を受ける（`new` は `normal`）。端末に覚えるのは W4a。採らなかった案: Swift と同じ大域の値。wasm で文書を二つ開くと取り違える。
- `TraceRecord` の日時と時刻の帯: `RecordedAt { seconds_since_1970 }` を自前の暦の計算で持ち、ファイル名は UTC で作る。Swift を `TZ=UTC` で動かした名前と一致を確かめた。採らなかった案: 端末の時刻の帯を中核に渡す案。名前は開発者向けで、帯に意味が無い。
- なぞりの見本の形: Swift の書き出し（`tests/fixtures/trace-fits/`）は、形ごとの画面の点の列と、なぞりごとの拡大・始め終わり・円を持ち、地図の点へは同じ式で写す。揺らしたなぞりは Swift が書き出した点の列をそのまま入力にした。採らなかった案: Rust で揺らしを作り直す案。Swift の `Double.random(in:using:)` は標準ライブラリの手順を通すので、一致を保証できない。
- テストの補助: 文書の状態のテストは W3a-2 の `tests/support/mod.rs` の `App` を使い、なぞりの形と書き出しの読み込みは `tests/trace_support/mod.rs` に分けた。
- カスタムの頂点（`customObjectVertex`）は Rust で求める。W3a-2 は描画側の当たりとして `LaterStageHits::custom_vertex` で受けていたが、選んだオブジェクトの道の頂点は文書だけで決まるので消した。採らなかった案: 描画側から受け続ける案。WC が同じ距離の決まりを二重に持つことになる。
- `allControlsList` の並べ（`compare(options: .numeric)`）は、全角などの Unicode の数字を値で比べる。この比べは推移しないことがあるので、Swift の標準ライブラリと同じ挿入ソートで並べた。採らなかった案: Rust の `sort_by`。全順序でない比べでは panic してよいことになっている。
- 定義の行の数の読み取りは Swift の `Double(String)` に合わせ、16 進と `nan(…)` を読む。

## 計画への追記

- 追いつく Swift 版 X を ddcd252 にし、移す正を「c066669 ＋ 4269adc のコースを取る形 ＋ 5c0f792」にした。
- Swift 版と違えた規則:
  - 選んだなぞりの許容を大域の値にせず、文書の状態ごとに持つ。wasm の中核に大域の可変状態を置かないため。
  - なぞりの跡の書き出し（`record(_:)`、`OMSTR_TRACE_RECORD_DIR`）を移さない。開発者の道具で、利用者の操作ではない。
  - `TraceRecord` のファイル名を UTC で作る（Swift は端末の時刻の帯）。
- なぞりの突き合わせの許容は広げていない（座標の差は 0）。
- なぞりの見本は計画の goldens ではなく、`core/crates/omstr-edit/tests/fixtures/trace-fits/`・`traces/` に置いた。読むのが omstr-edit のテストだけなので。
- ux4 と混ざって持ち込めなかった変更の候補: 無い。

## 次の段へ

- W3c: `setSpecialSymbolCourses`・`controlsMissingDescription`。
- W3d: 定義表の置き場（`placeDescriptions(_:cell:)`・`descriptionTopLeft`・`placedDescriptionCorner`）、マスクの多角形の `finish_pending_symbol`、0badc35 の `deleteKeyPressed` の 2 行。
- W4a: wasm の口に出す関数は、なぞり（押す・動かす・離すから届く）、許容の選び直し（`choose_trace_tolerance`）、なぞりの文（`trace_heading`・`trace_tolerance_title`・`trace_summary`・`trace_notices`）、カスタムの編集（`document_state/custom.rs` の公開の関数）、定義の欄（`document_state/descriptions.rs`）、コードの変更（`set_code`・`code_sharing_note`）、コントロールの一覧（`control_list`・`select_control_list_row`）。選んだ許容を端末に覚え、`with_trace_tolerance` で渡す。緯度経度の登録のテスト。
- W4b: カードの位置の材料（`traceKeepsVisible`・`legKeepsVisible`・`cardKeepsVisible` ほか）と、動いた隙間の印の位置（`movedGapEnds`。Rust は `moved_gap_legs` を持つ）。
- WC: カスタムのオブジェクトの描き方（`customPainting`）、動いた隙間の印。カスタムの頂点の当たりは Rust の `custom_object_vertex` を使う。
- W5a: 定義表（`descriptionSheet`・`descriptionTableNote`）、`controlListNote`。
- WM: なぞりをタッチで行うときは、点の列を `press_down`・`press_moved`・`press_up` に送る。
- 範囲の外で見つけたこと: `cancelOnEscape` の定義の欄の段となぞりのカードの段は、Swift でも同時に成り立たない（定義の欄はカードが選択のカードのときだけ選ばれる）。順を確かめる壊し方は、この二つの間では効かない。

## 未検証

- 完了条件 5 の「`cancelOnEscape` の定義の欄の段となぞりのカードの段の順を入れ替える」。入れ替えても振る舞いが変わらないので、落ちるテストを作れない。埋めるには、壊し方を別の物（例: 定義の欄の段とカードか選択の段の入れ替え）に替える判断が要る。
- なぞりの見本と `TraceRecord`: Swift の `ISO8601DateFormatter` のミリ秒の丸めは 0.25 秒と 0.5 秒でしか比べていない。整数でない Double の JSON の字面（例 `1e-05`）は Swift の書式と比べていない（読むのは確かめた）。
- 知らせの「（1 つにまとめました）」の形（`merged_gaps`）は、文書の状態のテストで出していない。
- 書き写したなぞりの UI テストから外した行（画面の倍率・カードの下を押す・動いた隙間の端の位置）は、`docs/test-port/W3b.md` の「確かめたほかのテストファイル」の表に引き取る段（W4b・WC）と並べた。

## テストの書き写し

`docs/test-port/W3b.md`。数えた元は 76（c066669 の割り当て 13 ファイルの 70 と、5c0f792 の `CourseLegOwnershipTests` の 6）。書き写した 70、上流が書き写した 6（`LegHandleTests`、W3a-1）、保留 0。ddcd252 にだけある ux4 の 3 は「不要（ux4）」に分けた。割り当ての外の OmstrAppTests は 7 ファイルの 50 メソッドを振り分けた（書き写した 38、W4b へ 5、W5a へ 2、W3c へ 1、WC へ 1、跡の書き出しで移さない 3）。

## コミット

- b200bb1 Port W3b's editing and trace fitting into omstr-edit
- 386adce Add W3b's wiring, trace card and text tests and the test-port list
- Finish W3b's report（この報告の完了条件 8 とコミットの節）

変更ファイル:

```text
core/Cargo.lock
core/crates/omstr-edit/Cargo.toml
core/crates/omstr-edit/src/control_code.rs
core/crates/omstr-edit/src/control_list.rs
core/crates/omstr-edit/src/custom_editing.rs
core/crates/omstr-edit/src/description_cell.rs
core/crates/omstr-edit/src/description_editing.rs
core/crates/omstr-edit/src/description_lines.rs
core/crates/omstr-edit/src/document_state/card.rs
core/crates/omstr-edit/src/document_state/code.rs
core/crates/omstr-edit/src/document_state/control_list.rs
core/crates/omstr-edit/src/document_state/custom.rs
core/crates/omstr-edit/src/document_state/descriptions.rs
core/crates/omstr-edit/src/document_state/gestures.rs
core/crates/omstr-edit/src/document_state/mod.rs
core/crates/omstr-edit/src/document_state/press.rs
core/crates/omstr-edit/src/document_state/stage.rs
core/crates/omstr-edit/src/document_state/testing.rs
core/crates/omstr-edit/src/document_state/trace.rs
core/crates/omstr-edit/src/event_editing.rs
core/crates/omstr-edit/src/later_stage.rs
core/crates/omstr-edit/src/leg_replacement.rs
core/crates/omstr-edit/src/leg_trace.rs
core/crates/omstr-edit/src/lib.rs
core/crates/omstr-edit/src/map_press.rs
core/crates/omstr-edit/src/recent_description_symbols.rs
core/crates/omstr-edit/src/trace_curve_fit.rs
core/crates/omstr-edit/src/trace_preparation.rs
core/crates/omstr-edit/src/trace_record.rs
core/crates/omstr-edit/src/trace_target.rs
core/crates/omstr-edit/tests/control_code_editing.rs
core/crates/omstr-edit/tests/control_list.rs
core/crates/omstr-edit/tests/course_leg_ownership.rs
core/crates/omstr-edit/tests/custom_editing.rs
core/crates/omstr-edit/tests/description_cell.rs
core/crates/omstr-edit/tests/description_editing.rs
core/crates/omstr-edit/tests/description_lines.rs
core/crates/omstr-edit/tests/document_code.rs
core/crates/omstr-edit/tests/document_control_list.rs
core/crates/omstr-edit/tests/document_custom.rs
core/crates/omstr-edit/tests/document_descriptions.rs
core/crates/omstr-edit/tests/document_escape.rs
core/crates/omstr-edit/tests/document_press.rs
core/crates/omstr-edit/tests/document_trace.rs
core/crates/omstr-edit/tests/document_undo.rs
core/crates/omstr-edit/tests/document_w3b_texts.rs
core/crates/omstr-edit/tests/document_w3b_wiring.rs
core/crates/omstr-edit/tests/fixtures/trace-fits/TraceFitExportTests.swift.txt
core/crates/omstr-edit/tests/fixtures/trace-fits/fits.json
core/crates/omstr-edit/tests/fixtures/trace-fits/record.json
core/crates/omstr-edit/tests/fixtures/trace-fits/splitmix64.json
core/crates/omstr-edit/tests/fixtures/traces/synthetic-s-curve.json
core/crates/omstr-edit/tests/leg_plus.rs
core/crates/omstr-edit/tests/leg_replacement.rs
core/crates/omstr-edit/tests/leg_trace.rs
core/crates/omstr-edit/tests/recent_description_symbols.rs
core/crates/omstr-edit/tests/recorded_trace.rs
core/crates/omstr-edit/tests/support/mod.rs
core/crates/omstr-edit/tests/trace_fits_swift.rs
core/crates/omstr-edit/tests/trace_support/mod.rs
core/crates/omstr-edit/tests/trace_target.rs
docs/reports/W3b.md
docs/test-port/W3b.md
```
