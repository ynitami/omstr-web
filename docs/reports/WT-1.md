# WT-1 報告（フォントと字形の中核）

## 引き継ぎ

終わった（区切り 3 まで）。

## 持ち込み

| 項目 | 値 |
|---|---|
| 追いついた Swift 版のコミット | ddcd252 |
| 持ち込んだコミット | 無し |
| 持ち込まなかった物 | ux4 |
| 正解を作ったコミット | `fixtures/goldens-source.json` の `commit` = `ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`（`reverts`・`skipped` は空） |

## 完了条件

始めのコミットは `efd7243`（`tmp/WT-1/start-sha`）。その後に司令塔のコミット `def04c3`・`74302ea`（`.claude/skills/port-conductor/` だけ）が入ったので、`git diff "$START" HEAD` を使う確かめ（完了条件 7）には、その 6 ファイルが出る。この段のコミット（下の「コミット」）だけで見ると、許した範囲に収まる。

### 1. テストの名前

- 始めの 291 の名前は、`a_character_outside_the_table_has_no_width_and_no_ink` のほか全部ある。
- 決まった名前の 6 つのテストがある。
- ignore の増えは無い（`tmp/WT-1/ignored-diff.txt` は空）。
- 表に無い字のテスト `a_character_outside_the_table_has_no_width_and_no_ink` は、名前を `a_character_outside_the_table_takes_the_advance_and_ink_of_the_bundled_font` に変えた。`?` が Arimo の送り幅（1139/2048 em）と墨を持つことを確かめる。

### 2. 番号の字形の比べの許容

測り方（コードを書く前、区切り 1 でコミット）:

- 書体: Mac の `/System/Library/Fonts/Supplemental/Arial.ttf`（版 5.01）と `fonts/Arimo-Regular.ttf`。どちらも 2048 単位/em。値は digitHeight（1498 単位）あたり。
- 墨の箱の各辺: `hb-shape --show-extents --output-format=json` の `xb`・`yb`・`w`・`h`。原点（基準線と送り幅の始まり）で揃える。
- ハウスドルフと対称差: `hb-raster --font-size=upem -O ppm --logical --margin=300 --font-extents=1854,434,0` で 2048px/em に描き、縁の画素の灰色の濃さで覆いの割合を数える。対称差は Σ|覆いの差| ÷ Arial の面積。ハウスドルフは縁の画素どうしの距離。
- スクリプト: `tmp/WT-1/measure_numbers.py`。流すコマンドは `python3 -I tmp/WT-1/measure_numbers.py fonts/Arimo-Regular.ttf`。
- 余り: 箱とハウスドルフは 0.005（`NUMBER_MARGIN`）、対称差は割合で 0.005（`SYMMETRIC_MARGIN`）。

字ごとの予想と Rust の結果（予想 / Rust。どれも digitHeight あたり。対称差は Swift の字の面積に対する割合）:

| 字 | 左 | 下 | 右 | 上 | ハウスドルフ | 対称差 |
|---|---|---|---|---|---|---|
| `0` | 0.003338 / 0.003338 | 0.003338 / 0.003338 | 0.012016 / 0.012016 | 0.028037 / 0.028037 | 0.028541 / 0.028288 | 0.140936 / 0.140846 |
| `1` | 0.044726 / 0.044726 | 0.000000 / 0.000000 | 0.184246 / 0.184246 | 0.042056 / 0.042056 | 0.285047 / 0.285047 | 1.039387 / 1.039085 |
| `2` | 0.028705 / 0.027477 | 0.000000 / 0.000000 | 0.003338 / 0.003338 | 0.028037 / 0.028037 | 0.028109 / 0.028048 | 0.198160 / 0.197994 |
| `3` | 0.005340 / 0.005340 | 0.004005 / 0.004005 | 0.002003 / 0.002003 | 0.028037 / 0.028037 | 0.051834 / 0.051808 | 0.339152 / 0.339069 |
| `4` | 0.014019 / 0.014019 | 0.000000 / 0.000000 | 0.026035 / 0.026035 | 0.038051 / 0.038051 | 0.049173 / 0.049173 | 0.461162 / 0.461190 |
| `5` | 0.002003 / 0.002003 | 0.003338 / 0.003338 | 0.002670 / 0.002670 | 0.024700 / 0.024700 | 0.053446 / 0.053807 | 0.332283 / 0.332241 |
| `6` | 0.018024 / 0.018024 | 0.003338 / 0.003338 | 0.002670 / 0.002670 | 0.028037 / 0.028037 | 0.029258 / 0.029261 | 0.239888 / 0.239858 |
| `7` | 0.005340 / 0.005340 | 0.000000 / 0.000000 | 0.006676 / 0.006676 | 0.025367 / 0.025367 | 0.044806 / 0.044842 | 0.477753 / 0.477599 |
| `8` | 0.004005 / 0.004005 | 0.003338 / 0.003338 | 0.000668 / 0.000668 | 0.028037 / 0.028037 | 0.041673 / 0.041919 | 0.256518 / 0.256525 |
| `9` | 0.007343 / 0.007343 | 0.003338 / 0.003338 | 0.004673 / 0.004673 | 0.028037 / 0.028037 | 0.044039 / 0.044251 | 0.179728 / 0.179739 |
| `/` | 0.000000 / 0.000000 | 0.003338 / 0.003338 | 0.000000 / 0.000000 | 0.004673 / 0.004673 | 0.010102 / 0.010030 | 0.114249 / 0.114322 |
| `A` | 0.004673 / 0.004673 | 0.000000 / 0.000000 | 0.004673 / 0.004673 | 0.038051 / 0.038051 | 0.040109 / 0.040110 | 0.194854 / 0.194933 |
| `a` | 0.008678 / 0.008678 | 0.002670 / 0.002670 | 0.058077 / 0.058077 | 0.010681 / 0.010681 | 0.084440 / 0.084662 | 0.247749 / 0.247647 |
| `S` | 0.000668 / 0.000668 | 0.003338 / 0.003338 | 0.008678 / 0.008678 | 0.040721 / 0.040721 | 0.086936 / 0.087191 | 0.282263 / 0.282208 |
| `-` | 0.017356 / 0.017356 | 0.016021 / 0.016021 | 0.018024 / 0.018024 | 0.002003 / 0.002003 | 0.024115 / 0.024116 | 0.230715 / 0.230720 |
| `.` | 0.000668 / 0.000668 | 0.000000 / 0.000000 | 0.006008 / 0.006008 | 0.009346 / 0.009346 | 0.009346 / 0.009345 | 0.113742 / 0.113738 |
| 空白 | 0.000000 / — | 0.000000 / — | 0.000000 / — | 0.000000 / — | 0.000000 / — | 0.000000 / — |

Rust の結果は全部、予想 + 余りの内。予想との差はいちばん大きくて 1.3e-3（`2` の左。Rust の方が小さい）、予想を上回る側では 3.6e-4（`5` のハウスドルフ）。未検証の表（`UNVERIFIED_OUTLINES`）は空。

二字以上の組の Rust の結果（左・下・右・上 / ハウスドルフ / 対称差）。予想は字ごとの値から「左は先頭、右は末尾、上下とハウスドルフは最大、対称差は面積の重み付き」で求め、どれもその内:

| 組 | 各辺 | ハウスドルフ | 対称差 |
|---|---|---|---|
| `11` | 0.044726, 0.000000, 0.184246, 0.042056 | 0.285047 | 1.039085 |
| `10` | 0.044726, 0.003338, 0.012016, 0.028037 | 0.285047 | 0.461238 |
| `47` | 0.014019, 0.000000, 0.006676, 0.038051 | 0.049173 | 0.468322 |
| `1/3` | 0.044726, 0.004005, 0.002003, 0.004673 | 0.285047 | 0.507125 |
| `12/34` | 0.044726, 0.004005, 0.026035, 0.004673 | 0.285047 | 0.416330 |
| `S1` | 0.000668, 0.003338, 0.184246, 0.040721 | 0.265065 | 0.521795 |

`1` の差が大きいのは、Arimo の `1` に足（下の横棒）があり、縦棒も右に寄るため。Arial の `1` には足が無い。

テストの表の値と余り（`grep -nE "NUMBER_MARGIN|SYMMETRIC_MARGIN|character: '" core/crates/omstr-model/tests/support/number_expectations.rs`）:

