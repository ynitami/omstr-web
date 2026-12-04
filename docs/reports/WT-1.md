# WT-1 報告（フォントと字形の中核）

## 引き継ぎ

区切り 2（`omstr-text` と単体テスト）までコミットした。区切り 3 の途中で、止まって聞く条件に当たったため止まっている。

止まった所:

- 番号の字形を Arimo の輪郭に替えると、窓の配置が変わる。Rust の窓は項目の墨の箱を包む形で中心と大きさを決める（`sheet_layout.rs` の `Enclosure::new`）。番号の墨の箱が Arial と Arimo で違う（`1` の右で 0.18 digitHeight、6 mm の番号で 1.1 mm）ため、番号が囲みの端にある窓が丸ごとずれる。
- `every_swift_window_layout_matches` で 38 の窓のうち 10 が落ちる。回した配置の項目の線をハウスドルフ 0.001 で比べる所が、窓のずれ（最大 1 mm ほど）で落ちる。
- `every_swift_print_page_matches` は、番号の分を `spread` の d に足すと許容が広がり、`PRINT_PAGE_UNVERIFIED` の 4 行（course-m の `courseExtent`・`automaticPrintContent`）が「いま一致する」で落ちる。
- どちらも、直すには「許した変更」の外（窓の比べ方、未検証の表）を変える必要がある。

済んだこと（未コミット）:

- `number_glyphs.rs` の差し替え、`number_glyphs_golden.rs` の二つの比べ（どちらも通る。結果は `tmp/WT-1/number-results.txt`）、`layout_compare.rs`・`course_layout_golden.rs`・`sheet_layout_golden.rs` の許した直し。
- コースの配置の比べ（`course_layout_golden`）は全部通る。

## 持ち込み

- 追いつく Swift 版のコミット: ddcd252。持ち込んだコミットは無い。ux4 は持ち込まない。
- 正解はまだ作っていない。

## 完了条件

全部が未着手（フォントが無いため）。

## Swift 版と Rust の対応

未着手。

## ux4 を外した所

この段で外した物は無い。手順 4 の `grep` は、見本のプロジェクトで次の鍵だけに当たった。どれも c066669 にある ux4 より前の鍵で、期待どおり。

| 鍵 | 数 |
|---|---|
| `circleGaps` | 21 |
| `gaps` | 5 |
| `gap` | 1 |
| `drawsCutLines` | 3 |

## 作った正解の一覧

まだ無い。

## 推奨案で決めたことと、採らなかった案

まだ無い。候補は、欧文が Arimo（Apache-2.0 で予約フォント名が無い見込み）、日本語が BIZ UDGothic（OFL、TrueType、全角 1em の見込み）。どちらも取得して確かめる前の見込み。

## 持ち主の確認

この段には無い（WT-3 で行う）。

## 計画への追記

まだ無い。

## 次の段へ

まだ無い。

## 未検証の一覧

- 完了条件 1〜13 の全部: フォントの取得が権限で拒まれたため。埋めるには、フォントの取得を許すか、元のフォントを `tmp/fonts-src/` に置くことが要る。

## テストの書き写し

この段に割り当てたテストファイルは無い（WT-2 が扱う）。

## コミット

まだ無い。
