# W3d の報告（区切り 3 まで）

## 引き継ぎ

区切り 1〜3 が終わり、区切り 4 が残っている。新しい文脈で続けるときは、この節と `tmp/stages/W3d-goal-prompt.md` の「進める順」の 7〜8 を読み直す。

### 終わったこと

| 区切り | コミット | 中身 |
|---|---|---|
| 1 | `W3d part 1: mask ranges and problems, mask editing, MaskLines, symbol hiding, print area handles` | 白と記号を隠すの CourseEditor の部分と、そのテスト |
| 2 | `W3d part 2: sheets and windows, paper press, sheet and split specifications, split editing` | シートと分割の CourseEditor の部分と、そのテスト |
| 3 | `W3d part 3: document state wiring, LaterWork replaced, sheet state` | 文書の状態へのつなぎ、`LaterWork` の W3d の腕の置き換え、SheetStateTests と上流の 3 メソッド |

始めの時点は `tmp/W3d/start-sha`（0c4932d）。メソッドの一覧は `tmp/W3d/methods-target.tsv`（116）、期待の元の候補の差分は `tmp/W3d/changed-hunks.txt`。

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

### 区切り 3 で足した物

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

区切り 3 で足したテストファイル: `document_wiring_w3d.rs`（腕と 5 項目と状態の分け方）、`sheet_state.rs`（SheetStateTests の 17）、`document_w3d_upstream.rs`（EscapeEntryTests と MaskUndoTests の 1 ずつ）、`document_undo_w3d.rs`（確かめの 6・7）。W3a-2 のテストの書き換えは下の「名前を替えた試験」と、`document_press.rs` の `finishing_pending_points_with_each_tool`・`releasing_each_gesture` のマスクの腕。

### 残っていること（区切り 4）

- 割り当ての外の OmstrAppTests の振り分け（`docs/test-port/W3d.md` の「確かめたほかのテストファイル」）。
- `docs/test-port/W3d.md` の全部の表（まだファイルが無い）。116 の振り分け。SheetStateTests のページの行（`page`・`sidebarPanels`・`showsEmptyCoursePage`・`dockSlots`・`sheetRowSummary`・`courseWindowsLine`・`addWindowTitle`）は W4d、`waitForChecks` は W4a。
- 確かめの残り（1・2・4・9〜15 の表）と、わざと壊す 18 項目。
- 報告の全部の節。

## 名前を替えた試験」の節に書く）。Esc（7206ee1 の `cancelOnEscape` の 1 段）・取り消しのあとの選び直し（`sheetsDidRevert`・`maskSelectionAfterRevert`）・道具の覚え・`go_to` の足し。SheetStateTests（17）と、上流が回した `EscapeEntryTests.testEscapeClosesTheRowsASelectionOpenedButKeepsThePressedSheetRow`・MaskUndoTests の 1（`tmp/W3d/methods-target.tsv`）。確かめの 5〜8・16。
- 区切り 4（「進める順」の 7）: 割り当ての外の OmstrAppTests の振り分け（`docs/test-port/W3d.md` の「確かめたほかのテストファイル」）、確かめの残り（1・2・4・11〜15）、わざと壊す確かめ（完了条件 5 の 18 項目）、`docs/test-port/W3d.md` の全部の表、報告の全部の節。
- 区切り 3 で使う、区切り 2 までの口:
  - シートと窓の編集は、窓の配置と見出しの大きさを測るのに `SheetContext`（W3c の `SheetNoticeContext` の別名。書体・見出しの測り・記号の一覧）を受ける。`DocumentState` から呼ぶときも同じ物を渡す。
  - 新しい id は、ほかの編集と同じく `random_bytes` を受ける。
  - `split_editing` の編集は `EditError::Split(SplitRefusal)` で断る（Swift の `SplitRefusal` を投げる所）。
  - `split_windows::arrange_unplaced_split_ranges` は `SplitArrangeError`（断りかシートの誤り）を返す。
  - `sheet_editing::move_window_in_order` が Swift の `moveWindow(in:from:to:)`、`sheet_editing::move_window` が `moveWindow(_:in:to:)`。
  - `sheet_editing::layout_of` が Swift の `layout(of:in:)`。`minimum_manual_size`・`paper_per_map`・`paper_offset`・`clamped_map_center` は `SheetWindowLayout` の拡張を関数にした物。