```text
3:pub const NUMBER_MARGIN: f64 = 0.005;
4:pub const SYMMETRIC_MARGIN: f64 = 0.005;
19:    ExpectedDifference { character: '0', left: 0.003338, right: 0.012016, bottom: 0.003338, top: 0.028037, hausdorff: 0.028541, symmetric: 0.140936, area: 0.266784 },
20:    ExpectedDifference { character: '1', left: 0.044726, right: 0.184246, bottom: 0.0, top: 0.042056, hausdorff: 0.285047, symmetric: 1.039387, area: 0.147859 },
21:    ExpectedDifference { character: '2', left: 0.028705, right: 0.003338, bottom: 0.0, top: 0.028037, hausdorff: 0.028109, symmetric: 0.19816, area: 0.251008 },
22:    ExpectedDifference { character: '3', left: 0.00534, right: 0.002003, bottom: 0.004005, top: 0.028037, hausdorff: 0.051834, symmetric: 0.339152, area: 0.239951 },
23:    ExpectedDifference { character: '4', left: 0.014019, right: 0.026035, bottom: 0.0, top: 0.038051, hausdorff: 0.049173, symmetric: 0.461162, area: 0.238955 },
24:    ExpectedDifference { character: '5', left: 0.002003, right: 0.00267, bottom: 0.003338, top: 0.0247, hausdorff: 0.053446, symmetric: 0.332283, area: 0.265976 },
25:    ExpectedDifference { character: '6', left: 0.018024, right: 0.00267, bottom: 0.003338, top: 0.028037, hausdorff: 0.029258, symmetric: 0.239888, area: 0.292636 },
26:    ExpectedDifference { character: '7', left: 0.00534, right: 0.006676, bottom: 0.0, top: 0.025367, hausdorff: 0.044806, symmetric: 0.477753, area: 0.183721 },
27:    ExpectedDifference { character: '8', left: 0.004005, right: 0.000668, bottom: 0.003338, top: 0.028037, hausdorff: 0.041673, symmetric: 0.256518, area: 0.29972 },
28:    ExpectedDifference { character: '9', left: 0.007343, right: 0.004673, bottom: 0.003338, top: 0.028037, hausdorff: 0.044039, symmetric: 0.179728, area: 0.290239 },
29:    ExpectedDifference { character: '/', left: 0.0, right: 0.0, bottom: 0.003338, top: 0.004673, hausdorff: 0.010102, symmetric: 0.114249, area: 0.097623 },
30:    ExpectedDifference { character: 'A', left: 0.004673, right: 0.004673, bottom: 0.0, top: 0.038051, hausdorff: 0.040109, symmetric: 0.194854, area: 0.287898 },
31:    ExpectedDifference { character: 'a', left: 0.008678, right: 0.058077, bottom: 0.00267, top: 0.010681, hausdorff: 0.08444, symmetric: 0.247749, area: 0.246357 },
32:    ExpectedDifference { character: 'S', left: 0.000668, right: 0.008678, bottom: 0.003338, top: 0.040721, hausdorff: 0.086936, symmetric: 0.282263, area: 0.31937 },
33:    ExpectedDifference { character: '-', left: 0.017356, right: 0.018024, bottom: 0.016021, top: 0.002003, hausdorff: 0.024115, symmetric: 0.230715, area: 0.044605 },
34:    ExpectedDifference { character: '.', left: 0.000668, right: 0.006008, bottom: 0.0, top: 0.009346, hausdorff: 0.009346, symmetric: 0.113742, area: 0.018728 },
35:    ExpectedDifference { character: ' ', left: 0.0, right: 0.0, bottom: 0.0, top: 0.0, hausdorff: 0.0, symmetric: 0.0, area: 0.0 },
48:        return ExpectedDifference { character: ' ', left: 0.0, right: 0.0, bottom: 0.0, top: 0.0, hausdorff: 0.0, symmetric: 0.0, area: 0.0 };
65:    [expected.left, expected.bottom, expected.right, expected.top].map(|side| (side + NUMBER_MARGIN) * digit_height)
```

予想の表が Rust より先にある: 表のファイルを足したコミットは `6d2032d`、`number_glyphs.rs` を変えた最初のコミットは `aaf9e7c`。`6d2032d` は `aaf9e7c` の祖先で、同じではない。

測り直し: 区切り 3 で同じコマンドをもう一度流し、出力をテストの表と比べた。字ごと・比べる物ごとの差は、いちばん大きくて 0（全部一致）。

`every_bundled_number_outline_matches` の許容はハウスドルフ 0.001。

### 3. 正解との比べ

`cargo test --manifest-path core/Cargo.toml -p omstr-model --locked --test number_glyphs_golden --test course_layout_golden --test sheet_layout_golden -j 5 -- --test-threads=5` は 0 で終わる。

`spread` の d の最大（`tmp/WT-1/spread-start.txt` と `tmp/WT-1/spread-end.txt`。71 行）:

| | 始め | 終わり |
|---|---|---|
| 番号のほか | 4.498e-7 | 4.498e-7 |
| 番号 | （分けていない） | 2.64e-7 |

番号のほかの分は、始めと同じ 4.5e-7 にとどまる。窓と用紙の比べは Swift の番号の箱を差し込んで流すので（下の「窓と用紙の比べ」）、番号の分も 1e-6 より小さい。

壊すと落ちることの確かめ（今のコードで取り直した。どれも戻して流し直し、全部通ることを確かめた）:

| 壊し方 | 落ちたテスト | 記録 |
|---|---|---|
| `number_glyphs.rs` の書体を `LatinBold` に替える | `course_layout_golden` の 3 つ（`a_character_outside_the_table_takes_the_advance_and_ink_of_the_bundled_font`・`the_number_glyph_table_gives_the_swift_widths_and_boxes`・`every_swift_course_layout_matches`）、`number_glyphs_golden` の 2 つ、`sheet_layout_golden` の 2 つ（`every_swift_split_range_layout_matches`・`every_swift_window_layout_matches`。窓のほうは差し込みの外の番号の幅と箱の確かめで落ちる） | `tmp/WT-1/break-bold.txt` |
| `sheet_layout.rs` で、大きさを合わせる窓の `map_center` を x に +1.0 mm ずらす | `bundled_number_ink_meets_the_edge_of_every_fitted_window_and_course_extent`・`every_swift_window_layout_matches` | `tmp/WT-1/break-shift.txt` |
| 窓と用紙の比べから Swift の箱の差し込みを外す | `every_swift_window_layout_matches`（17 の窓）・`every_swift_print_page_matches`（12 の用紙） | `tmp/WT-1/break-no-ink.txt` |

#### 窓と用紙の比べ（司令塔の答えによる形）

番号の字形を Arimo にすると、番号が囲みの端にある窓が最大 1 mm ほどずれる。Rust の窓は項目の墨の箱を包んで中心と大きさを決め（`sheet_layout.rs` の `Enclosure::new`）、用紙の自動の範囲も項目の箱の和から決まる（`print_page.rs` の `course_extent`）ため。これで 38 の窓のうち 10 が落ち、用紙では `PRINT_PAGE_UNVERIFIED` の 4 行が古くなったので、止まって司令塔に聞いた。答えは次の形:

- 製品の道は、窓が同梱の書体の墨を包む（変えない）。
- Swift との比べ（`every_swift_window_layout_matches`・`every_swift_print_page_matches`）は、番号の墨を Swift の箱で差し込んだ Rust の配置で、今の許容と今の未検証の表のまま通す。
- 同梱の書体の道は、新しいテストで、全部の項目の墨が窓と用紙の中に入ることを確かめる。

作った形:

- `number_glyphs.rs` に `NumberInk`（番号の輪郭を作る形）、`BundledNumberInk`（既定。Arimo）、`use_number_ink`（差し込み。戻り値の `NumberInkScope` を捨てると前の物に戻る）を足した。差し込み先はスレッドごとの値なので、テストのスレッドの間で混ざらない。
- テストの側の `tests/support/swift_number_ink.rs` が、`fixtures/number-glyphs/widths.json` の `inkBoxes` と Swift の送り幅・カーニングの表から、字ごとの墨の箱の四角を並べる（W2b-1 の仮の字形と同じ物）。
- 二つの比べは、その差し込みの中で流す。今の許容（回した配置の線 0.001、窓と用紙 1e-6 + 2d）と、今の `PRINT_PAGE_UNVERIFIED`（4 行とも残す。4 行とも今も未検証のまま当たる）のまま通る。
- `course_layout.rs`・`sheet_layout.rs` は変えずに済んだ。

新しいテスト `bundled_number_ink_meets_the_edge_of_every_fitted_window_and_course_extent`（`sheet_layout_golden.rs`）:

- 同梱の書体で組んだ、大きさを合わせる窓 27 の全部で、`enclosed_items` の墨の箱の角を、窓から余白（`SheetMeasure::MARGIN` = 3 mm）を引いた内側の縁と比べる。四角は中心からの x と y の最大が (幅/2 − 余白)/縮尺 と (高さ/2 − 余白)/縮尺 に、円は中心からの距離の最大が (半径 − 余白)/縮尺 に、1e-6 で等しい。いちばん外の墨が縁に接するので、中に入ることと、余白の分だけ緩んでいないことを一度に確かめる。
- 用紙は、大きな用紙に丸めた後の刷る範囲でなく、コースの範囲（`course_extent`）と比べる。範囲のある 25 コースの全部で、特別でない項目の墨の箱の外側の 4 辺が、範囲の 4 辺と 1e-6 で等しい。用紙の正解 28 コースのうち 3 コースは範囲が無い（項目の箱が無い）。
- 手で枠を決めた窓は、中身がはみ出すのが決まりの内なので外した。
- 数えた窓と範囲は `assert_eq!` で 27 と 25 に固定した。場面が減れば落ちる。

同梱の書体の窓と Swift の窓の差（`OMSTR_PRINT_WINDOWS=1` で出す。`tmp/WT-1/bundled-windows.txt`）。説明できる上限は、その窓の番号の箱の予想の差の最大（`box_limits` の値。余りを含む）。円の窓は角が動くので √2 倍、大きさは 2 倍に紙の縮尺を掛ける。差の無い窓（1e-6 以下）は省いた:

| 窓 | 中心の差（地図 mm） | 上限 | 大きさの差（紙 mm） | 上限 |
|---|---|---|---|---|
| sample sheet-splits window-range-first | 0.0119 | 1.6058 | 0.0089 | 2.1411 |
| sample sheet-splits window-range-third | 0.0892 | 1.1355 | 0.1682 | 1.5140 |
| sheet-subject sheet-0 window-0 | 0.0597 | 1.6058 | 0.0793 | 3.2116 |
| sheet-subject sheet-0 window-1 | 0.5886 | 1.6058 | 0.1366 | 3.2116 |
| sheet-subject sheet-0 window-2 | 0.0103 | 1.6058 | 0.0141 | 3.2116 |
| sheet-subject sheet-0 window-3 | 0.0020 | 1.6058 | 0.0025 | 3.2116 |
| sheet-subject sheet-0 window-4 | 0.3908 | 1.6058 | 0.3346 | 3.2116 |
| sheet-subject sheet-1 window-5 | 0.1262 | 1.1355 | 0.2523 | 2.2710 |
| sheet-subject sheet-1 window-6 | 0.0087 | 1.1355 | 0.0200 | 2.2710 |
| sheet-subject sheet-1 window-7 | 0.0071 | 1.1355 | 0.0200 | 2.2710 |
| sheet-subject/far-special sheet-0 window-0 | 0.0071 | 1.1355 | 0.0200 | 2.2710 |
| sheet-subject/far-special sheet-0 window-1 | 0.0597 | 1.6058 | 0.0793 | 3.2116 |
| split/line sheet-0 window-2 | 0.0060 | 0.1982 | 0.0120 | 0.3964 |
| split/line sheet-0 window-4 | 0.1142 | 1.1355 | 0.2283 | 2.2710 |
| split/line-corridor sheet-0 window-2 | 0.0060 | 0.1982 | 0.0120 | 0.3964 |
| split/line-corridor sheet-0 window-4 | 0.1142 | 1.1355 | 0.2283 | 2.2710 |

