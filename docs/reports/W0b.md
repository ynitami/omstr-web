# W0b パスの部品の報告

## 引き継ぎ

終わった。完了条件 1〜8 はすべて満たした。正解との比較では、41 場面のうち対称差の 5 場面が許容を超えたので `#[ignore]` で外し、「未検証の一覧」に並べた。5 場面とも Swift 版の結果の側に、動いていない円弧に沿った細い切れ端が残っていることが原因で、比べた二つの部品（i_overlay と clipper2-rust）がどちらも同じ値を出す。Swift の自分用の複製 `tmp/swift/c066669-W0b` の削除は権限で止められたので残っている（コミットには入らない）。

## 完了条件ごとの結果と根拠

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1. テストが通る・名前が出る・ignore が swift_golden.rs の外に無い | 満たす | 下の「条件 1」 |
| 2. 正解との比較が通り、数が README と同じ | 満たす | 下の「条件 2」 |
| 3. wasm32 のビルドと wasm-bindgen の依存 | 満たす | 下の「条件 3」 |
| 4. `docs/test-port/W0b.md` | 満たす | 36 メソッドすべて「書き写した」。保留と不要は無い。ほかのターゲットの表もある |
| 5. `scripts/test.sh` が通り、作業ツリーが汚れない | 満たす | 下の「条件 5」 |
| 6. 選定と告知 | 満たす | 下の「条件 6」と「選定」 |
| 7. 報告の節と順 | 満たす | この文書 |
| 8. 未コミットの変更が無い（tmp/ を除く） | 満たす | 最後のコミットのあとの `git status --short` が空 |

### 条件 1

```bash
cargo test --manifest-path core/Cargo.toml -p omstr-path
```

116 件のうち 111 件が通り、5 件が ignore（どれも `swift_golden.rs` の対称差の場面）。`docs/test-port/W0b.md` の 36 件の Rust のテスト名は、すべて `-- --list` に出る。

```bash
grep -rn '#\[ignore' core/crates/omstr-path --include='*.rs' | grep -v 'tests/swift_golden.rs'
```

出力は空。

### 条件 2

```bash
cargo test --manifest-path core/Cargo.toml -p omstr-path --test swift_golden
cargo test --manifest-path core/Cargo.toml -p omstr-path --test swift_golden -- --list --include-ignored | grep -c ': test$'
```

1 つ目は 36 件が通り 5 件が ignore で、0 で終わる。2 つ目は 41 で、`fixtures/geometry/README.md` の `jq '.scenes | length' fixtures/geometry/scenes.json` の 41 と同じ。ignore の 5 件は「未検証の一覧」の 5 件と同じ。

### 条件 3

```bash
cargo build --manifest-path core/Cargo.toml -p omstr-path --target wasm32-unknown-unknown --locked
cargo tree --manifest-path core/Cargo.toml --workspace --target all -e normal -i wasm-bindgen --prefix none | grep -oE '^omstr-[a-z]+' | sort -u
```

1 つ目は通る。2 つ目の出力は `omstr-wasm` だけ。

### 条件 5

```bash
OMSTR_TEST_OUT="$PWD/tmp/W0b" scripts/test.sh
```

最後のコミットのあとに流して 0 で終わった。出力は `tmp/W0b/` に出る。流したあとの `git status --short` は空だった。

### 条件 6

```bash
cargo tree --manifest-path core/Cargo.toml -p omstr-path -e normal,no-proc-macro --target wasm32-unknown-unknown --prefix none | grep -v '^omstr-' | grep -v '(\*)' | sort -u | while read n v; do grep -q "^| \`$n\` | ${v#v} |" THIRD_PARTY_NOTICES.md || echo "$n $v"; done
```

出力は空。`omstr-path` の wasm32 での依存は `clipper2-rust` 1.3.0 と `num-traits` 0.2.19 の二つで、どちらも `THIRD_PARTY_NOTICES.md` の新しい節「Rust crates used by omstr-path」に行がある。`cargo tree -e normal,features --target wasm32-unknown-unknown` に `rayon` と `getrandom` は出ない。

使う機能は次の通り。

| crate | 機能 |
|---|---|
| `clipper2-rust` 1.3.0 | 既定の機能を切る（`default-features = false`）。既定の機能はもともと空で、`geo` と `using_z` は使わない |
| `num-traits` 0.2.19 | `clipper2-rust` が入れる `default`（`std`） |

## 選定

