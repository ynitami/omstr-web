# W4c の報告

分岐と周回のページ（構成の木・木のメニュー・画面に描くもの・バリエーション）、クラスと割り当てのページ（クラスの行・リレーの走・割り当ての表・作れない理由・クラスの付け替え）、検査の結果の案内（規則セットの行と知らせ・所見の群と行・所見から行き先・上の帯と目次の点と注意の数・地図の所見の印）。

## 引き継ぎ

終わった。完了条件の 1〜10 を満たした（6 の `scripts/build-deploy.sh` は W4b-1・W4b-2 と同じく npm の公開日の制限に当たったので、残りの段を同じ手順で流した。「未検証」に書いた）。

pnpm はどのコマンドも `MISE_PNPM_VERSION=10.34.10` を付けて流した。

## 持ち込み

ゴールプロンプトの表のとおり、入れたコミットは無い。Swift 版は ddcd252 をそのまま読んだ（`tmp/swift/ddcd252`）。表の 79cdb4a の紙の知らせの行と `.printArea` の腕は、W3c が入れた Rust の `finding_rows` と `go_to` をそのまま使った。

## 完了条件ごとの結果と根拠

### 1. 振り分けの一覧と照合

`docs/test-port/W4c.md` に 106 の鍵（W4a-1 34・W4b-1 33・上流の 6・7 ファイルの 33 メソッド）を一度ずつ置いた。

| 行き先 | 数 |
|---|---|
| この段の流れ（35 の Playwright のテスト） | 83 |
| 書き写した（Rust） | 0 |
| 上流で済み | 5 |
| 後の段 | 4 |
| 不要 | 0 |
| 1 の行に出るメソッド | 14 |

```bash
node web/tests/support/testPortCheckW4c.mjs --results tmp/W4c/results.json --listed tmp/W4c/rust-listed.txt --ignored tmp/W4c/rust-ignored.txt --webkit-skips-before tmp/W4c/webkit-skips-before.txt
```

```
webkit skipped: 16 (before 16)
input: W4a-1 34, W4b-1 33, W4a-2 0, W4b-2 0, upstream 6, methods 33 = 106 keys (14 methods named by a row)
placed: 106 (flows 35 rows, copied 0, done upstream 5, later 4, unneeded 0, named by a row 14); other files 6
testPortCheckW4c: ok
```

結果の JSON（`tmp/W4c/results.json`）は、d8ada3a で Chromium と WebKit の全 spec を一度に流したもの。expected 724・skipped 20・unexpected 10・flaky 0。落ちた 10 件の内訳は次のとおり。

- PWA の更新の 2 つの spec（両方のブラウザ）と `release-build` の 2 件（Chromium）。`scripts/test.sh` が作るビルドが要るので、スクリプトの外では流せない（W4b-2 と同じ）。
- WebKit の `analysis-entry`・`analysis-page` の 4 件（時間切れ 60 秒）。この段はこの 2 つに触っていない。単独で流すと 8 件とも通った（`tmp/W4c/analysis-webkit-rerun.log`）。WebKit だけで全 spec を流し直すと、分析の 4 件も含めて 359 件が通り、落ちたのは PWA の 2 件だけだった（`tmp/W4c/webkit-all-2.log`）。流し直しのあいだのメモリは、空きが 27〜55%、スワップは約 18GB 使用（`tmp/W4c/webkit-all-2-memory.log`）。時間切れは、二つのブラウザを並列 5 で同時に流したときの機械の負荷によるものと見ている。最初の実行の trace は、単独の流し直しで出力のフォルダが消えて読めなかった。

壊し方（どれも `--doc` か `--w4a-1` に写しを渡して流した。写しは `tmp/W4c/check-breaks/`）:

