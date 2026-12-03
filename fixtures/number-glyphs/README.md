# 番号の字幅の正解データ

Swift 版の `NumberGlyphs`（CoreText の `ArialMT`）の字幅と字の墨の矩形を、Rust の `omstr-model` の番号の字形の仮の表（`src/number_glyphs.rs` の定数）と突き合わせるための正解データ。`core/crates/omstr-model/tests/course_layout_golden.rs` の `the_number_glyph_table_gives_the_swift_widths_and_boxes` が読む。Rust の表は、このファイルから作った。本物の字形は WT が差し替える。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `cda3f2cf31457a96e78ff49a6a4e1e499d8cf6cf`） |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenCourseLayoutTests.swift`（`testGoldenWriteNumberGlyphWidths`） |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit cda3f2c --out "$PWD/fixtures"
```

## 中身

`widths.json` の一つ。

| キー | 中身 |
|---|---|
| `font` | 字形の書体の名前（`ArialMT`） |
| `characters` | `0123456789/` の 11 字 |
| `advances` | `digitHeight` = 1 での字ごとの送り幅（`NumberGlyphs.size(of:digitHeight:).width`） |
| `inkBoxes` | `digitHeight` = 1 での字ごとの墨の矩形 `[x, y, 幅, 高さ]`（`NumberGlyphs.path(_:digitHeight:center: .zero).boundingBoxOfPath`） |
| `pairs` | 11 字の二字の並び全部（121）の `text` と幅 |
| `strings` | `fixtures/course-layout/layouts.json` の場面に出る（文字列, `digitHeight`）の全部について、`text`・`digitHeight`・幅 `width`・外接矩形 `box`（中心を原点に置いた `path` の物） |

字の墨の矩形と `strings` の `box` の原点は、字（文字列）の中心（Swift の `center: .zero`）で、左下の角ではない。

二字の詰めは、二字の幅から二つの送り幅を引いた物。この表では `11` だけが詰まる。