選んだのは `clipper2-rust` 1.3.0（ライセンス BSL-1.0）。Clipper2 の C++ 版を Rust だけで書き直した crate で、`core/Cargo.toml` の `[workspace.dependencies]` で `=1.3.0` に固定した。

まず wasm32 のビルドと文書で絞り、残った i_overlay と clipper2-rust の二つを、同じ薄い適合の層（`src/engine.rs` だけを差し替える）で正解と比べた。

| 観点 | i_overlay 9.2.1 | clipper2-rust 1.3.0（選んだ） | clipper2 0.6.1 | geo 0.34.0 |
|---|---|---|---|---|
| ライセンス | MIT OR Apache-2.0 | BSL-1.0 | MIT OR Apache-2.0 | MIT OR Apache-2.0 |
| wasm32 のビルド | 通る | 通る | 通らない（C++ の `cstdint` が見つからない） | 形は比べず |
| 開いた線を面で切る | できる | できる | ― | ― |
| 丸い端・切りっぱなしの端 | できる | できる | ― | ― |
| 正解との形（41 場面） | 36 通る・対称差の 5 超える | 36 通る・同じ 5 超える（差の値もほぼ同じ） | ― | ― |
| even-odd | できる | できる | ― | ― |
| 対称差 | できる | できる | ― | ― |
| 線の内側だけ残す | できる | できる | ― | ― |
| 成分の分離 | できる（結果が成分ごと） | できる（PolyTree から組む） | ― | ― |
| 端（butt・round・square） | できる | できる | ― | ― |
| 角（round・miter・bevel）と miter の上限 | できる | できる。上限を超えた角は四角く切る（CoreGraphics は bevel） | ― | ― |
| 丸い端と角の細かさ | 1.8° より細かくしない。半径 5mm で弦のずれ 0.00062、40mm で 0.0025（許容 0.0002 を超える） | 渡した許容（0.0002）をどの半径でも守る | ― | ― |
| 変わらない輪郭が同じ点列で出る | 格子を固定すれば出る（呼び出しごとの外接矩形で格子を決めると出ない） | 出る（格子は小数 6 桁で固定） | ― | ― |
| 依存の数（wasm32） | 5 crate（i_float・i_key_sort・i_shape・i_tree・libm） | 1 crate（num-traits） | ― | ― |
| 速さ（全場面の比較、1 スレッド） | 0.78 秒 | 0.75 秒 | ― | ― |
| 形を比べなかった理由 | ― | ― | wasm32 で通らない | 面の演算と輪郭化は i_overlay を包むだけで、結果は i_overlay と同じ。既定の機能が rayon を入れる |

決め手は丸い端と角の細かさ。形の比較と速さで差が無く、i_overlay は太い線の丸い端が、呼び出し側が渡す平らにする細かさを守れない。clipper2-rust は渡した値を円弧の許容としてそのまま使う。

自前で補った機能は次の通り。どれも面の演算の中核ではなく、その上に載せる層。

| 機能 | 補い方 |
|---|---|
| miter の上限を超える角 | Clipper2 は四角く切るが、CoreGraphics は bevel にする。違う形を黙って返さないよう、上限を超える角があれば `StrokeError::MiterLimitExceeded` を返す。上限が 1 以下なら全部の角を bevel にする |
| 成分の分離 | `boolean_op_tree_d` の木から、外側の輪郭とその穴を一組ずつ取り出す |
| 点の内外・面積の有無・外接矩形 | 平らにした輪郭から自前で求める |
| 塗りの差の範囲・輪の面積・相似変換・SegmentedPath・CircleArcs | Swift 版を書き写した。部品は使わない |

## 公開の型と関数（対応の表）と平らにする細かさ

曲線を平らにする細かさは、弦と曲線のずれの最大を mm で決める。名前付きの既定値は `DEFAULT_TOLERANCE = 0.0002` で、テストと正解との比較はこの値を使う。面の演算は `Fill`（塗りの規則と細かさ）を、輪郭化は `StrokeStyle::tolerance` を引数で受けるので、W1 の描画は粗い値を渡せる。半径 1 の円で面積の相対誤差は約 4s/(3r) = 0.027% で、0.1% の許容に収まる。`SegmentedPath` の弧長の表の刻み `ARC_LENGTH_STEP` と `flattened` の刻みは Swift 版のまま 0.05、`nearest` の刻み `NEAREST_STEP` は 0.02。

Swift 版の `CGPath` の演算（CoreGraphics の `union`・`subtracting` など）は、Rust では `Path` のメソッドにした。

