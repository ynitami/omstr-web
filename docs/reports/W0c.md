# W0c 正解の書き出しの報告

## 引き継ぎ

終わった。完了条件 1〜9 はすべて満たした。窓を開いて撮るテストも流せたので、`--skip OmstrAppTests` は使っていない。

手で作った自分用の Swift のコピー `tmp/swift/W0c-dev`（約 860MB）と、Rust の使い捨ての crate のビルド物 `tmp/W0c/ocad-probe-target`（約 9MB）が残っている。どちらも `tmp/` の下でコミットには入らない。消そうとした `rm -rf` が権限の設定で拒まれたため、持ち主が消す。スクリプトが作るコピーは、スクリプトの中の `trap` で毎回消えている（完了条件を流したあとの `tmp/swift/` は、この 2 つのほかに参照用のコピー `c066669` だけ）。

## 完了条件ごとの結果と根拠

どのコマンドも `--source "$PWD/tmp/swift/c066669"` を付けて流した（下では省く）。ログは `tmp/W0c/` にある。

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1. スクリプトで正解を作れる | 満たす | 0 で終わり、9 ファイルすべてが「kept」（一致したので上書きしない）。そのあとの `git status --short` は空 |
| 2. 作り直した結果が固定したものと一致する | 満たす | 作り直しも `--compare` も 0 で終わる |
| 3. 戻すコミットを一つ与えても作り直せる | 満たす | 0 で終わり、`grep -q 4bd81a0` が通る |
| 4. 合成の .ocd と基準 PNG | 満たす | `.ocd` は 2、PNG は 2 枚とも 800 × 800 |
| 5. 窓を開いて撮る正解 | 満たす | `fixtures/canvas-unmasked/` に 1 枚。差が 3 を超える画素は 0 |
| 5b. 比べる処理が違いを見つける | 満たす | 3 つの壊し方すべてで 1 で終わる |
| 5c. 参照用のコピーが変わっていない | 満たす | `status --short` が空、HEAD は c066669 |
| 6. 全テストが一つのスクリプトで通る | 満たす | 0 で終わり、そのあとの `git status --short` は空 |
| 7. 配信のビルドに地図が入らない | 満たす | ビルドは 0 で終わり、`find` は何も出さない |
| 8. 報告 | 満たす | この文書 |
| 9. 未コミットの変更が無い | 満たす | 最後のコミットのあとの `git status --short` が空 |

### 条件 1

```bash
scripts/swift-goldens.sh --commit c066669 --out "$PWD/fixtures"
git status --short
```

出力の終わりは「swift-goldens: kept」が 9 行（`canvas-unmasked/image-course-A.png`、`geometry/` の 2 つ、`goldens-source.json`、`ocad/` の 5 つ）。書き出しのテストの中で、合成の .ocd の読み戻し（記号の種類と条件、フォント名、`MapScene.notes` が空）と、窓の画像と Swift 版の記録との比べが通った。`render.json` の条件（2 枚の画素が違う、2 枚とも白でない画素がある）もスクリプトの中で通った。

最初に作ったとき（`tmp/W0c/first`）は、`diff -r -x README.md tmp/W0c/first/geometry fixtures/geometry` が何も出さなかった。

### 条件 2

```bash
scripts/swift-goldens.sh --commit c066669 --out "$PWD/tmp/W0c/rebuild"
scripts/swift-goldens.sh --compare "$PWD/tmp/W0c/rebuild"
```

2 つとも 0。2 つ目の出力は `swift-goldens: .../tmp/W0c/rebuild matches fixtures`。

### 条件 3

```bash
scripts/swift-goldens.sh --commit 4bd81a0 --revert 4bd81a0 --out "$PWD/tmp/W0c/revert-one"
grep -q 4bd81a0 tmp/W0c/revert-one/goldens-source.json
```

どちらも通る。記録の `commit` と `reverts` はどちらも `4bd81a026cae90ca9af2bb36f284974044d893d6`。

`--compare "$PWD/tmp/W0c/revert-one"` は 1 で終わる。違いとして出たのは作った元の記録の 2 行だけで、正解のファイル 8 つは全部 `fixtures/` と一致した。

```text
differs: goldens-source.json: commit: 4bd81a026cae90ca9af2bb36f284974044d893d6 / fixtures c06666992efba8a220a3dd9fd99d70e928282ac4
differs: goldens-source.json: reverts: ["4bd81a026cae90ca9af2bb36f284974044d893d6"] / fixtures []
```

### 条件 4

