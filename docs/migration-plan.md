# Swift 版から Web 版への移行計画

2026-12-01 に、omstr を Web 版一本で作り直すと決めた。この文書は、Swift 版の機能をどの順で、どの区切りで Web 版へ移すかを決める。各段は別のセッションに丸ごと任せる単位で、段ごとにこの文書を読んでから始める。

## 前提

- **構成**: 中核は Rust で書き、WebAssembly にする。描画は WebGL2。画面は TypeScript。Windows と Mac は Tauri で包み、iPad は PWA（ホーム画面に置ける Web アプリ）で配る
- **置き場所**: このリポジトリ（`omstr-web`）を本体として育てる。計測用の試作（`core/`・`web/`）が出発点になる
- **Swift 版**: `../omstr` は新しい機能を足さず、移植元として読むだけにする。HEAD は c066669 で、約 4.0 万行（画面 1.6 万行）、テスト約 2.7 万行
- **軽さの裏付け**: 試作で、実地図 3 枚（最大 3MB・頂点 216 万）が iPad Safari 27.2 で毎秒 60 フレーム、1 フレームの描画 5ms 前後、読み込み 0.7 秒以内、メモリ一定だった（README の計測結果）。文字と破線の隙間は未描画で、その分の余裕は未確認
- **iPad と出力**: iPad 版は自分用のコース設定が目的。出力は Mac と Windows で足りるが、Web 一本なので iPad でも出力が動いて困ることはない

## 段の一覧

```mermaid
flowchart LR
  W0[W0 土台] --> W1[W1 地図の描画]
  W0 --> W2[W2 保存形式とモデル]
  W2 --> W3[W3 編集の中核]
  W1 --> W4[W4 画面]
  W3 --> W4
  W4 --> W5[W5 出力]
  W4 --> W6[W6 配布]
  W5 --> W6
```

W1 と W2 は互いに依存しないので、同時に別のセッションで進められる。

| 段 | 届けるもの | 移植元（Swift 版） | 終わりの条件 |
|---|---|---|---|
| W0 土台 | Rust のワークスペースを crate に分け、WebAssembly の境界と TypeScript の土台、テストの仕組み、Swift 版との突き合わせ（基準ファイルの生成）を用意する | Package.swift のモジュール分け、開発用 CLI | `cargo test`・型検査・ブラウザのテストが一つのスクリプトで回る。Swift 版の CLI から基準ファイルを作る手順がある |
| W1 地図の描画 | OCAD 地図の見た目を Swift 版と揃える。文字、破線の隙間、二重線の側線、紫の差し込み、画面外の省略。iPad で再計測する | OCADKit、MapRender | Swift 版の基準 PNG と許容差内で一致する。iPad Safari で毎秒 60 フレームを保つ |
| W2 保存形式とモデル | 保存形式の読み書き（版 0〜8 の移行を含む）、コースのモデル、パスのブール演算、緯度経度、検査の規則 | CourseModel、Geometry、Geodesy、Rules、Symbology | 版 0〜8 の見本を読め、版 8 の書き出しが見本と 1 バイトずつ一致する。分岐の列挙・リレーの公平さ・緯度経度・検査の結果が Swift 版と一致する |
| W3 編集の中核 | 押した物で動きを決める規則、選択、分岐・シート・分割・マスクの編集、曲線の当てはめ、取り消しとやり直し | CourseEditor | 画面なしのテストで、Swift 版の編集テストと同じ結果になる |
| W4 画面 | 段階（地図〜出力）ごとの画面、ツールの台、左の目次と 1 ページずつのサイドバー、カード、定義の記号の格子、コースの重ね描き、iPad のタッチ操作 | OmstrApp（作り直し）、docs/ux1〜ux3 の報告 | 地図を開いてコースを組み、保存して開き直せる。同じ操作が Mac のブラウザと iPad でできる |
| W5 出力 | PDF（コース地図・定義表・シート・分割範囲）、IOF XML 3.0、OCAD 2018 の .ocd | Export | 同じ入力から、Swift 版と同じ内容の出力になる（PDF は絵の比較、XML は一致と XSD の検証、.ocd は読み直して中身を比較） |
| W6 配布 | PWA（通信なしで動く、更新の配信）、Tauri で Mac と Windows のアプリにする、自動更新 | scripts/build-app.sh | 知人に URL か配布ファイルを渡せば使える |

