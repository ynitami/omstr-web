# W5a-2-fix の報告

## 引き継ぎ

優先 A と優先 B は Mac で終わり、コミットした。最後の通しも通った。Ubuntu 26.04 の WebKit で 2 本の画素の比べが落ちる件は、司令塔の答えで、Linux の WebKit でだけその画素の比べの assert を飛ばす形にした（下の 7）。同じテストのほかの assert は Linux の WebKit でも流す。Mac の両方のブラウザと Linux の両方のブラウザで 2 本が通る。

- 流し方は `docs/reports/W5a-2.md` の「引き継ぎ」と同じ。出力の置き場は `tmp/W5a-2-fix/`
- 編集の画面の spec は、`scripts/test.sh` と同じく `VITE_OMSTR_TESTING=1` と `OMSTR_MAPS_DIR`（ダミーの .ocd）を付けて作った `web/dist` で流す（`sh tmp/W5a-2-fix/build-test.sh`）。付けずに作ると、検査の口（`omstrEditorProbe`）を使う spec が落ちる
- spec の前に、正解を書く Rust のテストを同じ `OMSTR_TEST_OUT` で流す（`core/` で）:
  `OMSTR_TEST_OUT=$PWD/../tmp/W5a-2-fix cargo test -p omstr-pdf --locked --test golden_pdfs --test course_pdf --test partly_whitened_edge --test golden_sheet_pdfs --test sheet_pdf_flows --test description_symbol_marks --test sheets_zip_entries`
  - `description_symbol_marks` が `description-symbols/painter.json`（記号の絵の正解）を、`sheets_zip_entries` が `sheets-zip/`（2 枚のシートの計画と PDF）を書く
- 照合（`web/` で）: 7 本の spec を両方の project で一度に流した JSON を使う。`npx` が JSON の前に 1 行の案内を出すので、`{` より前を落としてから渡す
  `node tests/support/testPortCheckW5a2.mjs --results <json> --listed <cargo test --workspace -- --list> --ignored <cargo test --workspace -- --list --ignored> --webkit-skips-before ../tmp/W5a-2-fix/skips.txt`
- 壊す確かめ: `python3 tmp/W5a-2-fix/breaks/run.py <breaks の json> <log>`（直してテストの dist を作り、Chromium で流し、ファイルを戻す。最後に作り直す）
- 部品の置き場:
  - 定義の記号の絵は `omstr-wasm` の `CanvasSession.description_symbol_pictures()` の JSON を `sessionAnswers.ts` で読み、`descriptionSymbolPicture.ts` が SVG にする
  - 地図の上の定義表の矩形・印刷の下見の札と表・定義表の道具の枠は `omstr-wasm/src/canvas/printed_page.rs` が `PrintedPage::make` から作る
  - 紙の絵は `HeavyTasks` の `paperPicture`（`web/src/workers/paperPicture.ts`）。鍵と作り直しは `web/src/editor/paperPictures.ts`、倍率の段は `paperPictureLevel.ts`、貼る所は `overlayPainter.ts` の `paintPaper`
  - 主スレッドで PDF を作っていないことは、検査の口 `mainThreadPdfWrites` と `startedWorkerTasks` で見る

## 完了条件ごとの結果

| 完了条件 | 結果 | 根拠 |
|---|---|---|
| 1. 10 本が Chromium と WebKit で通る。足した・変えた spec を `--repeat-each=3` で両方に流す | 満たした | 下の 1 |
| 2. 照合が終了コード 0 | 満たした | 下の 2 |
| 3. 確かめの 1〜5 と、引き継いだ確かめの 6・7・9・10。壊す確かめ | 満たした | 下の 3 |
| 4. 未検証の 6 の (a)(b)(c) の assert | 満たした | 下の 4 |
| 5. `scripts/*.sh` の直しと見張り | 満たした | 下の 5 |
| 6. 紙の絵の時間とメモリ、`editor-sheet-cost.spec.ts` | 満たした（重くなったのを直した） | 下の 6 |
| 7. Linux（Ubuntu 26.04）の Chromium と WebKit | 満たした（WebKit の 2 本は画素の比べだけ飛ばす） | 下の 7 |
| 8. CI の `--test` | 満たした | `.github/workflows/ci.yml` の `web` のジョブの PDF を書く手順に `--test sheets_zip_entries` を足した（`description_symbol_marks` は区切り 2 で足した） |
| 9. 構成図 | 満たした | 部品は既にある部品の中に足したので、`node scripts/architecture.mjs --check` が終了コード 0 のまま。作り直しは要らなかった |
| 10. 配信のビルド | 満たした | 下の 8 |
| 11. 絞った全テストのスクリプト | 満たした | 下の 9 |
| 12. 報告 | 満たした | この文書 |
| 13. 未コミットの変更が無い | 満たした | 下の 9 |

### 1. 10 本と繰り返し

10 本は、照合に使った一つの実行で両方のブラウザで通った（下の 2。7 本の spec で 98 本が通過、落ち 0）。

足した・変えた 7 本の spec（`editor-controls-page`・`editor-description-grid`・`editor-description-table`・`editor-descriptions`・`editor-paper-picture`・`editor-print-export`・`editor-print-preview`）を、`--repeat-each=3` でブラウザごとに 3 workers で流した。

| ブラウザ | 結果 | 時間 | 記録 |
|---|---|---|---|
| Chromium | 102 通過・落ち 0 | 2.5 分 | `tmp/W5a-2-fix/repeat3-chromium.json` |
| WebKit | 102 通過・落ち 0 | 10.8 分 | `tmp/W5a-2-fix/repeat3-webkit.json` |

