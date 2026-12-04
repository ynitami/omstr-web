# W2c の報告（検査を移す）

## 引き継ぎ

終わった。

## 持ち込み

| 項目 | 中身 |
|---|---|
| 追いついた Swift 版のコミット | ddcd252（`ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 持ち込んだコミット | 5c0f792 と 4269adc の Rules・RulesTests の部分。どちらも W2a-3 が入れたコースごとのレッグの上に乗る形で、そのまま写した |
| 持ち込まなかった物 | ux4 の残り、`Sources/omstr-course-check/`、CourseEditor の `CourseChecks*`・`Finding*` |
| 正解を作ったコミット | ddcd252（`fixtures/goldens-source.json` の `commit`。`reverts`・`skipped` は空） |

司令塔は、計画の持ち込みの表に W2c の行としてこの表を写す。

## 完了条件

| # | 結果 | 根拠 |
|---|---|---|
| 1 | 満たした | `cargo test -p omstr-model -p omstr-rules --locked -j 5 -- --test-threads=5` が 0 で終わる（通った 328、落ちた 0）。四つの確かめは何も出さない。書き写した表の行は 38 で、3 列目が一つの名前の行も 38。「確かめたほかのテストファイル」の行は 22。`ignored-diff.txt` は空 |
| 2 | 満たした | `tmp/W2c/swift-methods.txt` は 38 行。`comm -3` と `uniq -d` は何も出さない |
| 3 | 満たした | 上の全体の実行で `rules_golden` の三つ（`every_swift_underlay_feature_matches`・`every_swift_finding_matches`・`the_bundled_rule_sets_match_swift`）が通る |
| 4 | 満たした | 下の「完了条件 4 の詳しい結果」 |
| 5 | 満たした | 一つ目は 0 で終わり、残りの八つは何も出さない |
| 6 | 満たした | 二つの JSON は `cmp` で参照用のコピーと同じ。`src` に `std::fs`・`File::open`・`read_to_string` は無い |
| 7 | 満たした | `git diff --name-only "$START" HEAD` の全部が許した範囲に収まる |
| 8 | 満たした | `OMSTR_TEST_OUT="$PWD/tmp/W2c" scripts/test.sh` が「すべて通った」で 0 で終わる（wasm32 のビルドと Playwright の WebKit・Chromium を含む）。そのあと `git status --short` は空 |
| 9 | 満たした | `git archive HEAD` を新しい `mktemp -d` のフォルダ（`tmp/W2c/deploy.ePabJk`）に展開して `scripts/build-deploy.sh` が 0 で終わり、`find` は何も出さない |
| 10 | 満たした | `tmp/swift/ddcd252`・`cda3f2c`・`c066669`・`ddcd252-W2c` の `status --short` は空で、HEAD はそれぞれ ddcd252・cda3f2c・c066669・ddcd252 |
| 11 | 満たした | この報告 |
| 12 | 満たした | 最後のコミットのあと、`tmp/` のほかに変更は無い。ブランチは `main` |
| 13 | 満たした | 五つとも何も出さない |
| 14 | 満たした | `docs/test-port/W2c.md` は空でなく、報告の 13 の見出しがそろう |

### 完了条件 4 の詳しい結果

| 項目 | 結果 |
|---|---|
| 1 回目を流した回数 | 2 回。`first-1` は書き出しのテストのコンパイルの誤り（`CourseSymbolID` が RulesTests から型として名指しできない）で落ち、出力のフォルダは作られなかった。`special(_:)` が `SpecialSymbol` を受け取る形に直し、`first-2` で通った |
| 最後のフォルダ | `tmp/W2c/first-2` |
| 1 回目の `--compare` | `not in fixtures: rules/…` の 6 行（`crossing-map.ocd`・`features.json`・`findings.json`・`number-formats.json`・`rule-sets.json`・`rules-map.ocd`）と、`differs: goldens-source.json: files of RulesTests` の 1 行だけ。`grep -vE` は何も出さない。既にある 61 の正解のファイルは一致した |
| UUID の `grep` | 何も出さない |
| 大きさ | 304KB（上限 2,048KB） |
| 覆う物の `jq` | 五つと見本の一つ、境の場面の四つが全部 0 で終わる |
| 合成の地図 | `.ocd` が 2 つ |
| 2 回目（`tmp/W2c/rebuild`）の `--compare` | `matches fixtures` で 0 で終わる |
| コミットのあとの確かめ直し | 既にある正解と書き出しのテストの `git diff --quiet` は 0、`goldens-source.json` の `jq -e` は真、`RulesTests` を除いた記録の `diff` は空、`fixtures/rules` の UUID の `grep` は空、`.ocd` は 2 つ、記録の一覧と最後のフォルダ（`first-2`）との二つの `diff` は空 |

`tmp/W2c/start-ignored.txt` は、`omstr-model` の tests と src のテストの部分を変える前に作れなかったので、作業の途中で作った。この段は `omstr-model` のテストを変えていない（完了条件 5 の一つ目が `omstr-model/tests` を含めて 0 で終わる）ので、始めの時点と同じ一覧になる。中身は 6 つの名前。`ignored-diff.txt` は空（この段は `#[ignore]` を足していない）。

