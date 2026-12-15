# 保存形式の正解データ

Swift 版の `ProjectFormat` が版 0〜11 の見本を読んだ結果を、Rust の `omstr-model` と突き合わせるための正解データ。`core/crates/omstr-model/tests/swift_golden.rs` の `every_swift_format_sample_reads_to_the_same_normalized_json` が読む。`input/` の見本は、保存形式のテスト（`tests/project_format.rs` など）の入力にもなる。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（今は omstr の `cda3f2cf31457a96e78ff49a6a4e1e499d8cf6cf`。版 9 を入れた W2a-3 で作り直した）。版 10 と版 11 は下の「版 10 の足し方」「版 11 の足し方」の通り、Mac で作り直さずに足した |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenProjectFormatTests.swift`（`testGoldenWriteProjectFormat`） |
| 入力 | Swift 版の `Tests/CourseModelTests/Fixtures/` の木（`Bundle.module` から写す） |

作り直すコマンドは次の通り（リポジトリの根で）。スクリプトは使い捨てのコピーに上のテストを写して書き出し、Swift 版のコードは変えない。

```bash
scripts/swift-goldens.sh --commit cda3f2c --out "$PWD/fixtures"
```

## 中身

| 場所 | 中身 |
|---|---|
| `input/<フォルダ>/` | Swift 版の見本をバイトを変えずに写したもの。版 0 は `project.json` を直に、版 1 以降は `sample.omstr/project.json` に持つ。`format-v4-m4a` は版 4 の一回目の見本。`format-v9` は Swift 版の `SampleProject.versionNine`（`course-b` が自分の形のレッグ `leg-32-f1` を持つ）。`format-v10` は `SampleProject.versionTen`（`course-a` が `drawsWholeMapInCircles` を立てる）。`format-v11` は `SampleProject.versionEleven`（`course-b` の `symbolSizePercent` が 80） |
| `decoded/<フォルダ>.json` | Swift 版の `ProjectFormat.decode` が通った見本を、`ProjectFormat.encode` で書き直したもの（版 11 の形。レッグは Event ではなくコースごとの `legs` に持ち、どのコースも `drawsWholeMapInCircles` と `symbolSizePercent` を持つ。版 8 以前の見本は、版 8→9 の移行でコースが通る組のレッグを写した形。版 9 以前の見本は、版 9→10 の移行でどのコースも `false`。版 10 以前の見本は、版 10→11 の移行でどのコースも `100`） |
| `refused/<フォルダ>.txt` | `decode` が断った見本の誤りを `String(describing:)` で書いたもの。末尾に改行は無い |

今の件数は `decoded/` が 12、`refused/` が 1（`format-v0` を `missingMigration(from: 0)` で断る。出荷の移行の列に版 0→1 が無いため）。

```bash
find fixtures/project-format/decoded fixtures/project-format/refused -type f | wc -l
```

`.omstr` は Swift 版のパッケージのフォルダの拡張子で、ここでは見本のフォルダの名前として残している。Web 版の zip の拡張子とは別。

## 版 10 の足し方

版 10 は omstr の `86d63897f381f9d48b33b0a5b7b4891a428d566c` で入った。クラウドでは Swift を動かせないので、次の形で足し、`scripts/swift-goldens.sh` では作り直していない。Mac で作り直すときは、このコミット以降を `--commit` に渡す。

- `input/format-v10/` は、そのコミットの `Tests/CourseModelTests/Fixtures/format-v10/` をバイトを変えずに写した
- `decoded/format-v10.json` は `input/format-v10/` と同じバイト列。Swift 版の `ProjectFormatTests` が、見本を開いて書き直すと同じ内容になることを確かめている
- `decoded/` のほかの見本は、版 9 の正解のどのコースにも `"drawsWholeMapInCircles" : false` を足し、`formatVersion` を 10 にした。版 9→10 の移行はこの一つのキーを足すだけで、Swift 版の `ProjectFormatTests` が、移行の後と書き直した後が等しいことを確かめている

## 版 11 の足し方

版 11 は omstr の `e1a0687e571b761a468625410a7a7e94d78322da` で入った。版 10 と同じく、Mac で作り直さずに次の形で足した。

- `input/format-v11/` は、そのコミットの `Tests/CourseModelTests/Fixtures/format-v11/` をバイトを変えずに写した
- `decoded/format-v11.json` は `input/format-v11/` と同じバイト列
- `decoded/` のほかの見本は、版 10 の正解のどのコースにも `"symbolSizePercent" : 100` を `symbolHiding` の後に足し、`formatVersion` を 11 にした。版 10→11 の移行はこの一つのキーを足すだけ

## 比べ方

`input/` のフォルダの集合が、`decoded/` と `refused/` のファイルの名前の集合と等しいことを確かめてから、見本ごとに Rust で読む。

- Rust でも読めたもの: Rust の書き出しと `decoded/` を、正規化した JSON で比べる。オブジェクトはキーの集合と値、配列は順のまま、文字列・真偽・`null` は完全に等しい。数は、どちらも小数部が 0 で絶対値が 2^53 未満で 0 でなければ値で、ほかは `f64::to_bits` で比べる（`0` と `-0` を分ける）。許容は足さない。バイト列とキーの順は比べない
- Rust が断ったもの: Rust の誤りを Swift の表記に直し、`refused/` の文と比べる。直せる誤りは `notAProject`・`missingVersion`・`newerVersion(found:supported:)`・`missingMigration(from:)` で、ほかは一致しない文になってテストが落ちる