PDF や画像を下絵にする機能（Swift 版の UnderlayLibrary）は W1 に入れず、W4 か W5 の途中で pdf.js などを使って足す。

## 決めたこと（Decisions）

| 論点 | 決めたこと | 採らなかった案と理由 |
|---|---|---|
| 状態の持ち主 | 文書（コース・取り消しの履歴）は Rust が持つ。TypeScript は表示と入力の受け渡しだけをする | TypeScript で状態を持つ案。Swift 版の CourseEditor の規則を二つの言語に分けると、規則の正本が割れる |
| パスのブール演算 | i_overlay か Clipper2（Rust 版）のどちらかを W2 の最初に Swift 版のマスクの基準で比べて決める | 自作。マスク・記号を隠す・シートの切り抜きの精度を自分で保証するのは重い |
| 文字 | rustybuzz と ttf-parser で字形を組み、SDF（距離場の文字テクスチャ）で WebGL に描く。フォントは Arial と寸法が同じ Liberation Sans（SIL OFL）を同梱する | ブラウザの Canvas で文字を描く案。WebAssembly からは OS のフォントを選べず、PDF・.ocd の出力と字幅がずれる |
| PDF | pdf-writer で Rust から書く | ブラウザの印刷機能。紙の寸法と色の再現を制御できない |
| Swift 版との突き合わせ | Swift 版の CLI（omstr-project・omstr-export・ocad-render など）で基準ファイルを作り、このリポジトリの fixtures に固定する。Swift 版はその後動かさない | 毎回 Swift 版を動かして比べる案。Swift 版の開発を止めるので、手元で常に動く保証がない |
| 実地図 | git に入れない。テストは合成の .ocd で行い、実地図は環境変数で渡したときだけ使う（Swift 版と同じ） | 実地図をコミットする案。他人の地図で、権利の確認が要る |

## 着手前にユーザーへ確かめること

次は戻すと手戻りが大きいので、該当する段を始める前に確かめる。

1. **保存形式（W2 の前）**: Swift 版の `.omstr` はフォルダで、地図は `../maps/MAP.ocd` のように外を相対パスで指す。ブラウザ（特に iPad の Safari）はフォルダを開けず、相対パスもたどれない。推奨は、版 9 として一つのファイル（zip で、中に project.json と地図そのものを入れる）に変え、版 0〜8 のフォルダは読み込み時に変換する案。地図を同梱しない案（開くたびに地図を選ばせる）と比べて決める
2. **Swift 版の未コミットの変更（W0 の前）**: `../omstr` にサイドバーの作り替えの途中の変更が残っている。コミットして区切るか、破棄するかを決める
3. **iPad で出力を見せるか（W4 の前）**: 以前は「iPad は出力なし」としていた。Web 一本なら出せるが、画面を絞るために隠すかどうか

## 移さない・後回しにするもの

- Swift 版の開発用 CLI のうち計測用のもの（ocad-bench など）。必要になった時点で Rust の examples に作る
- Swift 版でも未完成のもの（両面の刷り分け、分割範囲ごとの定義表、シート上の定義表、窓ごとの縮尺、多角形の窓、OCAD へのシートの書き出し）。Web 版で同じ機能に追いついてから考える
- Swift 版の既知の不具合（色の表によっては紫の差し込みが崩れる、など）は、移植の途中で再現したら直す。わざわざ再現させない

## 参照

- 各段の報告: `../omstr/docs/m0-report.md`〜`m6-report.md`、`ux1-report.md`〜`ux3-report.md`
- 保存形式: `../omstr/Sources/CourseModel/ProjectFormat.swift` と `Version*Migration.swift`、見本は `../omstr/Tests/CourseModelTests/Fixtures/format-v0`〜`v8`
- 同梱データと権利: `../omstr/THIRD_PARTY_NOTICES.md`（Purple Pen 由来の記号と OCAD の読み書きは BSD 3 条項）
- 外部の設計書: ryusui-seikuken の `docs/mvp-design.md`（コミット 468f53e）