| 壊し方 | 落ちた照合の文 |
|---|---|
| (i) 後の段の行の段を W4b にする | `"docs/test-port/W3c.md:97" goes to "W4b", which is not a stage after W4c` |
| (i) 流れの「残り」を段の名前の無い文にする | `leaves "残り: バリエーションごとの地図 PDF は後で", which does not name a later stage` |
| (ii) 流れの spec のファイルを、その題の無いファイルにする | `flow "TheBranchLengthNoticeIsShownUnderTheTree" is not in web/tests/editor-classes.spec.ts` |
| (iii) 流れを、この段で変えていない spec の題にする | `flow "UndoAndRedoFollowRust" lives in web/tests/editor-topbar.spec.ts, which this stage did not add or change` |
| (iv) 鍵が 4 つの行に 5 つ目を足し、「見る物」を空のままにする | `carries 5 keys but does not say what it sees for …`（5 鍵とも） |
| 入力の 2（W4a-1）の行を一つ消す | `"docs/test-port/W3c.md:131" is not a source key` |

確かめの 14: 四つの引数のどれかを欠くと `--<名前> is required` で落ちる（四つとも試した。`--results` を欠いたときの出力は `tmp/W4c/check-no-results.log`、終了コード 1）。

### 2. 両方のブラウザの流れと写し

足した・変えた spec の 47 件は、Chromium と WebKit の両方で通った（`tmp/W4c/webkit-new-1.log`、全 spec の結果の JSON）。写しは `tmp/W4c/screens/` に撮った。

| 写し | ファイル（`chromium-` と `webkit-` の両方） |
|---|---|
| 分岐と周回のページと木のメニュー | `forks-panels.png`・`forks-tree-menu.png` |
| 全体図と代表 | `forks-overview.png`・`forks-variation-a.png` |
| 選んだ変化の描き分け | `forks-variation-a.png` |
| クラスと割り当て（リレーの行を開いた所と割り当ての表） | `forks-panels.png`・`classes-team-rows.png` |
| 作れない理由の行 | `classes-refusal.png` |
| 検査のページ（規則の知らせ・注意と警告の群） | `rule-set-v1.png`・`rule-set-missing.png`・`findings-rows.png` |
| 所見から移った先 | `findings-go-control.png`・`findings-go-fork.png` |
| 地図の所見の印 | `finding-markers.png` |
| 上の帯と目次の点 | `rule-set-v1.png` |

### 3. 黙って誤らないための確かめと、わざと壊す確かめ

確かめの 1〜14 は、下の spec と照合で通った。わざと壊した確かめは、どれも壊した変更をコミットせず、戻したあとに同じテストが通ることを見た（壊したまま流したログは `tmp/W4c/breaks/<名前>.log`）。Rust を壊したものは wasm と dist を作り直してから流し、戻したあとも作り直した。

| 確かめ | 壊し方 | 落ちたテスト |
|---|---|---|
| 2 行の文 | 行の見出しを TypeScript で組み、コースの名前（括弧の中）を落とす | `editor-findings-rows` の TheFindingsPageGroupsWarningsAndNoticesWithTheirCoursesAndDestinations |
| 2 行の文 | 注意の群と警告の群の順を入れ替える | 同上 |
| 3 行き先 | `go_to` で `destination.course` を見ない | `editor-findings-go` の AFindingOfAnotherCourseNamesThatCourseAndSwitchesToIt・AWhiteNoticeGoesToStage3AndSelectsTheHandEdit |
| 3 行き先 | `focus` で地図を寄せない | `editor-findings-go` の ALegFindingSelectsTheLegAndBringsItIntoView |
| 4 印 | 全コースの所見から印を作る | `editor-finding-markers` の MarksTheMapOnlyWhereALegMeetsAFeature |
| 5 規則セット | 検査をいちばん新しい規則セットで回す | `editor-rule-set` の AVersionOneProjectStaysOnVersionOneAndIsToldAboutVersionTwo・SwitchingToVersionTwoIsUndoableAndKeptOnReopen |
| 5 規則セット | 閉じたことを端末に保存する | `editor-rule-set` の ClosingTheRuleSetNoticeLeavesTheDocumentAndComesBackOnReopen |
| 6 木の編集 | 枝を動かす一つの編集を二つの編集に分ける | `editor-forks` の EveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen・TheBranchMenuMovesAndRemovesBranchesAndThePlusMenuInsertsForks |
| 6 木の編集 | 取り消しで `forks` だけを戻さない | `editor-forks` の EveryForkEditUndoesAndRedoesAndSurvivesSaveAndReopen（「取り消し 4」） |
| 7 描き分け | ほかの枝を不透明度 1 で描く | `editor-forks` の ClickingControlsIntoEachBranchMakesTwoVariationsAndTheChosenBranchIsSolid（最大の不透明度が 0.75 を超えた） |
| 8 確定 | クラスの名前を `input` のたびに変える | `editor-classes` の AClassIsAddedRenamedOnCommitGivenACourseAndDeletedWithUndo |
| 9 理由の 1 行 | 省略の CSS を外す | `editor-classes` の TheAssignmentRefusalIsOneLineUnderTheBuildButton（高さが 20 px を超えた） |
| 11 分割の知らせ | 分割の知らせを空で渡す | `editor-findings-rows` の ASplitRangeOnNoSheetIsANoticeRowAndIsCounted |
| 12 コースを替えたとき | 検査の結果が替わるまで印を作り直さない | `editor-finding-markers` の MarksTheMapOnlyWhereALegMeetsAFeature |
| 13 今のコースの所見 | 枝の長さの知らせに全コースの所見を平らにして渡す | `editor-forks` の TheBranchLengthNoticeIsShownUnderTheTree（知らせが 2 件になった） |

