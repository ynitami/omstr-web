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

## 未検証

- 速さの組の新しい線が、CI の機械でどれだけ余裕を持つか。CI の記録は落ちた 4 回分しか無い。CI の機械でわざと壊したときの値も測っていない
- CI の Linux の WebKit で全 spec を流すこと。手元のコンテナでは 2 つの spec だけを流した。ほかの spec に、指の位置の端数や字体の幅で落ちるものが残っているかは、main の push の CI で分かる
- Linux の WebKit で、コース名のほかの文字の入力の見た目。ページのフォームのテストは全ページの入力が列に収まることを見るが、写しは撮っていない