どの窓も上限の内。上限に対する割合はいちばん大きくて 0.37。止まる理由にはしていない。

`spread()` は番号を d から外した（`Spread::d()` は番号のほかの項目の差だけ）。番号の箱の差は別に、予想の差 + 余りを上限に確かめ（`numbers_over`）、`report_spread` で分けて出す。前の版は d を番号のほかと番号の大きい方にしていたので、差し込みを外すと番号の差（1.1 mm）が d に入り、許容が約 2.2 mm に広がって通る窓があった。今は差し込みを外すと、上の表のとおり窓 17 と用紙 12 が落ちる。

### 4. 正解

- 1 回目は 4 回流した（`tmp/WT-1/first-1` は書き出しのテストが空白の字の箱で落ち、`first-2` で通った。`first-3` は物の文字の重なりを直す途中で止め、フォルダは無い。`first-4` が最後）。
- `first-4` の `--compare` は、新しい正解 9 ファイルの `not in fixtures` と、`goldens-source.json` の二行（`files of MapRenderTests`・`files of CourseModelTests`）だけ。UUID は無い。大きさは 764KB（上限 4096KB）、`.ocd` 2・`.png` 2。
- 2 回目（コミット `aaf9e7c` のあと）: `scripts/swift-goldens.sh --commit ddcd252 --source tmp/swift/ddcd252-WT-1 --out tmp/WT-1/rebuild` のあと、`--compare` は「matches fixtures」で 0 で終わった。PNG も完全に一致したので、`png_tolerance` に `text` の行は足していない。
- `goldens-source.json` の `targets` のほかの記録は変わっていない（ゴールプロンプトの `jq` のまま一致）。

### 5. 上流が変わらない

- 一つ目の `git diff --quiet` は 0。
- `omstr-model` の `src` で `number_glyphs.rs` のほかから消した行は無い。`lib.rs` も変えていない。
- 上流の tests で変えたのは許した三つだけ。足したのは `number_glyphs_golden.rs`・`support/number_expectations.rs`・`support/swift_number_ink.rs`。
- `Cargo.lock` から消した行は無い。`scripts/` の変更は新しい二つのスクリプトだけ。`swift-goldens.sh` は変えていない。

三つのファイルの差（`git diff efd7243 HEAD -- <三つ>`。この版のコミットの後の値）。`sheet_layout_golden.rs` の差には、司令塔が許した足し（窓と用紙の比べを Swift の箱で流す入口、新しいテスト）を含む:

```diff
diff --git a/core/crates/omstr-model/tests/course_layout_golden.rs b/core/crates/omstr-model/tests/course_layout_golden.rs
index 0fbf84d..977cbb3 100644
--- a/core/crates/omstr-model/tests/course_layout_golden.rs
+++ b/core/crates/omstr-model/tests/course_layout_golden.rs
@@ -10,6 +10,8 @@ mod mask_oracle;
 mod swift_event;
 #[path = "support/layout_compare.rs"]
 mod layout_compare;
+#[path = "support/number_expectations.rs"]
+mod number_expectations;
 
 #[path = "../../omstr-path/tests/support"]
 #[allow(dead_code)]
@@ -25,7 +27,7 @@ use layout_compare::{
 };
 use mask_cases::read_file;
 use omstr_model::event::{CourseID, Event};
-use omstr_model::number_glyphs::{number_path, number_size, GLYPH_ADVANCES, GLYPH_CHARACTERS, GLYPH_INK_BOXES, GLYPH_PAIR_KERNS};
+use omstr_model::number_glyphs::{number_path, number_size, DIGIT_HEIGHT_PER_EM, GLYPH_ADVANCES, GLYPH_CHARACTERS, GLYPH_PAIR_KERNS};
 use omstr_path::{AffineTransform, Path, Point, Rect};
 use serde_json::Value;
 use swift_event::swift_event;
@@ -67,7 +69,7 @@ fn every_swift_course_layout_matches() {
                 continue;
             }
         };
-        let mut differences = items_differences("items", &scene["items"], &layout.items);
+        let mut differences = items_differences("items", &scene["items"], &layout.items, &layout.numbers);
         let check = EdgeCheck {
             scene: name,
             event: &event,
@@ -78,7 +80,7 @@ fn every_swift_course_layout_matches() {
             exceptions: SWIFT_EDGE_DIFFERS,
         };
         differences.extend(edge_differences(&check, &scene["items"], &layout.items));
-        differences.extend(items_differences("pickOnlyItems", &scene["pickOnlyItems"], &layout.pick_only_items));
+        differences.extend(items_differences("pickOnlyItems", &scene["pickOnlyItems"], &layout.pick_only_items, &layout.numbers));
         differences.extend(number_differences(&scene["numbers"], &layout.numbers));
         if !differences.is_empty() {
             failures.push(format!("{label}: {}", differences.join("; ")));
@@ -94,8 +96,11 @@ fn the_number_glyph_table_gives_the_swift_widths_and_boxes() {
         golden["characters"].as_array().expect("characters").iter().map(|c| c.as_str().expect("a character").chars().next().expect("one")).collect();
     assert_eq!(characters, GLYPH_CHARACTERS.to_vec());
     assert_eq!(numbers_of(&golden["advances"]), GLYPH_ADVANCES.to_vec());
-    let boxes: Vec<Vec<f64>> = golden["inkBoxes"].as_array().expect("inkBoxes").iter().map(numbers_of).collect();
-    assert_eq!(boxes, GLYPH_INK_BOXES.iter().map(|b| b.to_vec()).collect::<Vec<_>>());
+    let boxes: Vec<Rect> = golden["inkBoxes"].as_array().expect("inkBoxes").iter().map(rect_of).collect();
+    for (character, swift_box) in GLYPH_CHARACTERS.iter().zip(boxes) {
+        let text = character.to_string();
+        assert_eq!(box_difference(&text, &text, 1.0, swift_box, number_path(&text, 1.0, Point::ZERO).bounding_box()), None);
+    }
     let pairs = golden["pairs"].as_array().expect("pairs");
     assert_eq!(pairs.len(), 121);
     for pair in pairs {
@@ -113,14 +118,15 @@ fn the_number_glyph_table_gives_the_swift_widths_and_boxes() {
         let width = number_size(text, digit_height).width;
         assert!((width - string["width"].as_f64().expect("a width")).abs() <= NUMBER_PLACE, "{text} width {width}");
         let path: Path = number_path(text, digit_height, Point::ZERO);
-        assert_eq!(box_difference(text, rect_of(&string["box"]), path.bounding_box()), None);
+        assert_eq!(box_difference(text, text, digit_height, rect_of(&string["box"]), path.bounding_box()), None);
     }
     assert!(seen.len() > 10, "{seen:?}");
 }
 
 #[test]
-fn a_character_outside_the_table_has_no_width_and_no_ink() {
-    assert_eq!(number_size("?", 6.0).width, 0.0);
-    assert!(number_path("?", 6.0, Point::ZERO).bounding_box().is_none());
-    assert_eq!(number_size("1?2", 6.0).width, number_size("12", 6.0).width);
+fn a_character_outside_the_table_takes_the_advance_and_ink_of_the_bundled_font() {
+    let question_mark = 1139.0 / 2048.0 / DIGIT_HEIGHT_PER_EM * 6.0;
+    assert!((number_size("?", 6.0).width - question_mark).abs() <= NUMBER_PLACE);
+    assert!(number_path("?", 6.0, Point::ZERO).bounding_box().is_some());
+    assert!((number_size("1?2", 6.0).width - number_size("12", 6.0).width - question_mark).abs() <= NUMBER_PLACE);
 }
diff --git a/core/crates/omstr-model/tests/sheet_layout_golden.rs b/core/crates/omstr-model/tests/sheet_layout_golden.rs
index 000cd5a..6521259 100644
--- a/core/crates/omstr-model/tests/sheet_layout_golden.rs
+++ b/core/crates/omstr-model/tests/sheet_layout_golden.rs
@@ -8,6 +8,10 @@ mod mask_compare;
 mod mask_ideal;
 #[path = "support/mask_oracle.rs"]
 mod mask_oracle;
+#[path = "support/number_expectations.rs"]
+mod number_expectations;
+#[path = "support/swift_number_ink.rs"]
+mod swift_number_ink;
 #[path = "support/swift_event.rs"]
 mod swift_event;
 
@@ -23,22 +27,24 @@ use std::collections::HashSet;
 
 use golden_shapes::{line_hausdorff, number_difference, swift_path, FLATTENING};
 use layout_compare::{
-    box_difference, edge_differences, items_differences, number_differences, numbers_of, rect_of, EdgeCheck, EdgeException, COINCIDENT_BOUNDARY,
-    NUMBER_PLACE, SWIFT_EDGE_DIFFERS,
+    box_difference, edge_differences, items_differences, number_box_off, number_differences, number_label, numbers_of, rect_of, EdgeCheck, EdgeException,
+    COINCIDENT_BOUNDARY, NUMBER_PLACE, SWIFT_EDGE_DIFFERS,
 };
+use number_expectations::box_limits;
 use mask_compare::{layout_summary_differences, mask_edge_differences, region_differences};
 use mask_ideal::{region_ideal_differences, SwiftDeparture};
 use mask_oracle::MaskOracle;
-use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner};
+use omstr_model::course_layout::{CourseLayout, LayoutItem, LayoutOwner, NumberLabel};
 use omstr_model::event::{Course, CourseID, Event};
-use omstr_model::number_glyphs::{number_path, number_size};
+use omstr_model::number_glyphs::{number_path, number_size, use_number_ink};
 use omstr_model::sheet::{SheetPaper, SheetWindow, WindowShape};
-use omstr_model::sheet_layout::{SheetRotation, SheetWindowLayout};
+use omstr_model::sheet_layout::{SheetMeasure, SheetRotation, SheetWindowLayout};
 use omstr_model::split_ranges::{SplitPointMark, SplitRange, SplitRangeDrawing};
 use omstr_model::symbology::CourseSymbolCatalog;
 use omstr_path::{AffineTransform, Point, Rect};
 use serde_json::Value;
 use swift_event::swift_event;
+use swift_number_ink::SwiftNumberInk;
 
 const SHEET_LAYOUT_EXCEPTIONS: &[EdgeException] = &[
     ("sample sheet-splits window-whole", "course-m", "section-corridor", &COINCIDENT_BOUNDARY),
@@ -165,16 +171,43 @@ fn excepted(item: &Value, sections: &[&str]) -> bool {
     item["owner"]["kind"] == "corridorEdge" && sections.iter().any(|section| item["owner"]["section"] == *section)
 }
 
-fn spread(swift: &Value, rust: &[LayoutItem], excepted_sections: &[&str]) -> f64 {
-    swift
+#[derive(Default)]
+struct Spread {
+    others: f64,
+    numbers: f64,
+    numbers_over: Vec<String>,
+}
+
+impl Spread {
+    fn d(&self) -> f64 {
+        self.others
+    }
+}
+
+fn spread(swift: &Value, rust: &[LayoutItem], numbers: &[NumberLabel], excepted_sections: &[&str]) -> Spread {
+    let boxes: Vec<(Rect, Rect, &LayoutItem)> = swift
         .as_array()
         .expect("items")
         .iter()
         .zip(rust)
         .filter(|(s, _)| !s["isSpecial"].as_bool().expect("isSpecial") && !excepted(s, excepted_sections))
-        .filter_map(|(s, r)| Some((swift_box(s)?, r.bounding_box()?)))
-        .flat_map(|(a, b)| sides(a).into_iter().zip(sides(b)).map(|(x, y)| (x - y).abs()))
-        .fold(0.0, f64::max)
+        .filter_map(|(s, r)| Some((swift_box(s)?, r.bounding_box()?, r)))
+        .collect();
+    let mut spread = Spread::default();
+    for (swift_box, rust_box, item) in boxes {
+        let Some(number) = number_label(&item.owner, numbers) else {
+            let off = sides(swift_box).into_iter().zip(sides(rust_box)).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
+            spread.others = spread.others.max(off);
+            continue;
+        };
+        let off = number_box_off(swift_box, rust_box);
+        let limits = box_limits(&number.text, number.digit_height);
+        spread.numbers = off.iter().copied().fold(spread.numbers, f64::max);
+        if off.iter().zip(limits).any(|(off, limit)| *off > limit) {
+            spread.numbers_over.push(format!("number {:?} box sides off {off:?} over {limits:?}", number.text));
+        }
+    }
+    spread
 }
 
 fn box_presence_differences(label: &str, swift: &Value, rust: &[LayoutItem]) -> Vec<String> {
@@ -284,10 +317,10 @@ fn drawing_differences(swift: &Value, rust: &SplitRangeDrawing) -> Vec<String> {
 }
 
 fn layout_differences(swift: &Value, rust: &CourseLayout, edges: &EdgeCheck) -> Vec<String> {
-    let mut differences = items_differences("items", &swift["items"], &rust.items);
+    let mut differences = items_differences("items", &swift["items"], &rust.items, &rust.numbers);
     differences.extend(box_presence_differences("items", &swift["items"], &rust.items));
     differences.extend(edge_differences(edges, &swift["items"], &rust.items));
-    differences.extend(items_differences("pickOnlyItems", &swift["pickOnlyItems"], &rust.pick_only_items));
+    differences.extend(items_differences("pickOnlyItems", &swift["pickOnlyItems"], &rust.pick_only_items, &rust.numbers));
     differences.extend(number_differences(&swift["numbers"], &rust.numbers));
     differences
 }
@@ -336,9 +369,9 @@ impl Failures {
     }
 }
 
-fn report_spread(label: &str, spread: f64) {
+fn report_spread(label: &str, spread: &Spread) {
     if std::env::var_os("OMSTR_PRINT_SPREAD").is_some() {
-        eprintln!("spread {label} {spread:e}");
+        eprintln!("spread {label} {:e} numbers {:e}", spread.others, spread.numbers);
     }
 }
 
@@ -367,17 +400,18 @@ fn window_differences(label: &str, event: &Event, swift: &Value, rust: &SheetWin
     differences.extend(exact("range", &swift["range"], &rust.range.as_ref().map_or(Value::Null, range_json)));
 
     let spread = match (&swift["rotatedLayout"], &rust.rotated_layout) {
-        (Value::Null, None) => 0.0,
+        (Value::Null, None) => Spread::default(),
         (Value::Null, Some(_)) | (_, None) => {
             differences.push(format!("rotatedLayout present {} against Swift {}", rust.rotated_layout.is_some(), !swift["rotatedLayout"].is_null()));
-            0.0
+            Spread::default()
         }
-        (swift_layout, Some(layout)) => spread(&swift_layout["items"], &layout.items, &excepted_edges(label, rust.course.id.raw_value())),
+        (swift_layout, Some(layout)) => spread(&swift_layout["items"], &layout.items, &layout.numbers, &excepted_edges(label, rust.course.id.raw_value())),
     };
-    report_spread(label, spread);
+    report_spread(label, &spread);
+    differences.extend(spread.numbers_over.iter().cloned());
     let scale = event.map_scale as f64 / rust.course.print_scale as f64;
-    let on_map = Tolerance::of(spread, 1.0).for_shape(rust.window.shape);
-    let on_paper = Tolerance::of(spread, scale).for_shape(rust.window.shape);
+    let on_map = Tolerance::of(spread.d(), 1.0).for_shape(rust.window.shape);
+    let on_paper = Tolerance::of(spread.d(), scale).for_shape(rust.window.shape);
 
     differences.extend(point_difference("mapCenter", &swift["mapCenter"], rust.map_center.point(), on_map));
     differences.extend(size_difference("size", &swift["size"], rust.size.width, rust.size.height, on_paper));
@@ -467,6 +501,7 @@ fn every_swift_window_layout_matches() {
     let layouts = fixture("course-layout/layouts.json");
     let scenes = golden["scenes"].as_array().expect("scenes");
     assert_eq!(scenes.len(), 8);
+    let swift_ink = use_number_ink(SwiftNumberInk::from_golden());
     let failures = Failures::new(WINDOW_UNVERIFIED);
     let mut windows = 0;
     for scene in scenes {
@@ -490,6 +525,7 @@ fn every_swift_window_layout_matches() {
     }
     assert_eq!(windows, 38);
     failures.check("windows");
+    drop(swift_ink);
 
     let widths = fixture("sheet-layout/number-widths.json");
     for string in widths["strings"].as_array().expect("strings") {
@@ -497,7 +533,7 @@ fn every_swift_window_layout_matches() {
         let digit_height = string["digitHeight"].as_f64().expect("a digit height");
         let width = number_size(text, digit_height).width;
         assert!((width - string["width"].as_f64().expect("a width")).abs() <= NUMBER_PLACE, "{text} width {width}");
-        assert_eq!(box_difference(text, rect_of(&string["box"]), number_path(text, digit_height, Point::ZERO).bounding_box()), None);
+        assert_eq!(box_difference(text, text, digit_height, rect_of(&string["box"]), number_path(text, digit_height, Point::ZERO).bounding_box()), None);
     }
 }
 
@@ -603,14 +639,16 @@ fn every_swift_overview_layout_matches() {
         match event.overview_layout(course) {
             Err(error) => failures.add(&label, vec![format!("overview: {error:?}")]),
             Ok(overview) => {
-                let mut differences = items_differences("items", &record["items"], &overview.items);
+                let mut differences = items_differences("items", &record["items"], &overview.items, &overview.numbers);
                 differences.extend(box_presence_differences("items", &record["items"], &overview.items));
                 let edges = overview.pickable_items().filter(|item| matches!(item.owner, LayoutOwner::CorridorEdge(_))).count();
                 differences.extend(exact("corridor edges in the overview", 0, edges));
                 let numbers: Vec<&str> = overview.numbers.iter().map(|number| number.text.as_str()).collect();
                 let swift_numbers: Vec<&str> = record["numbers"].as_array().expect("numbers").iter().map(|n| n.as_str().expect("a text")).collect();
                 differences.extend(exact("numbers", swift_numbers, numbers));
-                report_spread(&label, spread(&record["items"], &overview.items, &[]));
+                let spread = spread(&record["items"], &overview.items, &overview.numbers, &[]);
+                report_spread(&label, &spread);
+                differences.extend(spread.numbers_over);
                 failures.add(&label, differences);
             }
         }
@@ -646,6 +684,7 @@ fn every_swift_print_page_matches() {
     let layouts = fixture("course-layout/layouts.json");
     let scenes = golden["scenes"].as_array().expect("scenes");
     assert_eq!(scenes.len(), 20);
+    let _swift_ink = use_number_ink(SwiftNumberInk::from_golden());
     let failures = Failures::new(PRINT_PAGE_UNVERIFIED);
     let mut courses = 0;
     for scene in scenes {
@@ -663,9 +702,10 @@ fn every_swift_print_page_matches() {
                 continue;
             };
             let mut differences = extent_items_differences(&record["extentItems"], &source.items);
-            let spread = spread(&record["extentItems"], &source.items, &excepted_edges(name, id.raw_value()));
-            report_spread(&label, spread);
-            let on_map = Tolerance::of(spread, 1.0).plain;
+            let spread = spread(&record["extentItems"], &source.items, &source.numbers, &excepted_edges(name, id.raw_value()));
+            report_spread(&label, &spread);
+            differences.extend(spread.numbers_over.iter().cloned());
+            let on_map = Tolerance::of(spread.d(), 1.0).plain;
             differences.extend(
                 ((record["paperPerCanonical"].as_f64().expect("paperPerCanonical") - event.paper_per_canonical(course)).abs() > NUMBER_VALUE)
                     .then(|| format!("paperPerCanonical {}", event.paper_per_canonical(course))),
@@ -697,3 +737,93 @@ fn every_swift_print_page_matches() {
     assert_eq!(courses, 28);
     failures.check("print pages");
 }
+
+fn corners(rect: Rect) -> [Point; 4] {
+    [Point::new(rect.min_x(), rect.min_y()), Point::new(rect.max_x(), rect.min_y()), Point::new(rect.min_x(), rect.max_y()), Point::new(rect.max_x(), rect.max_y())]
+}
+
+fn ink_reach(rust: &SheetWindowLayout, scale: f64, inks: &[Rect]) -> Vec<(f64, f64)> {
+    let center = rust.map_center.point();
+    let (half_width, half_height) = ((rust.size.width / 2.0 - SheetMeasure::MARGIN) / scale, (rust.size.height / 2.0 - SheetMeasure::MARGIN) / scale);
+    let points = inks.iter().flat_map(|ink| corners(*ink));
+    match rust.window.shape {
+        WindowShape::Circle => vec![(points.map(|p| p.distance(center)).fold(0.0, f64::max), half_width)],
+        WindowShape::Rectangle => {
+            let points: Vec<Point> = points.collect();
+            vec![
+                (points.iter().map(|p| (p.x - center.x).abs()).fold(0.0, f64::max), half_width),
+                (points.iter().map(|p| (p.y - center.y).abs()).fold(0.0, f64::max), half_height),
+            ]
+        }
+    }
+}
+
+fn report_bundled_window(label: &str, swift: &Value, rust: &SheetWindowLayout, scale: f64) {
+    if std::env::var_os("OMSTR_PRINT_WINDOWS").is_none() {
+        return;
+    }
+    let numbers = rust.rotated_layout.as_ref().map_or(&[][..], |layout| &layout.numbers[..]);
+    let side = numbers.iter().flat_map(|number| box_limits(&number.text, number.digit_height)).fold(0.0, f64::max);
+    let reach = match rust.window.shape {
+        WindowShape::Circle => std::f64::consts::SQRT_2 * side,
+        WindowShape::Rectangle => side,
+    };
+    let center = numbers_of(&swift["mapCenter"]);
+    let size = numbers_of(&swift["size"]);
+    let moved = (center[0] - rust.map_center.x).abs().max((center[1] - rust.map_center.y).abs());
+    let grown = (size[0] - rust.size.width).abs().max((size[1] - rust.size.height).abs());
+    eprintln!("window {label} mapCenter {moved:e} within {reach:e} size {grown:e} within {:e}", 2.0 * reach * scale);
+}
+
+#[test]
+fn bundled_number_ink_meets_the_edge_of_every_fitted_window_and_course_extent() {
+    let layouts = fixture("course-layout/layouts.json");
+    let mut differences = Vec::new();
+    let mut windows = 0;
+    for scene in fixture("sheet-layout/windows.json")["scenes"].as_array().expect("scenes") {
+        let name = scene["name"].as_str().expect("a name");
+        let event = scene_event(scene, &layouts);
+        for sheet_record in scene["sheets"].as_array().expect("sheets") {
+            let sheet_id = sheet_record["sheet"].as_str().expect("a sheet id");
+            let sheet = event.sheets.iter().find(|sheet| sheet.id.raw_value() == sheet_id).expect("the sheet");
+            for (swift, rust) in sheet_record["windows"].as_array().expect("windows").iter().zip(event.window_layouts(sheet, catalog())) {
+                if rust.window.manual_frame.is_some() || rust.rotated_layout.is_none() {
+                    continue;
+                }
+                windows += 1;
+                let label = format!("{name} {sheet_id} {}", rust.window.id.raw_value());
+                let scale = event.map_scale as f64 / rust.course.print_scale as f64;
+                report_bundled_window(&label, swift, &rust, scale);
+                let inks: Vec<Rect> = rust.enclosed_items().iter().filter_map(|item| item.bounding_box()).collect();
+                for (reach, edge) in ink_reach(&rust, scale, &inks) {
+                    if (reach - edge).abs() > PLACE {
+                        differences.push(format!("{label}: the outermost ink reaches {reach} against the window's inner edge {edge}"));
+                    }
+                }
+            }
+        }
+    }
+    let mut extents = 0;
+    for scene in fixture("sheet-layout/print-pages.json")["scenes"].as_array().expect("scenes") {
+        let name = scene["name"].as_str().expect("a name");
+        let event = scene_event(scene, &layouts);
+        for record in scene["courses"].as_array().expect("courses") {
+            let course = event.course(&CourseID::new(record["course"].as_str().expect("a course"))).expect("the course");
+            let Some(extent) = event.course_extent(course) else { continue };
+            let layout = if course.has_forking_elements() { event.overview_layout(course).ok() } else { event.layout(course).ok() }.expect("a layout");
+            extents += 1;
+            let inks: Vec<Rect> = layout.items.iter().filter(|item| !item.is_special()).filter_map(|item| item.bounding_box()).collect();
+            let outer = [
+                inks.iter().map(|ink| ink.min_x()).fold(f64::INFINITY, f64::min),
+                inks.iter().map(|ink| ink.min_y()).fold(f64::INFINITY, f64::min),
+                inks.iter().map(|ink| ink.max_x()).fold(f64::NEG_INFINITY, f64::max),
+                inks.iter().map(|ink| ink.max_y()).fold(f64::NEG_INFINITY, f64::max),
+            ];
+            if outer.iter().zip(sides(extent)).any(|(ink, side)| (ink - side).abs() > PLACE) {
+                differences.push(format!("{name} {}: the outermost ink {outer:?} against the course extent {:?}", course.id.raw_value(), sides(extent)));
+            }
+        }
+    }
+    assert_eq!((windows, extents), (27, 25));
+    assert!(differences.is_empty(), "{}", differences.join("\n"));
+}
diff --git a/core/crates/omstr-model/tests/support/layout_compare.rs b/core/crates/omstr-model/tests/support/layout_compare.rs
index bc79973..19af03f 100644
--- a/core/crates/omstr-model/tests/support/layout_compare.rs
+++ b/core/crates/omstr-model/tests/support/layout_compare.rs
@@ -9,6 +9,7 @@ use serde_json::{json, Value};
 use crate::golden_shapes::{closed_loops, line_difference, line_hausdorff, number_difference, region_difference, swift_path, BOOLEAN_HAUSDORFF, PLAIN_HAUSDORFF};
 use crate::mask_ideal::{departure_differences, edge_ends_off_the_neighbours, edge_ideal_differences, edge_off_its_section, SwiftDeparture, SwiftSide, EDGE_ENDS, EDGE_OFF};
 use crate::mask_oracle::MaskOracle;
+use crate::number_expectations::box_limits;
 
 pub const NUMBER_PLACE: f64 = 1e-6;
 pub const DASH: f64 = 0.001;
@@ -52,10 +53,28 @@ pub fn owner_json(owner: &LayoutOwner) -> Value {
     }
 }
 
-pub fn box_difference(name: &str, swift: Rect, rust: Option<Rect>) -> Option<String> {
+pub fn box_sides(rect: Rect) -> [f64; 4] {
+    [rect.min_x(), rect.min_y(), rect.max_x(), rect.max_y()]
+}
+
+pub fn number_box_off(swift: Rect, rust: Rect) -> [f64; 4] {
+    let (swift, rust) = (box_sides(swift), box_sides(rust));
+    [0, 1, 2, 3].map(|side| (swift[side] - rust[side]).abs())
+}
+
+pub fn box_difference(name: &str, text: &str, digit_height: f64, swift: Rect, rust: Option<Rect>) -> Option<String> {
     let Some(rust) = rust else { return Some(format!("{name}: Rust has no box")) };
-    let pairs = [(swift.x, rust.x), (swift.y, rust.y), (swift.width, rust.width), (swift.height, rust.height)];
-    pairs.iter().any(|(a, b)| (a - b).abs() > NUMBER_PLACE).then(|| format!("{name}: box {rust:?} against Swift {swift:?}"))
+    let off = number_box_off(swift, rust);
+    let limits = box_limits(text, digit_height);
+    off.iter()
+        .zip(limits)
+        .any(|(off, limit)| *off > limit)
+        .then(|| format!("{name}: box {rust:?} against Swift {swift:?}, sides off {off:?} over {limits:?}"))
+}
+
+pub fn number_label<'a>(owner: &LayoutOwner, numbers: &'a [NumberLabel]) -> Option<&'a NumberLabel> {
+    let LayoutOwner::Number(id) = owner else { return None };
+    numbers.iter().find(|number| &number.course_control == id)
 }
 
 pub struct EdgeCheck<'a> {
@@ -106,7 +125,7 @@ pub fn edge_differences(check: &EdgeCheck, swift: &Value, rust: &[LayoutItem]) -
     differences
 }
 
-pub fn item_differences(label: &str, swift: &Value, rust: &LayoutItem) -> Vec<String> {
+pub fn item_differences(label: &str, swift: &Value, rust: &LayoutItem, numbers: &[NumberLabel]) -> Vec<String> {
     let mut differences = Vec::new();
     let symbol = serde_json::to_value(rust.symbol).expect("a symbol name");
     let layer = serde_json::to_value(rust.layer).expect("a layer name");
@@ -139,7 +158,10 @@ pub fn item_differences(label: &str, swift: &Value, rust: &LayoutItem) -> Vec<St
         }
         (LayoutShape::Fill(path), Some("fill")) => {
             if matches!(rust.owner, LayoutOwner::Number(_)) {
-                differences.extend(box_difference(label, rect_of(&shape["boundingBox"]), path.bounding_box()));
+                match number_label(&rust.owner, numbers) {
+                    Some(number) => differences.extend(box_difference(label, &number.text, number.digit_height, rect_of(&shape["boundingBox"]), path.bounding_box())),
+                    None => differences.push(format!("{label}: no number label for {}", owner_json(&rust.owner))),
+                }
             } else {
                 let limit = if from_booleans { BOOLEAN_HAUSDORFF } else { PLAIN_HAUSDORFF };
                 differences.extend(region_difference(&swift_path(&shape["path"]), path, limit).map(|d| format!("{label}: fill {d}")));
@@ -150,12 +172,12 @@ pub fn item_differences(label: &str, swift: &Value, rust: &LayoutItem) -> Vec<St
     differences
 }
 
-pub fn items_differences(label: &str, swift: &Value, rust: &[LayoutItem]) -> Vec<String> {
+pub fn items_differences(label: &str, swift: &Value, rust: &[LayoutItem], numbers: &[NumberLabel]) -> Vec<String> {
     let swift = swift.as_array().expect("items");
     if swift.len() != rust.len() {
         return vec![format!("{label}: {} items against Swift {}", rust.len(), swift.len())];
     }
-    swift.iter().zip(rust).enumerate().flat_map(|(k, (s, r))| item_differences(&format!("{label}[{k}]"), s, r)).collect()
+    swift.iter().zip(rust).enumerate().flat_map(|(k, (s, r))| item_differences(&format!("{label}[{k}]"), s, r, numbers)).collect()
 }
 
 pub fn number_differences(swift: &Value, rust: &[NumberLabel]) -> Vec<String> {
```