| Swift 版 | Rust | 確かめるテスト |
|---|---|---|
| `CGPath`（要素の列） | `Path`・`PathElement` | `paths_transform_and_report_their_current_point` |
| `CGMutablePath.move/addLine/addQuadCurve/addCurve/closeSubpath` | `Path::move_to`・`line_to`・`quad_to`・`cubic_to`・`close` | `flattening_follows_the_tolerance` |
| `addRect`・`addEllipse`・`addArc`（CoreGraphics と同じ始点と向き） | `Path::add_rect`・`add_ellipse`・`add_arc` | `every_primitive_matches_the_core_graphics_element_sequence` |
| `addLines`・`addPath` | `Path::add_lines`・`add_path` | `line_subtracting_keeps_the_pieces_outside_the_area` |
| `currentPoint`・`copy(using:)` | `Path::current_point`・`transformed` | `paths_transform_and_report_their_current_point` |
| `boundingBoxOfPath` | `Path::bounding_box` | `bounding_box_follows_curve_extrema` |
| （平らにする処理） | `Path::flatten`・`Polyline`・`DEFAULT_TOLERANCE` | `flattening_follows_the_tolerance` |
| `normalized(using:)` | `Path::normalized` | `the_fill_rule_decides_whether_a_nested_square_is_a_hole` |
| `union`・`subtracting` | `Path::union`・`subtracting` | `union_and_difference_of_two_squares` |
| `intersection` | `Path::intersection` | `intersection_of_two_squares_is_their_overlap` |
| `symmetricDifference` | `Path::symmetric_difference` | `symmetric_difference_of_two_squares_leaves_two_pieces` |
| `lineSubtracting` | `Path::line_subtracting` | `line_subtracting_keeps_the_pieces_outside_the_area` |
| `lineIntersection` | `Path::line_intersection` | `line_clipping_includes_the_closing_edge_of_a_closed_subpath` |
| `componentsSeparated` | `Path::components_separated` | `components_keep_each_hole_with_its_outline` |
| `contains(_:using:)` | `Path::contains` | `the_fill_rule_decides_whether_a_nested_square_is_a_hole` |
| （面積の有無） | `Path::has_area` | `has_area_is_false_for_lines_and_empty_paths` |
| `CGPathFillRule` | `FillRule`・`Fill` | `components_keep_each_hole_with_its_outline` |
| `copy(strokingWithWidth:lineCap:lineJoin:miterLimit:)` | `Path::stroked`・`StrokeStyle`・`LineCap`・`LineJoin`・`StrokeError` | `joins_fill_the_outer_corner_differently` |
| （miter の上限） | `StrokeStyle::miter_limit` | `a_corner_beyond_the_miter_limit_is_an_error` |
| `Region.circle` | `region::circle` | `pairwise_union_agrees_with_single_normalisation` |
| `Region.rectangle` | `region::rectangle` | `an_unchanged_hole_keeps_its_point_list_after_another_hole_moves` |
| `Region.polyline` | `region::polyline` | `acute_dogleg_leaves_no_sliver` |
| `Region.corridor` | `region::corridor` | `curved_leg_keeps_its_width_along_the_bezier` |
| `Region.band` | `region::band` | `band_is_a_rectangle_along_the_segment` |
| `Region.union` | `region::union` | `pairwise_union_agrees_with_single_normalisation` |
| `Region.unionPairwise` | `region::union_pairwise` | `pairwise_union_agrees_with_single_normalisation` |
| `Region.subtract` | `region::subtract` | `an_unchanged_hole_keeps_its_point_list_after_another_hole_moves` |
| `Region.window` | `region::window` | `coincident_circles_count_once` |
| `Region.visibleArea` | `region::visible_area` | `legs_through_the_same_point_form_one_cross` |
| `Region.mask` | `region::mask` | `mask_has_one_hole_per_separate_window` |
| `fillDifferenceBounds` | `Path::fill_difference_bounds` | `moving_one_hole_bounds_only_that_hole_before_and_after` |
| （テストの補助の輪） | `Path::loops`・`Loop` | `the_area_of_curved_and_straight_loops_matches_their_shapes` |
| `droppingClosedLoops(enclosingLessThan:)` | `Path::dropping_closed_loops` | `only_closed_loops_smaller_than_the_limit_are_dropped` |
| `PointCorrespondence` | `registration::PointCorrespondence` | `two_points_recover_rotation_scale_and_shift` |
| `RegistrationFit`（`rootMeanSquare`・`scale`・`rotationDegrees`） | `registration::RegistrationFit`（`root_mean_square`・`scale`・`rotation_degrees`） | `more_points_average_the_error_and_report_residuals` |
| `Registration.similarity` | `registration::similarity` | `one_point_or_coincident_points_are_not_enough` |
| `Registration.minimumPoints` | `registration::MINIMUM_POINTS` | `named_steps_and_tolerance_keep_the_swift_values` |
| `CGAffineTransform`（適用・`concatenating`・`inverted`） | `AffineTransform`（`apply`・`concatenating`・`inverted`） | `transforms_apply_concatenate_and_invert` |
| `CGAffineTransform.scaledBy/rotated/translatedBy` | `AffineTransform::scaled_by`・`rotated_by`・`translated_by` | `prepended_transforms_act_first_like_core_graphics` |
| `CGPoint`・`distance(to:)`・`lerp` | `Point`・`distance`・`lerp` | `flattening_follows_the_tolerance` |
| `CGRect`（`union`・`insetBy`・`contains`） | `Rect`・`bounds_of` | `rects_union_contain_and_inset` |
| `PathSegment`・`end` | `PathSegment`・`end` | `flattened_samples_use_the_requested_step` |
| `CubicBezier`（`point`・`split`・`portion`） | `CubicBezier`（`point`・`split`・`portion`） | `bezier_split_and_portion_stay_on_the_curve` |
| `SegmentedPath.init`・`straight`・`polyline` | `SegmentedPath::new`・`straight`・`polyline` | `straight_length_is_the_distance_between_ends` |
| `SegmentedPath.init?(cgPath:)`・`cgPath` | `SegmentedPath::from_path`・`to_path` | `path_round_trip` |
| `length` | `SegmentedPath::length` | `bezier_length_matches_the_arc_it_approximates` |
| `distance(toBend:)`・`isStraight` | `SegmentedPath::distance_to_bend`・`is_straight` | `nearest_projects_onto_the_leg` |
| `point(atDistance:)` | `SegmentedPath::point_at_distance` | `trimming_keeps_the_requested_arc_length_on_a_curve` |
| `flattened(maxStep:)` | `SegmentedPath::flattened`・`ARC_LENGTH_STEP` | `flattened_samples_use_the_requested_step` |
| `trimmed(from:to:)` | `SegmentedPath::trimmed` | `trimming_keeps_the_requested_arc_length_on_a_curve` |
| `removing(_:)` | `SegmentedPath::removing` | `removing_gaps_splits_the_leg` |
| `distanceLeaving(circleAt:radius:)` | `SegmentedPath::distance_leaving_circle` | `leaving_a_circle_along_a_curve` |
| `distanceEntering(circleAt:radius:)` | `SegmentedPath::distance_entering_circle` | `leaving_and_entering_circles_at_the_ends_of_a_straight_leg` |
| `insideRanges(circleAt:radius:)` | `SegmentedPath::inside_ranges_of_circle` | `inside_ranges_give_the_chord_through_a_circle` |
| `nearest(to:)` | `SegmentedPath::nearest`・`Nearest`・`NEAREST_STEP` | `nearest_projects_onto_the_leg` |
| `intersections(with:)` | `SegmentedPath::intersections` | `intersections_between_crossing_legs` |
| `tangentAngle(atDistance:)` | `SegmentedPath::tangent_angle_at_distance` | `tangent_angle_follows_the_leg` |
| `CircleArcs.overlapGap` | `circle_arcs::overlap_gap` | `overlapping_circles_cut_each_other_symmetrically` |
| `CircleArcs.visibleArcs` | `circle_arcs::visible_arcs` | `visible_arcs_wrap_around_zero` |
| `CircleArcs.path` | `circle_arcs::path` | `every_primitive_matches_the_core_graphics_element_sequence` |
| （CoreGraphics の円弧の取っ手の長さ） | `QUARTER_ARC_HANDLE` | `named_steps_and_tolerance_keep_the_swift_values` |

