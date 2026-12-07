# WC-1 の報告

## 引き継ぎ

WC-1 は区切り 1〜4 の全部を終えた。完了条件 1〜13 は全部満たした（下の「完了条件」）。未検証の項目は無い。始めの時点は `tmp/WC-1/start-sha`（63bb77a）。ブランチは `main` のまま。push はしていない。

この段が作った物は、コースと下絵とカスタムと磁北線を「描く物の列」（パスと塗りと線の状態）にする層と、画面の層の並び・白・隠した記号の場面の控えの値までである。PDF を書く所は W5a、タイルに描いて重ねる所は WC-2 が、この上に作る。

| 区切り | コミット | 中身 |
|---|---|---|
| 1 | 22a79f8 | 描く物の型と線の墨、重ねる順、白、描く磁北線、磁北線の検出と選び方、読み込めた下絵の値、カスタムの欠片、クラスの札と純粋なテスト |
| 2 | 2d5b80a | ddcd252 から書き出した正解（`fixtures/course-paint/`、場面 32）と `goldens-source.json` |
| 2 | 2b4c66d | Swift の書き出しのテスト、正解の比べのテスト、PDF の側の記号を隠す計画 |
| 2 | a4e55a3 | 区切り 2 の報告と、比べのテストの関数名の変更 |
| 3 | 12854f8 | 画面の層の並び・白・隠した場面の控えと鍵・札の背景の鍵、`lightensWhite` と区間の輪郭の読み取り、層の並びの正解との比べ |
| 4 | 62081f8 | 絵のメソッドのデータの所の書き写し（`picture_data.rs`）と `docs/test-port/WC-1.md` |
| 4 | このコミット | この報告と、わざと壊す確かめで弱さが分かった白の変わった範囲のテストの直し |

WC-2・W5a が使う入り口:

| 使う段 | 入り口 | 中身 |
|---|---|---|
| W5a・WC-2 | `composer::CourseMapComposer::groups` | 描く順の列（下絵の色の表の範囲・白の掛け方・コースの上下・カスタムの段・磁北線・枠） |
| W5a・WC-2 | `course_painter::course_marks`・`custom_painting::CustomObjectPainting`・`drawn_north_lines::DrawnNorthLinePainting::mark` | 描く物（`mark::Mark`）。`Mark::ink` が墨の輪郭を返す |
| W5a | `mask_painting::MaskPainting`・`symbol_hiding::HiddenSymbolPlans` | PDF の側の白と記号を隠す計画 |
| W5a | `class_label` | 札の文字列・寸法・置き場（墨の格子 `InkGrid` を受け取る） |
| WC-2 | `canvas_scene::CanvasCache::layers` | 画面の層（id・世代・中身・範囲・濃さ・合成・白の掛け方）と、隠した場面を作る頼み |
| WC-2 | `canvas_scene::CanvasCache::white` | 画面の白（面・濃さ・世代・変わった範囲） |
| WC-2 | `hidden_scenes::build_hidden_scene`・`CanvasCache::finish_hidden_scene` | Worker で場面を作り、控えに戻す |
| WC-2 | `DocumentState::lightens_white`・`selected_mask_outline`・`mask_row_points` | 曲げを引いている間の白と、区間の輪郭と行の印 |

## 持ち込み

追いついた Swift 版のコミットは ddcd252。移す正は「c066669 ＋ c1de1cd ＋ 7d2b7da の `canvasPrintArea` の 2 行 ＋ 0badc35 の区間の輪郭の求め方 ＋ 4269adc のコースを取る形」。

| コミット | 入れた所 |
|---|---|
| c1de1cd | コースの層は段階 1〜4 のどれでも濃さ 1（`CanvasCache::layers` のコースの層） |
| 7d2b7da | `canvasPrintArea` は選んだコースの紙。Rust では `Event::print_page(course)` の `printed_area`（`canvas_scene::canvas_print_area`） |
| 0badc35 | `selectedMaskOutline`（引いている間は引く前の文書で求める）と `maskRowPoints`（`omstr-edit` の `document_state/canvas_reading.rs`） |
| 4269adc | 入れる行は無かった。絵のテストのこのコミットの行（レッグの経路をコースを指して取る）は、画素を見る行の中にだけあり、その行は外した |

外したコミットは 652292d（窓を直径で測る。WX）と 7d2b7da の残り（`fallbackArea` を外す所の PDF の側。W5a）。