### 6. フォント

- `fonts/` は Arimo の 4 つ、BIZ UDGothic の 2 つ、`jis-x0208.txt`、`README.md`。
- 作り直すと同じバイト列になる（`differs` は出ない）。番号の輪郭の作り直しも `diff -r` が何も出さない。
- `grep -cE 'sha256|SHA-256' fonts/README.md` は 2（SHA-256 を書いた表の見出しの行と、確かめのコマンドの行。4 つの値は表の各行にある）。告知の無いフォントは無い。`SIL Open Font License|Apache License` の数は 4。
- name テーブル（`tmp/WT-1/font-names.txt`）: どちらの書体も予約フォント名は無い。著作権（name 0）とライセンス（name 13・14）の欄は残っている。Arimo の太字は、可変フォントから太さ 700 で切り出したため、subfamily が `Regular`、PostScript 名が `Arimo-Regular` のまま（`fonts/README.md` に書いた。同梱の書体はファイル名で選ぶので、振る舞いには効かない）。
- JIS の字の揃い: 非漢字 531、第 1 水準 2965、第 2 水準 3390、和 6886。両方の太さで全部ある（`MISSING_JIS_CHARACTERS` は空）。数は `RANGES` に定数で置き、作った一覧の数と `fonts/README.md` の数の両方をその定数と比べる。非漢字の 531 は 524 区点と、CP932 と JIS で読みが二つある 7 区点（1-29・1-33・1-34・1-61・1-81・1-82・2-44）の両方の字の 7。両方の字があることも `TWO_READINGS` で確かめる。
- 重なった輪郭: `OVERLAPPING_GLYPHS` は 47。全部 Arimo（可変フォントの元が重なりを持つ）で、BIZ UDGothic は 0。書体ごとに Regular 10、Bold 14、Italic 9、BoldItalic 14。どれも付け記号の付いた合成の字（Å・Ç・ç・Ą・ą・ę・Ş・ş・ţ・Ų など）。数字・`/`・ASCII は 0。この端末に重なりを解く道具が無いので、表に残した。
- 元のフォント（`tmp/fonts-src/`）は 9.9MB で、残してある。