## 正解の作り方

自分用の複製の `git -C tmp/swift/c066669-W0b rev-parse HEAD` は `c06666992efba8a220a3dd9fd99d70e928282ac4`。複製に足したファイルは `Tests/GeometryTests/GoldenGeometryTests.swift`（omstr-web の `goldens/swift/GeometryTests/GoldenGeometryTests.swift` の写し）の一つだけ。

流したコマンドは次の通り。ビルドは裏で流し、ログは `tmp/W0b/swift-build.log`・`tmp/W0b/swift-build-golden.log`・`tmp/W0b/swift-golden.log` にある。最初のビルドから書き出しまでは約 16 分で、30 分の打ち切りに収まった。

```bash
git clone -q tmp/swift/c066669 tmp/swift/c066669-W0b
git -C tmp/swift/c066669-W0b checkout -q --detach c066669
(cd tmp/swift/c066669-W0b && timeout 1800 swift build --build-tests -j 5 > ../../W0b/swift-build.log 2>&1)
cp goldens/swift/GeometryTests/GoldenGeometryTests.swift tmp/swift/c066669-W0b/Tests/GeometryTests/
(cd tmp/swift/c066669-W0b && timeout 1500 swift build --build-tests -j 5 > ../../W0b/swift-build-golden.log 2>&1)
ROOT=$PWD; (cd tmp/swift/c066669-W0b && OMSTR_GOLDEN_OUT="$ROOT/fixtures/geometry" timeout 900 swift test --skip-build --filter GeometryTests.Golden > ../../W0b/swift-golden.log 2>&1)
```