最初は両方のブラウザを一度に 4 workers で流し、33 本が時間切れになった（`tmp/W5a-2-fix/repeat3.json`）。落ちた所は、ほとんどが計画を読み込む段（`projects.ts` の準備を待つ所）で、比べの assert ではなかった。その間の手元の負荷は 15 分の平均で 43 あり、途中で機械が約 5.8 時間眠っていた。負荷が下がってから、ブラウザごとに 3 workers で流し直して上の結果になった。`--repeat-each=3` を足す前の 1 回ずつの実行でも、10 本は両方のブラウザで通っていた。

### 2. 照合

`print-pdf`・`sheet-pdf`・`editor-print-export` とこの段の 4 本の spec を、chromium と webkit の両方の project を一度に指定して流した（98 通過、`tmp/W5a-2-fix/port-check.json`）。その JSON で照合が終了コード 0 で終わった（`tmp/W5a-2-fix/port-check.log`）。

```
webkit skipped: 0 (may skip at cbe937b: 18)
input: rows sent by W5a-1 35, methods 35 = 70 keys (0 methods named by a row)
placed: 70 (copied 26, flows 35 rows, done upstream 0, later 2, unneeded 0, named by a row 0, notices 0); other files 2
testPortCheckW5a2: ok
```

照合に、この段の 10 本の（spec のファイル、テスト名）を定数 `FIX_FLOWS` で足した。それぞれが一覧の「この段の流れ」にあり、両方のブラウザで通ったことを求める。一覧から `EveryDescriptionSymbolPictureIsTheRustPainterOutput` の行を消すと、足した確かめだけが落ちて終了コード 1 になった（`tmp/W5a-2-fix/breaks/port-check-row-removed.log`）。

```
W5a-2-fix flow "EveryDescriptionSymbolPictureIsTheRustPainterOutput" of web/tests/editor-description-grid.spec.ts is not in the list
```

`docs/test-port/W5a-2.md` の 10 行は、最後の列（残り）を `W5a-2-fix` から `済み（W5a-2-fix）` にしただけ。`git diff --word-diff=porcelain` の差は、この 10 語の入れ替えだけだった。鍵・テスト名・spec のファイルの列の差は空。

### 3. 黙って誤らないための確かめと壊す確かめ

壊した変更はどれもコミットしていない。壊す確かめは Chromium で流し、戻したあと同じテストが通った（記録は `tmp/W5a-2-fix/breaks/` と `tmp/W5a-2-fix/break-*.json`）。

| 確かめ | 壊し方 | 落ちたテスト（落ちた所） |
|---|---|---|
| 1. 記号の絵 | 記号を一つ別の記号の形で返す | EveryDescriptionSymbolPictureIsTheRustPainterOutput（「画面の絵と描き手の出力の違い」） |
| 1. 記号の絵 | y の反転を落とす | 同上（向きと座標の比べ） |
| 1. 記号の絵 | 線の太さを無視する | 同上（線の太さの比べ） |
| 2. 地図の上の定義表 | 角を取り違える | PastingTheTableInACornerPutsItThereAndItIsDrawnOnlyWithTheTableTool（152 mm ずれる） |
| 2. 印刷の下見の札 | 札が避けない | ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt（札の位置が 200 mm ずれる） |
| 2. 表の当たり | 表の当たりを外す | DraggingTheTableOnTheMapMovesItAndFreesItsCorner、TheTableCoversTheCourseBelowIt |
| 2. 紙から地図への変換 | 印刷範囲の原点を取り違える | PastingTheTable…、AMovedTableShowsTheFreeCorner…、TheTableCoversTheCourseBelowIt |
| 2. 角に貼るときの大きさ | 列に分けた表の大きさを使う | PastingTheTable…、AMovedTableShowsTheFreeCorner… |
| 4. 分岐のコースの下見 | 既定の表示でも全体図の札を出す | AForkedCoursePreviewSaysThePdfIsTheOverview |
| 3. 紙の絵の鍵 | 鍵からシートを外す | ThePaperPictureIsBuiltInAWorkerAndKeyedByTheSheet（シートを替えても作り直さず時間切れ） |
| 3. 紙の絵の鍵 | 鍵から文書を外す | 同上（「窓を動かすと作り直す」） |
| 3. 紙の絵の鍵 | 鍵から下絵の世代を外す | 同上（「下絵の世代が変わると作り直す」。1 回のはずが 0 回） |
| 3. 倍率の段 | 段に `devicePixelRatio` を掛けない | 同上（8 のはずが 4） |
| 3. 古い答え | 古い答えを捨てない | 同上（「作り直す間は前の絵を出す」） |
| 3. 作る場所 | 主スレッドで PDF を作る | 同上（「主スレッドでは PDF を作らない」） |
| 3. 紙の影 | 影を描かない | 同上（縁の近くの明るさが 199 で、191 未満のはず） |
| 3. 貼る位置 | 絵を貼らない | ThePaperPictureIsTheSheetPdfPage（差の割合 0.9997） |
| 4. 書き出しの (a) | 書き出しの PDF を主スレッドの wasm で作る | ExportingTheOpenSheet…、EverySheetZipHoldsEachSheetPdfAsRustWritesIt（「書き出しは Worker で作る」。1 回のはずが 0 回） |
| 4. 書き出しの (c) | zip の 2 枚の中身を入れ替える（`export.rs` でシートを逆順に書く） | EverySheetZipHoldsEachSheetPdfAsRustWritesIt（「練習.pdf が Rust の書いた PDF と同じ」） |
| 優先 B の MediaBox | 置く側で原点を 0 とみなす | `a_pdf_underlay_whose_media_box_does_not_start_at_zero_is_placed_at_its_own_origin`（Rust） |
| 5. sh | `$jobs）` の形を一つ戻す | `scripts/check-repository-rules.mjs`（下の 5） |