確かめの 7 は、重ね描きの canvas の画素を読んで見た（Chromium と WebKit の両方）。ほかの枝の円の周りは不透明度が 0 より大きい画素が 10 を超え、最大が 0.75 未満。選んだ枝の円の周りは 0。ほかの枝のコントロールを押すと、その変化に替わり、ほかの枝の円の位置が入れ替わる。

確かめの 8 で、欄を離れたときの扱いは「文書の名前に戻す」にした（下の「推奨案で決めたこと」）。

### 速さ（確かめ 10）

`chromium-timing` の組を、段の始め（56d82a0 を別の作業フォルダに出して組み立てた。`tmp/W4c/timing-start.log`）と終わり（d8ada3a。`tmp/W4c/timing-head.log`）で 1 回ずつ流した。どちらも 17 件が skip されずに通った。値は「1 回の仕事」の中央値。線（多の段 16 ms、`editor-grip-cost` は 40 ms）は変えていない。所見の印は `drawFrame` の中の重ね描きで描く。ただし、測りの場面にレッグの所見があるかは確かめていない（見送った minor のとおり）。

| 組 | 操作 | 段 | 始め（56d82a0）の中央値 ms | 終わり（HEAD）の中央値 ms |
|---|---|---|---|---|
| bend | drag-bend | few | 3.0 | 3.2 |
| bend | drag-bend | mid | 5.3 | 5.3 |
| bend | drag-bend | many | 8.8 | 9.0 |
| bend | hover | few | 1.6 | 1.8 |
| bend | hover | mid | 2.2 | 2.4 |
| bend | hover | many | 6.2 | 6.3 |
| bend | pan | few | 1.1 | 1.1 |
| bend | pan | mid | 1.3 | 1.3 |
| bend | pan | many | 4.3 | 4.3 |
| bend | zoom | few | 1.4 | 1.4 |
| bend | zoom | mid | 1.7 | 1.7 |
| bend | zoom | many | 5.3 | 5.1 |
| card | drag-bend | few | 3.0 | 3.1 |
| card | drag-bend | mid | 5.2 | 5.4 |
| card | drag-bend | many | 9.0 | 9.2 |
| card | drag-control | few | 4.1 | 4.2 |
| card | drag-control | mid | 7.9 | 7.9 |
| card | drag-control | many | 10.7 | 11.5 |
| card | hover | few | 1.6 | 1.9 |
| card | hover | mid | 2.3 | 2.4 |
| card | hover | many | 6.0 | 6.2 |
| card | pan | few | 1.1 | 1.1 |
| card | pan | mid | 1.5 | 1.4 |
| card | pan | many | 4.7 | 4.7 |
| card | row-click | few | 0.5 | 0.5 |
| card | row-click | mid | 0.5 | 0.5 |
| card | row-click | many | 0.9 | 0.8 |
| card | zoom | few | 1.4 | 1.5 |
| card | zoom | mid | 1.6 | 1.7 |
| card | zoom | many | 5.8 | 5.7 |
| grip | drag-custom | few | 2.2 | 2.3 |
| grip | drag-custom | mid | 2.3 | 2.4 |
| grip | drag-custom | many | 2.8 | 3.1 |
| grip | drag-handle | few | 3.2 | 3.4 |
| grip | drag-handle | mid | 5.4 | 5.8 |
| grip | drag-handle | many | 7.2 | 7.5 |
| grip | drag-plus | few | 3.1 | 3.5 |
| grip | drag-plus | mid | 6.8 | 6.9 |
| grip | drag-plus | many | 13.2 | 13.6 |
| grip | edge-scroll | few | 2.8 | 2.9 |
| grip | edge-scroll | mid | 3.6 | 3.6 |
| grip | edge-scroll | many | 6.5 | 7.0 |
| grip | hover-grips | few | 1.9 | 2.2 |
| grip | hover-grips | mid | 2.3 | 2.7 |
| grip | hover-grips | many | 5.8 | 5.9 |
| grip | trace | few | 2.1 | 2.2 |
| grip | trace | mid | 2.6 | 2.7 |
| grip | trace | many | 5.7 | 6.0 |
| bend | trace（early） | few | 2.2 | 2.3 |
| bend | trace（late） | few | 2.2 | 2.3 |
| bend | trace（early） | mid | 2.5 | 2.7 |
| bend | trace（late） | mid | 2.6 | 2.7 |
| bend | trace（early） | many | 5.9 | 6.1 |
| bend | trace（late） | many | 5.7 | 5.9 |