```bash
git ls-files fixtures | grep -c '\.ocd$'
sips -g pixelWidth -g pixelHeight fixtures/ocad/*.png
```

1 つ目は 2。2 つ目は 2 枚とも幅 800・高さ 800。

### 条件 5b

`tmp/W0c/rebuild` を 3 つに写して、それぞれ一つずつ壊した。

| 壊し方 | `--compare` の終わり方 | 出た違い |
|---|---|---|
| 文字ありの PNG を文字なしの PNG で上書き | 1 | `ocad/synthetic-with-text.png: 2400 of 640000 pixels differ by more than 0 (share 0.00375, allowed 0.0), largest 255` |
| `geometry/scenes.json` の 1 バイトを変える | 1 | `geometry/scenes.json: ... differ: char 325, line 1` |
| `geometry/primitives.json` を消す | 1 | `missing: geometry/primitives.json` |

### 条件 5c

```bash
git -C tmp/swift/c066669 status --short
git -C tmp/swift/c066669 rev-parse --short HEAD
```

1 つ目は空、2 つ目は `c066669`。

### 条件 6

```bash
OMSTR_TEST_OUT="$PWD/tmp/W0c" scripts/test.sh
git status --short
```

1 つ目は「すべて通った」で 0 で終わった。cargo test は 135 件が通り 5 件が ignore（W0b の対称差の 5 場面）、Playwright は WebKit 7 件・Chromium 10 件が通った。2 つ目は空。`docs/progress.md` の「知られた失敗」は無い。この段は `core/` と `web/` を変えていない。

### 条件 7

```bash
mkdir -p tmp/W0c/deploy && git archive HEAD | tar -x -C tmp/W0c/deploy && (cd tmp/W0c/deploy && scripts/build-deploy.sh)
find tmp/W0c/deploy/web/dist -iname '*.ocd' -print
```

`tmp/W0c/deploy` はまだ無かったので、`rm -rf` を省いて空のフォルダから流した。1 つ目は 0 で終わり、2 つ目は何も出さない。`git archive` の中身には `fixtures/ocad/` の 2 つの .ocd が入っていて、`.gitignore` の例外が効いている。

## 正解の仕組みの使い方

### 呼び方

```bash
scripts/swift-goldens.sh --commit <SHA> [--revert <SHA>]... [--skip <ターゲット>]... [--source <パス>] [--keep] --out <絶対パス>
scripts/swift-goldens.sh --compare <絶対パス>
scripts/swift-goldens.sh --help
```

| 引数 | 意味 |
|---|---|
| `--commit` | 書き出す Swift 版のコミット。記録には完全な SHA で書く |
| `--revert` | コピーで戻すコミット。何度でも渡せて、渡した順に `git revert --no-edit` する |
| `--skip` | 写さず流さないテストターゲット。窓を開くテストが流せない機械では `--skip OmstrAppTests` |
| `--source` | clone の元。既定は omstr-web の根から見た `../omstr` |
| `--keep` | 使い捨てのコピーを残す（`tmp/swift/swift-goldens.XXXXXX`）。書き出しのテストを直して流し直すとき、そこで `swift build --build-tests` を流せば差分だけがビルドされる |
| `--out` | 書き出す先。`"$PWD/fixtures"` ならコミットする正解の並びになる |
| `--compare` | 渡したフォルダを `fixtures/` と比べる |

流れは次の通り。

```mermaid
flowchart TD
  A[clone して --commit を checkout] --> B[--revert を順に戻す]
  B --> C[goldens/swift/ターゲット/Golden*.swift を写す]
  C --> D{コピーの変更は写したファイルだけか}
  D -- いいえ --> X[1 で終わる]
  D -- はい --> E{空きが 5GB 以上か}
  E -- いいえ --> X
  E -- はい --> F[swift build --build-tests]
  F --> G[ターゲットごとに swift test --filter ターゲット.Golden]
  G --> H{ファイルが増えたか}
  H -- いいえ --> X
  H -- はい --> I[render.json のとおり ocad-render で描き、条件を確かめる]
  I --> J[goldens-source.json を書く]
  J --> K[一致しないファイルだけ --out へ写す]
  K --> L[コピーを消す]
```

ビルドと書き出しの時間は、この機械では新しいコピーで約 1 分半だった（W0b の報告の約 15 分より短い）。打ち切りはビルド 3600 秒、ターゲットごとの書き出し 1800 秒。

### 書き出しのテストを足す手順