確かめごとの値:

- 確かめの 1: 記号の一覧の全 182 id について、カードの欄と記号の格子の両方で、点の数と座標（紙の mm で 0.01 mm 以内）・塗りか線か・線の太さ・cap・join を比べた。比べた id の集合は正解の全 id と一致した。向きは、上下を反転した形が自分と違う 122 の記号について、Swift の記号の一覧の頁の同じ欄の画素と比べた。上下を反転しても同じ形の記号は、画素の比べで向きを見分けられないので、形の幾何で外した（WebKit で半画素の切り出しのずれが、反転した絵を選ばせたため）
- 確かめの 2: 表の矩形は overlay が描いた枠のパスから取り、Swift の式を写した `tests/support/pastedTable.ts` と 0.05 mm 以内で合った。下見の表の画素は、重ねの canvas を直接読んで同じ PDF の pdf.js の絵と比べた（文字の箱は外す）。差の割合は Chromium 0.0021・WebKit 0.0015
- 確かめの 3: 紙の絵を、テストの側で別に書き出したシートの PDF を pdf.js で 8 px/mm に描いた絵と比べた。選んでいない窓の外（紙の縁から 8 mm 内側）と、選んだ窓の中（内側 20%、窓の印の矩形は外す）の両方で見た。差の割合は次のとおり

| ブラウザ | 選んでいない窓の外 | 選んだ窓の中 |
|---|---|---|
| Chromium | 0.00036 | 0 |
| WebKit | 0.0046 | 0.0027 |

- 確かめの 5: 下の 5

### 4. 書き出しの (a)(b)(c)

`editor-print-export.spec.ts` のすべての書き出しで、`writeCoursePdf` の Worker の仕事が 1 回始まり、主スレッドの `CoursePdfWork` の PDF を書く口（`course_pdf`・`every_course_zip`・`sheet_pdf`・`sheets_zip`・`descriptions_pdf`・`assignment_pdf`）が 0 回呼ばれることを見る。

足したテスト `EverySheetZipHoldsEachSheetPdfAsRustWritesIt` は、Rust のテスト `sheets_zip_entries` が書いた 2 枚のシートの計画を読む。2 枚は名前・コース・窓が互いに違う。spec はこれを読み込んで全シートを書き出し、zip の名前と並びがシート名と同じこと（2 枚以上）を見る。さらに各ファイルが、Rust が書いた同じシートの PDF と、`/CreationDate`・`/ModDate`・`/ID` を除いて同じバイト列であることを見る。シートの PDF はこの三つをもともと書かないので、除く処理は何も変えない。三つを書くようになっても比べが日付で落ちないように残した。

18 本が両方のブラウザで通った（`tmp/W5a-2-fix/m5.json`）。

### 5. `scripts/*.sh` の直し

直す前の `scripts/test.sh` は、`LC_ALL=ja_JP.UTF-8 /bin/sh scripts/test.sh rust` の最初の step で落ちた（`tmp/W5a-2-fix/sh-before.log`）。

```
scripts/test.sh: line 26: jobs�: unbound variable
```

直したあとは同じ所を通り、Rust のテストまで進んだ（`tmp/W5a-2-fix/sh-after.log`）。`scripts/check-repository-rules.mjs` に足した確かめは、`$jobs）` の形を一つ戻すと落ちた（`tmp/W5a-2-fix/sh-guard-break.log`）。

```
落ちた: sh の変数の名前のすぐ後に ASCII でない文字を置かない
  scripts/test.sh:26 の $jobs の直後に ASCII でない文字が続く。…${jobs} と書く
```

### 6. 紙の絵の時間とメモリ

合成の計画の 2 枚のシート（`sheet-two-windows` の場面のシートと、足した 2 枚目）を、倍率の段 4・8・16 で作った時間（Mac、1 worker、`tmp/W5a-2-fix/paper-measure.json`）。時間は頼んでから絵が届くまで（ミリ秒）。

| ブラウザ | シート | 段 | 全体 | PDF を作る | pdf.js で描く |
|---|---|---|---|---|---|
| Chromium | 1 枚目 | 4 | 238 | 27 | 139 |
| Chromium | 1 枚目 | 8 | 279 | 27 | 151 |
| Chromium | 1 枚目 | 16 | 344 | 28 | 202 |
| Chromium | 2 枚目 | 4 | 229 | 27 | 144 |
| Chromium | 2 枚目 | 8 | 294 | 29 | 157 |
| Chromium | 2 枚目 | 16 | 374 | 30 | 226 |
| WebKit | 1 枚目 | 4 | 206 | 56 | 76 |
| WebKit | 1 枚目 | 8 | 222 | 56 | 79 |
| WebKit | 1 枚目 | 16 | 312 | 58 | 81 |
| WebKit | 2 枚目 | 4 | 330 | 86 | 95 |
| WebKit | 2 枚目 | 8 | 302 | 78 | 110 |
| WebKit | 2 枚目 | 16 | 404 | 94 | 137 |

