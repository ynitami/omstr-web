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

## 未検証

- CI の Linux の WebKit で全 spec を流すこと。手元のコンテナでは 2 つの spec だけを流した。ほかの spec に、指の位置の端数や字体の幅で落ちるものが残っているかは、main の push の CI で分かる
- Linux の WebKit で、コース名のほかの文字の入力の見た目。ページのフォームのテストは全ページの入力が列に収まることを見るが、写しは撮っていない