### 7. 変えたファイル

この段のコミットが変えたファイルは、許した範囲に収まる（上に書いた司令塔のコミットの 6 ファイルは除く）。

### 8. 全テスト

`OMSTR_TEST_OUT="$PWD/tmp/WT-1" scripts/test.sh` は「すべて通った」で 0 で終わった（cargo test、wasm32 のビルド、型検査、告知の一覧、配信のビルド、Playwright の WebKit・Chromium を含む）。そのあとの `git status --short` は、この報告の書きかけ 1 ファイルだけで、テストの出力は残っていない。

`docs/progress.md` の「知られた失敗」は無い。

### 9. 配信のビルド

`git archive HEAD` を新しい空のフォルダに出して `scripts/build-deploy.sh` を流した（0 で終わった）。見本・正解・フォントの元を探す `find` は何も出さない（`.ttf` も無い）。

| | W2c | WT-1 |
|---|---|---|
| ファイルの数 | 13 | 13 |
| 合計 | 524KB | 536KB |
| WebAssembly | 430,002 バイト | 430,002 バイト |
| `third-party-notices.txt` | 35,704 バイト | 48,371 バイト |

増えたのは告知の文書だけ（同梱のフォントの OFL の全文と `ttf-parser` の節）。`omstr-model` はまだ `omstr-wasm` につながっていないので、WebAssembly は変わらない。つなぐと、Arimo の 4 書体の埋め込み（108,424 バイト）と `omstr-text` の分だけ太る見込み。

### 10. 参照用のコピー

`tmp/swift/ddcd252`・`tmp/swift/c066669`・`tmp/swift/ddcd252-WT-1` は、どれも `status --short` が空で、HEAD は ddcd252・c066669・ddcd252。

### 11. 範囲を移した

四つの確かめは、どれも何も出さない。

### 12・13

報告の見出しは全部ある。コミットされていない変更は無く、ブランチは `main`。

## Swift 版と Rust の対応

| Swift | Rust |
|---|---|
| `FontResolver`（`Sources/MapRender/FontResolver.swift`） | `omstr_text::FontResolver`（`resolve.rs`） |
| `FontResolver.isInstalled` | `omstr_text::is_installed` と `MAC_FONT_FAMILIES` |
| 置き換えの記録（`substitutedFonts`） | `FontResolver::substitutions` |
| `NumberGlyphs`（`Sources/CourseModel/NumberGlyphs.swift`） | `omstr_model::number_glyphs` |
| `NumberGlyphs.size` | `number_size`（呼び方は変えていない） |
| `NumberGlyphs.path` | `number_path`（呼び方は変えていない）。中で `NumberInk` を通す |
| `NumberGlyphs.digitHeightPerEm` | `DIGIT_HEIGHT_PER_EM` = 0.7314453125（= 1498/2048） |
| CoreText の `CTLine` の組み | `FontLibrary::layout_line`・`layout_line_with` |
| CoreText の字の輪郭 | `glyph_outline`・`FontLibrary::line_outline` |
| `CTFont` の ascent・descent・leading・capHeight・xHeight | `FontMetrics`（`hhea` と `OS/2`） |

字の選び方の二層:

| 層 | 決まり | 出どころ |
|---|---|---|
| 一層目 | 名前が、正解を作った Mac のファミリー名 244 のどれかと大文字小文字を除いて同じなら、その名前のまま。違えば Arial に置き換え、置き換えを記録する。PostScript 名（`ArialMT` など）も置き換えになる | `fixtures/text/mac-fonts.json` の `families`。Rust の `MAC_FONT_FAMILIES` と一致することをテストで確かめる |
| PostScript 名の道 | 題（`HiraginoSans-W3`・`W6`）と番号（`ArialMT`）は一層目を通らない | `postscript_face` |
| 二層目 | `JAPANESE_FAMILIES`（Mac のファミリーのうち日本語・中国語・韓国語の 58）なら日本語の書体、ほかは欧文の書体。太字なら Bold。斜体は欧文だけ Italic を持つ | `resolve.rs` |

二層目の対応の例:

| 一層目の名前 | 同梱の書体 |
|---|---|
| Arial・Helvetica・Helvetica Neue・ほかの欧文 | Arimo（太字・斜体を付ける） |
| Hiragino Sans・YuGothic・ほかの日本語 | BIZ UDGothic（太字は Bold、斜体は無し） |
| 置き換えた名前（Arial） | Arimo |

- 字ごとの書体の切り替え: 一行の中で、字ごとに欧文の書体を先に引き、無ければ日本語の書体を引く。日本語の書体を選んだ行でも、ASCII の字は欧文の書体（Arimo）で組む。これは Swift と違う（下の「計画への追記」）。Swift の CoreText は、Hiragino Sans を頼んだ行を、ASCII を含めて一つの Hiragino の run で組む（`fixtures/text/runs.json` の「Aコース（上級）・Elite 2026」は Hiragino の run 一つ、19 字）。Arial を頼んだ行で、日本語の字だけが Hiragino に切り替わる。区切り 2 のコミットメッセージ（`51470d6`）にある「which is how CoreText's cascade looks on these goldens」は誤り。カーニングは同じ書体の字どうしにだけ付ける。
- 表に無い字（番号）: 送り幅も輪郭も Arimo から取る。
- どちらの書体にも無い字: 並べず、`LineLayout::missing` に字を残す。四角（豆腐）は描かない。
- 日本語の書体が渡されていないとき: 日本語の字は並べず、`missing` に残す。寸法は `None`。