Worker の WebAssembly のメモリの最大は、両方のブラウザで 11,206,656 バイト（約 10.7 MiB）。下絵を読み込み直す前は 6,946,816 バイト。全体の時間から PDF と描く時間を引いた残りは、Worker との受け渡しと順番待ち。測る段 16 は spec の流れに入れず、この計測のためだけに流した。

`editor-sheet-cost.spec.ts` の時間の比べは `chromium-timing` の組でだけ流れる。区切り 4 の広い実行は `chromium` と `webkit` の組で流したので、この spec の 5 本は流れていなかった。最後の通しで初めて流れ、5 本のうち 3 本が線（多の段の 1 回の仕事の中央値 40 ms）を超えた。段の始め（b4af1c1）を別の worktree で作って同じ機械で測り、この段の変更で重くなったことを確かめた。それぞれを止めて測り、原因を二つ見つけて直した（1713cad）。

- 定義表の当たりと画面の印刷の頁が、頁の形を `PageGeometry::of` で作っていた。自動の印刷範囲のときはコースを配置し直すので重く、ポインタが動くたびに何度も呼ばれていた。画面が出している枠（`DocumentState::paper_frame`。控えたコースの配置を使う）から作るように直した。当たりは、定義表を貼っていないコースならすぐ返す
- 紙の影のぼかしを、毎フレーム紙の全体にかけていた。ぼかした影を紙の大きさと `devicePixelRatio` ごとに絵として控え、毎フレームは置くだけにした

多の段の 1 回の仕事の中央値（ms、`chromium-timing`、並列 1、同じ機械）:

| 操作 | 段の始め | 直す前 | 直した後 |
|---|---|---|---|
| 地図で窓の中心を引く | 27.6 | 72.1 | 19.8 |
| 印刷範囲の枠を引く | 5.9 | 52.0 | 6.2 |
| 紙で回す丸を引く | 30.0 | 51.7 | 21.2 |
| 紙で窓を引く | 5.8 | 27.9 | 4.6 |
| 紙の空いた所を引く | 1.1 | 23.4 | 1.1 |

印刷の頁の鍵から文書の版を外す案も測ったが、変わらなかった。直したあと、紙の絵・定義表・印刷の下見・紙で見る画面・印刷範囲・窓の spec（10 本、122 本のテスト）が両方のブラウザで通った（`tmp/W5a-2-fix/fix-check.json`）。控えた影を置かないように壊すと、`ThePaperPictureIsBuiltInAWorkerAndKeyedByTheSheet` が「紙の下の縁に影が落ちる」（191 未満のはずが 199）で落ちた（`tmp/W5a-2-fix/breaks/cached-shadow.log`）。

### 7. Linux

`tmp/W5a-2/linux/run-2604.sh` を `tmp/W5a-2-fix/linux/run-2604.sh` に写し、Chromium も入れて、project を固定しない形にした（差は 2 行）。`ubuntu:26.04` のコンテナで、足した・変えた 7 本の spec を両方のブラウザで流した（`tmp/W5a-2-fix/linux/run.log`）。

```
2 failed
  [webkit] › tests/editor-paper-picture.spec.ts:283:3 › 紙で見る画面の絵 › ThePaperPictureIsTheSheetPdfPage
  [webkit] › tests/editor-print-preview.spec.ts:106:3 › 印刷の下見 › ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt
66 passed (12.1m)
```

Chromium は 34 本すべて通った。WebKit は 34 本のうち、画素を比べる 2 本が落ちた。

| テスト | 差の割合 | 縁の無い所 | 塊 | 閾値（差の割合） |
|---|---|---|---|---|
| ThePaperPictureIsTheSheetPdfPage（選んでいない窓の外） | 0.0189 | 0 | 0 | 0.015 |
| ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt | 0.223 | 0 | 0 | 0.015 |

差は縁の画素にだけある。画面の絵と PDF の絵のずれを ±3 画素で探すと、どちらもずれ 0 が最もよく合った。平均の差（0〜255）は、下見の表で Linux WebKit 2.5・Linux Chromium 2.4・Mac WebKit 1.9 で、形と位置は合っている。

原因は、Linux の WebKit の canvas の縁の滑らかさ。画面の重ねの canvas の画素は 23 段（32 刻み）しかなく、PDF の側は 256 段あった。同じコンテナで、同じ線と円を 4 種類の canvas に描いて段の数を数えて確かめた（`tmp/W5a-2-fix/linux/probe.log`）。

| canvas | Chromium | WebKit |
|---|---|---|
| 画面の canvas（既定） | 241 段 | 5 段（0・64・128・191・255） |
| 画面の canvas（`willReadFrequently: true`） | 241 段 | 241 段 |
| `OffscreenCanvas`（`willReadFrequently: true`） | 241 段 | 241 段 |
| `OffscreenCanvas`（既定） | 241 段 | 5 段 |

アプリの重ねの canvas と、紙の絵を描く Worker の `OffscreenCanvas` は既定の作り方で、Linux の WebKit では縁が 5 段になる。比べの正解を描く `pdf-check.html` は `willReadFrequently: true` で作るので 256 段になる。この違いで、縁の画素が 1 画素ごとの許容 16 を超える。Mac の WebKit と Chromium では、どの作り方でも段が細かい。

CI の `web` のジョブは同じ Ubuntu 26.04 の WebKit で流す（W5a-2 で、このコンテナと CI の WebKit の振る舞いが同じことを確かめた）ので、そのままでは CI でも落ちる。