## 名前を替えた試験

click_select_window_is_left_to_a_later_stage	click_select_window_opens_the_sheets_page_and_selects_the_window	`SelectWindowOnMap` を後の段に回す期待から、W3d が窓を選んで「シート」のページを開く期待に替えた
starting_a_move_on_later_stage_objects_is_left_to_a_later_stage	starting_a_move_on_a_window_a_print_area_or_the_description_table	`StartMapWindowDrag`・`StartPrintAreaEdit`・`StartDescriptionMove` を後の段に回す期待から、W3d が窓の中心・印刷範囲・定義表を動かす期待に替えた
starting_a_reshape_on_later_stage_objects_is_left_to_a_later_stage	starting_a_reshape_on_a_window_edge_or_a_print_handle	`StartMapWindowDrag`・`StartPrintAreaEdit` を後の段に回す期待から、W3d が窓の縁と印刷範囲のつまみを引く期待に替えた
in_the_white_stage_a_leg_click_offers_to_add_a_section_and_then_to_extend_it	in_the_white_stage_a_leg_click_adds_a_section_and_then_offers_to_extend_it	`ApplySectionCard` を後の段に回す期待から、W3d が区間を足して白のページを開く期待に替えた

`finishing_pending_points_with_each_tool` と `releasing_each_gesture` は名前を替えず、マスクの多角形と円の腕の期待だけを本物の実行に替えた。

## 持ち込み

区切り 4 で全部を書く。区切り 2 までに入れた物: aa482bc（`MaskProblemSet`・`MaskRanges`・`MaskEditError` の文）、da7f754（区間の境のコントロールを外したときの形）、4269adc のコースを取る形と 5c0f792（`MaskLines`）、79cdb4a の `emptyWindowCenter`。外した物: 652292d（`diameter`・`D=`・「change D and W」）、4bd81a0（SplitMenuTests の「円の切れ目をすべて消す」の 1 行）。

## 完了条件

区切り 2 の時点の結果。区切り 4 で全部を書く。

| 条件 | 結果 |
|---|---|
| 1 | `cargo test` が 0 で終わる。始めの時点のテスト名が全部残り、`#[ignore]` は増えていない（下の「区切りの確かめ」） |
| 6 | `omstr-model/src` の差は 0 行。始めの時点のテストの `-` 行は `tests/document_press.rs` の 1 行だけ（下） |
| 7 | 変えたファイルは `core/crates/omstr-edit/` と `docs/reports/W3d.md` だけ |
| 8 | `scripts/test.sh` の結果は下の「区切りの確かめ」 |

W3a-1〜W3c のテストを変えた所（呼び方の変更）: `tests/document_press.rs` の `press.print_area_hit = Some(PrintAreaHit::Handle(0));` を `Some(PrintAreaHit::Handle(PrintAreaHandle::new(Side::Low, Side::Low)))` にした。W3a-2 が置いた仮の `Handle(usize)` を、Swift の `PrintAreaHit.handle(PrintAreaHandle)` の形にしたため。期待の値は変えていない。

区切り 2 で通っていなければならない確かめ（黙って誤らないための確かめ）の受け持ち:

| 確かめ | 受け持つテスト |
|---|---|
| 3 白の規則 | `mask_range.rs` の 11 と `comparing_the_first_partner_values_would_refuse_removing_the_wide_section`・`mask_troubles_list_every_problem_in_the_order_of_the_sections`、`mask_section_editing.rs` の `moving_start_to_one_onto_four_to_six_one_end_at_a_time_is_refused_either_way` |
| 9 紙とつまみの当たり | `print_area_handles.rs` の全部（八つのつまみ・四つの辺・中と外・等しい距離は先の物・辺は左右下上の順）、`sheet_paper_press.rs` の `the_dial_wins_over_the_window_only_when_the_window_is_selected`・`the_dial_comes_before_the_title_and_the_badge_belongs_to_its_window`・`the_title_counts_from_its_low_edges_but_not_its_high_edges_and_only_when_drawn`・`the_later_window_wins_where_windows_overlap`（`paperTarget` の四つの値の順）、`dragging_the_dial_turns_clockwise_and_snaps_to_the_step`・`the_dial_reads_straight_down_as_half_a_turn_and_rounds_halves_away_from_zero`（0・90・180・270 度、45 度の丸めの境目） |
| 10 文の書式 | `mask_lines.rs`（CRLF と U+0085・U+2028・U+2029 の行番号、タブを区切りにしない、全角空白、`":1,2"`・`"R==60"`・`"1,x,2"`、16 進の数、有限でない位置、`nonPositiveLength`・`opacityOutOfRange` の名前、NFD と NFC の名前と番号）、`specifications.rs` の `split_specifications_go_through_the_course_names_in_canonical_order`・`split_specifications_find_courses_under_canonical_equivalence_and_count_elements_with_forks`・`sheet_specifications_skip_unknown_keys_find_courses_under_canonical_equivalence_and_refuse_fractional_ranges` |