1. `goldens/swift/<Swift のテストターゲット名>/Golden<何か>.swift` を置く。クラス名は `Golden` で始める（`swift test --filter <ターゲット>.Golden` に当てるため）。同じターゲットの既存の型の名前とぶつけない（例: MapRenderTests の `OcadFixture`・`ByteWriter` など）
2. テストは環境変数 `OMSTR_GOLDEN_OUT` を読み、その下の自分のフォルダ（例 `courses/`）に書く。フォルダは他のターゲットと分ける。スクリプトは、ターゲットを流す前と後のファイルの差を、そのターゲットが書いたファイルとして記録する。何も書かなければ 1 で終わる
3. 毎回同じバイトになるように書く。JSON はキーを並べ替えて書き、日時を入れない。スクリプトは `SWIFT_DETERMINISTIC_HASHING=1` で流すので、辞書の並びは毎回同じになる
4. ocad-render で描く物があれば、同じフォルダに `render.json` を書く（下の形）。スクリプトにファイル名や dpi を足す必要は無い
5. 窓を開くテストは `@MainActor` にし、`CanvasPictures` と `AppHarness` を使う。OmstrAppTests のテストターゲットの `Fixtures` は `Bundle.module` で読める
6. PNG を許容つきで比べるフォルダなら、`scripts/swift-goldens.sh` の `png_tolerance` に行を足す（既定は完全な一致）
7. `scripts/swift-goldens.sh --commit <X> --out "$PWD/tmp/<段>/first"` で作り、中身を確かめてから `--out "$PWD/fixtures"` で書いてコミットする。フォルダに README を置く（スクリプトは自分が作らないファイルを消さない）

`render.json` の形は次の通り。パスは `render.json` を置いたフォルダからの相対。`checks` は省ける。

```json
{
  "renders": [
    {"input": "map.ocd", "output": "map.png", "dpi": 200, "region": "minX,minY,maxX,maxY"}
  ],
  "checks": [
    {"kind": "differ", "images": ["a.png", "b.png"]},
    {"kind": "non-white", "images": ["a.png"]}
  ]
}
```

`region` は ocad-render の `--region` にそのまま渡すので、`print` や `extent` も書ける。`differ` は 2 枚の画素が一つでも違うこと、`non-white` は白でない画素があることを確かめる。描いた PNG は、`render.json` を書いたターゲットのファイルとして記録する。

### 出力の並び

`--out` の下は、書き出しのテストが書いたフォルダの並びそのまま。

| パス | 書くターゲット |
|---|---|
| `geometry/` | GeometryTests |
| `ocad/` | MapRenderTests（PNG はスクリプトが ocad-render で描く） |
| `canvas-unmasked/` | OmstrAppTests |
| `goldens-source.json` | スクリプト |

### 作った元の記録の形

`goldens-source.json` は次のキーを持つ。キーと一覧はどれも並べ替えて書く（`reverts` だけは渡した順）。日時、戻したあとの HEAD、clone の元のパスは書かない。

| キー | 中身 |
|---|---|
| `commit` | `--commit` の完全な SHA |
| `reverts` | 戻したコミットの完全な SHA の一覧 |
| `skipped` | `--skip` で外したターゲットの一覧 |
| `targets` | ターゲットごとの、書き出したファイルの一覧（`--out` からの相対パス） |

### 比べ方と許容

`--compare` は次の順に比べ、違いを一行ずつ出す。どれか一つでも違えば 1、全部一致すれば 0。

| 比べるもの | 規則 |
|---|---|
| 渡したフォルダのファイル | `fixtures/` の同じパスと比べる。`fixtures/` に無ければ違い |
| PNG | 解いた画素の RGB で比べる。許容はフォルダごとに `png_tolerance` の表。今は `canvas-unmasked/` が「差 3 を超える画素が 0.05% 以下」、ほかは完全な一致 |
| PNG 以外 | バイトで比べる |
| `fixtures/` の記録にあって、渡したフォルダに無いファイル | 違い。ただし渡したフォルダの記録が `skipped` に挙げるターゲットの分は除く |
| 作った元の記録 | バイトでは比べない。`commit`、`reverts`、両方で外していないターゲットの `targets` を比べる |

`fixtures/` に記録が無いときは、記録にもとづく比べを飛ばしてファイルどうしだけ比べる。PNG を解く道具は `scripts/lib/png.swift` で、`/usr/bin/swift` で流す。ImageIO で読み、sRGB の `premultipliedLast` の RGBA8 に描いて比べる（Swift 版の `RGBAImage` と同じ）。Swift のコピーは要らない。

