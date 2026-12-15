# 分岐とリレーの正解データ

Swift 版の分岐の列挙・形の決まり・リレーの割り当て・公平さの確かめを、Rust の `omstr-model` と突き合わせるための正解データ。次のテストが読む。

| テスト | 使い方 |
|---|---|
| `core/crates/omstr-model/tests/swift_golden.rs` の `every_relay_case_enumerates_the_same_variations_as_swift` | コースごとの列挙を比べる |
| 同じファイルの `every_relay_case_gives_the_same_outcomes_as_swift` | 問題・形の決まり・リレーの計画・割り当て・公平さを比べる |
| `core/crates/omstr-model/tests/forking_property.rs` | ForkingPropertyTests の性質を、生成器の代わりにこの 400 件で確かめる |
| `swift_golden.rs` の `forking_scenes_enumerate_and_summarize_the_same_as_swift` | `scenes.json` の場面ごとに、列挙・`outputVariations`・`summary` を比べる |

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（今は omstr の `cda3f2cf31457a96e78ff49a6a4e1e499d8cf6cf`。版 9 を入れた W2a-3 で作り直した。列挙・リレー・長さの値は c066669 で作った物と同じで、変わったのは `event` が版 9 の形になったことと、`summaries` の `course` に `legs` が増えたことだけ）。`scenes.json` は版 10 に合わせ、どのコースにも `drawsWholeMapInCircles` の `false` を足して `event` を版 10 にした。版 11 では、どのコースにも `symbolSizePercent` の `100` を足して `event` を版 11 にした（どちらも Mac で作り直していない。`relay-cases.json` は版 9 のまま読み、移行で `false` と `100` が入る） |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenForkingTests.swift`（`relay-cases.json` は `testGoldenWriteForking`、`scenes.json` は `testGoldenWriteForkingScenes`） |
| `relay-cases.json` の入力 | Swift 版の `ForkingPropertyTests.seeds`（種 1〜400）を、同じターゲットの `RelayCaseGenerator` に渡して作った Event |
| `scenes.json` の入力 | Swift 版の `SampleProject.versionEight`（版 8 の見本の Event。cda3f2c ではコースごとのレッグを持つ）と、同じターゲットの `ForkFixture` で組んだ四つの場面（`GoldenForkingScenes.all()`） |

作り直すコマンドは次の通り（リポジトリの根で）。スクリプトは使い捨てのコピーに上のテストを写して書き出し、Swift 版のコードは変えない。

```bash
scripts/swift-goldens.sh --commit cda3f2c --out "$PWD/fixtures"
```

## 中身

`relay-cases.json` と `scenes.json` の二つ。

### relay-cases.json

キーを並べ替えた区切りの無い JSON（`JSONEncoder` の `.sortedKeys`）で、最上位は `{"limit": 1000, "cases": [...]}`。`limit` は `ForkingLimits.variationsPerCourse`。`cases` は種の順に 400 件並ぶ。

| キー | 中身 |
|---|---|
| `seed` | 種（1〜400） |
| `event` | 生成器の Event を `ProjectFormat.encode` で書いたもの（`relay-cases.json` は版 9、`scenes.json` は版 11。コースの `legs` は全部空）。JSON の値として埋めてある |
| `classID` | リレーの部門の id |
| `bigCourse` | 列挙の上限を超える個人のコースの id。無ければ `null` |
| `traits` | 生成器が付けた特徴の名前（並べた配列） |
| `roundTrips` | `event` を `ProjectFormat.decode` で読み直した Event が、生成器の Event と等しいか |
| `courses` | コースごとの列挙（下の表） |
| `forkingProblems` | `forkingProblems` |
| `shapeViolations` | リレーのレッグのコースに対する `shapeViolations(courses:)` |
| `relayPlan` | 通れば `{"plan": {legCourses, divisions, loopBranchCounts, period}}`、断れば `{"refused": [問題]}`。`loopBranchCounts` は `{loop, count}` を周回の id の順に並べた配列 |
| `assignments` | 通れば `{"built": [TeamLegAssignment]}`（`JSONEncoder` の形）、断れば `{"refused": [問題]}` |
| `fairness` | 作った割り当てに対する `checkRelayFairness`。作れなかったときは `null` |
| `naiveFairness` | ForkingPropertyTests の `naiveRotation` の割り当てに対する `checkRelayFairness`。`forkingProblems` が空でないときは `null` |

`courses` 以降は、`event` を読み直した Event から計算している（Rust が同じ JSON を読んで計算するので、出発点をそろえる）。

`courses` の一つは `{"course", "count", "isTruncated", "codes"}` で、`codes` は列挙した変化ごとの `variationCode`。`variations(of:)` が投げたときは `{"course", "error"}` になる。はじめは変化ごとに `variationName` と `Variation` そのものも書いたが、ファイルが 14.8 MB になり 10 MB を超えたので、レッグのコースもビッグコースと同じく数・`isTruncated`・`variationCode` だけにした。変化の名前と `Variation` の形は、`tests/forking.rs` と `tests/forking_property.rs` が確かめる。

公平さは `{"problems": [問題], "legCounts": [{"team", "legs": [{"from", "to", "count"}]}]}`。チームは id の順、区間は Swift の `DirectedLeg` の `<`（出発・到着の id の順）に並べる。

問題は、Swift の case の名前を `kind` に、値をそれぞれのキーに、`message`・`message(in:)` の文を `message` に持つオブジェクト。`ForkNeighbours` は `{"predecessors", "successors"}` で、どちらも Swift の `Boundary` の `<` で並べ、`none` を `null`、コントロールを id の文字列で書く。

| 型 | `kind` と値のキー |
|---|---|
| `ForkingError` | `unknownFork`・`containsItself`・`stillReferenced`（`fork`） |
| `ForkingProblem` | `invalidForks`（`error`）、`unknownFork`（`course`・`fork`）、`tooDeep`（`course`・`depth`・`limit`）、`forkWithoutBranches`（`fork`）、`loopWithoutBranches`・`emptyLoopBranch`（`loop`） |
| `ShapeRuleViolation` | `ambiguousNeighbours`（`course`・`fork`・`neighbours`）、`inconsistentNeighbours`（`fork`・`occurrences`）、`repeatedOnPath`（`course`・`fork`・`times`） |
| `RelayProblem` | `notARelayClass`・`noTeams`、`legWithoutCourse`・`unknownCourse`（`leg`）、`model`（`problem`）、`shape`（`violation`）、`indivisible`（`fork`・`runners`・`branches`）、`undetermined`（`fork`・`outer`） |
| `FairnessProblem` | `missingLeg`・`duplicateLeg`・`wrongCourse`・`unknownVariation`（`team`・`leg`）、`differentLegs`（`team`・`reference`） |

### scenes.json

最上位は `{"scenes": [...]}`。場面は次の五つで、この順に並ぶ。

| `name` | 中身 |
|---|---|
| `sample` | 版 8 の見本の Event（版 11 の形で書く）。分岐と周回を持つ `course-r` と、経路に沿って測るレッグ（`course-a`・`course-b` の `leg-32-f1`）を含む |
| `long` | 二つの枝の分岐のあとに、二つの枝の周回 |
| `butterfly` | 枝の長さが違う二つの枝の周回 |
| `nested` | 分岐の枝の中に分岐を入れ子にし、そのあとに三つの枝の周回（変化は 18） |
| `many` | 二つの枝の分岐を 10 並べたコース（変化は 1024 で上限を超える）を、3 チーム・2 レッグのリレーに割り当てたもの |

場面は `{"name", "event", "roundTrips", "courses"}` で、`event` と `roundTrips` は `relay-cases.json` と同じ意味。`courses` の一つは次のキーを持つ。

| キー | 中身 |
|---|---|
| `course`・`count`・`isTruncated` | `variations(of:)` のコースの id・数・上限を超えたか |
| `variations` | 上限を超えないとき、変化ごとの `{code, name, variation}`（`variationCode`・`variationName`・`Variation`） |
| `codes` | 上限を超えたとき、変化ごとの `variationCode` だけ |
| `output` | `outputVariations(of:)` の `{enumerationWasTruncated, variations}` |
| `summaries` | `output` の変化ごとの `summary(of:_:)`。`{variation, name, code, course, controlCodes, numbers, legs, length}` で、`course` は平らにした Course（元のコースの `legs` を持つ）、`numbers` は番号の無い所が `null`、`legs` は `{from, to, length}`、長さは `{millimetres, metres}` |

## 比べ方

Rust は件ごとに `event` を `ProjectFormat::decode` で読み、同じ形の JSON の値を作って、`tests/support/mod.rs` の `first_difference`（`same_normalized_json` と同じ決まり）で比べる。オブジェクトはキーの集合と値、配列は順のまま、文字列・真偽・`null` は完全に等しい。許容は足さない。違ったら種と、最初に違った場所を出して落ちる。`roundTrips` が偽の件は、種を出して比べから外す（今は 0 件）。

`scenes.json` は、場面の `roundTrips` が真であることを確かめてから、長さのほかを同じ決まりで比べる。長さは小数なので分けて比べる。経路に沿って測らないレッグは `f64::to_bits` で完全に等しいことを、経路に沿って測るレッグ（`Leg::measures_along_path`）は弧長の表を通るので相対 1e-9 以内を求める。コースの長さは、そのコースに経路に沿って測るレッグが一つでもあれば相対 1e-9、無ければ `f64::to_bits` で比べる。今は完全に等しく比べる値が 726、許容つきで比べる値が 8 で、許容つきの値が 0 になったらテストが落ちる。

## 大きさ

`relay-cases.json` は 6,196,359 バイト、`scenes.json` は 123,794 バイト。`relay-cases.json` の中身の数は次の通り。

| 項目 | 数 |
|---|---|
| 件 | 400（`roundTrips` が偽の件は 0） |
| コース | 857（うちビッグコース 65、`isTruncated` が真 39） |
| 列挙した変化 | 72,717 |
| リレーの計画が通った件・断った件 | 71・329 |

```bash
jq '[.cases[].courses | length] | add' fixtures/forking/relay-cases.json
jq '[.cases[].courses[].count // 0] | add' fixtures/forking/relay-cases.json
```