正解のファイルは `fixtures/geometry/scenes.json`（41 場面）と `fixtures/geometry/primitives.json`（15 件）。形式は `fixtures/geometry/README.md` に書いた。要点は次の通り。

| ファイル | 中身 |
|---|---|
| `scenes.json` | 場面ごとに `name`、組み立て直せる入力 `input`（演算の名前 `op` と引数。パスは CoreGraphics の要素の列）、結果 `result`（平らにした輪郭・面積・成分の数・穴の数）。輪郭は細かさ 0.0002 で平らにし、座標は小数 7 桁に丸める |
| `primitives.json` | 円・矩形・`CircleArcs.path`・`addArc` の、平らにする前の要素の列（丸めない） |

場面ごとの差は次の通り。面積の差は両側の点列を同じ関数で測った差の絶対値、成分と穴は「Rust/Swift」。

| 場面 | Swift の面積 | 面積の差 | 相対 | ハウスドルフ距離 | 成分・穴 | 判定 |
|---|---|---|---|---|---|---|
| region_tangent_circles_keep_both_discs | 6.283478 | 3.09e-7 | 0.0000% | 5.98e-7 | 2/2 0/0 | 通る |
| region_ring_of_tangent_circles_leaves_the_middle_uncovered | 12.566955 | 6.19e-7 | 0.0000% | 5.98e-7 | 4/4 0/0 | 通る |
| region_ring_of_slightly_overlapping_circles_encloses_one_hole | 12.546151 | 5.92e-3 | 0.0472% | 6.81e-3 | 1/1 1/1 | 通る |
| region_nearly_overlapping_circles_merge_into_one | 3.141939 | 2.22e-7 | 0.0000% | 6.12e-7 | 1/1 0/0 | 通る |
| region_coincident_circles_count_once | 3.141739 | 1.55e-7 | 0.0000% | 5.98e-7 | 1/1 0/0 | 通る |
| region_nearly_tangent_circles_stay_separate | 6.283478 | 2.77e-7 | 0.0000% | 6.09e-7 | 2/2 0/0 | 通る |
| region_self_intersecting_leg_encloses_the_loop | 39.624203 | 4.82e-4 | 0.0012% | 3.34e-4 | 1/1 1/1 | 通る |
| region_crossing_zigzag_leg_encloses_the_triangle | 37.453120 | 2.28e-3 | 0.0061% | 1.76e-3 | 1/1 1/1 | 通る |
| region_dogleg_returning_on_itself_is_one_capsule | 10.792485 | 7.50e-3 | 0.0695% | 9.34e-3 | 1/1 0/0 | 通る |
| region_acute_dogleg_leaves_no_sliver | 12.990320 | 6.80e-3 | 0.0524% | 8.61e-3 | 1/1 0/0 | 通る |
| region_curved_leg_keeps_its_width_along_the_bezier | 16.497237 | 2.29e-3 | 0.0139% | 3.35e-4 | 1/1 0/0 | 通る |
| region_legs_through_the_same_point_form_one_cross | 40.570517 | 5.53e-4 | 0.0014% | 3.34e-4 | 1/1 0/0 | 通る |
| region_legs_through_a_control_circle_union_with_the_window | 50.385247 | 1.35e-2 | 0.0267% | 3.55e-3 | 1/1 0/0 | 通る |
| region_mask_has_one_hole_per_separate_window | 9943.439991 | 4.65e-7 | 0.0000% | 6.00e-7 | 1/1 2/2 | 通る |
| region_mask_keeps_the_island_inside_a_looped_leg | 2460.375797 | 4.82e-4 | 0.0000% | 3.34e-4 | 2/2 1/1 | 通る |
| region_pairwise_union_agrees_with_single_normalisation_single | 461.322850 | 2.22e-1 | 0.0481% | 6.44e-3 | 1/1 16/16 | 通る |
| region_pairwise_union_agrees_with_single_normalisation_pairwise | 461.321856 | 2.23e-1 | 0.0483% | 6.44e-3 | 1/1 16/16 | 通る |
| fill_difference_the_same_path_has_no_difference | 9685.760194 | 5.55e-8 | 0.0000% | 6.01e-7 | 1/1 1/1 | 通る |
| fill_difference_moving_one_hole_before | 9484.647912 | 3.08e-6 | 0.0000% | 6.07e-7 | 1/1 2/2 | 通る |
| fill_difference_moving_one_hole_after | 9484.647912 | 3.08e-6 | 0.0000% | 6.07e-7 | 1/1 2/2 | 通る |
| fill_difference_random_move_0_before | 8504.169710 | 2.15e-1 | 0.0025% | 2.70e-2 | 1/1 3/3 | 通る |
| fill_difference_random_move_0_after | 8482.543052 | 1.91e-1 | 0.0023% | 2.70e-2 | 1/1 3/3 | 通る |
| fill_difference_random_move_0_symmetric_difference | 21.671157 | 6.79e-2 | 0.3135% | 4.18e0 | 1/2 0/0 | 超える（ignore） |
| fill_difference_random_move_1_before | 8903.536593 | 1.09e-1 | 0.0012% | 1.52e-2 | 1/1 3/3 | 通る |
| fill_difference_random_move_1_after | 8931.416853 | 9.40e-2 | 0.0011% | 1.52e-2 | 1/1 3/3 | 通る |
| fill_difference_random_move_1_symmetric_difference | 94.392800 | 4.70e-2 | 0.0498% | 8.30e0 | 2/4 0/0 | 超える（ignore） |
| fill_difference_random_move_2_before | 8638.848905 | 1.07e-2 | 0.0001% | 7.15e-3 | 1/1 5/5 | 通る |
| fill_difference_random_move_2_after | 8638.848905 | 1.07e-2 | 0.0001% | 7.15e-3 | 1/1 5/5 | 通る |
| fill_difference_random_move_2_symmetric_difference | 246.429909 | 9.63e-2 | 0.0391% | 1.39e1 | 2/3 0/1 | 超える（ignore） |
| fill_difference_random_move_3_before | 8699.890937 | 8.29e-3 | 0.0001% | 3.99e-2 | 1/1 5/5 | 通る |
| fill_difference_random_move_3_after | 8699.890937 | 8.29e-3 | 0.0001% | 3.99e-2 | 1/1 5/5 | 通る |
| fill_difference_random_move_3_symmetric_difference | 207.640132 | 3.68e-2 | 0.0177% | 1.64e1 | 2/5 0/1 | 超える（ignore） |
| fill_difference_random_move_4_before | 8510.386947 | 8.50e-2 | 0.0010% | 1.53e-2 | 1/1 4/4 | 通る |
| fill_difference_random_move_4_after | 8513.080137 | 7.73e-2 | 0.0009% | 1.77e-2 | 1/1 4/4 | 通る |
| fill_difference_random_move_4_symmetric_difference | 16.231895 | 3.43e-2 | 0.2116% | 3.71e0 | 2/2 0/0 | 超える（ignore） |
| extra_line_subtracting_circle_outline_by_circle | ―（線） | ― | ― | 2.21e-3 | ― | 通る |
| extra_line_subtracting_window_outline_by_circle | ―（線） | ― | ― | 2.83e-3 | ― | 通る |
| extra_intersection_of_two_circles_is_a_lens | 4.910719 | 3.80e-3 | 0.0773% | 1.99e-3 | 1/1 0/0 | 通る |
| extra_intersection_of_corridor_and_rectangle | 16.946315 | 6.86e-5 | 0.0004% | 3.25e-4 | 1/1 0/0 | 通る |
| extra_band_along_the_x_axis | 10.000000 | 0.00e0 | 0.0000% | 2.66e-15 | 1/1 0/0 | 通る |
| extra_band_on_a_slant | 10.000000 | 3.81e-6 | 0.0000% | 4.26e-7 | 1/1 0/0 | 通る |