多の段の差は、いちばん大きいコントロールを引く操作で +0.8 ms。

### 4. 全テストのスクリプトと WebKit の繰り返し

```bash
OMSTR_SPECS="tests/editor-forks.spec.ts tests/editor-classes.spec.ts tests/editor-rule-set.spec.ts tests/editor-findings-go.spec.ts tests/editor-finding-markers.spec.ts tests/editor-findings-rows.spec.ts tests/editor-every-course.spec.ts tests/editor-findings.spec.ts tests/editor-page-form.spec.ts tests/editor-outline.spec.ts tests/editor-topbar.spec.ts tests/editor-pages.spec.ts tests/canvas-compositor.spec.ts tests/canvas-overlay.spec.ts tests/canvas-pick.spec.ts tests/canvas-scenes.spec.ts tests/canvas-session.spec.ts tests/canvas-unmasked.spec.ts tests/canvas-white.spec.ts tests/analysis-entry.spec.ts tests/editor-bend-cost.spec.ts tests/editor-card-cost.spec.ts tests/editor-grip-cost.spec.ts" OMSTR_TEST_OUT="$PWD/tmp/W4c" scripts/test.sh
```

b60b6ee の作業ツリーで通った（`tmp/W4c/test-sh.log`）。Rust・lint・型検査・構成図・コメント・リポジトリの決まり・ビルドは絞らずに流れた。Playwright は WebKit 106 件、Chromium 106 件、`chromium-timing` 17 件がすべて通った。絞った spec は、足した・変えた spec に、変えた部品（上の帯・目次・重ね描き・検査のページ）を使う spec と速さの 3 つを足したもの。

足した・変えた 9 つの spec を `--repeat-each=3` で流した。Chromium 141 件、WebKit 141 件がすべて通った（`tmp/W4c/repeat-chromium.log`・`repeat-webkit.log`）。

### 5. Linux の WebKit

始める前の `df -h .` の空きは 47GB。W4b-fix の手順（`tmp/W4b-fix-linux/run.sh` を `tmp/W4c/linux/run.sh` に写した物）で、colima の `mcr.microsoft.com/playwright:v1.66.0-noble`（`@playwright/test` と同じ 1.66.0）に b60b6ee の作業ツリーを読ませ、足した・変えた 9 つの spec を並列 2 で流した。47 件すべて通った（`tmp/W4c/linux/run.log`）。