正解の描き方を画面に寄せる手を 4 つ試したが、どれも 4 つの組（Mac と Linux の WebKit と Chromium）では通らなかった（下の「推奨案で決めたこと」）。そこで司令塔の答えのとおり、この 2 本の画素の比べの assert だけを、`process.platform === "linux"` かつ `browserName === "webkit"` のときに飛ばした。飛ばす口は `web/tests/support/coarseCanvasEdges.ts` に一つだけ置き、飛ばしたときは `test.info().annotations` に「画素の比べを飛ばした」と理由を残す。テスト全体は飛ばさない。鍵・作り直し・Worker の数・矩形と札の 0.05 mm・札が避けること・文の assert は、Linux の WebKit でも流す。

直したあと、2 本の spec（4 本のテスト）を流した。

| 組 | 結果 | 出力 |
|---|---|---|
| Mac Chromium・WebKit | 8 本通過 | `tmp/W5a-2-fix/skip-mac.json` |
| Linux Chromium・WebKit | 8 本通過 | `tmp/W5a-2-fix/linux/skip.log` |

Linux の WebKit で画素以外の assert の壊す確かめを流した。`course_map.rs` の札が避ける枠を `None` にして wasm を作り直すと、`ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt` が札の寄せた角の assert で落ちる（札が左下 5 mm に出る。`tmp/W5a-2-fix/linux/break-label-not-avoiding.log`）。流したあとは元に戻し、wasm を作り直した。

### 8. 配信のビルド

`sh scripts/build-deploy.sh` が終了コード 0 で終わった（`tmp/W5a-2-fix/build-deploy.log`）。W5a-2 で落ちた pnpm の取得は、版が 7 日を過ぎて通った。

| | W5a-2 | W5a-2-fix |
|---|---|---|
| 大きさ（`du -sh web/dist`） | 14M | 14M（14,060 KiB） |
| ファイルの数 | 27 | 27 |

成果物に、地図のファイル（.ocd・.omap）・PDF・zip・25 MB を超えるファイル・ダミーの地図の文字列は無い。`omstrEditorProbe`・`omstrPdfCheck` も無い。

最初のビルドで、この段が `omstrEditorTesting` に足した口（主スレッドの PDF を書く口を数える仕掛けと、紙の絵の記録・遅らせる口・Worker の仕事の数）が成果物に入っていた。テストのビルドでだけ作る `omstrEditorProbe` に移して作り直し、成果物から消えたことを確かめた（9c551ef）。`omstrEditorTesting` そのものは、W4a-1 から配信に入る口として報告されている物で、この段では口を足していない。

### 9. 最後の通し

段の最後に、全テストのスクリプトを絞って流し、終了コード 0 で通った（`tmp/W5a-2-fix/final-test.log`）。Rust・lint・型検査・構成図・コメント・リポジトリの決まり・ビルドは絞らずに流れた。

```
OMSTR_SPECS="<下の 22 本>" OMSTR_TEST_OUT="$PWD/tmp/W5a-2-fix" sh scripts/test.sh
```

| 組 | 結果 |
|---|---|
| WebKit | 130 通過 |
| Chromium | 131 通過 |
| chromium-timing | 5 通過 |

絞った spec は、足した・変えた 7 本と、変えた画面の部品（紙で見る画面・印刷の下見・印刷範囲・窓・書き出し・定義表・重ね描き）を使う 15 本: `editor-controls-page.spec.ts`・`editor-description-grid.spec.ts`・`editor-description-table.spec.ts`・`editor-descriptions.spec.ts`・`editor-paper-picture.spec.ts`・`editor-print-export.spec.ts`・`editor-print-preview.spec.ts`・`print-pdf.spec.ts`・`sheet-pdf.spec.ts`・`editor-sheet-cost.spec.ts`・`editor-paper-view.spec.ts`・`editor-paper.spec.ts`・`editor-map-windows.spec.ts`・`editor-split-windows.spec.ts`・`editor-sheet-page.spec.ts`・`editor-print-area.spec.ts`・`editor-print-paper.spec.ts`・`editor-course-pdf-export.spec.ts`・`editor-every-course.spec.ts`・`editor-card-placement.spec.ts`・`canvas-overlay.spec.ts`・`editor-overlay-reuse.spec.ts`。`docs/progress.md` の「知られた失敗」は空なので、除いたテストは無い。

1 回目の通しは、機械が約 11 時間スリープして 43 本が時間切れになった（`tmp/W5a-2-fix/final-test-slept.log`）。2 回目は、`chromium-timing` で `editor-sheet-cost` が線を超えて落ちた。重くなった原因を直したあと（上の 6）、3 回目で通った。流したあと、`git status --short` は `tmp/` の外が空だった。

Linux のコンテナの実行（上の 7）は、9c551ef と 1713cad の前のコードで流した。この二つが変えたのは、確かめ用の口の置き場と、頁の形と影の作り方だけ。落ちた WebKit の 2 本の原因（canvas の縁の段）は、この二つでは変わらない。

## Swift 版と Web 版の対応