超えた 5 場面は、どれも二つのマスクの対称差。真の円で面積を細かく数え直すと（`tmp/W0b/probe-examples/probe_xor.rs`、刻み 0.004）、5 場面とも Rust の面積のほうが真の値に近い。

| 場面 | 数え直した面積 | Rust | Swift |
|---|---|---|---|
| random_move_0 | 21.6136 | 21.6032 | 21.6712 |
| random_move_1 | 94.3401 | 94.3457 | 94.3928 |
| random_move_2 | 246.4791 | 246.5262 | 246.4299 |
| random_move_3 | 207.6611 | 207.6769 | 207.6401 |
| random_move_4 | 16.1999 | 16.1976 | 16.2319 |

Swift 版の結果は、動いていない円弧に沿って幅の無い切れ端を残すので、成分の数が増え、ハウスドルフ距離が切れ端の長さの分だけ大きくなる。

## 推奨案で決めたことと採らなかった案

| 論点 | 決めたこと | 採らなかった案と理由 |
|---|---|---|
| 部品 | clipper2-rust 1.3.0 | i_overlay 9.2.1。形と速さは同じだが、太い線の丸い端が渡した細かさを守れない。i_overlay で面の演算をして丸い端と角を自前の円で足す案は、二つの部品を混ぜることになり、曲線を平らにした頂点ごとに円が要る |
| 格子 | 小数 6 桁の固定の格子（1e-6 mm）。クレートの外からは見えない | 呼び出しごとの外接矩形で格子を決める案。局所の変更で変わらない輪郭の点列が変わり、対称差に細い切れ端が出る（i_overlay で確かめた） |
| miter の上限を超えた角 | エラーを返す | Clipper2 の四角い切り方をそのまま返す案。CoreGraphics の bevel と形が違うのに、呼び出し側が気付けない |
| 平らにする既定の細かさ | 0.0002（Swift の `RegionMeasure` と同じ） | 推奨の上限の 0.0005。正解と同じ値にすると、場面の差に平らにする差が混ざらない |
| 正解の JSON の読み込み | テストの補助に小さな読み込みを書く | serde_json。テストにしか使わない依存で `Cargo.lock` が増える |
| 面積を数える処理（テスト） | 走査線で数える（40 px/単位） | CoreGraphics の塗り。Rust には無い。許容の 1% はそのまま |
| 乱数（テスト） | 種を固定した SplitMix64 | rand。テストにしか使わない依存が増え、`getrandom` が木に入るおそれがある |
| 保留してよいメソッド | 書き写して通した | 保留。clipper2-rust の固定の格子で通るので、保留にする理由が無い |
| 告知 | `omstr-path` の依存を別の節に置き、`num-traits` の全文も繰り返す | 既存の WebAssembly の節に足す案。まだモジュールに入らず、`scripts/third-party-list.mjs` の照合とずれる |