W2b-2 から申し送られた `WindowOutline` の確かめ（触れるだけの二つは重ならない、`overlaps_rect`・`is_inside`・`contains`・`distance`・`clearance_rect` の具体の値）は `sheet_editing.rs` の `touching_outlines_do_not_overlap_and_crossing_ones_do` に置いた。どれも Swift の定義どおりだった。`freePosition` の具体の位置（外接の矩形の角、2 mm ずつの足し算、見つからないときの紙の真ん中、切り取り線の輪郭）は、見出しを描かないシートで `the_first_free_place_on_an_empty_sheet_without_a_title_touches_the_clearance_corner`・`a_second_window_steps_right_by_two_millimetres_until_it_no_longer_overlaps`・`a_window_that_fits_nowhere_goes_to_the_middle_of_the_paper`・`a_sheet_with_cut_lines_places_by_the_cut_line_outline` が確かめる。

### 区切りの確かめ

区切り 2 のコミットの時点で流した結果:

- `OMSTR_TEST_OUT="$PWD/tmp/W3d" scripts/test.sh`: 0 で終わった（cargo test、wasm32 のビルド、型検査、告知の一覧、配信のビルド、Playwright の 71 件と 79 件が通った。流し直しは無し）
- 完了条件 1 の二行目〜四行目: 何も出さない
- 完了条件 6 の一つ目: 0 で終わる。二つ目・三つ目: 0 行
- 完了条件 7: 何も出さない

## Swift 版と Web 版の対応

区切り 4 で全部を書く。区切り 2 までの CourseEditor の対応は「引き継ぎ」の表。

## ux4 を外した所

区切り 4 で全部を書く。区切り 2 まで: SplitMenuTests の `testTheSplitItemSitsJustAboveMakeFinishAndForkItemsAreGreyedOnASplitCourse` は c066669 の項目の並び（「円の切れ目をすべて消す」が無い）で書き写した（`split_ranges.rs` の同名のテスト）。

## 推奨案で決めたことと、採らなかった案

区切り 2 までに決めたこと:

- 白・記号を隠す・`MaskLines` の誤りは、`EditError` に値を足さず、それを包む型（`MaskEditError`・`SymbolHidingError`・`MaskLinesError`）にした。W3c の全部の値を名指しするテストの一覧を変えないため。
- シートと窓の編集は `SheetEditError` を返す。分け目の編集は Swift が `EditError` と `SplitRefusal` の両方を投げるので、既にある `EditError::Split` で返す。分割範囲を並べる編集は `SplitArrangeError`（断りかシートの誤り）。
- 窓の配置と見出しを測る物は、W3c の `SheetNoticeContext` を `SheetContext` という別名で受ける。同じ三つ（書体・見出しの測り・記号の一覧）を別の型にすると、呼ぶ側が二つ作ることになるため。採らなかった案: 編集の関数ごとに三つを別の引数で受ける案（引数が増え、知らせと編集で渡す物がずれうる）。
- `SheetSpecification`・`SplitSpecification` の JSON は serde で読み、知らないキーは読み飛ばす。整数の欄の `2.0` は断る（W2a-1 の `10000.0` と同じ扱い）。
- 乱数の場面は Rust の SplitMix64 で作り、Swift と同じ不変条件を確かめる（Swift の `random(in:using:)` の並びは合わせられない）。