```bash
docker run --rm --ipc=host -v "$PWD":/src:ro -v "$PWD/tmp/W4c/linux/out":/out -v "$PWD/tmp/W4c/linux":/scripts:ro -e JOBS=2 mcr.microsoft.com/playwright:v1.66.0-noble sh /scripts/run.sh <9 つの spec> --reporter=line
```

### 6. 配信のビルド

`scripts/build-deploy.sh` は Rust と wasm の段を通り、「npm の依存」の段で止まった（`tmp/W4c/build-deploy.log`）。W4b-1・W4b-2 と同じく、npx が pnpm 10.34.10 を取りに行き、npm の公開日の制限に当たった。制限は変えていない。残りの二つの段（`install --frozen-lockfile` と `run build`）は、手元の同じ版の pnpm で流して通した（`tmp/W4c/build-deploy-rest.log`）。

| | W4b-2 | W4c |
|---|---|---|
| `web/dist` の大きさ | 12MB | 12M |
| ファイルの数 | 27 | 27 |

`omstrEditorProbe` を含むファイルと地図のファイルは、`web/dist` に無かった（`grep -rl` と `find` で 0 件）。

### 7. 型と構成図

`wasmTypes.ts` は `OMSTR_WRITE_WASM_TYPES=1 cargo test -p omstr-wasm --lib` で作り直した（0594d13）。`node scripts/architecture.mjs` を流したが、`docs/architecture.md` は変わらなかった。部品の一覧は `web/src/editor` の単位で並ぶので、足したページのファイルは図を変えない。食い違いの確かめは、条件 4 の中で通った。

### 8. profiles

条件 4 のあと、`tmp/W4c/profiles` は無かった。

### 9. 作業ツリー

最後のコミットのあと、`git status --short` は空（`tmp/` は除く）。

## 足した・変えたテスト

足した spec:

| spec | テストの数 | 移した物 |
|---|---|---|
| `editor-findings-rows.spec.ts` | 4 | 検査のページの群と行、空のときの文、上の帯と目次の数、分割の知らせ（確かめの 2・11） |
| `editor-findings-go.spec.ts` | 6 | 行き先の種類ごとの移り先、ほかのコースの所見、コースを替えたときの行き先の名前（確かめの 3・12） |
| `editor-finding-markers.spec.ts` | 1 | 印の位置と、ほかのコースだけの所見で印が出ないこと（確かめの 4・12） |
| `editor-rule-set.spec.ts` | 5 | RuleSetNoticeTests の 4 メソッドと、アプリに無い規則セット（確かめの 5） |
| `editor-forks.spec.ts` | 13 | ForkEditingUITests・ForkTreeWindowTests の分岐の木（確かめの 6・7・13） |
| `editor-classes.spec.ts` | 6 | SheetAndClassPagesTests と ForkEditingUITests のリレー・一斉スタート（確かめの 8・9） |

共有の部品として `web/tests/support/findingsScenes.ts` を足した。

変えた spec（どれも、検査の結果の JSON の形が Worker の行から `EveryCourseFindings` に替わったことによる）:

| spec | 前の `expect` | 後の `expect` | 根拠 |
|---|---|---|---|
| `editor-every-course.spec.ts` | `expect(shown.findings).toBe(2)` | `expect(shown.lists.every_course.length).toBe(2)` | 所見の数はコースをまたいで一つにまとめた数（Swift の `EveryCourseFindingsTests`） |
| 同上 | `expect({ findings: shown.findings, sheetNotices: shown.sheetNotices }).toEqual({ findings: 2, sheetNotices: 1 })` | `expect({ findings: shown.lists.every_course.length, sheetNotices: shown.lists.sheet_notices.length }).toEqual({ findings: 2, sheetNotices: 1 })` | 同上 |
| 同上 | `expect((await checked(pane)).findings).toBe(0)` | `expect((await checked(pane)).lists.every_course.length).toBe(0)` | 同上 |
| 同上 | `rows()` が行の `text` と `destination.location` を読み、Swift の所見と文と位置を比べる | `firstFindings()` が各所見の `message` と `location` を読み、同じ許しの幅で比べる | 行の文は画面の側の Rust が作るようになった。Worker の結果は所見そのもの |
| `editor-findings.spec.ts` | `report.warnings` を上の帯の「警告 n」と比べる | `mapState().findings.warnings` を比べる | 警告の数は Rust の `total_warnings` が作る |
| `editor-page-form.spec.ts` | `PAGES_BUILT_FROM_THE_FORM` が 5 ページ | 分岐と周回（`forks`）とクラスと割り当て（`classes`）を足して 7 ページ | 決めたこと 4 |

