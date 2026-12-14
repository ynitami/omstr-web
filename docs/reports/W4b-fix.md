# W4b-fix: main の Linux の WebKit で落ちた 2 件を直す

## 困っていたこと

main の push の CI（run 49311389577）は Linux の WebKit だけを流す。W4b の段で足したテストが 2 件落ち、本番の配信が止まっていた。PR の CI は Chromium だけを流すので、PR では見つからなかった。手元の macOS の WebKit では 2 件とも通る。

| テスト | 落ち方 |
|---|---|
| `editor-handles.spec.ts` の `TheCurveToolBendsALegWhereItIsGrabbed` | 曲げ点は 2 つできたが、(66, −32) から 0.05 mm 以内のものが無い |
| `editor-page-form.spec.ts` の `ThePageFormKeepsRowsAndLabelsInsideTheColumn` | コースの設定のページで、コース名の入力（`course-name`）が列の外にはみ出した |

Linux の WebKit で再現した。手元の colima で `mcr.microsoft.com/playwright:v1.66.0-noble`（`@playwright/test` と同じ 1.66.0）を動かし、リポジトリの写しで依存を入れ直し、2 件を流した。2 件とも CI と同じ形で落ちた（`tmp/W4b-fix-linux/before.log`）。流した手順は `tmp/W4b-fix-linux/run.sh`。

### コース名の入力は実装の不具合

同じコンテナで、使い捨ての spec で寸法を読んだ（`tmp/W4b-fix-linux/probe.log`、spec は `tmp/W4b-fix-linux/probe-done/`）。

| 物 | 左 px | 右 px | 幅 px |
|---|---|---|---|
| 横の列（`sidebar`） | 151 | 451 | 300 |
| 値の欄（`.form-value`） | 265.5 | 427.5 | 162 |
| コース名の入力 | 265.5 | 477.5 | 212 |

入力は `size` が既定の 20 で、字体は `16px -webkit-standard` のまま。幅は字体の文字幅から決まるので、Linux の字体では 212 px になり、162 px の値の欄から列の外へ 26 px はみ出す。値の欄の選び欄と範囲の入力には `min-width: 0; max-width: 100%` があるが、文字の入力には無かった。Linux の WebKit（Epiphany など）で開いた利用者も同じ画面になるので、実装を直した。

### 曲線の道具はテストの側の許しの幅

同じ使い捨ての spec で、ページが受け取った指の位置を記録した。Linux の WebKit は、Playwright が送る指の位置の端数を切り捨てて渡す。

| 送った位置 | ページが受け取った位置 |
|---|---|
| 押す (940.5, 393) | (940, 393) |
| 途中 (943.125, 398.25) | (943, 398) |
| 放す (961.5, 435) | (961, 435) |

掴む位置が 0.5 px（この拡大率で約 0.083 mm）左にずれ、レッグの別の所を掴んだことになる。できた曲げ点は (65.942, −32.038) で、(66, −32) から 0.069 mm 離れた。CI の trace に残った曲げ点も同じ値だった。macOS の WebKit と Chromium は端数のまま渡すので、ずれない。

実装は受け取った位置どおりに曲げている。利用者の指も端数の無い位置でしか届かないので、1 px より細かいずれは利用者には見えない。持ち主の方針「安定してテストが通る閾値にした方が良さそう」に沿って、テストの許しの幅を直した。

## 変えたこと

| ファイル | 前 | 後 |
|---|---|---|
| `web/editor.html` | `.form-value` の中で幅を欄に収めるのは選び欄と範囲の入力だけ | 文字の入力（`input[type=text]`）も `min-width: 0; max-width: 100%` で値の欄に収める |
| `web/tests/editor-handles.spec.ts` | 引いた先の曲げ点を 0.05 mm 以内で比べる | 取っ手の表示の拡大率（`GRIP_VIEW`、6 pt/mm）で 1 pt にあたる約 0.167 mm 以内で比べる（`ONE_SCREEN_POINT_AT_GRIP_VIEW`） |

数字の入力（`number-field`）は幅 64 px を持つので、見た目は変わらない。

## 足した・変えたテスト