## 計画への追記

- W0b の表の「Swift 版のファイル」を「Geometry（SegmentedPath・Region・FillDifference・LoopArea・Registration）」に直す。実在する Geometry のファイルは五つで、テストも五つのファイルに分かれている
- 許容の値は変えていない。書き写したテストのうち RegionCorrectnessTests の 16 件は、CoreGraphics で塗った面積の代わりに走査線で数えた面積（40 px/単位）を同じ 1% の許容で比べる
- `primitives.json` との突き合わせは、計画どおり要素の種類・座標（1e-9 以内）・始点・終点・回る向きで一致した。ハウスドルフ距離に落とす逃げ道は使っていない
- Swift 版と違えた規則: 輪郭化で miter の上限を超える角は、CoreGraphics のように bevel にせずエラーにする（部品が bevel に対応しないため）

## 次の段へ

- W1（地図の描画）: 輪郭化で miter の上限を超える角は `StrokeError::MiterLimitExceeded` になる。OCAD の線記号で上限を超える角を bevel にしたいときは、W1 がその角だけ bevel の角で輪郭化し直すか、角を切った線を渡す。上限が 1 以下なら全部の角が bevel になる。描画で粗い細かさを渡すときは `StrokeStyle::tolerance` と `Fill::tolerance` で渡す
- W1・W2b: 面の演算と輪郭化の結果の点は 1e-6 mm の格子に乗る
- W2b（マスク）: `region::corridor` と `region::visible_area` は Swift 版と同じく winding で正規化する。`lineSubtracting` は `Path::line_subtracting` で、閉じた部分パスの閉じる辺も線として切られる。MaskCaseGenerator の場面を比べるときは、この段の `tests/support/`（輪郭の面積・ハウスドルフ距離・JSON の読み込み）が使える
- W5b（.ocd）: 輪の向きはこの段のテストで確かめていない。書き出しで向きが要るときは、入れ子の深さから決めるか、向きを確かめるテストを足す
- WC: 対称差は、変わらない輪郭が同じ点列で出るので、白の変わった範囲を `Path::symmetric_difference` で求めても細い切れ端は出ない（`an_unchanged_hole_keeps_its_point_list_after_another_hole_moves`）
- W0c（正解の仕組み）: 書き出しのテストは `goldens/swift/GeometryTests/GoldenGeometryTests.swift`。`OMSTR_GOLDEN_OUT` は omstr-web の根で展開した絶対パスで渡す。Swift のフルビルドはこの機械で約 15 分かかった
- 比べる観点のうち選んだ部品が満たさないものは、miter の上限を超えた角の bevel だけ（W1 が補う）

