# WU のテストの書き写し

WU に割り当てた 3 つの組・11 メソッドを振り分けた。7 を「書き写した」、3 を「保留」、1 を「W4a の Playwright で置き換え」に載せた。「不要」は無い。`testAdjustsDisplayAndDetectsChangedFiles` は書き写したが、表示の調整を記録して取り消す所だけを保留の表にも載せた。

Swift 版の参照は ddcd252。`UnderlayUITests` は `OmstrAppTests.swift`（W3a に割り当て）の中にあるが、画面に依らない確かめをこの段で引き取った。W3a はこのクラスを数えなくてよい。

ほかのテストファイルで名前に下絵（Underlay・Raster・Image）を含むメソッドも確かめた。どれも北線の省き方・白・マスク・コースの PDF・OCAD の書き出しのように、下絵と別の物を組み合わせた確かめで、範囲と描き方だけを確かめるメソッドは無かった。そのため振り分けに入れず、元の割り当て（W3a〜W5b）のままにした。

Swift 版に無いテストとして、次を足した。

| テスト | ファイル | 中身 |
|---|---|---|
| `native_and_reference_bounds_of_pdf_and_image_underlays_match_swift` | `core/crates/omstr-underlay/tests/swift_goldens.rs` | 8 見本の下絵ごとの `native_bounds` と `reference_bounds` を 1e-9 mm で比べる |
| `image_resolution_is_read_as_image_io_reads_it` | 同上 | `dpi.json` の 12 のファイルの解像度が ImageIO の値と一致する |
| `the_pdf_page_box_is_the_media_box_and_rotation_core_graphics_reports` | 同上 | `pages.pdf` の頁ごとの MediaBox と回転、頁の数 |
| `underlays_are_layered_in_the_order_swift_drew_them` | 同上 | 見本ごとの紫の重ね方と重ねる順 |
| `removing_the_jpeg_orientation_changes_only_the_orientation_value` | 同上 | 向き 6 を 1 に書き換え、ほかのバイトを変えない |
| `every_written_sample_is_read` | 同上 | 見本の JSON の数が 8 |
| `pages_in_a_compressed_object_stream_inherit_the_box_and_rotation_from_the_page_tree` ほか 3 | `core/crates/omstr-underlay/tests/pdf_structures.rs` | 圧縮したオブジェクトストリーム・相互参照ストリーム・増分の更新・壊れた相互参照・頁が無いとき |
| `the_kind_follows_the_extension_whatever_its_case` | `core/crates/omstr-underlay/tests/files_and_order.rs` | 拡張子から種類を決める |
| `the_stored_path_climbs_out_of_the_project_folder_and_is_absolute_when_only_the_root_is_shared` | 同上 | 相対パスの作り方 |
| `an_extent_within_a_hundredth_of_a_millimetre_is_the_same_and_no_stored_extent_always_is` | 同上 | sameExtent の 0.01 mm |
| `a_changed_file_is_read_again_only_when_its_hash_differs` | 同上 | 見張りで読み直す条件 |
| `inserting_purple_puts_the_ocad_underlays_above_the_others_and_splits_at_the_first_inserting_ocad` | 同上 | 差し込みのときの重ねる順と分け目 |
| `the_underlay_being_registered_is_left_out_of_the_layers` | 同上 | 位置合わせ中の下絵を重ねる順から除く |
| `an_adjusted_scene_changes_every_layer_colour_and_nothing_else` | `core/crates/omstr-symbolize/tests/display_adjustment.rs` | `MapScene::adjusted` が色だけを変える |
| `画素の上限を超える下絵は縦横の比を保って上限の中に縮め、上限までの下絵は縮めない` | `web/tests/underlay-check.spec.ts` | PDF と画像を小さな上限で開くと縮み、上限ちょうどなら縮まない |
| `縦通しで画素の上限を超える PDF を開くと、上限の中に縮めたことを画素の数と一緒に出す` | `web/tests/underlay-open.spec.ts` | A1 の PDF を既定の上限 16M 画素で開いたときの画面の文言と画素の数 |
| `縦通しで PDF・PNG・JPEG・TIFF でないファイルを下絵に選ぶと、開けない理由を出す` | 同上 | 種類を Rust の `kind_of` で決め、下絵にならないファイルを断る |

## 書き写した（Rust と Playwright のテスト名）