| ファイル | 変えたこと | 理由 |
|---|---|---|
| `editor-handles.spec.ts` の `TheCurveToolBendsALegWhereItIsGrabbed` | 引いた先の曲げ点の許しの幅を 0.05 mm から、取っ手の表示の拡大率で 1 pt（約 0.167 mm）に広げた。もとの曲げ点（`BEND_AT`）の比べ（0.05 mm）・曲げ点の数・取り消しの名前は変えていない | Linux の WebKit は指の位置の端数を切り捨てる。掴む位置が最大 1 pt ずれ、曲げ点が 0.069 mm 離れた。1 pt の幅は、ブラウザが指の位置を丸める大きさに合わせた。引いた量は 7.8 mm で、許しの幅はその約 2% |

`editor-page-form.spec.ts` は変えていない。CSS を直す前は Linux の WebKit で落ち、直したあとは通る。足したテストは無い。

## 確かめ

直したあと、Linux の WebKit（同じコンテナ）で流した（`tmp/W4b-fix-linux/after.log`・`after2.log`）。

| 流したもの | 結果 |
|---|---|
| `ThePageFormKeepsRowsAndLabelsInsideTheColumn` を `--repeat-each 10` | 10 passed |
| `TheCurveToolBendsALegWhereItIsGrabbed` を `--repeat-each 10` | 10 passed |
| `editor-handles.spec.ts` と `editor-page-form.spec.ts` の全体 | 15 passed |

手元の macOS で次を 1 回流した（`tmp/W4b-fix-linux/test-sh.log`）。

```bash
MISE_PNPM_VERSION=10.34.10 OMSTR_SPECS='tests/editor-handles.spec.ts tests/editor-page-form.spec.ts' sh scripts/test.sh
```

exit 0 で、「すべて通った」まで進んだ。Rust のテストと lint・型検査・構成図・コメント・リポジトリの決まりの確かめが通り、Playwright は WebKit 15 passed・Chromium 15 passed だった（時間を測る組は、この 2 つの spec に該当するテストが無い）。

## 速さの組の線（PR の CI のあと）

### 困っていたこと

この PR の CI（34ee14c、run 49324442247）で、本体の Chromium 338 件は通った。速さの組（`chromium-timing`）の 1 件が落ちた。`editor-card-cost.spec.ts` の「カードを開いてからコントロールを引く」で、多の段の 1 回の仕事が中央値 16.8 ms・p95 18.1 ms になり、16 ms の線を越えた。直しの中身とは関係しない。

W4b-2 で `editor-grip-cost` の線を 40 ms に上げたのと同じ種類の外れで、計画の確認 12 の決定に当たる。

> 速さを測るテストの線は、CI の Linux で揺れずに通る値にしてよい（16 ms に固定しない）。線を上げたときは、CI で見た値・壊したときに見逃す重さを段の報告に書く。

持ち主の言葉は「16msじゃなくても良いよ。一旦安定して開発しきろう。パフォチューは後でも良い。」。1 件ずつ直すと PR のたびに落ちるので、速さの組（`playwright.config.ts` の `timingTests`）の三つの spec の線をまとめて見直した。

### 線ごとの値

CI の値は、速さの記録の JSON が artifact に残っている 4 回（run 49262878791・49278824431・49297365725・49324442247、どれも落ちた回の PR の Chromium）から取った。通った回の記録は artifact に残らない。写しは `tmp/W4b-fix-timing/ci-records/` にある。手元の値は macOS で並列 1 で流した 1 回（`tmp/W4b-fix-timing/base.log`・`base-records/`）。値はどれも多の段の 1 回の仕事の中央値（ms）。

| spec | 操作 | 手元 | CI（4 回） | CI の最大 | 線 前 → 後 |
|---|---|---|---|---|---|
| `editor-bend-cost` | 地図を引く | 4.3 | 6.0・5.5・8.5・7.3 | 8.5 | 16 → 40 |
| `editor-bend-cost` | ホイールで拡大と縮小 | 5.4 | 6.5・6.2・8.8・7.7 | 8.8 | 16 → 40 |
| `editor-bend-cost` | 光らせる物を動かす | 5.9 | 8.7・7.9・11.1・10.2 | 11.1 | 16 → 40 |
| `editor-bend-cost` | 曲げ点を引いて動かす | 8.8 | 11.8・10.6・15.0・14.5 | 15.0 | 16 → 40 |
| `editor-card-cost` | カードを開いたまま地図を引く | 4.5 | 6.5・5.8・9.1・8.0 | 9.1 | 16 → 40 |
| `editor-card-cost` | カードを開いたままホイールで拡大と縮小 | 5.7 | 6.1・6.0・8.9・7.9 | 8.9 | 16 → 40 |
| `editor-card-cost` | カードを開いたまま光らせる物を動かす | 5.8 | 8.4・7.4・11.2・10.4 | 11.2 | 16 → 40 |
| `editor-card-cost` | カードを開いてからコントロールを引く | 10.5 | 13.4・12.2・15.7・16.8 | 16.8 | 16 → 40 |
| `editor-card-cost` | カードを開いてから曲げ点を引く | 8.7 | 11.8・10.9・15.1・14.6 | 15.1 | 16 → 40 |
| `editor-card-cost` | 一覧の行を押して地図を送る | 0.8 | 1.1・1.1・1.3・1.5 | 1.5 | 16 のまま |
| `editor-grip-cost` | 6 操作 | — | W4b-2 の報告のとおり（最大 20.2） | 20.2 | 40 のまま |