Rust のテスト `omstr-wasm/tests/every_course.rs` と `every_course_underlays.rs` は、戻り値の形を `{lists, missingDescription, stages}` に合わせた。findings の数の比べは `lists.every_course` の長さと警告の数に、sheetNotices の比べは `lists.sheet_notices` の長さに替えた。比べる値は変えていない。

テストを緩めた・消した物は無い。

## 推奨案で決めたことと採らなかった案

- 所見の行・上の帯の題・注意の数・地図の印・分岐の木の下の枝の長さの知らせは、描くたびに画面の側の Rust（`CanvasSession`）が、Worker から受け取った全コースの所見と今のコースから作る。Worker は全コースの所見と白・シート・分割・紙の知らせを `EveryCourseFindings` の JSON で返すだけにした。採らなかった案: Worker で行まで作っておく形。検査を頼んだときのコースで行と印が固まり、コースを替えたときに作り直せない（確かめの 12・13）。
- 今のコースの所見は `DocumentState::current_course_findings` の一つで作り、印（`finding_markers`）と枝の長さの知らせの両方がそれを使う（確かめの 13）。
- 古い `finding_json.rs`（Worker の JSON を TypeScript が読む形）は消した。`findingsPage.ts` の行と帯の文を TypeScript で組む形は残していない（決めたこと 2）。
- クラスの名前は Enter で確定したときだけ変える。欄を離れたら文書の名前に戻す。Swift の `ClassRow` は `TextField` の `onCommit` で変え、確定せずに離れた打ちかけの文字は次に描き直すと文書の名前に戻るので、Web 版も離れたときに戻す形にした。採らなかった案: 離れたときにも確定する形。打ちかけの文字が知らないうちに取り消しの一手になる。
- 検査のページの警告の群の数は、Swift の `FindingsList` のとおり「注意の行を除いた残りのうち警告の行の数」にした。注意の行を先に並べる。
- testid は Swift の識別子にそろえた（`structure-add`・`structure-branch-length`・`course-display`・`class-relay-<名前>`・`relay-leg-<n>`・`relay-leg-count`・`class-menu-<名前>`・`assignment-menu-<n>`・`assignment-reasons`・`assignment-build`）。
- Web 版には新しいプロジェクトを作る口が無いので、RuleSetNoticeTests の「新しいプロジェクトは今の規則セット」の流れは、今の規則セット（v2）の合成の計画を取り込む形で確かめた。
- 検査が終わると分岐と周回のページを描き直すので、開いていた行のメニュー（`details`）と木の右クリックのメニューが指の下で閉じていた。描き直す前に開いていたメニューを覚えて開き直す形にした。採らなかった案: テストの側で検査が終わるのを待ってからメニューを開く形。人が編集の直後にメニューを開くと、やはり閉じる。
- 速さの線は変えていない（決めたこと 6）。

## 持ち主の確認

開く場所は W4a-1 の報告の「持ち主の確認」と同じ（`pnpm --dir web dev` で `http://localhost:5173/projects.html`）。

