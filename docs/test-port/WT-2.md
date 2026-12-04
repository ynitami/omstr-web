# WT-2 のテストの書き写し

WT-2 に割り当てた 3 ファイル・11 メソッドを振り分けた。5 を「書き写した」、6 を「不要」に載せ、「保留」は無い。

Swift 版の参照は ddcd252。OcadFontsTests は上流の一覧（`docs/test-port/W2b-2.md`）で W5a・W5b に回っていたが、`OcadFonts` をこの段で移したので、この段が引き取った。SheetLayoutTests の `testTheTitleListsTheWindowsWithLengthAndOrientation` は、W2b-2 が `entries` と `orientationText` の所を `the_title_lists_the_windows_with_length_and_orientation` に書き写し、`SheetTitle.layout` の所を WT に回していた（`docs/test-port/W2b-2.md` の 54 行目）。W2b-2 のテストは変えず、`layout` の所を新しい名前のテストに書き写した。

Swift 版に無いテストとして、次を足した。

| Rust のテスト | ファイル | 中身 |
|---|---|---|
| `the_font_tables_and_cjk_ranges_match_the_swift_source` | `core/crates/omstr-export/tests/ocad_fonts.rs` | `macToWindows` の全部の行（`HiraginoSans-W0`〜`W9` を含む 32 行）と `japaneseWindowsFonts` の 14、CJK の 5 つの範囲の両端の字と一つ外の字を、`OcadFonts.swift` の値で並べる |
| `every_swift_title_layout_matches` | `core/crates/omstr-model/tests/sheet_title_golden.rs` | `fixtures/sheet-title/layouts.json` の題を、Swift の送り幅と同梱の書体の二つの道で比べる |
| `every_title_tolerance_stays_under_the_japanese_limit` | `core/crates/omstr-model/tests/sheet_title_golden.rs` | 題の許容に使った測った最大 × 1.1 が日本語の上限 6 mm を超えない |
| `every_swift_text_run_matches` | `core/crates/omstr-symbolize/tests/text_golden.rs` | `fixtures/text/runs.json` の run ごとの記号・物・色番号・行・書体・基準点・角度・揃え・`origin`・行の間隔・縁取りの幅と、地図の注記と置き換えの表を二つの道で比べる |
| `every_swift_glyph_position_is_within_tolerance` | `core/crates/omstr-symbolize/tests/text_golden.rs` | 字ごとの位置と行の幅を二つの道で比べる。欧文は予想される差を引いた残りを 0.05 mm で止める |
| `unverified_rows_are_bundled_font_differences_within_the_limits` | `core/crates/omstr-symbolize/tests/text_golden.rs` | 未検証の表が場面の 10% 以内で、上限の内の同梱の書体の差だけであること |
| `an_empty_text_still_resolves_its_font_and_records_the_substitution` | `core/crates/omstr-symbolize/tests/text_run.rs` | `Symbolizer.swift` 351〜355 行（書体を選んでから空かを見る） |
| `only_the_first_empty_line_is_dropped` | `core/crates/omstr-symbolize/tests/text_run.rs` | `lines.first == ""` の時だけ一つ除く |
| `line_text_keeps_its_breaks_and_carriage_returns_on_one_line` | `core/crates/omstr-symbolize/tests/text_run.rs` | 391 行（線の文字は分けず、CRLF も置き換えない） |
| `a_weight_of_500_and_above_is_bold` | `core/crates/omstr-symbolize/tests/text_run.rs` | 352 行（`weight >= 500`。499 と 500） |
| `framing_mode_two_without_a_width_adds_no_run_and_no_note` | `core/crates/omstr-symbolize/tests/text_run.rs` | 枠 2 で幅 0 なら縁取りの run も注記も出ない |
| `a_framed_text_returns_the_framing_run_before_the_body` | `core/crates/omstr-symbolize/tests/text_run.rs` | 376〜379 行（縁取り → 本体の順と色番号）。枠 1 の注記 |
| `the_map_drops_a_run_whose_color_is_not_in_the_table_and_keeps_the_other` | `core/crates/omstr-symbolize/tests/text_run.rs` | 87〜93 行（色の表に無い run を落とし、注記を一つ付け、同じ物の別の色の run は残す） |

## 書き写した（Rust のテスト名）

| Swift のファイル | Swift のメソッド | Rust のテスト名 | Rust のファイル | 書き写し方 |
|---|---|---|---|---|
| OcadFontsTests | testEveryFixedFontExportDrawsWithHasAWindowsName | `every_fixed_font_export_draws_with_has_a_windows_name` | `core/crates/omstr-export/tests/ocad_fonts.rs` | `NumberGlyphs.fontName`（`ArialMT`）と `ClassLabel.fontName`（`Helvetica-Bold`）は、Rust にまだ定数が無いので（`ClassLabel` は W5）、テストの中の定数にした |
| OcadFontsTests | testAsciiTextKeepsAWindowsNameTheSetterChose | `ascii_text_keeps_a_windows_name_the_setter_chose` | `core/crates/omstr-export/tests/ocad_fonts.rs` | そのまま |
| OcadFontsTests | testJapaneseTextGetsAJapaneseWindowsFontWithANotice | `japanese_text_gets_a_japanese_windows_font_with_a_notice` | `core/crates/omstr-export/tests/ocad_fonts.rs` | そのまま |
| OcadFontsTests | testANonAsciiFontNameBecomesArial | `a_non_ascii_font_name_becomes_arial` | `core/crates/omstr-export/tests/ocad_fonts.rs` | そのまま |
| SheetLayoutTests | testTheTitleListsTheWindowsWithLengthAndOrientation | `the_title_layout_lists_the_windows_and_sits_at_the_top_right` | `core/crates/omstr-model/tests/sheet_layout.rs` | `SheetTitle.layout` の所（行の文字・`bounds` の右端と上端・行の右端が `bounds` に入る・縮尺が混ざると縮尺の行が消える・題の位置）。同梱の書体（日本語を渡した `FontLibrary`）と `TitleMeasures::BUNDLED` で組み、どの行も `missing` が空であることを足した。`entries` の所は W2b-2 の `the_title_lists_the_windows_with_length_and_orientation` のまま |

## 保留（理由と引き取る段）

無し。

## 不要（理由）

| Swift のファイル | Swift のメソッド | 理由 |
|---|---|---|
| LineLayoutTests | stretchesDashesSoBothEndsCarryAFullEndDash | W1-2 が書き写し済み（`docs/test-port/W1-2.md`） |
| LineLayoutTests | drawsSolidWhenTheLineIsTooShortForTheMinimumGaps | W1-2 が書き写し済み（`docs/test-port/W1-2.md`） |
| LineLayoutTests | splitsEachMainDashAtItsMiddleBySecondaryGap | W1-2 が書き写し済み（`docs/test-port/W1-2.md`） |
| LineLayoutTests | placesSymbolsAtGapCentres | W1-2 が書き写し済み（`docs/test-port/W1-2.md`） |
| LineLayoutTests | spacesSymbolsEvenlyBetweenTheFirstPositionAtEachEnd | W1-2 が書き写し済み（`docs/test-port/W1-2.md`） |
| LineLayoutTests | groupsSymbolsAroundEachCentre | W1-2 が書き写し済み（`docs/test-port/W1-2.md`） |