`--out` へ写すときも同じ規則を使う。同じパスに一致するファイルがあれば上書きしない。

## 作った正解の一覧

| ファイル | 中身 | 使う段 |
|---|---|---|
| `fixtures/goldens-source.json` | 作った元の記録。今は c066669、戻したコミットと外したターゲットは無し | 後の段すべて |
| `fixtures/geometry/scenes.json`・`primitives.json` | W0b の正解。この段のスクリプトで作り直し、バイトで同じ | W0b |
| `fixtures/ocad/synthetic-with-text.ocd` | 合成の地図（文字あり）。色 6・記号 11・物 12 | V・W2c（入力）、WT（PNG の元） |
| `fixtures/ocad/synthetic-without-text.ocd` | 上から文字の物 2 つを除いたもの | W1（PNG の元） |
| `fixtures/ocad/synthetic-with-text.png` | 文字ありの基準 PNG | WT |
| `fixtures/ocad/synthetic-without-text.png` | 文字なしの基準 PNG | W1 |
| `fixtures/ocad/render.json` | 2 枚の描き方と確かめる条件 | スクリプト |
| `fixtures/canvas-unmasked/image-course-A.png` | 窓を開いて撮った 1 枚（合成の画像の下絵、コース A、バリエーションの表示） | WC |

合成の .ocd の記号は次の通り。色・座標・画素の対応の詳細は `fixtures/ocad/README.md` にある。

| 番号 | 種類 | 説明 |
|---|---|---|
| 101000 | 線（曲線の物） | 等高線 |
| 201000 | 線 | 通行不能な崖 |
| 301000 | 面（曲線の辺と穴のある物） | 通行不能な水域 |
| 412000 | 面（模様） | 果樹園（模様） |
| 415000 | 面（ハッチ） | 耕作地（ハッチ） |
| 502000 | 線（二重線、`dblMode` 1、塗りと両側の線） | 広い道（二重線） |
| 505000 | 線（破線） | 小径（破線） |
| 520000 | 面 | 立入禁止区域 |
| 531000 | 点（線・面・円・点の要素） | 合成の点記号 |
| 950000 | 文字（Arial） | 地名（欧文） |
| 951000 | 文字（Hiragino Sans） | 地名（日本語） |

基準 PNG は 2 枚とも次の通り。

| 項目 | 値 |
|---|---|
| 範囲 | x・y とも −0.8〜100.8 mm |
| dpi | 200 |
| 画素の大きさ | 800 × 800（1 画素 0.127 mm） |
| 色の換算 | `ColorConversion.naiveRGB`（ocad-render の既定） |

置き換えたフォント（`MapScene.substitutedFonts`）は無かった。Arial と Hiragino Sans はどちらもこの機械に入っている。

## 推奨案で決めたことと、採らなかった案

| 決めたこと | 採らなかった案と理由 |
|---|---|
| 書き出しのテストを `SWIFT_DETERMINISTIC_HASHING=1` で流す | `GoldenGeometryTests.swift` で値を丸める案。書き出す中身を変えることになり、W0b の正解と同じにならない。Swift 版のソースを直す案は制約で禁じている |
| 合成の地図の範囲を −0.8〜100.8 mm にした | 0〜100 mm の範囲。787.4 画素になり丸めが入る。101.6 mm なら 200dpi でちょうど 800 画素で、1 画素が 0.127 mm に揃う |
| 文字の物には範囲（`bounds`）を渡さない | 字の幅を見積もって渡す案。見積もりは Swift 版の結果ではない。基準 PNG は範囲を明示して描くので、索引の範囲は効かない |
| 文字なしの .ocd でも記号の表は文字ありと同じにした | 文字の記号も除く案。ゴールプロンプトの「文字の物だけを除く」に合わせ、2 つの差を物だけにした |
| ターゲットの書いたファイルは、流す前と後のファイルの差で決める | ターゲットとフォルダの対応表をスクリプトに持つ案。正解を足すたびにスクリプトも直すことになる |
| PNG を比べる道具は `scripts/lib/png.swift`（`/usr/bin/swift` で流す） | Node や Rust の PNG の crate を足す案。新しい依存が要る |
| 窓の画像は `image-course-A` | ゴールプロンプトの推奨どおり |
| `--compare` の違いの一行は「differs」「missing」「not in fixtures」で始める | 差分を全部出す案。JSON は 1 行の大きなファイルなので、`cmp` の最初の違う位置だけ出す |