| 確かめること | 操作 | 見るもの |
|---|---|---|
| 分岐の木の編集と木のメニュー | 分岐のあるコースを開き、目次の「分岐と周回」で木を出す。枠の「＋枝」、枝の行の …（↑ 上へ・↓ 下へ・枝を消す）、枠の …（この分岐を外す・周回をやめる）、コントロールの丸を右クリック（後に新しい分岐・周回をつくる…・このコースから外す） | どの操作も ⌘Z 一つで戻る。循環する分岐を入れようとすると文書が変わらず、理由の文（「自分自身」を含む）がページの上に出る |
| 選んだ変化の描き分けの見え方 | 段階 2 で分岐のあるコースのバリエーションの行を押す。ほかの枝のコントロールを地図で押す | ほかの枝の円とレッグが薄い紫の破線で描かれ、選んだ枝は濃い。押した枝に代表が替わり、描き分けが入れ替わる（写し `tmp/W4c/screens/*-forks-variation-a.png`） |
| クラスの名前の確定と割り当ての表 | 段階 4 の「クラスと割り当て」でクラスの名前を打ち、Enter で確定する。打ちかけで別の欄に移る。リレーのクラスを開き「割り当てを作る」 | 確定で取り消しが一つ増え、打ちかけで離れると元の名前に戻る。表の行は「番号・1 走の変化・2 走の変化」。行の … で「クラスを R2 に変える」 |
| 作れない理由の 1 行 | リレーの走数を 3 にする（枝が 2 本の分岐） | 「割り当てを作る」の下に「作れません: …」が 1 行で出て、はみ出す分は省略される。指を置くと全文が出る |
| 所見から移った先 | 上の帯の「検査」から検査のページを開き、行を押す | コントロール・レッグはカードが開いて地図がその点に寄る。分岐は木の枠が色付きになる。リレーのクラスは割り当てのクラスになる。白の手修正は段階 3 で選ばれる。ほかのコースの行はそのコースに替わる |
| 規則セットの知らせと点 | 版 1 の規則セットの計画を開く | 上の帯・目次・検査のページに点と「新しい v2 があります」が出る。「v2 にする」で所見が増え、⌘Z 一つで戻る。「閉じる」で点が消え、開き直すと戻る |

## 計画への追記

Swift 版と違えた規則と理由:

- 規則セットの知らせを閉じたことは、編集のページを開いている間だけ持つ（決めたこと 3 のとおり。Swift 版も開き直すと戻す）。
- 新しいプロジェクトを作る口が Web 版に無いので、「新しいプロジェクトは今の規則セット」は、今の規則セットの計画を取り込んで確かめた。
- クラスの名前の欄を確定せずに離れると、文書の名前に戻す（Swift 版は描き直したときに戻る）。

足したキーとメニューの対応表（W4a-1 の対応表の形）:

| 項目 | キー | 置き場所 |
|---|---|---|
| 枝を足す | なし | 分岐・周回の枠の「＋枝」 |
| この分岐を外す・周回をやめる | なし | 枠の … のメニュー |
| ↑ 上へ・↓ 下へ・枝を消す | なし | 枝の行の … のメニュー |
| 最後に分岐を入れる・ほかの分岐を入れる | なし | 「分岐と周回」の題の横の ＋ のメニュー |
| 置き場所をコースの最後に戻す | なし | 置き場所の行の「最後に戻す」 |
| 後に新しい分岐・周回をつくる…・このコースから外す ほか | 地図の右クリックのメニューと同じ（このコースから外すは ⌫） | 木のコントロールの丸の右クリックのメニュー（項目は Rust の `tree_control_menu`。地図の右クリックのメニューと同じ命令） |
| クラスを消す | なし | クラスの行の … のメニュー |
| クラスを X に変える | なし | 割り当ての表の行の … のメニュー |
| v2 にする・閉じる | なし | 検査のページの規則セットの行 |

## 次の段へ

- W4d が白・シート・分割・印刷範囲のページを作るとき、所見の行き先は `session.go_to_finding(id)` が返す `FindingArrival`（`focus` と `assignmentClass`）と、Rust の `go_to` が開くページ（`destination_page`）で決まる。白の手修正は `selected_mask_edit`、シートの窓は `show_paper`、分割範囲と印刷範囲は今は段階とページを開くだけで、選ぶ物は W4d がページを作るときに足す。
- 分岐と周回のページは、描き直す前に開いていた行のメニューを開き直す。ほかのページ（下絵・コースの設定など）は、検査が終わったときの描き直しの鍵に検査の結果が入っていないので閉じないが、鍵に検査の結果を入れるページを足すときは同じ形が要る。
- `tmp/W4c/breaks/` に壊す確かめの記録が残る。消していない。