## ux4 を外した所

この段で外した物は無い。手順 4 の `grep` は、見本のプロジェクトで次の鍵だけに当たった。どれも c066669 にある ux4 より前の鍵で、期待どおり。

| 鍵 | 数 |
|---|---|
| `circleGaps` | 21 |
| `gaps` | 5 |
| `gap` | 1 |
| `drawsCutLines` | 3 |

## 作った正解の一覧

| フォルダ | ファイル | 中身 |
|---|---|---|
| `fixtures/text/` | `text-points.ocd`・`text-points.png` | 文字の物 48（揃え方・大きさ・太字と斜体・語・フォント名・日本語・複数行・枠・角度・書式つき・長い日本語） |
| | `text-lines.ocd`・`text-lines.png` | 線に沿う文字 2 |
| | `runs.json` | 物ごとの文字の描き方（行の幅・寸法・字の位置）、地図の置き換えと注記 |
| | `mac-fonts.json` | Mac のファミリー名 244、PostScript 名 614、名前ごとの `isInstalled` |
| | `render.json` | 描く物と確かめる条件 |
| `fixtures/sheet-title/` | `layouts.json` | 場面 2（`sample` 用紙 3、`built` 用紙 6）の題の行 |
| | `number-outlines.json` | 番号の輪郭 23（一字 17、組 6） |
| `fixtures/number-glyphs/bundled/` | SVG 17 と `README.md` | Arimo の番号の字の輪郭（`hb-vector` 15.1.0） |

- 大きさ: `text/` と `sheet-title/` で 764KB。
- 正解を作った Mac: macOS バージョン 27.2.1（ビルド 26B131）。
- 範囲を決められる形: 白の地にした（文字の物のほかに物を置かない）。画素と座標の対応は `fixtures/text/README.md`。
- 書き出せなかった物: 無い。

## 推奨案で決めたこと

| 決めること | 決めたこと | 採らなかった案と理由 |
|---|---|---|
| 1. 欧文 | Arimo（OFL-1.1、予約フォント名無し、google/fonts の可変フォントから 400・700 と斜体を切り出す） | Liberation Sans 2.x: Arimo から作られた書体で、予約フォント名「Liberation」を持つため、切り出すと名前を変える必要がある。取得も測りもしていない（未検証） |
| 2. 日本語 | BIZ UDGothic（OFL-1.1、予約フォント名無し、TrueType、Regular と Bold） | 他の候補は取得していない。BIZ UDGothic で JIS 第 1・第 2 水準が揃い、全角の送り幅が 1em だったので、そこで決めた |
| 3. 切り出し | `hb-subset`。日本語は ASCII と JIS X 0208 の 1〜8 区・16〜84 区（EUC-JP と CP932 の読みの和、6886 字）。欧文は ASCII・Latin-1・Latin Extended-A ほか | — |
| 4. 置き場 | `fonts/` にコミット。`scripts/subset-fonts.sh` が取得・SHA-256・字の一覧・切り出しをする | — |
| 5. 読み手 | `ttf-parser` 0.25.1（MIT OR Apache-2.0、`std`・`opentype-layout` だけ） | `rustybuzz`: 正解の文字は欧文と日本語の一行の札で、字の組のカーニングで足りた |
| 6. 渡し方 | 欧文は `include_bytes!` で埋め込む（4 書体で約 108KB）。日本語は呼び手がバイト列を渡す（`FontLibrary::with_japanese`） | 日本語の埋め込み: WebAssembly が約 4.7MB 太る |
| 7. 寸法の出どころ | 両方とも `hhea`（下の表） | `OS/2` の typo・win: 欧文は typo が hhea と同じ、win は離れる。日本語も同じ |
| 8. 二層 | 上の「Swift 版と Rust の対応」のとおり | — |

1 の材料（Arial.ttf と Arimo。2048 単位）:

| 比べる物 | Arial | Arimo |
|---|---|---|
| 数字の送り幅 | 1139 | 1139 |
| `/` の送り幅 | 569 | 569 |
| `11` のカーニング | −152 | −152 |
| `fixtures/text/` の文字の ASCII の部分を Arial と Arimo で組んだ幅（34 行） | — | 差 0 em（Swift が Arial で組んだ行だけに当てはまる。Hiragino で組んだ行の ASCII は下の差がある） |
| `1` の足 | 無し | 有り |
| 配る形 | — | 可変フォントだけ。`hb-subset` で静的にできる |
| 輪郭の重なり | — | 合成の字 47（数字には無い） |

2 の材料（Hiragino Sans W3 と BIZ UDGothic）:

| 比べる物 | 値 |
|---|---|
| JIS 第 1・第 2 水準 | 全部ある |
| `fixtures/text/` の日本語の字 74 の送り幅の差 | 0 em（全角は 1em。日本語の字だけの値で、ASCII は含まない） |
| 切り出した大きさ | Regular 2,371,784 バイト、Bold 2,361,436 バイト |
| 輪郭の重なり | 無し |

7 の材料（em あたり。CoreText の値は正解の `fonts` から）:

| 寸法 | Arial（CoreText） | Arimo hhea | Arimo typo | Arimo win | Hiragino W3（CoreText） | BIZ hhea | BIZ typo | BIZ win |
|---|---|---|---|---|---|---|---|---|
| ascent | 0.9053 | 0.9053 | 0.9053 | 1.0430 | 0.8800 | 0.8799 | 0.8799 | 0.8799 |
| descent | 0.2119 | 0.2119 | 0.2119 | 0.3892 | 0.1200 | 0.1201 | 0.1201 | 0.1201 |
| leading | 0.0327 | 0.0327 | 0.0327 | — | 0.5000 | 0 | 0 | — |
| capHeight | 0.7163 | 0.6880（OS/2） | | | 0.7660 | 0.7651（OS/2） | | |
| xHeight | 0.5186 | 0.5283（OS/2） | | | 0.5450 | 0.5410（OS/2） | | |

ascent と descent は両方とも hhea でほぼ一致する。違うのは、Arimo の capHeight（0.028 em 低い）と、BIZ UDGothic の leading（Hiragino は 0.5、BIZ は 0）。区切り 2 のコミットメッセージ（`51470d6`）にある「hhea は Arial と Hiragino Sans の ascent・descent・leading に合う」は、Hiragino の leading については誤り。WT-2 への申し送りを下に書いた。

## 持ち主の確認

この段には無い（WT-3 で行う）。

## 計画への追記

- 新しい crate `omstr-text`（九つ目）。依存の向きは `omstr-model` → `omstr-text` → `omstr-path`。計画と `docs/progress.md` の crate の数を 9 に直す。
- Decisions「欧文フォント」: Arimo を選んだ。送り幅・カーニング・hhea が Arial と同じで、予約フォント名が無い。日本語は BIZ UDGothic（ASCII と JIS X 0208 の 6886 字、Regular 2.37MB・Bold 2.36MB）。
- 段を WT-1・WT-2・WT-3 に分けた。依存は WT-1 → WT-2 → WT-3、WT-3 → WC。W5a は WT-1 の輪郭と WT-2 の並びを使う。
- 正解は ddcd252 から取り、ux4 を戻さなかった（W2b-1・W2b-2・W2c と同じ読み替え）。
- 「Swift 版と違えた規則」の W2b-1 の行（番号の字形の表に無い字は送り幅 0・墨無し）を外す。表に無い字は Arimo の字形と送り幅で描く。
- 番号の字形の比べの形: 同梱の書体の輪郭とはハウスドルフ 0.001、Swift の輪郭とは字ごとの予想される差 + 余り 0.005（上の「完了条件」の 2 の表）。
- 番号の字形は Arimo の輪郭で描き、窓と用紙は描いた墨を包む。Swift との窓と用紙の比べは、番号の墨を Swift の箱で差し込んで行う（`use_number_ink`）。同梱の書体の窓は、Swift の窓から番号の箱の予想の差の範囲でずれる（最大で中心 0.59 mm、6 mm の番号）。
- 計画の WT の「届けるもの」のうち、定義表の文字とコース番号を描くことは、WT でなく WC（コース番号を地図に描く）と W5a（定義表と出力）に移る。WT は字形（WT-1）と並び（WT-2）と地図の文字を描くこと（WT-3）までを受け持つ。
- Swift 版と違えた規則:
  - Mac にあって同梱に無い書体は、Mac の字形でなく同梱の字形（Arimo か BIZ UDGothic）で描く。
  - 二層目は、Mac の日本語・中国語・韓国語のファミリーを全部 BIZ UDGothic に寄せる。明朝や丸ゴシックの違いは消える。
  - 一行の字の書体の切り替えは「欧文の書体を先に、無ければ日本語の書体」の一つの決まりにした。CoreText の切り替えの表（カスケード）は真似ていない。
  - そのため、日本語の書体を頼んだ行の ASCII は、Swift では Hiragino の欧文、Rust では Arimo で組む。送り幅の差（em あたり、Hiragino − Arimo、`hb-shape`）は、数字が W3 で +0.101・W6 で +0.156、`f` +0.139、`t` +0.114、`W` +0.114。字ごとの送り幅の和で見積もると、「Aコース（上級）・Elite 2026」（W3、10 pt）は Swift の 48.31 mm に対し 46.27 mm（−2.0 mm）、「女子二十歳以下（W20A）・全長 5.2 km・登距離 180 m」（W6、6 pt）は 57.41 mm に対し 53.52 mm（−3.9 mm）。選び方を直すかは WT-2 が決める。
  - どちらの書体にも無い字と、日本語の書体が渡されていないときの日本語の字は、描かずに `missing` に残す（CoreText は別の書体で描くか豆腐にする）。
  - 斜体の日本語は、BIZ UDGothic に斜体が無いので直立で描く。Swift の CoreText が斜体の日本語をどう描いたかは、この段では比べていない（WT-3 が `fixtures/text/` の PNG で比べる）。