## 計画への追記

- 「Swift 版から正解を取り出す」に足す: 書き出しのテストは `SWIFT_DETERMINISTIC_HASHING=1` で流す（`scripts/swift-goldens.sh` が付ける）。付けないと、Swift の辞書の並びが実行ごとに変わり、`Dictionary` を回して足し合わせる値が最後の桁で変わることがある（W0b の `fillDifferenceBoundsFromPrevious` の 1 つで、4 回に 1 回ほど起きた）
- 許容の値は変えていない。地図の基準 PNG は完全な一致で、同じ機械での作り直しは画素もバイトも同じだった
- 新しいコピーのビルドと書き出しは、この機械で約 1 分半だった。計画やゴールプロンプトの「約 15 分」は、これから見積もり直してよい

## 次の段へ

- V: 合成の .ocd は W0a の `omstr-ocad`（`OcdFile::parse`）で読めた。2 つとも版 2018、色 6、記号 11、診断は空。物は文字ありで 12、文字なしで 10。文字の記号は `SymbolKind::Text` として読まれる。確かめに使った使い捨ての crate は `tmp/W0c/ocad-probe/` にある（`core/` には何も足していない）
- W1: 文字なしの基準 PNG は `naiveRGB` で換算した色で描いてある。`omstr-ocad` の `Color::rgba` と同じ式。画素と地図の座標の対応は `fixtures/ocad/README.md` にある。二重線は `dblMode` 1 で、中心の線の幅は 0
- WT: 「字の位置（基準点と幅）0.05mm 以内」は PNG だけでは判定できない。0.05 mm は 200dpi の 0.4 画素にあたる。Swift 版の字の基準点と幅（`TextRun` と CoreText の行の幅など）を、この仕組みで JSON に書き出す正解が要る。WT が `goldens/swift/MapRenderTests/` に書き出しのテストを足すとよい
- WT・W1: Swift 版の書き出しの部品は `lineText`（線に沿う文字）と `rectangle`（四角）の記号を書けない（`preconditionFailure`）。合成の .ocd にこの 2 つは無い。読み込みと描画は W1（四角）と WT（線に沿う文字）の範囲なので、確かめるには別の書き方（例: W1 が Rust のテストの中で小さな .ocd を組む）が要る
- W2a: CourseModelTests の書き出しのテストは `goldens/swift/CourseModelTests/` に置けば、スクリプトを直さずに流れる。`Bundle.module` の `Fixtures` も読める（OmstrAppTests で確かめた）。フォルダは `courses/` などに分ける
- W2c: 合成の .ocd に 520（面）・201（線）・301（面）の物がある。`UnderlayFeatures.extract` は物の番号を 1000 で割るので、それぞれ 520・201・301 として拾われる。307・515・518・529 は無い
- WC: 窓を開いて撮るテストは画面の記録やアクセシビリティの許可を求めず、約 2 秒で撮れた。残りの 8 枚は `GoldenCanvasUnmaskedTests` の `underlay` と `view` を全部回す形に広げればよい
- `GoldenGeometryTests.swift` の JSON の `source` は「Swift c066669」で固定の文字列。本当に書き出したコミットは `fixtures/goldens-source.json` の `commit` を見る
- `swift test --filter` は、当たるテストが無いバンドルの空の結果も出すので、スクリプトの出力は長い。終わりの「swift-goldens: kept／wrote」の行を見る

## 未検証の一覧

無い。

## テストの割り当てと持ち主の確認

- 割り当てたテストファイルが無いので、`docs/test-port/W0c.md` は作らない
- 持ち主の確認点は無い

## コミットの件名と変更ファイルの一覧

| コミット | 件名 | 変更ファイル |
|---|---|---|
| 028e5ed | Write Swift goldens with one script and add the W0c goldens | `.gitignore`、`scripts/swift-goldens.sh`、`scripts/lib/png.swift`、`goldens/swift/GeometryTests/GoldenGeometryTests.swift`、`goldens/swift/MapRenderTests/GoldenSyntheticOcadTests.swift`、`goldens/swift/OmstrAppTests/GoldenCanvasUnmaskedTests.swift`、`fixtures/goldens-source.json`、`fixtures/geometry/README.md`、`fixtures/ocad/`（README.md・render.json・.ocd 2 つ・PNG 2 枚）、`fixtures/canvas-unmasked/`（README.md・PNG 1 枚） |
| （このコミット） | Report W0c | `docs/reports/W0c.md` |