## 計画への追記

- 追いつく Swift 版を ddcd252 にし、移す正を「c066669 ＋ 入れたコミットの W3d の部分」にした。
- Swift 版と違えた規則:
  - `SheetSpecification` の「分割範囲が無い」の誤りの `sheet` に、Swift は分割範囲の番号を入れる（`if let number = window.range` が引数を隠す）。Rust はシートの番号を入れる（`a_missing_split_range_names_the_sheet_by_its_own_number_not_the_range_number`）。誤りの文が利用者に違うシートを指さないため。
  - `MaskLines`: Swift が止まる所（`":1,2"` のように配列の外を読む、`Int(Double)` が有限でない値や範囲の外の値で止まる）は、止めずにその行の誤りにした。16 進の浮動小数（`0x1p3`）は Swift のとおり読む。
  - JSON の整数の欄の小数の形（`"range": 2.0`・`"at": 2.0`）は断る。Swift の JSONDecoder は読むかもしれないが、W2a-1 の `10000.0` と同じく、Swift 版が書かない形なので断ってテストで固定した。
  - `SplitSpecification` の JSON の鍵が正準等価で同じ二つ（NFC と NFD）のとき、Swift の辞書は一つにまとめ、Rust の `HashMap` は二つに分ける。Swift 版が書かない形なので合わせていない。
- 計画の表の外のファイル（`+Mask`・`+MaskList`・`+MaskKeys`・`+MaskNames`・`+Splits`・`+SplitWindows`・`+PaperPress`・`+MapWindows` の規則の部分・`MapPress+PrintArea`）は区切り 3 で移す。MaskRangeTests を割り当てに足した（区切り 1 で書き写した）。

## 次の段へ

区切り 4 で全部を書く。

## 未検証

| 項目 | 理由・埋めるのに要る物 |
|---|---|
| 区切り 3・4 の全部 | 上の「引き継ぎ」の「残っていること」 |
| 見出しの大きさに寄る窓の位置 | 見出しは Rust の同梱の書体で測るので Swift（CoreText）より短い（計画の WT-1）。見出しを描くシートの `freePosition` の具体の座標は Swift と比べていない。性質（重ならない・左にある・上下の順・見出しにかからない）だけを確かめた |
| SheetEditingTests の見出しに付く知らせ | `the_title_and_the_window_badge_count_for_the_edge_and_for_overlaps` は Swift と同じ値で通った。見出しの大きさの違いが効く位置では比べていない |
| 割り当ての外の OmstrAppTests | 区切り 4 で読む |

## テストの書き写し

区切り 2 まで: 116 メソッドのうち、書き写した 93、上流が書き写した 4。残りの 19 は SheetStateTests（17）と、上流が回した EscapeEntryTests・MaskUndoTests の各 1（区切り 3）。上流が回した 3 のうち PaperNoticeTests の 1 は書き写した。`docs/test-port/W3d.md` は区切り 4 で書く。

## コミット

| 件名 | 変更ファイル |
|---|---|
| W3d part 1: mask ranges and problems, mask editing, MaskLines, symbol hiding, print area handles | `core/crates/omstr-edit/src/` の `lib.rs`・`map_press.rs`・`mask_editing.rs`・`mask_ranges.rs`・`mask_lines.rs`・`mask_problems.rs`・`print_area_handles.rs`・`swift_text.rs`・`symbol_hiding_editing.rs`・`symbol_hiding_list.rs`、`tests/` の `document_press.rs`・`mask_lines.rs`・`mask_range.rs`・`mask_section_editing.rs`・`mask_support/mod.rs`・`print_area_handles.rs`・`symbol_hiding_list.rs` |
| W3d part 2: sheets and windows, paper press, sheet and split specifications, split editing | `core/crates/omstr-edit/src/` の `lib.rs`・`sheet_editing.rs`・`sheet_paper_press.rs`・`sheet_specification.rs`・`split_editing.rs`・`split_specification.rs`・`split_windows.rs`、`tests/` の `sheet_editing.rs`・`sheet_paper_press.rs`・`specifications.rs`・`split_ranges.rs` |
| W3d: report after part 2 | `docs/reports/W3d.md` |