CI の最大は手元の約 1.6〜2.0 倍で、同じ操作でも CI の回ごとに最大で約 1.5 倍散らばる。線の 40 ms は、CI で見た一番重い値（16.8 ms）の約 2.4 倍で、`editor-grip-cost` と同じ値にそろえた。一覧の行を押す操作は CI の値が 16 ms の半分に届かないので、線を変えていない。`editor-grip-cost` の線（40 ms・端での送りの超過の中央値 0.3 ms・タイマーの回数）は W4b-2 で CI の値から決めたもので、今回は変えていない。

### 足した・変えたテスト

| ファイル | 変えたこと | 理由 |
|---|---|---|
| `editor-bend-cost.spec.ts` | 多の段の 1 回の仕事の中央値の線（`WORK_LIMIT_MS`）を 16 ms から 40 ms に上げた。回数・段・測り方は変えていない | 上の表。CI の最大は 15.0 ms で 16 ms の境目に近い |
| `editor-card-cost.spec.ts` | 線を操作ごとに持たせた（`workLimitMs`）。一覧の行を押す操作は `LIGHT_WORK_LIMIT_MS` の 16 ms のまま、ほかの 5 操作は `WORK_LIMIT_MS` の 40 ms にした。テストの名前は操作の線から作る。回数・段・測り方は変えていない | 上の表。run 49324442247 でコントロールを引く操作が 16.8 ms で落ちた。一覧の行を押す操作は CI でも 1.5 ms なので、線を上げると見逃しが増えるだけになる |

テストの名前は、前から線の定数から作っていた（`${WORK_LIMIT_MS} ms 以下`）。カードの spec は操作ごとの線から作る形に変えたので、名前は「… 40 ms 以下」と「一覧の行を押して地図を送るときの … 16 ms 以下」になる。

壊し方は W4b-2 と同じく、描画 1 回の測る区間（`FrameCosts.drawing`）に決まった時間の空回りを足した。配信のビルドを作り直してから速さの 10 件を流し、確かめたあと実装を戻してビルドを作り直した。

| 足した重さ | 落ちた件数 | 多の段の中央値 ms |
|---|---|---|
| 30 ms | 10 件のうち 2 件（コントロールを引く 40.5、一覧の行を押す 30.7。16 ms の線） | 40 ms の線の 9 件は 34.2〜40.5 |
| 40 ms | 10 件とも | 40.7〜50.5 |

記録は `tmp/W4b-fix-timing/break-30ms-per-frame.log`・`break-40ms-per-frame.log`。40 ms の線では、元が手元で 10 ms より軽い操作に 30 ms ほどの重さが足されても見逃す。CI の機械では元の値が手元の約 1.6〜2.0 倍なので、見逃す重さはその分小さくなる。速さを詰めるのは確認 12 のとおり後の段。

### 確かめ

手元の macOS で次を 1 回流した（`tmp/W4b-fix-timing/test-sh.log`）。速さの組は `scripts/test.sh` のとおり並列 1。

```bash
MISE_PNPM_VERSION=10.34.10 OMSTR_SPECS='tests/editor-bend-cost.spec.ts tests/editor-card-cost.spec.ts' sh scripts/test.sh
```

exit 0 で、「すべて通った」まで進んだ。WebKit と Chromium の組は、この 2 つの spec が速さの組だけにあるので 0 件。速さの組は 11 passed（線の 10 件と、なぞった点の数を記録する 1 件）。多の段の中央値は、曲げ点の spec が地図を引く 4.1・拡大と縮小 5.5・光らせる 5.8・曲げ点を引く 8.6 ms、カードの spec が地図を引く 4.5・拡大と縮小 5.7・光らせる 5.8・コントロールを引く 10.4・曲げ点を引く 8.6・一覧の行を押す 0.7 ms。