## Swift 版と Rust の対応

| Swift 版（ddcd252） | Rust（`omstr-rules`） | 確かめるテスト |
|---|---|---|
| `RuleSet.swift` の `Severity`・`RuleSource`・`ForbiddenCrossingRule`・`ImpassableCrossingRule`・`MissingDescriptionRule`・`ControlCodeRule`・`ForkingRules` の五つの行・`RuleSet`・`RuleSetError` | `rule_set.rs` の同じ名前の型。JSON は serde の camelCase で読む。`forking` は `Option` で、無ければ書かない | `rule_set.rs`・`forking_checker.rs`、`the_bundled_rule_sets_match_swift` |
| `RuleSet.bundled(_:)`・`bundledReferences`・`newestBundled(replacing:)` | `RuleSet::bundled`（`include_str!` で埋め込んだ二つの JSON から読む）・`bundled_references`・`newest_bundled` | 同上 |
| `ControlCodeRule.upsideDownReading(_:)`・`BranchLengthRow.reports(shortest:longest:)` | `upside_down_reading`・`reports` | `control_checker.rs`・`forking_checker.rs` |
| `MapFeature.swift` の `Polyline`・`FeatureShape`・`FeatureOrigin`・`MapFeature` | `map_feature.rs` の `FeaturePolyline`・`FeatureShape`・`FeatureOrigin`・`MapFeature`。`Polyline` は `omstr-path` の名前と紛れないよう `FeaturePolyline` にした。`FeatureShape::bounds` は面の輪が無いとき `None` | `crossing_checker.rs`・`underlay_features.rs` |
| `UnderlayFeatures.extract(from:isomNumbers:toReference:)`・`OcadOutline.rings(_:)`・`curveSteps` | `UnderlayFeatures::extract`・`OcadOutline::rings`・`flatten`・`CURVE_STEPS` | `underlay_features.rs`、`every_swift_underlay_feature_matches` |
| `CrossingChecker.swift` の `FindingKind`・`FindingSubject`・`RuleFinding`・`CrossingChecker` と `check`・`samples`・`firstContact`・`rightAngleViolation`・`runAlong`・`crossings`・`intersection`・`describe` | `crossing_checker.rs` の同じ名前の型と関数。`RuleFinding::leg_kind` は Swift のテストの拡張を写した物 | `crossing_checker.rs`、`every_swift_finding_matches` |
| CGRect の `intersects` | `cg_intersects`（下の段落） | `bounds_overlap_the_way_core_graphics_judges_it`、境の三つの場面 |
| `ControlChecker.swift` | `control_checker.rs` の `ControlChecker::new`・`check` | `control_checker.rs`、コントロールの場面 |
| `ForkingChecker.swift` と `relayFindings`・`branchLengthFindings`・場所の関数 | `forking_checker.rs` の `ForkingChecker::new`（v1 では `None`）・`check`・`relay_findings`・`branch_length_findings`・`location_of_course`・`location_of_fork`。走順の文言は `LegOrder` の trait にまとめた | `forking_checker.rs`、分岐の場面 |
| `String(format: "%.0f", x)`・`Int(x.rounded())` | `format_whole`（`format!("{:.0}")`。偶数への丸めと `-0`）と `f64::round() as i64` | `the_bundled_rule_sets_match_swift` の数の書き方（24 値） |