| Swift 版 | Web 版 |
|---|---|
| `DescriptionImages.symbol`（`DescriptionPanels.swift`） | Rust の `description_symbol_marks` → `omstr-wasm` の `description_symbol_pictures` → `descriptionSymbolPicture.ts`（SVG） |
| `DescriptionImages.sheet`（定義表の欄の表の絵） | Rust の `DescriptionRenderer` の表の絵を定義表の欄に出す |
| `descriptionTopLeft`・`PastedDescriptions`（`DocumentModel+Descriptions.swift`） | `PrintedPage::make` と `omstr-wasm/src/canvas/printed_page.rs` |
| `hitsDescriptionTable`（`MapPress+PrintArea.swift`） | 定義表の当たりを、印刷範囲の道具と同じ当たりと取り消しの形で選ぶ道具と定義表の道具に入れた |
| `drawRepresentativeLabel`（`CanvasOverlay+Branches.swift`） | `PrintedPage::make` の `label` を `omstr-wasm` から出して描く。分岐のコースの代表の札は別の overlay の種類 |
| `PaperPictureKey`・`PaperPictures.request`・`level`・`maximumPixels`（`PaperPictures.swift`） | `paperPictures.ts`（鍵・作り直し・古い答えを捨てる）、`paperPictureLevel.ts`（段 4・8・16 と 2400 万画素の上限） |
| `SheetPainter` で絵を作る背景の仕事 | `HeavyTasks.paperPicture`（`web/src/workers/paperPicture.ts`）。書き出しと同じ `writtenCoursePdf` で PDF を作り、同じ Worker の pdf.js で描く |
| `DocumentModel.pageGeometry` の自動の印刷範囲の控え（`automaticPrintContentCache`） | 画面の印刷の頁と定義表の当たりは `DocumentState::paper_frame`（控えたコースの配置）から頁の形を作る |
| `CanvasOverlay+Paper.swift` の紙と影 | `overlayPainter.ts` の `paintPaper`（影は下に 2、ぼかし 6、黒の 30%） |
| `UnderlayRendering.nativeBounds` の `box.minX`・`minY` | `course_map.rs` の MediaBox の扱い（もともと合っていた。テストを足した） |

## 推奨案で決めたことと採らなかった案

| 決めたこと | 採らなかった案と理由 |
|---|---|
| 記号の絵は Rust の描き手の出力を JSON で出し、画面は SVG で描く。大きさは Swift の pt（カードの欄 38、格子 30、一覧 18） | TypeScript に形を写す（描き手が二つになる）。Rust で画素にする（ほかの大きさでぼける） |
| 地図の上の定義表の正解は、Swift の式を写した値と Swift の PDF から取る | `omstr-wasm` の答えから正解を作る（コードを自分と比べることになる） |
| 下見の表の画素は重ねの canvas を直接読む | 画面の写しで比べ、閾値を緩める（canvas がページの y = 38.5 にあり、写しは半画素ずれて描き直される） |
| 札は、Swift の PDF の比べと同じく、札が寄る角で比べる | 札の矩形の全体で比べる（同梱の太字の字面が Helvetica より高い） |
| 紙の絵は Worker でシートの PDF を作り、同じ Worker の pdf.js で描いた `ImageBitmap` を返す | 主スレッドで pdf.js を回す（Swift の背景で作る形に反し、`editor-sheet-cost` を重くする）。Rust で画素に描く（PDF と絵の描き手が二つになる） |
| 新しい鍵を頼んでも前の仕事は止めず、届いた古い答えを捨てる | Worker の仕事を止める（`runInWorker` に止める口が無く、捨てれば画面の振る舞いは Swift と同じ） |
| 紙の絵の画素の比べの場面から、知らせ 2 件の枠を外す | 知らせの枠ごと比べる（橙の枠が絵を覆い、絵が出ていても差が大きくなる） |
| zip の比べは、Rust が書いた PDF とバイト列で比べる | 文字だけ比べる（既にある 1 枚のテストと同じで、2 枚の入れ替わりに気付かない） |
| MediaBox の原点は `native_bounds` で見る | 画素で見る（境界が既に事実を述べており、描いた頁が要る） |
| 紙の影は、ぼかした影を大きさごとに絵として控え、毎フレームは置くだけにする | 影を線形のグラデーションで描く（Swift のぼかした影と形が変わる） |
| 画面の印刷の頁の形は、画面が出している枠から作る | 頁の鍵から文書の版を外す（測って変わらなかった） |
| sh の誤りは `${名前}` に直し、`check-repository-rules.mjs` で見張る | shebang を bash にする（CI の `/bin/sh` は dash で、スクリプトは POSIX の sh） |
| Linux の WebKit でだけ、画面の canvas と PDF の画素の比べ 2 本の assert を飛ばす（司令塔の決定）。Mac の WebKit と Linux の Chromium の比べで代える | (a) 正解を `willReadFrequently` の無い canvas で描く。`OffscreenCanvas` でも文書の `<canvas>` でも、Mac の WebKit で下見の表が 0.0174 で落ちた（前は 0.0015）。Linux の WebKit では紙の絵 0.0138・下見の表 0.298 で落ちた。Mac の WebKit は読み出しで描き方を CPU に替えないことも確かめた。4 つ目の手（正解を透明な canvas に描いて白に重ねる）も、Mac の WebKit で下見の表が 0.0174 で落ちた。Mac の WebKit では、画面に近い正解が下見の表では CPU の描き方、紙の絵では GPU の描き方で、一つの描き方では両方に合わない。(c) Linux の WebKit でだけ閾値を広げる。差の割合 0.298 を許す閾値では比べの意味が無くなる |

## 足した・変えたテスト

足した spec とテスト:

| ファイル | テスト |
|---|---|
| `web/tests/editor-description-table.spec.ts` | 5 本（一覧の 10 行のうち 5 行） |
| `web/tests/editor-print-preview.spec.ts` | 2 本 |
| `web/tests/editor-paper-picture.spec.ts`（新しいファイル） | 2 本 |
| `web/tests/editor-description-grid.spec.ts` | 1 本 |
| `web/tests/editor-print-export.spec.ts` | `EverySheetZipHoldsEachSheetPdfAsRustWritesIt`。既にある書き出しのテストに Worker の数と主スレッドの 0 回の assert を足した |
| `core/crates/omstr-pdf/tests/description_symbol_marks.rs` | 記号の絵の正解を書く |
| `core/crates/omstr-pdf/tests/sheets_zip_entries.rs`（新しいファイル） | 2 枚のシートの計画と PDF を書く |
| `core/crates/omstr-pdf/tests/pdf_import.rs` | `a_pdf_underlay_whose_media_box_does_not_start_at_zero_is_placed_at_its_own_origin` |
| `web/tests/support/testPortCheckW5a2.mjs` | 10 本の定数と、その確かめ |
| `scripts/check-repository-rules.mjs` | sh の変数の名前の直後の ASCII でない文字 |

既にある spec の `expect` を変えたのは 2 か所。どちらも、記号の番号を文字で探していたのを、その記号の絵を探すように直した。消した期待は無い。

| spec | 前 | 後 | Swift 版の根拠 |
|---|---|---|---|
| `editor-controls-page.spec.ts` | `expect(…locator('[data-column="D"]')).toHaveText("1.7")` | `expect(…locator('[data-column="D"] svg[data-symbol-picture="1.7"]')).toHaveCount(1)` | `DescriptionPanels.swift:61`（欄に `DescriptionImages.symbol` の絵を出す） |
| `editor-descriptions.spec.ts` | `expect(pane.getByTestId("description-column-D")).toContainText("1.7")` | `expect(pane.getByTestId("description-column-D").locator('svg[data-symbol-picture="1.7"]')).toHaveCount(1)` | `DescriptionPanels.swift:165`（カードの欄に記号の絵を出す） |

`editor-print-export.spec.ts` と `editor-print-preview.spec.ts` は、既にある `expect` を残したまま assert を足した。テストの許容は広げていない。比べから外した場面も無い。

飛ばす assert を 2 か所に足した。`editor-paper-picture.spec.ts` の `ThePaperPictureIsTheSheetPdfPage`（選んでいない窓と選んだ窓）と、`editor-print-preview.spec.ts` の `ThePrintPreviewDrawsThePastedTableAndTheLabelAvoidsIt` の画素の比べ（`pdfFails`）を、Linux の WebKit のときだけ飛ばす。理由は、Linux の WebKit が画面の canvas の縁を粗い段で描き、PDF の正解と縁の画素が合わないため（上の 7）。ほかの組では今のまま比べ、閾値・場面は変えていない。

## 持ち主の確認

| 項目 | 開く場所 | 操作 | 見るもの |
|---|---|---|---|
| 紙の絵（選んでいない窓） | 窓が 2 つ以上あるシートを持つ大会の編集の画面 | シートを開き、紙で見る画面にする。窓を何も選ばない | 紙の全体に、そのシートの PDF と同じ絵（地図・コース・題・札）が出る。白い枠だけにならない。紙の右と下に薄い影が出る |
| 紙の絵（選んだ窓） | 同じ画面 | 窓の一つを押して選ぶ | 選んだ窓の中にも地図とコースが見え、上に選んだ印（枠と角のつまみ）が重なる。選んでも絵は作り直されず、すぐ出たまま |
| 紙の絵の作り直し | 同じ画面 | 窓を動かす。拡大する。下絵を白黒・薄くに切り替える | 作り直す間は前の絵が出たままで、少し後に新しい絵に替わる。拡大すると細部が細かくなる |
| 紙の影 | 同じ画面 | 紙の縁を見る | Swift の紙で見る画面と同じくらいの濃さとぼかしの影か |
| 記号の絵 | コントロールのページと定義の欄、記号の格子 | コントロールを選び、定義の欄と格子を開く | 番号ではなく記号の絵が出る。大きさと線の太さが Swift と同じくらいか |
| 地図の上の定義表 | 定義表の欄の「地図に貼る」 | 角を選んで貼る。定義表の道具で引いて動かす。⌘Z で戻す | 表が角に貼られ、動かすと角の選びが外れる。表の上を選ぶ道具で押しても下のコースが選ばれない |
| 印刷の下見 | 印刷の下見 | 定義表を貼ったコースと、分岐のあるコースを開く | 札が表を避ける。分岐のあるコースは既定では札が無く文が出て、全体図に切り替えると札が全体図の名前になる |

## 計画への追記

- 紙の絵を作り直している間、Swift は前の仕事を取り消す。Web は Worker の仕事を止めずに、届いた古い答えを捨てる。画面に出る絵の順は Swift と同じ
- 紙の絵の鍵の「下絵の世代」は、下絵を読み込んだときと読み込み直したときにだけ変わる。下絵の白黒・薄くは Web では大会のデータに入るので、文書の版が変わって作り直す。Swift でも同じく作り直す
- 定義表の欄の「start」の記号は、Swift と同じく欄の表の絵にだけ出る
- Linux の WebKit は画面の canvas の縁を粗い段で描く。画面の canvas と PDF の画素の比べ（紙の絵・印刷の下見の表）は、Linux の WebKit では飛ばし、Mac の WebKit と Linux の Chromium の比べで代える

## 次の段へ