## 完了条件

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| 1 テストが通り、上流のテストを消していない | 満たした | ワークスペースのテストは exit 0（1468 通過・0 失敗・18 ignore）。`tmp/WC-1/listed.txt` は 1482 行。始めの時点のテストの名前は全部ある。新しい ignore は `the_subject_map_gives_the_black_and_blue_north_lines_only` だけ（`#[ignore = "needs OMSTR_MAP …"]`）。名前を替えたテストは無い |
| 2 書き写したテストが全部ある | 満たした | 下のスクリプトで、二つの表から取り出した名前 36（書き写した 35 ＋ 上流が書き写した `.rs` の 1）が行数と一致し、全部 `tmp/WC-1/listed.txt` にある |
| 3 振り分けが漏れていない | 満たした | 同じスクリプトで、四つの表の行は 45、重複なし、`methods-target.tsv` と一致。保留の 8 行は W5a か WC-2 |
| 4 確かめの 1〜28 | 満たした | 下の受け持ちの表 |
| 5 わざと壊すと落ちる | 満たした | 下の「わざと壊した確かめ」の表 |
| 6 上流を変えていない | 満たした | 一つ目 0、二つ目 0、三つ目（消した行）1、四つ目（上流のファイルに足した行）8。下に全部挙げた |
| 7 変えたファイルが許した範囲 | 満たした | 正規表現の外のファイルは無い。`core/Cargo.lock` の差は `omstr-export` の依存の 9 行（どれも既にある crate）。`omstr-edit/Cargo.toml` は変えていない |
| 8 `scripts/test.sh` | 満たした | 二度目の `OMSTR_TEST_OUT="$PWD/tmp/WC-1" scripts/test.sh` が exit 0（webkit 71 通過・12 飛ばし、chromium 79 通過・4 飛ばし。`tmp/WC-1/test-sh-final-2.log`）。流したあとの `git status --short` はこの報告のコミット前の 3 ファイルだけ。一度目は負荷の平均が 90 を超える中で、webkit の `tests/japanese-fonts.spec.ts` の 3 件が 30 秒の待ちで落ちた（`tmp/WC-1/test-sh-final.log`）。この段は `web/` を変えていない。その 3 件は単独で通った |
| 9 告知の一覧 | 満たした | `node scripts/third-party-list.mjs --check` は「THIRD_PARTY_NOTICES.md に全部ある」で exit 0 |
| 10 参照用のコピー | 満たした | 二つのコピーの `status --short` は空。HEAD は c066669 と ddcd252 |
| 11 正解がそろっている | 満たした | `ls fixtures/course-paint/*.json \| wc -l` は 34。区切り 2 で `tmp/WC-1/rebuild` に作り直し、`scripts/swift-goldens.sh --compare "$PWD/tmp/WC-1/rebuild"` は「matches fixtures」で exit 0。区切り 3・4 は正解を変えていない（`git diff a4e55a3 HEAD -- fixtures goldens` は空） |
| 12 報告の見出し | 満たした | 見出しの grep は何も出さない |
| 13 コミットされていない変更が無い | 満たした | `git status --short` は空（`tmp/` は ignore）。ブランチは `main` |

完了条件 2・3 のスクリプト（`tmp/WC-1/check-port.sh`）。表の行を節ごとに取り出し、「書き写した」は 4 列目、「上流が書き写した」はファイルの列が `.rs` で終わる行の 3 列目を名前とする:

```bash
doc=docs/test-port/WC-1.md
section() { awk -v h="## $1" '$0 == h { on = 1; next } /^## / { on = 0 } on && /^\| / && !/^\|---/ && !/^\| 組 \|/' "$doc"; }
copied=$(section 書き写した); upstream=$(section 上流が書き写した); held=$(section 保留); unneeded=$(section 不要)
names=$( { printf '%s\n' "$copied" | awk -F' \\| ' '{print $4}'; printf '%s\n' "$upstream" | awk -F' \\| ' '$4 ~ /\.rs$/ {print $3}'; } | tr -d '`' | sed '/^$/d')
# 名前の数と行の数が等しく 0 でないこと、全部が listed.txt にあること
# 四つの表の「組<TAB>メソッド」を並べ、45 行・重複なし・methods-target.tsv と diff が空であること
# 保留の 4 列目が W5a か WC-2 であること
```

出力:

```
condition 2: names 36, rows 36
condition 3: rows 45
held rows 8, all W5a or WC-2
```

確かめの受け持ち:

| 確かめ | 受け持ち |
|---|---|
| 1 | 下の grep。当たるのはカスタムの点の記号の `diameter` の欄だけ（c066669 `Sources/CourseModel/CustomObjects.swift` 54 行の `case point(color: CustomColorID, diameter: Double)` の素直な移植）。`omstr-edit` の当たりは始めの時点と同じ 19 |
| 2 | `a_dash_starts_over_at_the_head_of_each_subpath`・`an_odd_dash_list_repeats_so_its_lengths_alternate_between_ink_and_gap`・`a_closed_square_dashes_round_its_corners_without_joining_its_last_dash_to_its_first`・`a_course_line_keeps_a_fifteen_degree_miter_under_the_core_graphics_limit_of_ten`（marks.rs） |
| 3 | `a_course_fill_takes_the_winding_rule_where_its_outlines_overlap`（marks.rs）。カスタムの面は `the_custom_pieces_match_the_swift_painting` の winding |
| 4 | `inserted_purple_splits_the_map_with_the_image_below_and_the_upper_purple_over_the_frame` ほか composer.rs の 4、`the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white`（canvas_scene.rs）、`the_colour_table_splits_below_first_then_above_even_past_its_end`（loaded_underlay.rs）。掛け合わせでどちらの層にも入らない項目は無かった（course A の `layout.items` の数と lower ＋ upper の数が等しい） |
| 5 | `text_lines_go_down_and_turn_with_the_object_about_its_anchor`（custom_painting.rs）、`every_edge_spot_touches_the_inner_margin_and_stays_inside`・`edge_spots_run_along_the_top_then_down_the_left_then_down_the_right_then_along_the_bottom`・`a_stride_takes_each_value_from_the_start_plus_a_multiple_of_the_step`（class_label.rs） |
| 6 | `the_course_purple_is_the_naive_conversion_of_cmyk_35_85_0_0`（marks.rs）、`a_swatch_colour_rounds_each_component_to_a_byte_with_halves_away_from_zero`（loaded_underlay.rs） |
| 7 | `every_stage_draws_the_course_at_one_and_the_custom_objects_at_the_stage_strength`（canvas_scene.rs）、`white_hides_only_with_some_opacity_and_a_white_area_and_leaves_one_minus_the_opacity`（loaded_underlay.rs） |
| 8 | `a_positive_angle_turns_the_lines_clockwise_from_map_up`・`the_map_up_azimuth_measures_east_against_north`・`parallel_lines_start_at_the_first_multiple_inside_and_include_one_on_the_far_edge`・`north_lines_over_the_whole_map_have_no_clip_and_in_the_white_area_follow_the_white`（drawn_north_lines.rs） |
| 9 | `the_detector_keeps_the_nine_defaults_of_the_swift_version`・`of_two_equally_heavy_directions_the_dominant_one_is_the_first`（north_line_detector.rs） |
| 10 | `pieces_sort_by_tier_then_position_then_colour_table_place_then_original_order`・`a_line_widens_its_extent_by_its_width_and_strokes_with_butt_ends_and_round_corners`・`of_two_overlapping_objects_the_hit_is_the_one_drawn_on_top`・`japanese_text_with_a_missing_font_is_drawn_as_real_text_and_the_substitution_names_the_drawing_fonts`（custom_painting.rs） |
| 11 | `a_class_that_runs_the_course_on_a_relay_leg_is_named_on_the_label`・`of_equally_covered_corners_the_first_is_chosen`・`a_spot_within_half_a_unit_of_the_least_ink_wins_by_coming_first`・`the_ink_grid_clips_a_rectangle_to_the_grid_and_finds_no_ink_in_an_unbounded_one`（class_label.rs） |
| 12 | canvas_scene.rs の `the_white_generation_moves_only_when_the_white_changes_and_measures_the_change_at_the_same_strength`・`a_change_against_a_missing_white_or_another_strength_covers_everything`・`a_layer_keeps_its_generation_while_its_content_stays_the_same`・`a_hidden_scene_stands_in_only_for_the_same_generation_and_each_slot_keeps_two`・`the_overview_of_a_forked_course_has_no_white_and_its_variation_has_one`・`changing_the_north_line_choice_changes_the_north_layer_content_and_generation`・`without_a_printed_area_the_white_is_empty_and_only_the_whole_map_north_lines_appear` |
| 13 | `docs/test-port/WC-1.md` の「期待の元」の列。`changed-methods.tsv` の書き写したメソッド（CustomObjectPictureTests の 3、SymbolHidingPictureTests の 1、MaskedPictureTests の 3）は全部表にあり、列は空でない。4269adc の行は外した画素の行の中にあるので、期待の元は「c066669 ＋ 7d2b7da」にした。652292d の行（窓の大きさの補助）は入れず、c066669 の半径の形で書き写した |
| 14 | `the_hidden_scene_key_treats_canonically_equivalent_codes_as_one_and_sorts_them_by_their_nfc_bytes`（canvas_scene.rs）、`a_course_named_in_another_normal_form_still_finds_its_classes`（class_label.rs）、`an_object_named_for_a_course_in_another_normal_form_is_shown_on_it`（custom_painting.rs） |
| 15 | `bending_a_leg_in_stage_three_lightens_the_white_until_the_release`・`bending_a_leg_outside_stage_three_or_dragging_without_a_bend_keeps_the_white`（document_canvas_reading.rs）、`bending_a_leg_in_stage_three_caps_the_white_at_half_and_only_a_new_white_moves_its_generation`（canvas_scene.rs。`lightensWhite` だけを切り替えて更新しても世代が同じ行を持つ） |
| 16 | 正解の比べの 8 つのテストは比べた数が 0 なら落ちる。`the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white` と custom_painting.rs の並びのテストは件数を確かめる。無しを返す確かめ（総覧の白、紙と交わらないとき、札の無いコース）は同じ形で有りの側も確かめる |
| 17 | 完了条件 6 |
| 18 | `special-objects` の場面と `the_course_items_and_their_ink_match_the_swift_layout_and_core_graphics`（破線と切り抜きの項目がそれぞれ 0 より多い）、`a_closed_square_dashes_round_its_corners_without_joining_its_last_dash_to_its_first` |
| 19 | `the_custom_pieces_match_the_swift_painting`（57 欠片）、`a_line_is_hit_within_half_its_width_plus_the_tolerance_with_round_ends`・`an_area_is_hit_inside_and_within_the_tolerance_of_its_edge`・`text_is_hit_in_the_box_of_each_line_lowered_by_a_quarter_of_the_line_spacing` |
| 20 | `the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built`（作る頼みを全部こなしてから層を取り、`is_building_hidden_symbols` が偽であることと、記号を隠す場面に `-reduced` か `-north` の層があることを確かめる） |
| 21 | 同上（層ごとの中身の種類・色の表の範囲・隠した符号・磁北線の場面か全体の場面かを、Swift の `layerGenerations[id].content` と `hiddenScenesShown` と比べる。133 層）。`the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white` |
| 22 | `the_symbol_list_carries_every_field_including_hidden_and_unused_symbols`（loaded_underlay.rs）、`the_symbol_lists_and_hiding_plans_match_swift` |
| 23 | `the_symbol_lists_and_hiding_plans_match_swift`（PDF の側の計画を course-A・RA・RA を平らにしたコースで比べる） |
| 24 | `no-course` の場面と `the_custom_pieces_match_the_swift_painting`・`the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built` |
| 25 | `a_font_the_bundled_face_stands_for_is_not_recorded_as_substituted`（custom_painting.rs）。正解に Arial を頼んだ欧文の文字（置き換えは空）を入れた |
| 26 | `text_splits_on_every_newline_character_like_foundation`（custom_painting.rs）。正解の文字に `\r\n` を一つ入れた |
| 27 | `the_selected_section_outline_holds_its_shape_while_a_leg_is_dragged`（document_canvas_reading.rs） |
| 28 | 許容は `tests/support/course_paint_tolerances.rs` の定数（下の「計画への追記」）。除外は `tests/course_paint_exclusions.json` だけに書き、外した項目が今も合わないことを確かめる。除外は 0 件 |

確かめの 1 の grep:

```bash
grep -rnE 'disc\b|Disc\b|whole_cut|wholeCut|rim_distance|rimDistance|drawn_range|drawnRange|diameter|Diameter|fallback_area|fallbackArea|automatic_print_content_cache|automaticPrintContentCache' core/crates/omstr-export fixtures/course-paint goldens/swift/OmstrAppTests/GoldenCoursePaintTests.swift
```

当たった行は次の 4 か所と、同じ欄を書いた正解の JSON 12 ファイル（`custom-insert`・`custom-multiply`・`no-course`・`stage-1`〜`stage-4` の場面と、それぞれの `project.json` に 1 行ずつ）。どれもカスタムの点の記号の直径で、窓を直径で測る 652292d とは別の物。

| ファイル | 行 |
|---|---|
| `core/crates/omstr-export/src/custom_painting.rs` | 248・249（`CustomSymbolKind::Point { color, diameter }` を描く） |
| `core/crates/omstr-export/tests/custom_painting.rs` | 32・33（点の記号を作る補助） |
| `core/crates/omstr-export/tests/canvas_scene.rs` | 223（点の記号の大きさを変える） |
| `goldens/swift/OmstrAppTests/GoldenCoursePaintTests.swift` | 131（`.point(color:diameter:)` の記号） |

### わざと壊した確かめ

壊すたびに `cargo test -p omstr-export --tests --no-fail-fast` を流し、落ちたテストを記録して元に戻した（`tmp/WC-1/breaks/run.py`、ログは `tmp/WC-1/breaks/`）。壊した変更はコミットしていない。戻したあとの木で同じテストを流して全部通った（下の完了条件 1 の実行）。重ねる順の 5 と 6 は、描く順の関数（`composer.rs`）と画面の層の関数（`canvas_scene.rs`）を別々に壊した。

| 番号 | 壊し方 | 落ちたテスト |
|---|---|---|
| 1 | 破線を副パスごとにやり直さず、前の副パスの続きから数える（`dashing.rs` の歩みを一つにした） | `a_dash_starts_over_at_the_head_of_each_subpath` |
| 2 | コースの塗りを even-odd にする（`course_painter.rs`） | `a_course_fill_takes_the_winding_rule_where_its_outlines_overlap` |
| 3 | コースの線の miter の限りを 4 にする（`course_painter.rs`） | `a_course_line_keeps_a_fifteen_degree_miter_under_the_core_graphics_limit_of_ten`・`the_course_items_and_their_ink_match_the_swift_layout_and_core_graphics` |
| 4 | 線の切り抜きを無視する（`mark.rs` の `ink`） | `a_clipped_course_line_inks_only_inside_its_clip`・`the_course_items_and_their_ink_match_the_swift_layout_and_core_graphics` |
| 5a | 差し込みの色の表の二つの範囲を入れ替える（描く順の関数 `composer.rs`） | `at_partial_opacity_the_lower_band_north_lines_stay_dark_under_the_lower_purple`・`each_tier_sits_at_its_place_among_the_underlay_bands_and_the_purple`・`inserted_purple_splits_the_map_with_the_image_below_and_the_upper_purple_over_the_frame`・`white_in_an_inserted_map_adds_the_reduced_map_or_the_north_lines_after_each_band`・`without_a_course_layout_or_custom_objects_only_the_maps_and_frame_remain` |
| 5b | 同上（画面の層の関数 `canvas_scene.rs`） | `the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white` |
| 6a | `betweenUnderlayBands` のカスタムをコースの下の後に置く（`composer.rs`） | `each_tier_sits_at_its_place_among_the_underlay_bands_and_the_purple`・`inserted_purple_splits_the_map_with_the_image_below_and_the_upper_purple_over_the_frame` |
| 6b | 同上（`canvas_scene.rs`） | `the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built`・`the_layers_stack_in_the_hand_written_order_for_insertion_multiplication_and_white` |
| 7 | 白の中の掛け方を 1 − p でなく p にする（`mask_painting.rs`） | `white_hides_only_with_some_opacity_and_a_white_area_and_leaves_one_minus_the_opacity`・`white_in_an_inserted_map_adds_the_reduced_map_or_the_north_lines_after_each_band` |
| 8 | `hides` を、白が空でも濃さ > 0 なら真にする | `white_hides_only_with_some_opacity_and_a_white_area_and_leaves_one_minus_the_opacity`・`without_a_printed_area_the_white_is_empty_and_only_the_whole_map_north_lines_appear` |
| 9 | `north_direction` の角度の符号を逆にする | `a_positive_angle_turns_the_lines_clockwise_from_map_up`・`the_drawn_north_lines_match_the_swift_painting` |
| 10 | `atan2` の二つの引数を入れ替える | `the_drawn_north_lines_match_the_swift_painting`・`the_map_up_azimuth_measures_east_against_north` |
| 11 | `parallel_lines` の `k` の始めを `floor` にする | `parallel_lines_start_at_the_first_multiple_inside_and_include_one_on_the_far_edge`・`the_drawn_north_lines_match_the_swift_painting` |
| 12 | `dominant_direction` で等しい最大のうち後の物を選ぶ | `of_two_equally_heavy_directions_the_dominant_one_is_the_first` |
| 13 | カスタムの欠片の並びから色の表の位置の鍵を抜く | `pieces_sort_by_tier_then_position_then_colour_table_place_then_original_order` |
| 14 | カスタムの外接矩形を線の幅で広げない | `a_line_widens_its_extent_by_its_width_and_strokes_with_butt_ends_and_round_corners`・`the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built`・`the_custom_pieces_match_the_swift_painting` |
| 15 | `emptiest_corner` で等しいとき後の角を選ぶ | `an_empty_map_puts_the_label_in_the_top_left_corner_inside_the_margin`・`of_equally_covered_corners_the_first_is_chosen`・`the_class_labels_take_the_swift_place_with_the_swift_measures_and_explain_the_rest`・`the_label_moves_to_the_corner_with_the_least_course_overprint`・`without_a_background_the_label_takes_the_emptiest_corner_of_the_printed_part_of_the_paper` |
| 16 | `InkGrid::ink(None)` を 0 にする | `the_ink_grid_sums_the_ink_under_a_rectangle` |
| 17 | カスタムの層の濃さ 0.4 を段階 3 に当てる | `every_stage_draws_the_course_at_one_and_the_custom_objects_at_the_stage_strength`・`the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built` |
| 18 | 磁北線の層の `whitening` を、切り抜きがあっても `None` にする（描く磁北線の層） | `the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built` |
| 19 | `lightensWhite` のとき白の濃さを 0.5 で切らない | `bending_a_leg_in_stage_three_caps_the_white_at_half_and_only_a_new_white_moves_its_generation` |
| 20 | 白の変わった範囲を、濃さが違っても `fill_difference_bounds` で求める | `a_change_against_a_missing_white_or_another_strength_covers_everything` |
| 21 | 層の世代を、中身が同じでも進める | `a_layer_keeps_its_generation_while_its_content_stays_the_same`・`changing_the_hidden_symbols_redraws_the_underlay_and_only_the_stages_that_hide_use_them`・`changing_the_white_never_redraws_the_underlay_tiles`・`custom_layers_reach_the_canvas_at_their_tier_without_white_and_follow_the_course`・`the_canvas_layers_match_the_swift_layers_once_the_hidden_scenes_are_built` |
| 22 | 隠した場面の代わりを、世代が違っても返す | `a_hidden_scene_stands_in_only_for_the_same_generation_and_each_slot_keeps_two` |
| 23 | カスタムの線の角を miter にする | `a_line_widens_its_extent_by_its_width_and_strokes_with_butt_ends_and_round_corners` |
| 24 | 閉じた副パスの破線で、最後と最初の破線をつなぐ | `a_closed_square_dashes_round_its_corners_without_joining_its_last_dash_to_its_first` |
| 25 | `class_names` でリレーの区間からのクラスを拾わない | `a_class_that_runs_the_course_on_a_relay_leg_is_named_on_the_label`・`a_course_named_in_another_normal_form_still_finds_its_classes`・`the_class_labels_take_the_swift_place_with_the_swift_measures_and_explain_the_rest` |

20 は、初めの実行では落ちなかった。受け持つ `a_change_against_a_missing_white_or_another_strength_covers_everything` が、面が同じで濃さだけ違う二つの白を比べていたため、壊しても範囲は無しのままだった。面も濃さも違う白（コリドーの白と窓の白）で比べる行を足し、同じ壊し方で落ち、戻すと通ることを確かめた。16 は `the_ink_grid_clips_a_rectangle_to_the_grid_and_finds_no_ink_in_an_unbounded_one` では落ちない。このテストの「範囲の無い矩形」は無限の値を持つ矩形で、`None` を渡すのは `the_ink_grid_sums_the_ink_under_a_rectangle` の方だった。

### 消した行と上流に足した行

消した行（三つ目、1 行）:

| 行 | 理由 |
|---|---|
| `-        self.in_one_operation(\|state\| state.start_gesture(pending))`（`omstr-edit/src/document_state/gestures.rs` の `start_drag`） | 戻り値を一度受けて `lightens_white` を立てるために、同じ呼び出しを `let gesture = …;` に書き換えた。`start_drag` の引数・戻り値・ほかの振る舞いは変えていない |

上流のファイルに足した行（四つ目、8 行）:

| 行 | ファイル | 種類 |
|---|---|---|
| `let gesture = self.in_one_operation(\|state\| state.start_gesture(pending));` | `omstr-edit/src/document_state/gestures.rs` | 立てる行（上の消した行の置き換え） |
| `self.lightens_white = self.stage == crate::press_rules::Stage::WhiteAndSpecial && gesture.bends_leg();` | 同上 | 立てる行 |
| `gesture` | 同上 | 立てる行（戻り値を返す） |
| `self.lightens_white = false;` | 同上（`released`） | 下ろす行 |
| `pub mod canvas_reading;` | `omstr-edit/src/document_state/mod.rs` | 新しいモジュールの宣言 |
| `lightens_white: bool,` | 同上 | `lightensWhite` の欄 |
| `lightens_white: false,` | 同上（`DocumentState::new`） | `lightensWhite` の欄 |
| `use omstr_export::class_label::CLASS_LABEL_FONT_NAME;` | `omstr-export/tests/ocad_fonts.rs` | 定数の行の置き換え |

`lightens_white()`・`selected_mask_outline()`・`mask_row_points()` は新しいファイル `document_state/canvas_reading.rs` に置いた。`omstr-model/src` は変えていない。W0a〜W3d のテストの `-` 行は `tests/ocad_fonts.rs` の `const CLASS_LABEL_FONT_NAME: &str = "Helvetica-Bold";` の 1 行だけで、`omstr_export::class_label` の同じ値の定数に置き換えた。`goldens-source.json` の差は、`commit` が ddcd252 のまま、`reverts` と `skipped` が空のままで、`targets` の OmstrAppTests に `course-paint/` のファイルを足しただけ。

## Swift 版と Web 版の対応

| Swift（c066669） | Rust |
|---|---|
| `CoursePainter` | `omstr-export` の `course_painter::course_marks` |
| 描く物（塗り・線・字） | `mark::Mark`・`MarkShape`・`StrokeMark`・`MarkGlyph` |
| `copy(dashingWithPhase:lengths:)` | `dashing::dashed` |
| `CourseMapComposer`（`purpleMode`・`draw(in:visible:steps:)`） | `composer` |
| `MaskPainting` | `mask_painting::MaskPainting` |
| `DrawnNorthLinePainting` | `drawn_north_lines::DrawnNorthLinePainting` |
| `NorthLineDetector` | `north_line_detector` |
| `NorthLineSymbolChoice`・`northLineCodes` | `north_line_choice` |
| `UnderlayRendering` の値と `symbolEntries` | `loaded_underlay::LoadedUnderlay` |
| `CustomObjectPainting` | `custom_painting::CustomObjectPainting` |
| `ClassLabel`・`InkGrid` | `class_label` |
| `HiddenSymbolScenes.plan`・`hiddenEverywhere`・`painting(for:whitens:)` | `symbol_hiding::HiddenSymbolPlans` |
| `CanvasScene.layers(for:)`・`customLayers`・`DrawnLayer` | `canvas_scene::CanvasCache::layers`・`DrawnLayer` |
| `TileLayer`・`TileBlend`・`TileWhitening`・`CanvasWhite`・`CanvasWhiteChange` の欄 | `canvas_scene` の同じ名前の型 |
| `DocumentModel+CanvasWhite`（`canvasMask`・`updateCanvasMask`・`white(for:)`） | `CanvasCache::refresh`・`update_canvas_mask`・`white` |
| `DocumentModel+SymbolHiding` の 1〜125 行（`HiddenSymbolScenes` の控え） | `hidden_scenes::HiddenSceneStore`・`HiddenSceneKey`・`build_hidden_scene` |
| `scene(without:)`・`northLineScene(only:)` | `hidden_scenes::build_hidden_scene`・`build_north_line_scene` |
| `LabelBackground` の鍵 | `label_background::LabelBackgroundKey` |
| `DocumentModel.lightensWhite` | `DocumentState::lightens_white`（`omstr-edit`） |
| `selectedMaskOutline`・`maskRowPoints`（ddcd252 `+MaskKeys`） | `DocumentState::selected_mask_outline`・`mask_row_points` |

画面の層の中身は絵でなくデータにした。下絵の層は「下絵の場面（全体・隠した場面の鍵・磁北線の場面）と色の表の範囲」を持ち、コース・カスタム・描く磁北線の層は描く物の列を持つ。Swift の `hiddenScene` は初めて呼ばれると裏で場面を作るが、Rust の `CanvasCache::layers` は作る頼みを返し、作るのは独立した同期の関数 `build_hidden_scene` にした。WC-2 が Worker から呼ぶ。

## ux4 を外した所

正解と Rust に `disc`・`wholeCutLegs`・`fallbackArea` を書いていない。

652292d（WX）を外したことで、窓の白の読み方が Swift の正解と Rust で違う。ddcd252 は保存形式の `radius` の欄を直径として読み、c066669 の意味を持つ Rust は同じ欄を半径として読む。比べのテストと画面の比べは、読み込んだ窓の値を半分にしてから白を作る（`course_paint_golden.rs` の `Scene::load` と `tests/support/canvas_harness.rs` の `halve_the_window_sizes_ddcd252_saves`）。これで窓の白の面積は Swift と合う。絵のテストの書き写しでは、Swift の補助 `MaskSection.sizedLikeTheRecordedPictures`（652292d）を使わず、c066669 の `MaskSection(first:last:style:)` の形にした。

## 推奨案で決めたことと、採らなかった案

- 正解の線の墨は、経路を 100 倍に広げて破線と太らせをかけ、元に戻して書いた。mm のまま太らせると、CoreGraphics が半径 0.15 mm の丸い角を斜めの切り落としにし、コリドーの縁の面積が 0.4% 減った。採らなかった案は、mm のまま太らせて合わない項目を除外に書く案。
- 墨の比べは、Swift と Rust の両方を winding で正規化してから行う。
- 番号の項目は墨を比べず、枠で比べる。字の組みの書体が違う（macOS の書体と同梱の書体）。画面の層の範囲の比べでも、番号の項目だけ Rust の枠を使い、Swift の範囲がその式（`layout.items` 全部の外接矩形の和を 2 ふくらませた物）どおりかも確かめる。番号の枠は書体の違いで約 0.25 mm ずれる。採らなかった案は、層の範囲の許容を広げる案（止まって聞く条件に当たる）。
- 層の世代は、下絵の層は 1 と比べ、コースの層は `refresh` の回数なので Swift とは比べず、キャッシュの値と比べる。no-course の場面は、Swift の書き出しが course A を見せてからコースを外したので、Rust の比べも同じ順にした。
- 画面の層の中身は、Swift の `content` の文字列を写さず、型（`LayerContent`）にした。比べのテストが Swift の文字列を読んで型と比べる。採らなかった案は、Swift と同じ文字列を作って比べる案。WC-2 が中身を使うのに文字列を読み直すことになる。
- 隠した場面を作る関数は、`OcadFile` と読み込めた下絵と鍵から `MapScene` を返す同期の関数にした。控え（`HiddenSceneStore`）は場面の型を引数に取り、テストでは `MapScene`、WC-2 では Worker の返す物を入れられる。
- 隠した場面の鍵の符号は NFC にしてバイトの順に並べる（確かめの 14、W2a-1 の決まり）。
- 絵のメソッドは、画素を数える行を外し、描く順の列・層の中身・白の面と濃さ・計画の符号の集合で書き写した（`picture_data.rs`）。採らなかった案は、Rust で PDF を画像にして画素を数える案。W5a の PDF の書き手と WC-2 の描き手を先に作ることになる。
- 白の中の濃さは、Swift どおり「隠す、かつ濃さ < 1」のときだけ `1 − p` を返し、100% では白の中に下絵を描かない（`None`）。
- 合成の OCAD の磁北線の符号は、`automatic` の選び方で 601.0 と 601.1 になり、601.2 は入らない。絵の書き写しの期待はこの値にした。

## 計画への追記

- X を ddcd252 にし、移す正を「c066669 ＋ 入れたコミットの WC-1 の部分」にした。
- 正解の許容は初めの値のまま。広げた値は無い。

  | 定数 | 値 |
  |---|---|
  | 色の成分 | 1e-12 |
  | 見本の色 | 1/255 |
  | 幅・破線の長さ・磁北線の端点 | 1e-9 |
  | `extent` | 1e-6 |
  | 墨の面積 | 0.1% か 0.001 mm² の大きい方 |
  | 墨の対称差の平均幅 | 0.05 mm |
  | 墨の向きのハウスドルフ | 0.35 mm |
  | 札の幅 | 0.05 mm |
  | 置き場の原点 | 1e-9 |
  | カスタムの文字の枠の中心 | 1 mm |

- Swift 版と違えた規則: カスタムの置き換えの名前は書体ファイルの名前（拡張子を除く）にした。同梱の Arimo は可変書体から切り出した物で、name 表の PostScript 名が太字でも Arimo-Regular のまま。クラスの札は Arimo で組むので、高さは Helvetica の 5 mm に対して 5.5859375 mm になり、札の原点は y で 0.5859375 mm ずれる（場面 32 の全部の札で同じ差）。
- 正解の作り方: 線の墨は 100 倍に広げて太らせる。計画の正解の手順に足してほしい。
- 画面の層の比べ方（番号の枠は Rust の物を使う、コースの層の世代は比べない、no-course の順）を、WC-2 の基準 PNG の比べでも同じに扱ってほしい。

## 次の段へ

- W5a: クラスの札の寸法は、ASCII でない文字列で Rust の幅が Swift と大きく違う。同梱の欧文の書体だけで組むので、日本語（「給水所」は幅 0）と一部の記号（「Ω µ ǅ」は 5.78 mm に対して Swift 15.21 mm）が字形を持たない。札を PDF に描くときに、日本語の書体へ落とす道が要る。比べは ASCII の文字列だけ幅を比べている。
- W5a: 保留の 4 メソッド（`testAPDFWithOnePageIsWrittenForACourse`・`testMultipliedPurpleVanishesOnBlackAndShowsOnWhite`・`testThePDFLabelAvoidsAnInkedBandOfTheUnderlay`・`testThePartlyWhitenedEdgeIsNeverLighterThanBothOfItsSides`）と、書き写したメソッドから外した PDF の画素の行。札の背景は鍵（`LabelBackgroundKey`）までを移した。墨の格子を下絵から作る所は W5a。
- WC-2: 保留の 4 メソッド（WhiteTileReuseTests の 3 と `testDrawsTheCourseInPurpleOnTheGPUCanvas`）と、CanvasWhitePictureTests から外した画面の画素の行。層の値は `CanvasCache::layers`、白は `CanvasCache::white`。隠した場面は、層の関数が返す頼みを Worker で `build_hidden_scene` にかけ、`finish_hidden_scene` で戻す。
- WC-2・W5a: 正解の線の墨を 100 倍で作ったので、画面や PDF の基準 PNG と比べるときは CoreGraphics の描画（拡大して描く）と同じ形になる。

## 未検証

無い。

## テストの書き写し

`docs/test-port/WC-1.md` に 45 メソッドを振り分けた。

| 振り分け | 数 |
|---|---|
| 書き写した | 35 |
| 上流が書き写した（WU） | 2 |
| 保留（W5a 4・WC-2 4） | 8 |
| 不要 | 0 |
| 不要（ux4） | 0 |

割り当ての外のファイル 19 も読み、ファイルごとの扱いを同じ文書の「確かめたほかのテストファイル」に書いた。Swift に無い確かめは 10 のファイルに置いた。

## コミット

| コミット | 件名 | 変えたファイル |
|---|---|---|
| 22a79f8 | WC-1 part 1: paint marks, composer order, custom pieces, class label, north lines | `core/Cargo.lock`、`core/crates/omstr-export/` の `Cargo.toml`・`src/` の 15 ファイル・`tests/` の 9 ファイル |
| 2d5b80a | WC-1 part 2a: course paint goldens from ddcd252 | `fixtures/course-paint/`、`fixtures/goldens-source.json` |
| 2b4c66d | WC-1 part 2: compare the course paint with the Swift goldens | `core/crates/omstr-export/src/lib.rs`・`src/symbol_hiding.rs`・`tests/course_paint_golden.rs`・`tests/course_paint_exclusions.json`・`tests/support/course_paint_tolerances.rs`、`goldens/swift/OmstrAppTests/GoldenCoursePaintTests.swift` |
| a4e55a3 | WC-1 part 2 report: stop after the goldens | `docs/reports/WC-1.md`、`core/crates/omstr-export/tests/course_paint_golden.rs` |
| 12854f8 | WC-1 part 3: canvas layers, white, hidden scene keys and the canvas readings | `core/crates/omstr-edit/src/document_state/` の `canvas_reading.rs`・`gestures.rs`・`mod.rs`、`core/crates/omstr-edit/tests/document_canvas_reading.rs`、`core/crates/omstr-export/src/` の `canvas_scene.rs`・`hidden_scenes.rs`・`label_background.rs`・`lib.rs`、`core/crates/omstr-export/tests/` の `canvas_scene.rs`・`course_paint_golden.rs`・`support/canvas_harness.rs` |
| 62081f8 | WC-1 part 4a: picture data tests and the test-port list | `core/crates/omstr-export/tests/` の `canvas_scene.rs`・`picture_data.rs`・`support/canvas_harness.rs`、`docs/test-port/WC-1.md` |
| （このコミット） | WC-1 part 4: report and a stronger white-change test | `docs/reports/WC-1.md`、`docs/test-port/WC-1.md`、`core/crates/omstr-export/tests/canvas_scene.rs` |