`omstr-model` に足した物（`fork_measures.rs` に足しただけで、既にある行は変えていない）:

| Swift 版 | Rust |
|---|---|
| `Event.courseControlsInTree(of:)` | `Event::course_controls_in_tree(&Course) -> Vec<CourseControl>` |
| `Event.relayClasses(using:)`・`isRelayLegCourse(_:)` | `Event::relay_classes(&CourseID)`・`is_relay_leg_course` |
| `Event.branchLengths(of:in:)` | `Event::branch_lengths(&ForkID, &Course) -> Option<Vec<BranchLength>>`。分岐の前のポストから後のポストまで（`legLengths` の `max(before(enter) - 1, 0)` から `min(before(leave), count - 1)` まで）のレッグの長さの和 |

`text` を公開にした所: `lib.rs` の `mod text;` を `pub mod text;` に、`text.rs` の四つの `pub(crate) fn` を `pub fn` にした。中身は変えていない。コードの trim に `trimming_whitespaces` を使うため。

`ForkingChecker.relayFindings` の `catch` の残りの枝（`"\(error)"`）に当たる入力は無い。Swift の `relayPlan(for:)`（`Relay.swift` 187 行目）が投げるのは、`relayLegCourses` の `RelayRefusal`、`forkingProblems` が空でないときの `RelayRefusal`、形の決まりの `RelayRefusal`、`forkCatalog()` の誤りの四つ。`forkCatalog()` の `ForkCatalog.init` が投げるのは `ForkingError` だけ（`Forking.swift` 125〜136 行目）で、そのときは先に `forkingProblems`（`Forking.swift` 241 行目）が `.invalidForks` を返し、`RelayRefusal` が投げられる。よって `forkCatalog()` の誤りが `catch` の残りの枝まで届くことは無い。Rust の `relay_plan` は全部を `RelayRefusal` で返すので、残りの枝は写していない。`invalidForks` の道は保存形式で表せない（読むときに断られる）ので正解に入れず、単体テスト `a_relay_whose_forks_cannot_be_catalogued_reports_the_models_reason` で確かめた。自分を含む分岐を `serde_json::from_value` で組み、リレーの公平の所見の文言がモデルの理由（`forking_problems` の先頭の `message`）になり、枝の長さの所見が出ないことを見る。

`cg_intersects` は、CoreGraphics の `CGRect.intersects` と同じく、軸ごとに半開の区間で重なりを見る。幅か高さが 0 の区間は、相手の半開の区間に入る点として扱い、両方が点なら等しいときだけ重なる。単体テスト `bounds_overlap_the_way_core_graphics_judges_it` で、辺が触れるだけ（重ならない）、高さ 0 の矩形と上下の矩形（片方だけ重なる）、点と角（最小の角は重なり、最大の角は重ならない）、道と縦の線（x = 0.5 は重なり、x = 99.5 は重ならない）を確かめた。閉じた比べに変えると `crossing/edge-end` と `crossing/edge-maxy` の比べが落ちることも確かめた（直したファイルは元に戻し、`cmp` で同じことを確かめた）。

コードの比べを NFC にした所: コードの重なりの判定（`ControlChecker`）と、逆さ読みが元のコードと同じかの判定（`upside_down_reading`）。Swift の `String` の `==` が正準等価で比べるため。`canonically_equal` は `unicode-normalization` の `nfc()` を並べて比べる。正解の `control/codes-v2`・`codes-v1` の `"3\u{00E9}"` と `"3e\u{0301}"` の組で通る。

道のりのサンプルの数に上限 `MAXIMUM_SAMPLES = 1_000_000` を設けた。超えるレッグは、そのレッグのサンプルを作らず、判定を飛ばす。正解の場面のレッグは長くて数百 mm で、0.1mm の刻みで数千点に収まる。