## 未検証

- `scripts/build-deploy.sh` を最後まで一度に通すこと（W4b-1・W4b-2 と同じ npm の公開日の制限）。埋めるには、制限より前に出た pnpm の版を使うか、制限を外した環境で流す
- 速さの測りの場面にレッグの所見があり、印を描く仕事が測られていること。埋めるには、速さの spec の場面に印の出る所見を足す（速さの spec の操作を変えるので、司令塔の判断が要る）
- 全 spec を二つのブラウザで同時に流したときの WebKit の分析のページ 4 件の時間切れの trace（流し直しで消えた）。WebKit だけの全 spec では通っている

## コミットの件名と変更ファイルの一覧

- 1d35568 Start W4c with the test port table and its check
  - `docs/test-port/W4c.md`
  - `web/tests/support/testPortCheckW4c.mjs`
- 0594d13 Build the findings, forks and classes pages on Rust answers
  - `core/crates/omstr-edit/src/document_state/finding_rows.rs`
  - `core/crates/omstr-edit/src/finding_summary.rs`
  - `core/crates/omstr-edit/src/mask_notices.rs`
  - `core/crates/omstr-edit/src/paper_notices.rs`
  - `core/crates/omstr-edit/src/sheet_notices.rs`
  - `core/crates/omstr-edit/src/split_notices.rs`
  - `core/crates/omstr-rules/src/crossing_checker.rs`
  - `core/crates/omstr-rules/src/map_feature.rs`
  - `core/crates/omstr-wasm/src/canvas.rs`
  - `core/crates/omstr-wasm/src/canvas/class_page.rs`
  - `core/crates/omstr-wasm/src/canvas/editor.rs`
  - `core/crates/omstr-wasm/src/canvas/findings_page.rs`
  - `core/crates/omstr-wasm/src/canvas/fork_page.rs`
  - `core/crates/omstr-wasm/src/canvas/pages.rs`
  - `core/crates/omstr-wasm/src/canvas/probe.rs`
  - `core/crates/omstr-wasm/src/canvas/views.rs`
  - `core/crates/omstr-wasm/src/every_course.rs`
  - `core/crates/omstr-wasm/src/finding_json.rs`
  - `core/crates/omstr-wasm/src/lib.rs`
  - `core/crates/omstr-wasm/tests/every_course.rs`
  - `core/crates/omstr-wasm/tests/every_course_underlays.rs`
  - `docs/reports/W4c.md`
  - `web/editor.html`
  - `web/src/canvas/mapRenderer.ts`
  - `web/src/canvasCheck/main.ts`
  - `web/src/editor/classesPage.ts`
  - `web/src/editor/editor.ts`
  - `web/src/editor/editorChrome.ts`
  - `web/src/editor/findingsPage.ts`
  - `web/src/editor/forksPage.ts`
  - `web/src/editor/outline.ts`
  - `web/src/editor/sessionAnswers.ts`
  - `web/src/editor/wasmTypes.ts`
  - `web/src/heavy/protocol.ts`
  - `web/tests/editor-every-course.spec.ts`
  - `web/tests/editor-finding-markers.spec.ts`
  - `web/tests/editor-findings-go.spec.ts`
  - `web/tests/editor-findings-rows.spec.ts`
  - `web/tests/editor-findings.spec.ts`
  - `web/tests/editor-page-form.spec.ts`
  - `web/tests/editor-rule-set.spec.ts`
  - `web/tests/support/canvasScenes.ts`
  - `web/tests/support/findingsScenes.ts`
  - `web/tests/support/mapPage.ts`
- d8ada3a Check the fork and class pages through their flows
  - `web/editor.html`
  - `web/src/editor/forksPage.ts`
  - `web/tests/editor-classes.spec.ts`
  - `web/tests/editor-forks.spec.ts`
- b60b6ee Take the overview and refusal screens in the fork and class flows
  - `web/tests/editor-classes.spec.ts`
  - `web/tests/editor-forks.spec.ts`
- （このコミット）Write the W4c report
  - `docs/reports/W4c.md`