## CI の時間（main の push の WebKit と PR の Chromium）

### 困っていたこと

W4b-fix を main に入れたあと、二つの CI が通らなかった。

| run | 仕事 | 起きたこと |
|---|---|---|
| 49343160507（main の push、2 回目の試み） | `web (webkit)` | 30 分の上限（`timeout-minutes: 30`）で打ち切られた。342 件のうち 229 件まで通り、落ちたテストは無い |
| 49343162446（PR） | `web (chromium)` | `editor-trace.spec.ts` の `TheTraceCardKeepsClearOfTheEndCircleAndTheNextLeg` が 60 秒の時間切れ。ほかの 337 件は通った |

### WebKit の仕事の時間

CI の API から仕事の段ごとの時間を読んだ（`tmp/W4b-fix-ci/`）。

| run | 配信と同じビルド | Playwright のブラウザ | 画面のテスト | 仕事の全体 |
|---|---|---|---|---|
| 49311389577（前の main の push） | 1.5 分 | 0.7 分 | 22.9 分（2 件落ちて完走） | 25.5 分 |
| 49343160507 の 2 回目 | 1.1 分 | 15.2 分 | 13.5 分で打ち切り（229 件） | 30 分 |

2 回目の試みで長かったのはブラウザを入れる段で、`playwright install --with-deps webkit` が Ubuntu の apt の取得で 1 つの包みに 1〜2 分ずつ待った（`tmp/W4b-fix-ci/main-a2.log`）。テストの進みは前の回より遅くない（229 件目が通るまで、前の回は 16.3 分、今回は 13.0 分）。テストが遅くなったのではなく、テストに 23 分ほど・入れる段に 1〜15 分かかる仕事を 30 分の上限で囲っていたのが外れの元。

`web` の仕事の上限を 30 分から 60 分に上げた。前の回の 25.5 分の約 2.4 倍で、入れる段が 15 分待った回でも、テストが今の 23 分から 1.5 倍の 35 分に増えるまで収まる。`rust` の仕事は 9 分で終わっているので 30 分のまま。

採らなかった案は、Playwright の shard で WebKit を matrix の 2〜3 本に分けること。分けた本ごとに配信と同じビルド（1〜1.5 分）とブラウザを入れる段（1〜15 分）を繰り返すので、今回の外れの元の apt の待ちは本の数だけ当たりやすくなり、上限を上げる必要は残る。落ちたときの出力の artifact の名前を本ごとに分け、`scripts/test.sh` に shard を渡す口を足す変更も要る。main の push の CI は配信の前の確かめで、人が待つものではないので、10 分ほど縮む利点より、一本のままの単純さを採った。

### なぞりのテストの時間切れ

落ちた回の trace（`tmp/W4b-fix-ci/pr-chromium/`、要約は `tmp/W4b-fix-ci/pr-trace-test.trace`）で、テストの 60 秒の内訳を足し上げた。

| 手順 | 回数 | 合計 秒 |
|---|---|---|
| 指を動かす（なぞり） | 162 | 24.9 |
| ページでの式の評価 | 970 | 10.6 |
| カードの外枠を読む | 476 | 10.2 |
| カードが見えているかを読む | 476 | 5.4 |

待ちが外れて止まった手順は無い。カードの下に点が無いことを、1 つの点ごとに「カードが見えるか・カードの外枠・地図の向き・canvas の位置」の 4 回の往復で確かめていて、2 つの場面で約 240 点ずつ、合わせて約 26 秒をこの往復に使っていた。カードと地図はこの確かめの間は動かないので、場面ごとに 1 回だけ読み、全部の点をまとめて比べる形に変えた。外れた点があると、その点の一覧が失敗の文に出る。実装の待ちの誤りではないので、実装は変えていない。

手元の macOS の Chromium（並列 4）で、このテストは変える前 14.1〜14.4 秒、変えたあと 8.8〜9.1 秒。CI の機械は手元の 4〜4.5 倍かかっていて（同じ spec の `AKeptTraceIsDroppedByPressesElsewhereEscapeToolChangesAndUndo` は手元 13 秒・CI 58.6 秒）、CI では 40 秒ほどになる見込み。

なぞりの組（`test.describe("なぞり")`）は、指を 1 つ動かすたびに描き直すので CI の機械で重く、`AKeptTrace…` も 58.6 秒で 60 秒の境目にいた。W4b-2 の保存の重なりのテストと同じ形で、組の時間の上限を 120 秒にした。Linux の WebKit の組の上限（`playwright.config.ts` の 120 秒）と同じ値。