Swift で落ちる所を Rust でどうしたか:

| 所 | Swift | Rust |
|---|---|---|
| サンプルの刻みの数が NaN・無限 | `Int(ceil(x))` で落ちる | 上限の比べ（`!(steps <= …)`）で `None` にし、そのレッグを飛ばす |
| 長さが端の許容の 2 倍以下のレッグ | `trimmed` の前に返す | 同じく `None` |
| 輪の無い面の外接矩形 | 空の配列の `reduce` で null の矩形 | `FeatureShape::bounds` が `None` で、その地物を外す |
| コードの数が `i64` を超える（`"99999999999999999999"`） | `Int(code)` が nil | `parse::<i64>` の誤りを「番号ではありません」に回す（Swift と同じ文言。正解の場面で通る） |

## ux4 を外した所

この段で外した物は無い。`grep -nE 'PathFollower|drawnRange|wholeLineOfCutLeg|cut|Cut|gap|Gap' tmp/swift/ddcd252/Tests/RulesTests/*.swift` は何も出さない（終わりの値 1）。38 メソッドに「不要（ux4）」は無い。

## 作った正解の一覧

足したファイルは `fixtures/rules/` の 6 つと `README.md`。全部で 304KB。

| ファイル | 中身 |
|---|---|
| `features.json` | 地図 6（`rules-map/identity`・`turned`・`other-symbols`・`only-520`・`status`・`crossing-map`）、`OcadOutline.rings` の場面 13 |
| `findings.json` | 35 場面・所見 190 |
| `rule-sets.json` | 埋め込んだ版 2 つ、無い参照 3、`newestBundled` 6 |
| `number-formats.json` | 24 値 |
| `rules-map.ocd`・`crossing-map.ocd` | 合成の地図 |

| 群 | 場面の数 |
|---|---|
| `crossing` | 12 |
| `control` | 2 |
| `forking` | 20 |
| `sample` | 1 |

合成の地図の中身: 規則 v2 の下絵の七つの記号（520・201・301・307・515・518・529）を線と面で置き、規則に無い 410・412、曲線と先頭が制御点の座標の列、穴のある面と穴が空の輪、点が 1 つの輪、同じ番号の記号が二つ、記号の無い物の番号、点の記号を含む。状態の場面は、読み直した .ocd の 18・19・20 番目を隠した・消した・取り消し用に消したにした。詳しくは `fixtures/rules/README.md`。

全部の場面で `roundTrips` は真。乱数の UUID は無く、覆う物の `jq` は全部通る（完了条件 4）。書き出せなかった覆う物は無い。未検証の表（`UNVERIFIED`）は空で、正解と合わない物は無かった。

## 推奨案で決めたことと、採らなかった案

- 規則セットの JSON の読み込みに失敗したとき（埋め込んだ物なので起きない見込み）は `RuleSetError::Missing` にした。Swift は読めないときも throw する。採らなかった案: panic にする（W2a-2 の決まりで panic を作らない）。
- `Polyline` を `FeaturePolyline` という名前にした。`omstr-path` にも線の型があり、`use` で紛れるため。
- 規則セットの JSON を `include_str!` で埋め込んだ。採らなかった案: 実行時に読む（WebAssembly で動かせない。完了条件 6）。
- `ForkingChecker::new` は、規則セットに分岐の行が無ければ `None` を返す。Swift の失敗できる初期化（`init?`）と同じ形。
- 分岐の検査のテストの補助 `ForkingEvent` は、Swift と同じ id の作り方で `tests/support/forking_event.rs` に写した。採らなかった案: `omstr-model` のテストの補助を使う（crate の外から見えない）。
- コミットは区切りごとに分けず、区切り 3 で一つにまとめた。区切り 1・2 の時点では比べのテストを全部通す前で、書き写しと比べを一度に通してからコミットした。

## 持ち主の確認

この段には無い。

## 計画への追記