## 未検証の一覧

| 項目 | 理由 | 埋めるのに要るもの |
|---|---|---|
| `fill_difference_random_move_0_symmetric_difference` | 面積の差 6.79e-2（0.31%）、ハウスドルフ距離 4.18、成分 1/2。Swift 版の結果に切れ端が残る | Swift 版で対称差のあとに切れ端を落とした正解か、真の円で数えた面積との比較に替えること（W0c で決める） |
| `fill_difference_random_move_1_symmetric_difference` | ハウスドルフ距離 8.30、成分 2/4。同上 | 同上 |
| `fill_difference_random_move_2_symmetric_difference` | ハウスドルフ距離 13.85、成分 2/3、穴 0/1。同上 | 同上 |
| `fill_difference_random_move_3_symmetric_difference` | ハウスドルフ距離 16.42、成分 2/5、穴 0/1。同上 | 同上 |
| `fill_difference_random_move_4_symmetric_difference` | 面積の差 3.43e-2（0.21%）、ハウスドルフ距離 3.71。同上 | 同上 |
| 自分用の複製 `tmp/swift/c066669-W0b` の削除 | 削除のコマンドが権限で止められた | 持ち主が `rm -rf tmp/swift/c066669-W0b` を流す。`tmp/` の下なのでコミットには影響しない |
| clippy と rustfmt | このツールチェーン（1.100.0）に入っていない | `rustup component add clippy rustfmt` |

## コミットの件名と変更ファイルの一覧

### fcadc37 Port the Swift Geometry module to omstr-path on i_overlay

- `core/Cargo.toml`・`core/Cargo.lock`・`core/crates/omstr-path/Cargo.toml`
- `core/crates/omstr-path/src/`: `engine.rs`・`fill_difference.rs`・`geometry.rs`・`lib.rs`・`loops.rs`・`ops.rs`・`path.rs`・`region.rs`・`registration.rs`・`segmented.rs`・`stroke.rs`
- `core/crates/omstr-path/tests/`: `fill_difference.rs`・`loop_area.rs`・`measure.rs`・`operations.rs`・`primitives.rs`・`region_correctness.rs`・`registration.rs`・`segmented_helpers.rs`・`segmented_path.rs`・`stroke.rs`・`swift_golden.rs`・`types.rs`
- `core/crates/omstr-path/tests/support/`: `hausdorff.rs`・`json.rs`・`measure.rs`・`mod.rs`・`oracle.rs`・`rng.rs`・`scene.rs`
- `fixtures/geometry/scenes.json`・`fixtures/geometry/primitives.json`
- `goldens/swift/GeometryTests/GoldenGeometryTests.swift`

### 413c824 Switch omstr-path from i_overlay to clipper2-rust

- `core/Cargo.toml`・`core/Cargo.lock`・`core/crates/omstr-path/Cargo.toml`
- `core/crates/omstr-path/src/engine.rs`・`core/crates/omstr-path/src/stroke.rs`
- `core/crates/omstr-path/tests/stroke.rs`・`core/crates/omstr-path/tests/swift_golden.rs`

### 8405e99 List the crates omstr-path depends on in the third-party notices

- `THIRD_PARTY_NOTICES.md`

### b97c15a Describe the geometry goldens and the W0b test port

- `docs/test-port/W0b.md`
- `fixtures/geometry/README.md`

### （このコミット）Write the W0b report and check the remaining named constants

- `docs/reports/W0b.md`
- `core/crates/omstr-path/tests/types.rs`