## 次の段へ

### WT-2

- 並べ方: `FontLibrary::layout_line(text, face, size)` が字の位置（`PlacedGlyph::x`、UTF-16 の位置）と行の幅を返す。表の値に替えるときは `layout_line_with(..., &TableMeasures { advances, kerning, metrics })`。表に無い字は書体の値を使う。
- 二層の字の選び方: `FontResolver::resolve(&FontRequest { family, size, style })` が `ResolvedFont { family, face, size }` を返し、`substitutions()` が置き換えの表を返す。地図ごとに新しい `FontResolver` を作る（Swift の `Symbolizer` と同じ）。
- 日本語の書体の渡し方: `FontLibrary::with_japanese(regular_bytes, bold_bytes)`。欧文だけなら `FontLibrary::shared_latin()`。
- 寸法の出どころ: 上の 7 の表。Symbolizer の原点の規則は ascent と capHeight を使うので、Arimo の capHeight（1409/2048）が Arial（1467/2048）より 0.028 em 低いことと、BIZ UDGothic の leading が 0（Hiragino は 0.5）であることが効く。Swift に合わせるなら、`TableMeasures::metrics` に CoreText の値（`fixtures/text/runs.json` の `fonts`）を入れる形がある。
- カーニングの差: `fixtures/text/` の文字の ASCII の部分（34 行）を Arial と Arimo で組んだ幅の差は 0 em（`tmp/WT-1/text-ink.json`、`tmp/WT-1/measure_text.py`）。これは Swift が Arial で組んだ行にだけ当てはまる。
- 混ざった行: 題（`SheetTitle`）は `HiraginoSans-W3`・`W6` で組み、コース名や長さに ASCII が入る。Swift はその ASCII を Hiragino の欧文で組むが、`omstr-text` は Arimo で組むので、行の幅が 2〜4 mm 短くなる（上の「計画への追記」の数）。選び方を直すか（日本語の書体を頼んだ行は ASCII も日本語の書体で組む、など）は WT-2 の判断。ただし BIZ UDGothic の ASCII は 0.5 em の固定幅で、Hiragino の欧文（比例。`0` は 0.657 em、`f` は 0.417 em）からはもっと離れる。直すなら、Hiragino の欧文の送り幅を `TableMeasures` で差し込む形もある。
- 正解の形: `fixtures/text/runs.json` は地図 → 物（記号・文字の記号・座標・文字）→ 描き方（フォント・原点・行ごとの幅と寸法と字）。`fixtures/sheet-title/layouts.json` は場面 → 用紙 → 題の行。どちらも `fixtures/*/README.md` に書いた。

### WT-3

- 輪郭: `glyph_outline(font, glyph, size, origin)` と `FontLibrary::line_outline(&line, origin)`。mm、y は上向き、原点は基準線と送り幅の始まり。
- 重なった輪郭: `OVERLAPPING_GLYPHS` は 47（全部 Arimo の付け記号の合成の字）。非零の規則で塗れば穴は空かない。`fonts/` を変えずに済ませるなら、塗りは非零にする。
- 欧文の `1`: Arimo の `1` には足がある（Arial には無い）。Liberation Sans 2.x は測っていない（Arimo から作られた書体なので、同じ見込み）。
- `fixtures/text/` の文字の字ごとの墨の箱の差（em あたり。いちばん大きい字。`tmp/WT-1/text-ink.json` に字ごとの値）:

| 組 | 字の数 | 左 | 右 | 下 | 上 | 送り幅 |
|---|---|---|---|---|---|---|
| Arial → Arimo | 50 | 0.0547（)） | 0.1348（1） | 0.0088（p） | 0.0532（t） | 0.0000（ú） |
| Hiragino Sans W3 → BIZ UDGothic | 74 | 0.0461（字） | 0.0560（男） | 0.2199（「） | 0.2202（」） | 0.0000（？） |

  日本語のかぎ括弧（「」）は、字の中の上下の位置が大きく違う（0.22 em）。
- フォントのファイルの大きさ（Service Worker が保存する量）: Arimo 4 つで 108,424 バイト（WebAssembly に埋め込む）、BIZ UDGothic 2 つで 4,733,220 バイト。
- `fixtures/text/` の PNG は白の地で、画素と座標の対応は `fixtures/text/README.md`。

### W5a

- 同梱の書体はどちらも TrueType の輪郭（`glyf`）。CFF ではない。
- 埋め込んだ Arimo のバイト列を外に出す公開の関数は無い（`library.rs` の `LATIN_*` と `FontData` の `bytes` は private）。PDF に埋め込むなら、読み出しの関数を足す。
- `Arimo-Bold.ttf` は可変フォントから切り出したので、name テーブルの PostScript 名が `Arimo-Regular` のまま。PDF の `BaseFont` に PostScript 名を使うと、Regular と Bold が同じ名前で重なる。埋め込むときは名前を付け直すか、`BaseFont` を書体ごとに決める。

### WT-3（混ざった行）

`fixtures/text/` の PNG で、Hiragino Sans を頼んだ混ざった行（「Aコース（上級）・Elite 2026」ほか）の ASCII の所は、字の幅と形が Arimo と違う。WT-2 が選び方を直さないなら、その所の差を許容に入れる。

### W5a・W5b・WC・W3d・W4

字の選び方の二層の表（上の「Swift 版と Rust の対応」）。Helvetica・Helvetica-Bold は Arimo の Regular・Bold、Hiragino Sans は BIZ UDGothic に行く。

### 範囲の外で見つけたこと

- `cp` は対話の確かめ付きの別名になっていて、`while read` の中で使うと標準入力を食う。ゴールプロンプトの写しのコマンドは `command cp -f ... </dev/null` で流した。
- この端末の Rust の道具には `clippy` と `rustfmt` が入っていない。

## 未検証

| 項目 | 理由 | 埋めるのに要る物 |
|---|---|---|
| Liberation Sans 2.x との比べ | 取得していない（予約フォント名があるので、先に Arimo に決めた） | Liberation Fonts のリリースの取得 |
| 実地図の文字の字の数え（どちらの書体にも無い CJK の字） | `OMSTR_MAPS_DIR` の実地図がこの端末に無い | 実地図 |

## テストの書き写し

この段に割り当てたテストファイルは無い（WT-2 が扱う）。

直した上流のテスト:

- `course_layout_golden.rs`: `the_number_glyph_table_gives_the_swift_widths_and_boxes`（箱の表を直に比べる所を、`number_path` の墨の箱を許容で比べる形に）、`every_swift_course_layout_matches`（呼び方の引数）、表に無い字のテストの名前を変えた。
- `sheet_layout_golden.rs`: 呼び方の引数、`spread()` の番号の扱いと `report_spread`、窓と用紙の比べの入口で Swift の箱を差し込む所。
- `support/layout_compare.rs`: 番号の墨の箱の許容。

足したテスト:

- `omstr-text`: `the_japanese_font_covers_jis_levels_one_and_two`、`no_bundled_glyph_has_overlapping_contours`、`the_mac_font_list_matches_the_swift_golden`、`the_resolver_substitutes_the_names_swift_substituted`、`a_family_name_matches_without_regard_to_case_but_a_postscript_name_does_not`、`japanese_families_take_the_japanese_face_and_its_bold`、`postscript_names_of_the_title_and_the_numbers_bypass_the_family_rule`、ほか並べ方の 7。
- `omstr-model`: `every_bundled_number_outline_matches`、`every_swift_number_outline_matches`、`bundled_number_ink_meets_the_edge_of_every_fitted_window_and_course_extent`。

## コミット

- `6d2032d` Bundle Arimo and BIZ UDGothic with the text and title goldens
  - `THIRD_PARTY_NOTICES.md`
  - `core/crates/omstr-model/tests/support/number_expectations.rs`
  - `docs/reports/WT-1.md`
  - `fixtures/goldens-source.json`
  - `fixtures/number-glyphs/bundled/` の 18 ファイル
  - `fixtures/sheet-title/README.md`
  - `fixtures/sheet-title/layouts.json`
  - `fixtures/sheet-title/number-outlines.json`
  - `fixtures/text/` の 8 ファイル
  - `fonts/` の 8 ファイル
  - `goldens/swift/CourseModelTests/GoldenSheetTitleTests.swift`
  - `goldens/swift/MapRenderTests/GoldenTextTests.swift`
  - `scripts/bundled-number-outlines.sh`
  - `scripts/subset-fonts.sh`
- `51470d6` Add omstr-text for bundled fonts, face choice and line layout
  - `README.md`
  - `THIRD_PARTY_NOTICES.md`
  - `core/Cargo.lock`
  - `core/Cargo.toml`
  - `core/crates/omstr-text/Cargo.toml`
  - `core/crates/omstr-text/src/` の 9 ファイル
  - `core/crates/omstr-text/tests/bundled_fonts.rs`
  - `core/crates/omstr-text/tests/font_resolver.rs`
  - `core/crates/omstr-text/tests/line_layout.rs`
  - `docs/reports/WT-1.md`
- `aaf9e7c` Draw control numbers with Arimo outlines
  - `README.md`
  - `THIRD_PARTY_NOTICES.md`
  - `core/Cargo.lock`
  - `core/Cargo.toml`
  - `core/crates/omstr-model/Cargo.toml`
  - `core/crates/omstr-model/src/number_glyphs.rs`
  - `core/crates/omstr-model/tests/course_layout_golden.rs`
  - `core/crates/omstr-model/tests/number_glyphs_golden.rs`
  - `core/crates/omstr-model/tests/sheet_layout_golden.rs`
  - `core/crates/omstr-model/tests/support/layout_compare.rs`
  - `core/crates/omstr-model/tests/support/swift_number_ink.rs`
  - `docs/reports/WT-1.md`
- この報告のコミット（Report WT-1）
  - `docs/reports/WT-1.md`