| Swift のファイル | Swift のメソッド | 書き写したテスト | ファイル | 書き写し方 |
|---|---|---|---|---|
| ExportTests（DisplayAdjustmentTests） | testGrayscaleKeepsLuminanceInEveryChannel | `grayscale_keeps_luminance_in_every_channel` | `core/crates/omstr-symbolize/tests/display_adjustment.rs` | そのまま |
| ExportTests（DisplayAdjustmentTests） | testDimmingBlendsTowardsWhite | `dimming_blends_towards_white` | `core/crates/omstr-symbolize/tests/display_adjustment.rs` | そのまま |
| ExportTests（CourseMapComposerTests） | testRasterUnderlaysAlwaysTakePurpleByMultiply | `raster_underlays_always_take_the_purple_by_multiplying` | `core/crates/omstr-underlay/tests/files_and_order.rs` | 100 dpi の画像の幅 100 mm と、画像の下絵だけなら掛け合わせになること。画像はファイルを作らず、画素の数と欄の値で範囲を計算する |
| ExportTests（CourseMapComposerTests） | testDimmedRasterUnderlayIsLighter | `下絵を描く: Swift の正解の見本 jpeg-gray-dim と W1 の三つの判定で合い、負の対照は落ちる`（`pdf-gray-dim`・`ocad-multiply` も同じ形の名前） | `web/tests/underlay-check.spec.ts` | 黒の画像を薄く 50 で描くと 127.5 になる所を、薄くを付けた見本（`jpeg-gray-dim`・`pdf-gray-dim`・`ocad-multiply`）の比べと、「表示の調整を付けない」負の対照が落ちることで確かめる |
| OmstrAppTests（UnderlayUITests） | testAdjustsDisplayAndDetectsChangedFiles | `loading_decides_the_status_from_the_stored_extent_and_hash`・`an_image_placed_without_a_resolution_is_three_hundred_dpi_and_a_wider_file_changes_the_extent` | `core/crates/omstr-underlay/tests/files_and_order.rs` | hash が変わっても範囲が同じなら読めたまま、幅 1400 画素にすると範囲が変わった状態になり、幅が 1400/(300/25.4) mm になる所。表示の調整を記録して取り消す所は W4a へ保留（保留の表） |
| OmstrAppTests（UnderlayUITests） | testStoresTheContentHashInTheSameFormAsAConvertedProject | `下絵の内容の hash は sha256: と小文字の 16 進で、変換した計画と同じ形になる` | `web/tests/underlay-open.spec.ts` | Web Crypto で求めた hash を、Node で求めた SHA-256 と比べる |
| OmstrAppTests（UnderlayUITests） | testRefreshesTheStoredExtentWhenOnlyTheCalculationChanged | `loading_decides_the_status_from_the_stored_extent_and_hash` | `core/crates/omstr-underlay/tests/files_and_order.rs` | 記録の範囲だけがずれていて hash が同じなら、読めたままで記録の範囲を新しい値に直す |

## 保留（理由と引き取る段）

| Swift のファイル | Swift のメソッド | 引き取る段 | 理由 |
|---|---|---|---|
| ExportTests（CourseMapComposerTests） | testMultipliedPurpleVanishesOnBlackAndShowsOnWhite | W5a | コースの紫を下絵に掛け合わせる確かめで、コースの描画が要る |
| OmstrAppTests（UnderlayUITests） | testAdjustsDisplayAndDetectsChangedFiles のうち、表示の調整を記録して取り消す所 | W4a | 表示の調整を計画に記録し、取り消しで戻すのは画面のモデルの仕事で、下絵の追加と一緒に W4a が作る。調整の式は `dimming_blends_towards_white` などで先に確かめた |
| OmstrAppTests（UnderlayUITests） | testPlacesOCADUnderlayWithPurpleEstimateAndMultiplyChoice | W4a | このテストが確かめるのは、OCAD の下絵を読んだときの組み立て（基準の下絵にする、地図の縮尺を計画に写す、紫の見積もりの分け目を計画に書く、地物と色の表を持つ）と、コースを足したときの層の名前。組み立て（Swift の `UnderlayFiles.load`）はこの段で移していないので、合成の `synthetic-without-text.ocd` を使っても書き写す先が無い。部品は既にテストがある（紫の見積もりは `omstr-symbolize/tests/purple_insertion.rs`、縮尺は `omstr-ocad/tests/ocad_scale_parameters.rs`）。重ねる順の規則は `inserting_purple_puts_the_ocad_underlays_above_the_others_and_splits_at_the_first_inserting_ocad` で先に確かめた |
| OmstrAppTests（UnderlayUITests） | testFilePresenterNoticesWritesThroughFileCoordination | W4a | ファイルの変化の見張りは画面の側の仕事。読み直す条件だけを `a_changed_file_is_read_again_only_when_its_hash_differs` で先に確かめた |

## W4a の Playwright で置き換え

| Swift のファイル | Swift のメソッド | 理由 |
|---|---|---|
| OmstrAppTests（UnderlayUITests） | testPlacesImageAndPDFUnderlaysAndRegistersThemWithTwoClickedPairs | 2 点ずつ押して位置を合わせる操作の確かめ。画面の操作として W4a で書く。置いた直後の範囲（DPI の読み方と 300 dpi の既定）は `native_and_reference_bounds_of_pdf_and_image_underlays_match_swift` と `image_resolution_is_read_as_image_io_reads_it` で確かめた |

## 不要（理由）

無し。
