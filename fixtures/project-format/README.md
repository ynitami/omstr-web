# 保存形式の正解データ

Swift 版の `ProjectFormat` が版 0〜8 の見本を読んだ結果を、Rust の `omstr-model` と突き合わせるための正解データ。`core/crates/omstr-model/tests/swift_golden.rs` の `every_swift_format_sample_reads_to_the_same_normalized_json` が読む。`input/` の見本は、保存形式のテスト（`tests/project_format.rs` など）の入力にもなる。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（今は omstr の `c06666992efba8a220a3dd9fd99d70e928282ac4`） |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenProjectFormatTests.swift`（`testGoldenWriteProjectFormat`） |
| 入力 | Swift 版の `Tests/CourseModelTests/Fixtures/` の木（`Bundle.module` から写す） |

作り直すコマンドは次の通り（リポジトリの根で）。スクリプトは使い捨てのコピーに上のテストを写して書き出し、Swift 版のコードは変えない。

```bash
scripts/swift-goldens.sh --commit c066669 --out "$PWD/fixtures"
```

## 中身

| 場所 | 中身 |
|---|---|
| `input/<フォルダ>/` | Swift 版の見本をバイトを変えずに写したもの。版 0 は `project.json` を直に、版 1 以降は `sample.omstr/project.json` に持つ。`format-v4-m4a` は版 4 の一回目の見本 |
| `decoded/<フォルダ>.json` | Swift 版の `ProjectFormat.decode` が通った見本を、`ProjectFormat.encode` で書き直したもの（版 8 の形） |
| `refused/<フォルダ>.txt` | `decode` が断った見本の誤りを `String(describing:)` で書いたもの。末尾に改行は無い |

今の件数は `decoded/` が 9、`refused/` が 1（`format-v0` を `missingMigration(from: 0)` で断る。出荷の移行の列に版 0→1 が無いため）。

```bash
find fixtures/project-format/decoded fixtures/project-format/refused -type f | wc -l
```

`.omstr` は Swift 版のパッケージのフォルダの拡張子で、ここでは見本のフォルダの名前として残している。Web 版の zip の拡張子とは別。

## 比べ方

`input/` のフォルダの集合が、`decoded/` と `refused/` のファイルの名前の集合と等しいことを確かめてから、見本ごとに Rust で読む。

- Rust でも読めたもの: Rust の書き出しと `decoded/` を、正規化した JSON で比べる。オブジェクトはキーの集合と値、配列は順のまま、文字列・真偽・`null` は完全に等しい。数は、どちらも小数部が 0 で絶対値が 2^53 未満で 0 でなければ値で、ほかは `f64::to_bits` で比べる（`0` と `-0` を分ける）。許容は足さない。バイト列とキーの順は比べない
- Rust が断ったもの: Rust の誤りを Swift の表記に直し、`refused/` の文と比べる。直せる誤りは `notAProject`・`missingVersion`・`newerVersion(found:supported:)`・`missingMigration(from:)` で、ほかは一致しない文になってテストが落ちる
