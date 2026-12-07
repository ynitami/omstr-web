# course-paint

Swift 版 ddcd252 の画面の層・コースの描く物・白・描く磁北線・カスタムの欠片・記号を隠す計画・クラスの札の正解。WC-1 の Rust の比べ（`core/crates/omstr-export/tests/course_paint_golden.rs`）が読む。

## 作り方

`goldens/swift/OmstrAppTests/GoldenCoursePaintTests.swift` が書き出す。

```bash
scripts/swift-goldens.sh --source "$PWD/tmp/swift/ddcd252" --commit ddcd252 --out "$PWD/fixtures"
```

場面ごとに、`SyntheticProject` に手を加えた文書を開き、表示と段階を決め、`CanvasScene.layers(for:)` を呼んで隠した場面を作り終えるのを待ってから、もう一度層を取って書く。文書の中の乱数の id は、書き出す前に出てきた順の `id-1`・`id-2`… に置き換えるので、流すたびに同じ物になる。

## ファイル

| ファイル | 中身 |
|---|---|
| `scenes.json` | 場面の名前の一覧 |
| `<場面>.json` | 層（id・世代・中身の文字列・範囲・濃さ・合成・白の掛け方）、表示している隠した場面、紫の入れ方、白、コースの項目と CoreGraphics の墨、描く磁北線、カスタムの欠片、記号の一覧と段階ごとの計画、PDF の側の計画、クラスの札 |
| `<場面>/project.json` | 場面の文書（保存形式の JSON） |
| `<場面>/synthetic.ocd`・`<場面>/synthetic.png` | 合成の下絵 |
| `class-label-measures.json` | 札の文字列 9 つの `ClassLabel.measure` |
| `north-line-detector.json` | 合成の `.ocd` の磁北線の検出と選べる記号 |

## 場面

| 場面 | 何を見るか |
|---|---|
| `image-*`・`ocad-insert-*`・`ocad-multiply-*` × `course-A`・`variation-RA`・`overview-RA` | 下絵 3 種と表示 3 種（開いたときの段階） |
| `stage-1`〜`stage-4` | 差し込みの `course-A` にカスタムを置き、段階ごとの層の濃さ |
| `white-window-100-*`・`white-corridor-100-*`・`white-corridor-50-*`（`ocad-insert`・`image`） | 窓とコリドーの白、濃さ 100% と 50% |
| `white-variation-RA` | 分岐のあるコースの選んだ組み合わせの白 |
| `hide-everywhere`・`hide-in-white`・`hide-reduced-map`・`hide-north-lines` | 記号を隠す 4 通り（段階 3） |
| `drawn-*` | 描く磁北線の範囲（全体・白の中）・紫の下と上・磁北と真北（手動の地理参照） |
| `custom-insert`・`custom-multiply` | 4 つの段のカスタム（線・破線・面と縁・点・日本語の文字・無い書体・Arial の `\r\n` を含む文字） |
| `special-objects` | 隙間で二つに分かれた誘導線（破線）と、破線の縁と切り抜いたハッチを持つ立入禁止区域 |
| `no-course` | コースを選んでいないときのカスタム |

`hide-*` の場面は OCAD の下絵の記号を隠す設定を持つ。この 4 つの場面の合成の `.ocd` には、OCAD で隠れた記号（998.0、オブジェクトを一つ持つ）と使われていない記号（997.0）を足してある。記号の一覧の全部の欄（隠れているか・使われているか）をこの二つで確かめる。

## 墨の作り方

線の墨は CoreGraphics の `copy(dashingWithPhase:lengths:)` と `copy(strokingWithWidth:lineCap:lineJoin:miterLimit:)` で作る。経路を 100 倍に広げて破線と太らせをかけ、元の大きさに戻す。CoreGraphics は経路の単位で曲線と丸い角を近似するので、mm のまま太らせると、半径 0.15 mm の丸い角が斜めの切り落としになり、コリドーの縁の面積が 0.4% 減る（画面と PDF は拡大して描くので、この近似は表に出ない）。

窓の白の大きさ: ddcd252 は保存形式の `radius` の欄を直径として読む（652292d、WX に回したコミット）。Rust（c066669 の意味）は同じ欄を半径として読むので、比べのテストは読み込んだ窓の値を半分にしてから白を作る。