- 新しい crate `omstr-rules`（八つ目）を作った。依存は `omstr-model`・`omstr-ocad`・`omstr-path`・`serde`・`serde_json`・`unicode-normalization` で、まだどの crate からも使われない。計画と `docs/progress.md` の「crate は七つ」を八つに直すこと。W3c の `omstr-edit` が `omstr-rules` に依存する見込み。
- 正解は ddcd252 から取り、ux4 を戻さなかった。W2b-1・W2b-2 と同じ読み替え。Rules の 5 ファイルとテストに ux4 の物は無く、4269adc の Rules の 2 行はコースを渡すだけで、Rust はその形を持っている。
- 道のりのサンプルの数に上限 1,000,000 を設けた（意図した違い）。超えたレッグは判定を飛ばす。Swift は上限が無く、とても長いレッグでメモリを食う。
- 正解は `fixtures/rules/` に置いた。`docs/progress.md` の備考の例 `fixtures/ocad-rules/` と違う名前にした。地図だけでなく検査の結果も置くため。
- Swift 版と違えた規則は、上の上限のほかに無い。Swift で落ちる所の扱いは「Swift 版と Rust の対応」の表。
- 比べの許容: 地物の座標は 1e-9 mm、所見は一致（`location` は 1e-6 mm）、長さは 1e-6。未検証の表は空。

## 次の段へ

| 段 | 引き取る物 |
|---|---|
| W3c | `CourseChecks*`・`Finding*`・`DocumentModel+RuleSet` と、そのテスト（`CourseChecksRuleSetTests`・`FindingDestinationsTests`・`FindingStagesTests`・`FindingSummaryTests`・`EveryCourseFindingsTests`）。`omstr-edit` から `omstr-rules` を使う |
| W3a・W3d | 所見を使う `StageTests`・`OmstrAppTests`（W3a）、`SplitEditingTests`・`SheetStateTests`（W3d）。`docs/test-port/W2c.md` の「確かめたほかのテストファイル」 |
| WU・W4 | `RuleSetNoticeTests`・`ForkTreeWindowTests`（`course_controls_in_tree` を使う）・`FindingMarkerTests`・`FindingsNavigationTests` ほかの画面のテスト。下絵の地物を取り出して検査に渡す所（Swift 版の `DocumentModel.swift` 426 行目・`UnderlayLibrary.swift` 92 行目） |
| 計画に行が無い物 | `Sources/omstr-course-check/`（コマンドラインの道具）。司令塔が計画に足すかを決める |

範囲の外で見つけたこと: `rustfmt` がこの端末のツールチェーンに入っていない（W2b-2 と同じ）。この段でも書式は確かめていない。`tmp/swift/swift-goldens.dPJke3` は、この段が `first-2` を流したときに残った使い捨てのコピー。`tmp/swift/swift-goldens.Vf2iPw` はこの段が作った物ではないので触っていない。

## 未検証

未検証の完了条件は無い。未検証の表（`UNVERIFIED`）も空。

| 物 | 埋めるのに要る物 |
|---|---|
| 書式（`rustfmt` がこの端末に無い） | `rustup component add rustfmt` を入れて `cargo fmt --check` を流す |

## テストの書き写し

一覧は `docs/test-port/W2c.md`。38 メソッドを全部「書き写した」に載せた。保留と不要は 0。確かめたほかのテストファイルは 22。Swift 版に無いテストとして 5 つを足した（正解との比べ 3、`cg_intersects` 1、`invalidForks` の道 1）。

## コミット

| コミット | 件名 | 変更したファイル |
|---|---|---|
| b1c50ae | Port the course checks to omstr-rules for W2c | `README.md`、`core/Cargo.toml`・`core/Cargo.lock`、`core/crates/omstr-model/src/` の `fork_measures.rs`・`lib.rs`・`text.rs`、`core/crates/omstr-rules/` の全部（`Cargo.toml`・`resources/` の 2 つ・`src/` の 6 つ・`tests/` の 8 つ）、`docs/reports/W2c.md`、`docs/test-port/W2c.md`、`fixtures/goldens-source.json`、`fixtures/rules/` の 7 つ、`goldens/swift/RulesTests/GoldenRulesTests.swift` |
| （このコミット） | Report W2c | `docs/reports/W2c.md` |
