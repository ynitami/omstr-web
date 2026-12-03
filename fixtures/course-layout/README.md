# コースの配置の正解データ

Swift 版の `Event.layout(of:)` の結果を、Rust の `omstr-model` の `Event::layout` と突き合わせるための正解データ。`core/crates/omstr-model/tests/course_layout_golden.rs` の `every_swift_course_layout_matches` が読む。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `cda3f2cf31457a96e78ff49a6a4e1e499d8cf6cf`） |
| 書き出したテスト | `goldens/swift/CourseModelTests/GoldenCourseLayoutTests.swift`（`testGoldenWriteCourseLayouts`） |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit cda3f2c --out "$PWD/fixtures"
```

## 中身

`layouts.json` の一つ。最上位は `{"scenes": [...]}` で、52 件。一件が一つのコースの配置。

| 場面の `name` | 入力 | 件数 |
|---|---|---|
| `sample` | Swift 版の `SampleProject.event`（版 9 の見本）の全部のコース | 4 |
| `forking/<場面名>` | `GoldenForkingScenes.all()` の場面の全部のコース（`fixtures/forking/scenes.json` と同じ場面） | 8 |
| `mask/4d41534b/<番号>` | `MaskCaseGenerator(seed: 0x4D41534B)` の初めの 40 件 | 40 |

| キー | 中身 |
|---|---|
| `name`・`course` | 場面の名前とコースの id。一つの event に複数のコースがある場面は、同じ `name` で `course` が分かれる |
| `event` | `sample` と `forking/…` の場面だけ。`ProjectFormat.encode` の封筒をそのまま置いた物 |
| `source` | 生成器の場面だけ。`{"mask": "cases-4d41534b.json", "index": k}` で、`fixtures/mask/` の場面の番号（0 始まり）を指す |
| `items`・`pickOnlyItems` | 項目ごとの `symbol`・`layer`・`owner`・`shape`。線（`kind` が `stroke`）は道のり `path`・`width`・`dash`・`clip`（無ければ `null`）。塗り（`fill`）は道のり `path` |
| `numbers` | 番号ごとの `courseControl`・`text`・`center`・`digitHeight` |

番号の項目（`owner.kind` が `number`）の塗りは、道のりの代わりに外接矩形 `boundingBox`（`[x, y, 幅, 高さ]`）だけを書いた。字の形は WT が比べる。

道のりの形は `fixtures/mask/README.md` と同じ。

## 読むときの決まり

- 区間の `"radius"` は、cda3f2c では直径を持つ。Rust は `tests/support/swift_event.rs` の `swift_event` で半分にして読む（`fixtures/mask/README.md`）。
- ux4（隙間の切り取り）の出力（円の `disc`、`wholeCutLegs`、当たりの結果、`drawnRange`）は書いていない。`items`・`numbers`・`pickOnlyItems` は ux4 が変えない。
- 生成器の場面の区間・編集・レッグの id は、場面の中の順番の固定の値（`section-<k>`・`edit-<k>`・`leg-<k>`）に付け替えてある（`fixtures/mask/README.md`）。
- 窓の配置・分割の配置・`overviewLayout` は、W2b-2 が別のファイルとフォルダで足す。
