# 検査の正解データ

Swift 版の `Rules`（規則セット・下絵の地物の取り出し・交差とコントロールと分岐の検査）を、Rust の `omstr-rules` と突き合わせるための正解データ。`core/crates/omstr-rules/tests/rules_golden.rs` が読む。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（omstr の `ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 書き出したテスト | `goldens/swift/RulesTests/GoldenRulesTests.swift`（`testGoldenWriteRules`） |

作り直すコマンドは次の通り（リポジトリの根で）。ddcd252 を取り出した clone を `--source` に渡す。ux4 のコミットは `Sources/Rules` と `Tests/RulesTests` に触れないので戻していない（`reverts` は空）。

```bash
scripts/swift-goldens.sh --commit ddcd252 --source <ddcd252 の clone の絶対パス> --out <空のフォルダの絶対パス>
scripts/swift-goldens.sh --compare <そのフォルダ>
```

## ファイル

| ファイル | 場面 | 中身 |
|---|---|---|
| `features.json` | 地図 6・輪の場面 13 | 合成の地図からの `UnderlayFeatures.extract` と、`OcadOutline.rings` を直に呼んだ結果 |
| `findings.json` | 35 場面・所見 190 | 場面の全部のコースに交差・コントロール・分岐の検査をかけた所見と、レッグと枝の長さ |
| `rule-sets.json` | 版 2 つ・無い参照 3・`newestBundled` 6 | 埋め込んだ規則セットを `JSONEncoder` で書いた物、無い参照の `RuleSetError` の文言、`newestBundled(replacing:)` の結果 |
| `number-formats.json` | 24 値 | `String(format: "%.0f", x)` と `Int(x.rounded())` の結果 |
| `rules-map.ocd` | — | 地物の取り出しの合成の地図 |
| `crossing-map.ocd` | — | 交差の場面と見本の場面で使う合成の地図 |

### `features.json`

最上位は `{"maps": [...], "rings": [...]}`。

- `maps`: 地図ごとに `name`・`file`（.ocd の名前）・`isomNumbers`・`toReference`（`a`・`b`・`c`・`d`・`tx`・`ty`）・`statusChanges`（`index` と `status`）・`features`（`isom`・`symbol`・`kind`（`line`・`area`）・`rings`（輪ごとの点の列））。
- `rings`: `name`・`coordinates`（生の `x`・`y` と印）・`rings`（輪ごとの点の列）。

| 地図 | 中身 |
|---|---|
| `rules-map/identity` | 規則 v2 の下絵の七つの番号を恒等の変換で取り出す |
| `rules-map/turned` | 同じ番号を、回し・拡大・平行移動を合わせた変換で取り出す |
| `rules-map/other-symbols` | 規則に無い 410・412 と、記号の無い 999 も番号に入れる |
| `rules-map/only-520` | 520 だけを取り出す |
| `rules-map/status` | 読み直した .ocd の 18・19・20 番目の物を隠した・消した・取り消し用に消したにしてから取り出す |
| `crossing-map` | 交差の場面の地図（`findings.json` から名前で指す） |

### 状態を書き換えた物

`OcadMapWriter` は物の状態をいつも Normal で書く。隠した物・消した物の場面は、書いた .ocd を `OcadFile` で読み直し、`objects[index].status` を書き換えてから取り出した。Rust も同じ .ocd を読み、`statusChanges` の添字を同じ状態に書き換えてから取り出す。

### 合成の地図の中身

`rules-map.ocd` は、規則 v2 の下絵の記号の七つ（520・201・301・307・515・518・529）を線と面の両方の種類で置き、規則に無い記号（410・412）、曲線（制御点の付いた座標）と先頭が制御点の座標の列、穴のある面と穴が空の輪になる面、点が 1 つしかない輪、同じ番号の記号が二つある場合、記号の無い物の番号（518005）、点の記号（301002）を含む。`crossing-map.ocd` は、交差の場面と見本の場面のレッグの下に来るよう、同じ記号の線と面を置いた物。

### `findings.json`

最上位は `{"scenes": [...]}`。場面ごとに `name`・`group`・`ruleSet`（`id`・`version`）・`event`（`ProjectFormat.encode` の封筒）・`roundTrips`（封筒を通した event が元と等しいか）・`features`（使った地図の `name`・`toReference`・`isomNumbers`・`statusChanges`。使わなければ `null`）・`hasForkingChecker`・`courses`。

`courses` はコースと検査（`crossing`・`control`・`forking`）の組ごとに `course`・`checker`・`findings` を持つ。所見は `ruleID`・`severity`・`course`・`subject`・`location`・`message`。交差の組はレッグごとの `legs`（`from`・`to`・`drawnLength`・`measuredLength`・`alongPath`）を、分岐の組は分岐ごとの `branchLengths`（`fork` と、枝ごとの `branch`・`millimetres`・`metres`、目録が作れなければ `null`）を診断として持つ。

| 群 | 場面の数 | 中身 |
|---|---|---|
| `crossing` | 12 | 下絵の地物（v1・v2）、曲げたレッグとコースごとの形、特設記号（v1・v2）、711 の角度、線に沿う距離、矩形の境（`edge-start`・`edge-end`・`edge-maxy`）、寄せた地図、長さ 0 などの崩れたレッグ |
| `control` | 2 | コードの端の場合・重なり（trim・NFC と NFD）・二度通るポスト・定義の有無（v1・v2） |
| `forking` | 20 | 公平な割り当て・割り当て無し・割り切れない・形の決まりに反する・走順・同じ枝を二度・最終走の共通のポスト・枝の長さの差の境・個人戦・v1 |
| `sample` | 1 | format-v9 の見本の全部のコースに三つの検査をかけた物（交差の地物は `crossing-map`） |

### 付け替えた id

id なしで作る物は、計算と `ProjectFormat.encode` の前に、場面の中の順番（0 始まり）で決まる固定の値へ付け替えた。`Control` → `control-<k>`、`Course` → `course-<k>`、`CourseControl` → `course-control-<k>`、`Leg` → `leg-<k>`、`SpecialSymbol` → `special-<k>`。`ForkingEvent` で作る分岐の場面は、id を書いて作るのでそのまま。正解に乱数の UUID は無い。