- WebKit の紙の絵の比べの差（0.0046）は Chromium（0.00036）より大きい。どちらも判定の閾値の中で、差は文字の縁に寄る。pdf.js の描き方の違いと見ている
- `--repeat-each=3` を 4 workers で両方のブラウザを同時に流すと、記号の格子のテスト（1 本 190〜240 秒）が重なり、WebKit のほかのテストが読み込みの段で時間切れになった。CI はブラウザごとに流すので当たらない見込み。手元で両方を一度に繰り返すときは worker を減らす

## 未検証

無し。

## コミットの件名と変更ファイルの一覧

- `118de13` Start W5a-2-fix by naming shell variables before full-width brackets with braces
  - `docs/reports/W5a-2-fix.md`
  - `scripts/build-deploy.sh`
  - `scripts/check-repository-rules.mjs`
  - `scripts/test.sh`
- `6959317` Draw description symbols with the Rust painter on the card, grid, lists and table panel
  - `.github/workflows/ci.yml`
  - `core/crates/omstr-pdf/src/course_map.rs`
  - `core/crates/omstr-pdf/tests/description_symbol_marks.rs`
  - `core/crates/omstr-wasm/src/canvas.rs`
  - `core/crates/omstr-wasm/src/canvas/descriptions.rs`
  - `core/crates/omstr-wasm/src/canvas/editor.rs`
  - `core/crates/omstr-wasm/src/canvas/print_area_page.rs`
  - `core/crates/omstr-wasm/src/canvas/printed_page.rs`
  - `core/crates/omstr-wasm/src/canvas/status.rs`
  - `core/crates/omstr-wasm/src/canvas/views.rs`
  - `docs/reports/W5a-2-fix.md`
  - `web/editor.html`
  - `web/src/editor/coursePages.ts`
  - `web/src/editor/descriptionGrid.ts`
  - `web/src/editor/descriptionSymbolPicture.ts`
  - `web/src/editor/editor.ts`
  - `web/src/editor/mapCard.ts`
  - `web/src/editor/printAreaPage.ts`
  - `web/src/editor/sessionAnswers.ts`
  - `web/src/editor/wasmTypes.ts`
  - `web/tests/editor-controls-page.spec.ts`
  - `web/tests/editor-description-grid.spec.ts`
  - `web/tests/editor-descriptions.spec.ts`
  - `web/tests/support/symbolPictures.ts`
- `d20ee7e` Check the pasted description table and the print preview label against Swift's formula and PDFs
  - `docs/reports/W5a-2-fix.md`
  - `web/src/editor/testingHook.ts`
  - `web/tests/editor-description-table.spec.ts`
  - `web/tests/editor-print-preview.spec.ts`
  - `web/tests/support/mapPage.ts`
  - `web/tests/support/pastedTable.ts`
  - `web/tests/support/sheetScenes.ts`
- `b6e80f3` Show the sheet PDF as the paper picture, built in a Worker and keyed like Swift
  - `docs/reports/W5a-2-fix.md`
  - `web/src/canvas/overlayPainter.ts`
  - `web/src/editor/coursePdfExport.ts`
  - `web/src/editor/editor.ts`
  - `web/src/editor/paperPictureLevel.ts`
  - `web/src/editor/paperPictures.ts`
  - `web/src/editor/testingHook.ts`
  - `web/src/heavy/protocol.ts`
  - `web/src/heavy/runInWorker.ts`
  - `web/src/workers/coursePdf.ts`
  - `web/src/workers/heavyWorker.ts`
  - `web/src/workers/paperPicture.ts`
  - `web/tests/editor-paper-picture.spec.ts`
  - `web/tests/editor-print-preview.spec.ts`
  - `web/tests/support/mapPage.ts`
  - `web/tests/support/overlayCanvas.ts`
  - `web/tests/support/projects.ts`
  - `web/tests/support/sheetScenes.ts`
  - `web/tests/support/storageProbe.ts`
- `e3463e4` Check that sheet exports run in a Worker and that each zip entry is the Rust-written PDF
  - `.github/workflows/ci.yml`
  - `core/crates/omstr-pdf/tests/sheets_zip_entries.rs`
  - `docs/reports/W5a-2-fix.md`
  - `web/tests/editor-print-export.spec.ts`
- `a98e20a` Pin the PDF underlay origin and require the ten W5a-2-fix flows in the port check
  - `core/crates/omstr-pdf/tests/pdf_import.rs`
  - `docs/test-port/W5a-2.md`
  - `web/tests/support/testPortCheckW5a2.mjs`
- `9c551ef` Keep the paper picture and PDF-writer hooks out of the deploy build
  - `web/src/editor/testingHook.ts`
  - `web/tests/editor-paper-picture.spec.ts`
  - `web/tests/editor-print-export.spec.ts`
  - `web/tests/support/mapPage.ts`
- `1713cad` Bring the sheet drags back under the editor-sheet-cost line
  - `core/crates/omstr-wasm/src/canvas/printed_page.rs`
  - `web/src/canvas/overlayPainter.ts`
- `4086653` Write the W5a-2-fix report
  - `docs/reports/W5a-2-fix.md`
- `5ca3e2d` Record why drawing the reference on a screen-like canvas did not fix Linux WebKit
  - `docs/reports/W5a-2-fix.md`
- （このコミット）Skip only the screen-canvas pixel comparisons on Linux WebKit
  - `docs/reports/W5a-2-fix.md`
  - `web/tests/editor-paper-picture.spec.ts`
  - `web/tests/editor-print-preview.spec.ts`
  - `web/tests/support/coarseCanvasEdges.ts`