### 足した・変えたテスト

| ファイル | 変えたこと | 理由 |
|---|---|---|
| `editor-trace.spec.ts` | カードの下の点の確かめを、場面ごとに 1 回読んでまとめて比べる形にした（`pointsUnderTheCard`）。確かめる点は前と同じ。なぞりの組の時間の上限を 120 秒にした | 上のとおり。CI の Chromium で 60 秒を超えた |
| `support/mapPage.ts` | 地図の点をページの位置に直す計算を、読んだ地図の向きと canvas の位置から計算するだけの関数（`pageOfIn`）に分けた。`pageOf` はこれを使う | 点ごとに往復せずに同じ計算をするため |
| `.github/workflows/ci.yml` | `web` の仕事の上限を 30 分から 60 分にした | 上のとおり |

まとめた確かめが外れを見逃さないことは、使い捨ての spec で地図の全面に 2 mm ごとの点を足して流し、カードの下の 1658 点が失敗の文に出て落ちることで確かめた（写しは消した）。

### 確かめ

手元の macOS で次を 1 回流した（`tmp/W4b-fix-ci/test-sh.log`）。

```bash
MISE_PNPM_VERSION=10.34.10 OMSTR_SPECS='tests/editor-trace.spec.ts' sh scripts/test.sh
```

exit 0 で、「すべて通った」まで進んだ。WebKit と Chromium の組がそれぞれ 16 passed。時間切れになったテストは WebKit で 13.6 秒、Chromium で 10.9 秒だった。

## 本番の配信の仕事が飛ばされる

### 困っていたこと

e3be98f の main の push の CI（run 49359792962）は `test` が success になったが、本番のビルドを頼む `deploy` が skipped になった。main の push の CI の記録を並べると、`rust` が success だった回（38a13db まで）は `deploy` も success で、`rust` を main で流さなくした dab4b7b のあとは、`test` が通った回でも `deploy` が skipped になっている。

GitHub Actions の文書（`https://docs.github.com/en/actions/reference/workflows-and-actions/expressions` の Status check functions と、`https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax` の `jobs.<job_id>.needs`）では、状態の関数を含まない `if` には `success()` が暗に付く。また、前の仕事の失敗や skip は、依存の鎖のその先の仕事すべてに及ぶ。`deploy` の `if` は状態の関数を持たず、さかのぼった先の `rust` が skipped なので、`test` が通っても飛ばされていた。

### 変えたこと

`deploy` の `if` を次にした。

```yaml
if: ${{ !cancelled() && needs.test.result == 'success' && github.event_name == 'push' && github.ref == 'refs/heads/main' }}
```

`!cancelled()` で暗の `success()` を外し、`test` の結果を直に見る。`test` は Rust と画面の結果をまとめて判定する仕事で、main の push で `rust` が skipped のときの扱いもそこで決めている。PR と週ごとの実行では push でないので動かない。main の push で `test` が落ちたときは `needs.test.result` が success でないので動かない。

`needs` に `rust` と `web` を足して結果を並べる案は採らなかった。通ったかどうかの判定が `test` と `deploy` の二か所に分かれ、片方だけ直す食い違いが起きうるため。

### 確かめ

手元では GitHub Actions の判定を流せない。Ruby の YAML で読み、`deploy` の `if` が上の式のとおり読めることだけを確かめた。

## 未検証

- 速さの組の新しい線が、CI の機械でどれだけ余裕を持つか。CI の記録は落ちた 4 回分しか無い。CI の機械でわざと壊したときの値も測っていない
- CI の Linux の WebKit で全 spec を流すこと。手元のコンテナでは 2 つの spec だけを流した。ほかの spec に、指の位置の端数や字体の幅で落ちるものが残っているかは、main の push の CI で分かる
- Linux の WebKit で、コース名のほかの文字の入力の見た目。ページのフォームのテストは全ページの入力が列に収まることを見るが、写しは撮っていない
- CI の上限の 60 分と、なぞりの組の 120 秒が CI で足りること。手元では CI の機械の遅さと apt の取得の待ちを再現できない。main の push の CI と PR の CI で分かる
- なぞりのテストが CI で何秒になるか。手元の比から 40 秒ほどと見込んだだけで、CI で測っていない
- 本番の配信の仕事が動くこと。main の push の CI で `deploy` が success になることで確かめる。PR の CI で `deploy` が skipped のままであることも、次の PR の CI で分かる
