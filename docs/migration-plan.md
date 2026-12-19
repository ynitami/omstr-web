# Swift 版から Web 版への移行計画

2026-12-01 に、omstr を Web 版で作り直すと決めた。この文書は、Swift 版の機能をどの順で、どの区切りで Web 版へ移すかを決める。各段は別のセッションに丸ごと任せる単位で、段ごとにこの文書を読んでから始める。

## 前提

- **構成**: 中核は Rust で書き、WebAssembly にする。描画は WebGL2。画面は TypeScript。まず Mac と Windows の PC のブラウザ（Chrome・Edge・Safari）向けに作り、PWA（インストールできる Web アプリ）で配る。iPad などのモバイルは優先度を下げ、W6 の後の WM でまとめて対応する（2026-12-01 の持ち主の指示）
- **置き場所**: このリポジトリ（`omstr-web`）を本体として育てる。計測用の試作（`core/`・`web/`）が出発点になる
- **Swift 版**: `../omstr` は並行して開発を続ける。移植の起点はタグ `web-port-base`（c066669）。起点より後の変更は「Swift 版の変更の持ち込み」の手順で Web 版へ持ち込む。段のセッションは `../omstr` を読むだけで、そこへの変更・コミット・worktree の追加はしない。Swift 版を動かす必要があるときは、使い捨てのコピーで行う（「Swift 版から正解を取り出す」）
- **軽さの裏付け**: 試作で、実地図 3 枚（最大 3MB・頂点 216 万）が iPad Safari 27.2 で毎秒 60 フレーム、1 フレームの描画 3.4〜4.8ms、読み込み 0.7 秒以内、メモリ一定だった（`web/results/results.jsonl`）。ただし文字と破線の隙間は未描画で、地図は 1 枚ずつ新しいタブで開いた。開き直しや長時間の利用でのメモリは未確認。配信は LAN の http で、HTTPS が前提の Service Worker・OPFS は iPad で試していない
- **モバイルの扱い**: WM までの段は、操作をマウスとキーボードとトラックパッドで設計し、確かめも PC のブラウザで行う。タッチ・iPad の画面の大きさ・共有シートには合わせない。ただし後で WM が困らないよう、中核（Rust）にマウスだけを前提にした規則を入れず、メモリを使いすぎない（Decisions の「メモリ」）
- **終わりの条件の書き方**: 実際のブラウザでの速さ・操作の感触・保存の挙動は、任せたセッションだけでは判定できない。各段の終わりの条件は「機械で判定するもの」と「持ち主の確認点」に分ける。セッションは機械の条件を満たし、持ち主の確認点の手順を報告に書いて終える
- **計画の更新**: 段を起こす前に、この文書の変更をコミットしておく。段のセッションはコミット済みの版を読む

## 共通の決まり

### Swift 版のテストの書き写し

テストはファイルではなくテストメソッドの単位で扱う。Swift 版のテストファイルは、一つの中に後の段の機能を使うメソッドを含むことが多いからだ。

- 各段の表の「割り当てるテストファイル」が出発点になる。各段は始めに、そのメソッドを「この段で書き写す」「後の段へ保留」「W4 の Playwright で置き換え」に振り分け、`docs/test-port/<段>.md` に一覧で書く
- 保留したメソッドは、引き取る段の名前を添える。引き取る段は、始めに自分あての保留を一覧に加える
- 機械の判定には「この段で書き写すと決めたメソッドが全部通る」ことを必ず含める。正解との一致はその上に加える条件で、書き写しの代わりにはしない
- 段の表に挙げていないテストファイルも、始めに自分の範囲に関わるメソッドがないかを確かめる。OmstrAppTests には、画面を使う準備（`AppHarness`）を呼んでいても中身はモデルの検査であるもの（`MaskUndoTests`・`OmstrAppTests.swift` の取り消しなど）や、画面を使わないもの（`SheetStateTests`・`EveryCourseFindingsTests`・`StageTests` など）が混ざっている

### Swift 版から正解を取り出す

「Swift 版と一致」で判定する段のために、Swift 版の結果をファイルに書き出して固定する。正解の入力の多くは Swift 版のテストの中にしかなく（`RelayCaseGenerator`・`MaskCaseGenerator`・`SyntheticProject`・`CanvasPictures` など）、`@testable import` で内部の API を使っている。そこで、テストターゲットの中で書き出す。

- 書き出し用のテストファイルは、このリポジトリの `goldens/swift/<Swift のテストターゲット名>/Golden*.swift` に置く
- 書き出すときは、指定したコミットの使い捨てのコピーを `tmp/swift/` に作り、ux4 のコミットを戻してから（司令塔のスキルの `references/constraints.md` の「ux4 の扱い」）、上のファイルを同じ名前のテストターゲットへ写し、`swift test --filter Golden` で書き出す。コピーはコミットせずに捨てる
- 窓を開いて撮る正解（WC の画面の基準 PNG）も、OmstrAppTests の中で同じ準備（`AppHarness`）を使えば撮れる
- 書き出したものは `fixtures/` に置き、作ったコミットを記録する
- 書き出すものは各段の表の「Swift 版から取り出す正解」に書く。W0c が仕組みと最初の分を作り、後の段は必要な分を足す
- 書き出しのテストは `SWIFT_DETERMINISTIC_HASHING=1` で流す（`scripts/swift-goldens.sh` が付ける）。付けないと Swift の辞書の並びが実行ごとに変わり、`Dictionary` を回して足し合わせる値が最後の桁で変わることがある（W0b の `fillDifferenceBoundsFromPrevious` の 1 つで、5 回に 2 回起きた）
- Swift のテストの中で乱数から作っている入力（分岐の性質テストの 400 件など）は、乱数の種ではなく、作られた入力と結果をそのまま書き出す。Rust の乱数は、同じ種でも Swift と同じ値を作らない

## 段の一覧

```mermaid
flowchart LR
  W0a[W0a 土台] --> W0b[W0b パスの部品]
  W0a --> W0c[W0c 正解の書き出し]
  W0c --> V[V 縦通し]
  W0b --> W1[W1 地図の描画]
  W0c --> W1
  W0b --> W2a[W2a 形式と分岐]
  W0c --> W2a
  W2a --> W2b[W2b 配置とマスク]
  W2b --> W2c[W2c 検査]
  W1 --> WT[WT 文字]
  W2b --> WT
  W1 --> WU[WU 下絵]
  W2a --> WU
  W2c --> WU
  V --> W2d[W2d 端末内の保存]
  W2a --> W2d
  W2b --> W3a[W3a 選択と取り消し]
  V --> W3a
  W3a --> W3b[W3b コース・レッグ・曲線]
  W3a --> W3c[W3c 分岐・リレー・クラス]
  W2c --> W3c
  W3a --> W3d[W3d マスク・シート・分割]
  W3c --> W3d
  W3c --> WC[WC コースの描画]
  W3d --> WC
  WT --> WC
  WU --> WC
  WC --> W4a[W4a 骨格と地図]
  W2d --> W4a
  W4a --> W4b[W4b コース]
  W3b --> W4b
  W4a --> W4c[W4c 分岐・リレー・クラス]
  W4a --> W4d[W4d マスク・シート・分割]
  W3d --> W4d
  WC --> W5a[W5a PDF]
  W3b --> W5a
  W3d --> W5a
  W3c --> W5b[W5b IOF XML と .ocd]
  W4b --> W6[W6 配布]
  W4c --> W6
  W4d --> W6
  W5a --> W6
  W5b --> W6
  W6 --> WM[WM モバイル]
```

W0a の後、W0b と W0c は同時に進められる。W0c の後に V、W0b と W0c の後に W1 と W2a を進められる（図のとおり）。移行の司令塔は段を一つずつ順に走らせる。出力（W5a・W5b）は画面（W4）を待たず、モデルとコースの描画ができた時点で並行して進められる。段の中の「Swift 版のファイル」は、タグ `web-port-base` の時点の名前で書いてある。各段が実際に移すのは、「Swift 版の変更の持ち込み」で決める X の時点のもの。

### W0a 土台

| 項目 | 内容 |
|---|---|
| 届けるもの | Rust のワークスペースを crate に分ける（OCAD の読み込み・パスと幾何・地図の記号化・モデル・編集・出力・WebAssembly の境界）。試作の OCAD の読み込みを crate に移す。重い処理を Worker で行い、終わったら Worker ごと捨てる仕組み。TypeScript の土台。Service Worker と manifest。配信するビルドに実地図が入らない仕組み（実地図は `OMSTR_MAPS_DIR` で渡したフォルダを開発サーバーだけが `/maps/<名前>` で配り、`web/public/maps/` は使わない。ビルドの成果物に .ocd が一つも無いことをテストで確かめる）。試作の計測ページは `web/bench.html` として開発サーバーだけに残し、計測の記録は `docs/bench.md` に置く。テストを一つのスクリプトで回す（`cargo test`・型検査・Playwright の WebKit と Chromium）。配信のビルドのコマンド（`git archive` で取り出したコミット済みの中身だけから通るもの）。配信は Cloudflare Pages の Git 連携が行うので、ビルドのコマンドは Cloudflare のビルド環境（Linux。Rust は入っていない）で、ツールチェーンの導入を含めて通るものにする |
| 前提 | 配信先は Cloudflare Pages に決めた（確認 1）。配信は Decisions の「配信」のとおり、司令塔の push を受けて Cloudflare が行う。Playwright の土台は .ocd を使わない画面で確かめる（合成の .ocd は W0c で作る） |
| 機械で判定 | 全テストが一つのスクリプトで通る |
| 持ち主の確認点 | PC の Chrome で HTTPS の配信先を開き、アプリとしてインストールし、ネットワークを切っても起動できる |

### W0b パスの部品

| 項目 | 内容 |
|---|---|
| 届けるもの | パスの型と、ブール演算・開いた線を面で切る処理（MaskGeneration の `lineSubtracting`）・輪郭化（線の太さの外形）の部品。候補（i_overlay、Clipper2 の Rust 実装など）を比べて一つ選ぶ。破線は OCAD の線記号の値から作る独自の処理なので、この段では扱わず W1 が持つ |
| 前提 | ux4 は持ち込まない（確認 3）。ux4 が Geometry に足した `PathFollower` は扱わない |
| Swift 版のファイル | Geometry（SegmentedPath・Region・FillDifference・LoopArea・Registration） |
| 割り当てるテストファイル | GeometryTests（FillDifferenceTests・LoopAreaTests・RegionCorrectnessTests・RegistrationTests・SegmentedPathTests） |
| 選ぶ条件 | `wasm32-unknown-unknown` でビルドできる。開いた線を面で切れる。輪郭化で丸い端（コリドー）と切りっぱなしの端（帯）を作れる（`Sources/Geometry/Region.swift`）。GeometryTests の場面で、Swift 版の結果との面積の差が 0.1% 以下、ハウスドルフ距離が 0.05mm 以下 |
| Swift 版から取り出す正解 | GeometryTests の場面の入力と結果の形（W0c の仕組みができるまでは、テストの期待値を書き写して先に進める） |
| 機械で判定 | 書き写すと決めたメソッドと、上の比較が通る |
| 結果（W0b の報告から） | 選んだ部品は `clipper2-rust` 1.3.0（BSL-1.0）。許容の値は変えていない。RegionCorrectnessTests の面積は、CoreGraphics の塗りの代わりに走査線で数えた面積（1 単位あたり 40 行、x は交点を解析で求める）を同じ 1% の許容で比べる。正解との比較で、対称差の 5 場面は Swift 版の結果に細い切れ端が残るので外し、入力のベジエの円で数え直した面積と片方向のハウスドルフ距離で別に確かめる。点で接する形の成分と穴の数は、部品で違うことがある（CoreGraphics は穴を持つ一つの輪郭、Clipper2 は別々の成分） |

### W0c 正解の書き出し

| 項目 | 内容 |
|---|---|
| 届けるもの | 「Swift 版から正解を取り出す」の仕組み。Swift 版の `OcadWriter`（`Sources/OCADKit/OcadWriter.swift`）で、記号の種類（点・線・面・文字・破線・二重線・ハッチ・模様）を網羅した合成の .ocd を作る。ocad-render で 200dpi 相当の基準 PNG を、文字ありと文字なしの 2 通り作る |
| 機械で判定 | Swift 版のコミットと、そのコピーで戻すコミットの一覧（ux4）を指定して、スクリプト一つで正解を作り直せる。戻すコミットを一つ与えて作り直す場合も通る。作り直した結果が固定したものと一致する。窓を開いて撮る正解を 1 枚（`canvas-unmasked` のうち 1 枚）書き出せる |

### V 縦通し試作

最小の画面で、捨ててよいコードとして作る。PC のブラウザで、保存の方式を決めるための材料を集める。

| 項目 | 内容 |
|---|---|
| 最初の手順 | Playwright の WebKit で OPFS（`createWritable` を含む）と `navigator.storage.persist()` が動くかを確かめる。動かなければ、下の機械の判定は Chromium で行い、WebKit での保存は持ち主の確認点に移す |
| 届けるもの | .ocd を開く → マウスでコントロールを置き、レッグを結ぶ → 端末内（OPFS）に保存 → 開き直す → ファイルに書き出す |
| 機械で判定 | Playwright で、ファイル入力に W0c の合成の .ocd を直接渡し、コントロールを置き、OPFS に保存し、ページを読み込み直して同じ内容が開ける |
| 持ち主の確認点 | PC の Chrome と Safari で、実地図を開く・ファイルに書き出す・ブラウザを閉じて開き直す、が通る |
| 報告に書くこと | OPFS・`persist()`・インストールしたアプリのデータが残る条件について、Chrome と Safari で分かったこと |

最初の手順の結果（V の報告）: Playwright の WebKit 27.2 では、持続するコンテキスト（`launchPersistentContext`）で OPFS（`createWritable` を含む）が動いた。機械の判定は Chromium と WebKit の両方で行い、WebKit での保存を持ち主の確認点に移す必要は無かった。既定のコンテキストで `getDirectory` が `UnknownError` になるのは、Playwright の私的なコンテキストの現象として扱う。`persist()` は両方のブラウザで false。

### W1 地図の描画

| 項目 | 内容 |
|---|---|
| 届けるもの | 記号をパスの列にする層を作り、そこから WebGL 用の三角形と、出力用のベクター（SVG で確かめる）の両方を作る二層構造にする。破線の隙間・二重線の側線・紫の差し込み・面の差し引き・画面外の省略。破線は Swift 版の LineLayout と PathMetrics（`Sources/MapRender/Symbolizer.swift` の `DashSpec`）を書き写して作る。ブール演算と輪郭化は W0b の部品を使う。文字は WT に回す |
| Swift 版のファイル | OCADKit、MapRender（FontResolver・LineLayout の文字の部分を除く） |
| 割り当てるテストファイル | OCADKitTests（OcadFileTests・OcadFuzzTests・OcadScaleParametersTests・OcadSymbolHidingTests・OcadWriterTests）、MapRenderTests（AlignmentTests・LineLayoutTests・PathMetricsTests・PurpleInsertionTests・SceneOrderTests・TiledRendererTests） |
| 機械で判定 | 書き写すと決めたメソッドが通る。W0c の文字なしの基準 PNG と比べ、初期値は「RGB の各成分の差が 16 を超える画素が全体の 1% 以下」。初期値で通らず、目で見て差が許せる場合は、値と理由を報告の「計画への追記」に書いて変える（司令塔がこの表に写す） |
| Swift 版から取り出す正解 | OCADKit で読んだ結果の JSON と、Swift 版の `OcadMapWriter` で書き直した .ocd（`fixtures/ocad-read/`、W1-1 が作った）。全部の項目を完全な一致で比べ、許容は無い |
| 持ち主の確認点 | PC の Chrome と Safari で、実地図 3 枚を順に開き直し、拡大縮小を 10 分続けてもタブが落ちず、滑らかに動く |
| 許容（W1-2 の追記） | 描画用の許容は `RENDER_TOLERANCE_MM` = 0.005 mm で、輪郭化・面の演算・平坦化のすべてに渡す。基準 PNG との比べは三つの判定（差が 16 を超える画素の割合、縁でない画素の割合 0.001、8×8 の升の割合 0.005）で、画素の割合の閾値は SVG 0.01、WebGL 0.03。WebGL を 0.03 にしたのは、MSAA の最大の数が webkit と chromium のどちらも 4 で、縁の画素の覆いが 4 段にしか分かれないため（縁でない所と升の差は 0）。MSAA のサンプル数は 4 で頭打ちにした（8〜16 にすると半透明の層の面が 2560 × 1600 で 131〜262 MB に増え、閾値も 4 で測ったため） |

### WT 文字

| 項目 | 内容 |
|---|---|
| 届けるもの | 欧文と日本語の字形。地図の文字・コース番号・シートの題・定義表の文字。WebGL と出力で同じ字形を使う。W2b が仮に置いた番号の字形の部品を差し替える |
| Swift 版のファイル | MapRender の FontResolver・LineLayout、CourseModel の NumberGlyphs・SheetTitle、Export の OcadFonts |
| 最初に確かめる前提 | SDF（距離場の文字テクスチャ）で描くか、字形の輪郭を三角形にして使い回すか。日本語は字数が多く、全部を前もって焼くことはできない |
| 機械で判定 | W0c の文字ありの基準 PNG と比べる。Swift 版は Mac に入っている Arial などを使い、Web 版は同梱のフォントを使うので、字形が少し違う。初期値は「差の大きい画素が 3% 以下」とし、W1 より緩める。字の位置（基準点と幅）は 0.05mm 以内で一致させる |
| 持ち主の確認点 | 日本語のコース名を入れた地図が PC のブラウザで滑らかに動く。フォントの読み込みが待てる長さか |
| 分け方と範囲（WT-1 の追記） | WT-1（フォント・`omstr-text`・番号の字形）、WT-2（SheetTitle・文字の並び・OcadFonts）、WT-3（WebGL の描画・配り方・PNG の比べ）に分けた。依存は WT-1 → WT-2 → WT-3、WT-3 → WC。W5a は WT-1 の輪郭と WT-2 の並びを使う。定義表の文字を描くことは W5a、コース番号を地図に描くことは WC に移る |
| 許容の追記（WT-1） | 番号の字形は、同梱の書体の輪郭（`fixtures/number-glyphs/bundled/`）とハウスドルフ 0.001、Swift の輪郭とは字ごとの予想される差（`number_expectations.rs`。src より先にコミットした）+ 0.005。Swift との窓と用紙の比べは番号の墨を Swift の箱で差し込み、今の許容のまま。同梱の書体の墨は、余白を除いた窓の縁と `course_extent` に収まり、いちばん外の墨が縁に 1e-6 で接する。同梱の書体の窓は Swift の窓から最大で中心 0.59 mm ずれる（6 mm の番号） |
| 許容の追記（WT-2） | 文字の並びと題は二つの道で比べる。Swift の送り幅と寸法を差し込んだ道 (a) と、物の基準点（`TextRun` の `anchor`）・角度・題の y と番号札の中心の y は 1e-6。同梱の書体の道 (b) は、欧文が測った最大 × 1.1（上限 0.5 mm）で、Arial→Arimo の予想される差（`omstr-symbolize/tests/support/text_expectations.rs`）を引いた残りが 0.05 mm 以下（測った残りは 1e-9 mm 未満）。日本語の書体を頼んだ行は測った最大 × 1.1（上限 6 mm）。測った最大は地図の文字の行の幅 3.90 mm、題の原点の x・`bounds` 3.47 mm（日本語の書体を頼んだ行の ASCII を Arimo で組むため） |
| 許容の追記（WT-3） | 文字の PNG の比べ（`web/tests/support/textCheck.ts`）。文字の所は Swift と Rust の文字の墨の和を 3 画素ふくらませた範囲で、範囲の外は W1-2 の許容。欧文の所の差の大きい画素の割合は 0.30 以下（計画の初期値 0.03 から変えた。CoreText が幹を太く描くことと Arimo と Arial の字形の違いによる差で、字の位置はずれていない。測った最大 0.296。物 1 つ・字 1 つの誤りは物ごとの比べが受け持つ）。日本語の所の割合は記録だけ（Hiragino と BIZ UDGothic は別の書体で、文字を描かない負の対照を落とせない）。物ごとに、墨の箱の辺（左右 0.25 em、上下は欧文と日本語 0.06 em・かぎ括弧を含む物 0.23 em、どれも + 1 画素）、字ごとの位置合わせの重心（2 画素）、色ごとの墨の量の比（0.75〜1.1、縁取りの色 0.9〜1.3）、墨のある字ごとの墨の比（0.5〜2）を比べる。負の対照は、物を描かない・1 字ずつ描かない・許容 + 3 画素ずらす・太字と標準の取り違え。三角形にしない判断の線（文字の多い地図で Chromium のフレームの平均が文字なしの 1.5 倍、または頂点が 3 倍）には当たらず、三角形に決めた |

### WU 下絵

| 項目 | 内容 |
|---|---|
| 届けるもの | PDF と画像の下絵の表示。出力での扱いは持ち主の決定（確認 5）に従い、W5a で実装する |
| Swift 版のファイル | OmstrApp/Model/UnderlayLibrary.swift（この段が持つ。下絵の地図から検査用の `MapFeature` を取り出す部分は W2c の型を使う）、Export/UnderlayRendering |
| Swift 版から取り出す正解 | 画像の下絵と PDF の下絵を置いた見本の、下絵入りの基準 PNG |
| 最初に確かめる前提 | PDF を描く部品（pdf.js、PDFium の WebAssembly 版など）を、容量・Worker で動くか・メモリで比べて選ぶ（WM で iPad に載せることも考えて、メモリの少ないものを選ぶ） |
| 機械で判定 | 下絵入りの基準 PNG と W1 と同じ条件で一致する |
| 持ち主の確認点 | PDF の下絵を開いても、PC のブラウザのタブが落ちない |
| 部品と比べ方（WU の追記） | PDF は pdf.js 6.5.438 を仕事ごとの Worker で動かす。配信に 1.69 MB 足し、Service Worker は全部を前もって保存したまま（始めの 1.43 倍）。PDFium の wasm は FreeType と libpng のライセンスを告知に揃えられず外した。正解は画面のタイルと同じ道（下絵ごとに透明な context に描き、白の地に重ねる）で ddcd252 から作り、比べは WebGL に絞った。SVG と出力の PDF に下絵を入れるのは W5a。許容は W1 のまま変えず、名指しで外した見本は無い |
| 解像度の読み方（WU の追記） | ImageIO の DPI の読み方はゴールプロンプトの記述と違い、測った振る舞いに合わせた。PNG の pHYs の単位 0 は単位無しとして読まない。pHYs は整数の dpi に丸める。TIFF と Exif の分数は Float で読み、単位 3（cm）は 2.54 を掛けたあと整数の dpi に丸める。JFIF の単位 2（dpcm）は丸めない。JFIF と Exif の両方があれば Exif を使う。白黒で塗っていない所は 146 の灰（Swift の正解で測った値）で、PDF の背景の白は透明なので白黒にすると灰の地になる |

### W2a 形式と分岐

| 項目 | 内容 |
|---|---|
| 届けるもの | 保存形式の読み込み（版 0〜8 の移行を含む）と zip 形式（地図ごと一つのファイル）の読み書き、Event の型、分岐の列挙、リレーと個人の割り当て、緯度経度（TM 投影の逆算と座標系の表）、定義記号のデータ |
| 前提 | ux4 は持ち込まない（確認 3）。zip 形式の中身は確認 2 の決定と、Decisions の「zip 形式と版の番号」に従う。Swift の JSONEncoder の書式（`"key" : value` など）にバイト単位で合わせることはしない |
| Swift 版のファイル | CourseModel の ProjectFormat・Version*Migration・Event・Forking・Variations・Relay・Individual・Georeferencing、Geodesy、Symbology |
| 割り当てるテストファイル | ProjectFormatTests・SheetFormatTests・SplitFormatTests・SymbolHidingFormatTests・NorthLineFormatTests・ForkingTests・ForkingPropertyTests・IndividualAssignmentTests・GeoreferenceComparisonTests、GeodesyTests、SymbologyTests |
| Swift 版から取り出す正解 | 版 0〜8 の見本（`Tests/CourseModelTests/Fixtures/format-v0`〜`v8`）を Swift 版で読んだ結果の JSON、分岐の列挙、リレーの性質テストの 400 件の入力と結果、緯度経度（AgencyCheckPointTests の点） |
| 機械で判定 | 書き写すと決めたメソッドが通る。版 0〜8 を読んだ結果が、正規化した JSON（キーを並べ替え、数値を同じ書式にしたもの）で正解と一致する。zip 形式で書いて読み直すと元に戻る。分岐・リレー・緯度経度が正解と一致する |
| zip 形式の形（W2a-1 の追記。2026-12-05 に持ち主が下の仮の形のまま決め、拡張子は `.omstrz` に決めた） | 拡張子は `.omstrz`（専用の拡張子。PWA に開く種類として登録でき、Finder で勝手に展開されない。採らなかった案: `.omstr.zip`（ダブルクリックで展開されて開けないフォルダになる）、`.zip`（ほかの zip と見分けがつかない））。以下は W2a-1 の仮の形: 根に `manifest.json`（`archiveVersion` は 1 から、`project` は `project.json`、`maps` は下絵の id → `maps/<id><拡張子>`。知らないキーは読むときに無視する）。拡張子は決めない（関数はバイト列だけを扱う）。書くときは全部 deflate、読むときは stored と deflate。下絵の `relativePath`・`bookmark`・`contentHash` は project.json のまま残し、地図は目録で引く。解いて固め直した zip も読む（`__MACOSX/` を無視し、上の 1 段のフォルダを外す）。`archiveVersion` が読める版より新しければ断る。採らなかった案: project.json に Web 版だけのキーを足す（Swift 版の形が崩れる）、目録を置かない（地図の名前の決まりを後から変えられない）、拡張子 `.omstr`（Swift 版のフォルダの形と Finder で取り違える）、地図だけ stored、下絵の欄を書き換える、固め直した zip を読まない |

### W2b 配置とマスク

| 項目 | 内容 |
|---|---|
| 届けるもの | コースの配置、番号の配置、マスクの生成（window・コリドー）、記号を隠す規則、シートと窓の配置、分割範囲、磁北線を描かない規則、コースの長さ |
| Swift 版のファイル | CourseModel の CourseLayout・NumberPlacement・MaskGeneration・ShapeRules・SymbolHidingRules・Sheet・SheetLayout・SplitRanges ほか、W2a に入らない残り。ShapeRules は全部 W2a-2 が写した（`relay_plan` が使うため）。CourseLayout は `number_text`、LegGeometry は `summary` が使う長さの部分を W2a-2 が写し、残りを同じ Rust のファイルに足す |
| 番号の字形 | コースの配置（`CourseLayout.swift`）は番号の字形（`NumberGlyphs`）の大きさと形を使う。この段では字形を部品の境界の向こうに置き、Swift 版から書き出した字幅の表で仮に埋める。WT が本物に差し替える |
| 割り当てるテストファイル | CourseLayoutTests・CourseLengthTests・MaskGenerationTests・CorridorEdgeTests・CorridorEdgeShapeTests・SheetLayoutTests・SplitRangeTests・SymbolHidingRulesTests・NorthLineOmissionTests |
| Swift 版から取り出す正解 | マスクの形（`MaskCaseGenerator` の場面）、配置の結果、番号の字幅の表 |
| 機械で判定 | 書き写すと決めたメソッドが通る。マスクの形は面積の差が 0.1% 以下、ハウスドルフ距離が 0.05mm 以下 |
| 許容の追記（W2b-1） | 閉じた面は、ハウスドルフ距離の代わりに対称差の各片の平均幅（2 × 面積 ÷ 周の長さ）を 0.05mm・0.001mm と比べる。CoreGraphics の細い欠片と尾のためで、計画の許容より緩い。緩めた分は、全部の場面で Rust の輪郭と回廊の縁をあるべき形（`MaskOracle`）から 0.005mm 以内と照らし、Rust→Swift の向きのハウスドルフ距離を 0.35mm 以下とすることで補う。開いた線はハウスドルフ距離のまま。Swift と合わない面と縁は、型と上限つきの例外にする。例外が流れの場面の 10% を超えても、あるべき形との照らしが全部の場面で通れば認める（司令塔の判断、2026-12-04） |
| 許容の追記（W2b-2） | 窓の寸法（`mapCenter`・`size`・`fittedSize` とそれから決まる外形・変換・バッジ）とコースの用紙の矩形は、紙の mm で 1e-6 + 2d まで許す（丸い窓の直径と中心は 2√2·d）。d はその配置の特設記号でなく例外の表にも載らない全部の項目の、Swift と Rust の外接矩形の辺の差の最大（W2b-2 の 71 件で最大 4.5e-7）。例外の回廊の縁の外接矩形で決まる寸法は、場面と項目と上限を名指しした未検証の行にする。回廊の縁が隣の区間の境界に接する所で Swift が縁を切る件（`TOUCHING_NEIGHBOUR`）も未検証 |

### W2c 検査

| 項目 | 内容 |
|---|---|
| 届けるもの | 交差・分岐・コントロールの検査と規則セット v1・v2 |
| Swift 版のファイル | Rules（`MapFeature.swift` は OCAD の読み込みの crate を使う） |
| 割り当てるテストファイル | RulesTests（ControlCheckerTests・ForkingCheckerTests・RulesTests） |
| Swift 版から取り出す正解 | 合成の .ocd と見本のプロジェクトに対する検査の結果 |
| 機械で判定 | 書き写すと決めたメソッドが通る。検査の結果が正解と一致する |
| 許容の追記（W2c） | 地物の座標は 1e-9 mm、所見は一致（`location` は 1e-6 mm）、長さは 1e-6。文字列は NFC にして比べる。未検証の行は無い |

### W2d 端末内の保存

| 項目 | 内容 |
|---|---|
| 届けるもの | 端末内のプロジェクトの一覧、ファイルとの取り込みと書き出し、自動保存、書き出しを促す仕組み、Chrome・Edge での元のファイルへの上書き保存。PWA を更新したときに、端末内のデータを新しい版へ移す仕組み |
| 前提 | 確認 2 の決定に従う。V の報告で Safari の OPFS が使えないと分かったら、IndexedDB に替える。保存先は差し替えられる境界の向こうに置き、後で持ち主のマイページ（サーバー側の保存）を足せるようにする。マイページそのものは作らない |
| 機械で判定 | Playwright で、保存・開き直し・書き出し・取り込みが通る（WebKit で OPFS が動かなければ V と同じ扱い）。古い版のデータを入れた状態で新しい版を開いても読める |
| 持ち主の確認点 | PC のブラウザで数日使ってもデータが残る |
| 端末内の置き方（W2d の追記） | OPFS の根の `omstr/` に置く。`omstr/layout.json` の `layoutVersion` が置き方の版で、今は 1。プロジェクトは `omstr/projects/<id>/` に `meta.json`（付帯の情報）・`project-<世代>.json`（Swift 版の版 9 の project.json と同じバイト列の形）・`maps/map-<下絵の id を encodeURIComponent した名前>` を置く。書くときは新しい世代のファイルを書き切ってから `meta.json` の指し先を替え、取り込みは `meta.json` を最後に書く。`meta.json` の無いフォルダは書きかけとして一覧に出さない。`meta.json` を書き直すときは知らないキーを残すので、後の段は版を上げずにキーを足してよい |
| 置き方の版の上げ方（W2d の追記） | 置き方を変える段は `layoutVersion` を上げ、`web/src/storage/deviceStore.ts` の移行の列に一つ前の版から移す関数を足す。移行は Web Locks の `omstr-layout` を占有で取って行い、最後に `layout.json` を書く。ふだんの読み書きは同じ鍵を共有で取り、書くたびに版を読み直して、上がっていたら書かない。読める版より新しい置き方は読まず書かない。版 1 の見本 `web/tests/fixtures/device-layout-v1/` は作り直さず、置き方を変えてもこの見本から移行して読めることを確かめる |
| 取り込みの決め（W2d の追記） | X は cda3f2c（保存まわりの Swift 版のファイルは ux4 のどのコミットも触らない）。「Swift 版は読み、Rust は断る形」（W2a-1 の行）は断ることにし、`core/crates/omstr-model/tests/import_guards.rs` が見本で固定する。画面では「omstr が書かない形が含まれている」の文を出す。試作の `v-prototype/` は残して一覧に出さず、`vertical.html` を置き換える W4a が捨てる |

### W3 編集の中核

Swift 版の取り消しは、編集のたびに Event 全体を控える方式（`Sources/OmstrApp/Model/DocumentModel.swift` の `perform` と `record`）で、Foundation の UndoManager に頼っている。Web 版では Rust で同じ「まるごと控える」方式を作る（Decisions）。Swift 版の DocumentModel は文書と画面の状態を一つの型に混ぜているので、Decisions の「画面の状態の持ち主」に従って分ける。

OmstrApp/Model のファイルは次のように分ける。

| 扱い | ファイル |
|---|---|
| 画面のマスクの白なので WC へ | DocumentModel+CanvasWhite |
| 出力・下絵に触るので W5a・W5b・WU へ | DocumentModel+NorthLines、+Ocad（W5b）、+PDFExport、+Print、+SheetExport、PaperPictures（W5a）、UnderlayLibrary（WU） |
| 編集の部分は W3、出力の部分は W5a・W5b へ | DocumentModel.swift、+Classes、+Custom、+Descriptions、+MaskTools、+Sheets、+SymbolHiding |
| TypeScript が持つ画面の状態なので W4 へ | Dock、SidebarPage、SidebarLayout、OutlinePreference、DocumentModel+Pages、+Status、+MapWindows、+SplitTags |
| 残りは W3a〜d のうち中身が合う段へ | 各段の始めに振り分ける。下の表の「Swift 版のファイル」に当たらない CourseEditor のファイル（CourseStructure・EventEditing・FinishConversion・OtherBranches など）も同じ |

| 段 | 届けるもの | Swift 版のファイル | 割り当てるテストファイル |
|---|---|---|---|
| W3a 選択と取り消し | 文書の状態、取り消しとやり直し、選択、段階と道具、押した物の判定の規則、カード、Esc の順 | CourseEditor の PressRules・Picking・PickOrder・SelectionGroup・InsertionAnchor・MapMenu、OmstrApp/Model の DocumentModel.swift の編集の部分・Tool・Tool+Stage・+Stage・+Card・MapPress・CanvasGestures | PressRulesTests、PickOrderTests、SelectionGroupTests、InsertionAnchorTests、CourseEditorTests、MapMenuTests、OmstrAppTests.swift、MaskUndoTests、EscapeEntryTests、SelfTestPressRulesTests、ToolModeTests、StageTests |
| W3b コース・レッグ・曲線 | コントロールの配置と番号、レッグ、曲げ点と曲線の当てはめ、定義、カスタムのオブジェクト | CourseEditor の Control*・Leg*・Trace*・Description*・Custom* | ControlCodeEditingTests、ControlListTests、LegHandleTests、LegPlusTests、LegReplacementTests、LegTraceTests、RecordedTraceTests、TraceTargetTests、DescriptionEditingTests、DescriptionCellTests、DescriptionLinesTests、RecentDescriptionSymbolsTests、CustomEditingTests |
| W3c 分岐・リレー・クラス | 分岐の木の編集、リレーの割り当て、クラス、検査の結果の案内 | CourseEditor の Fork*・OtherBranches・Relay*・Class*・CourseChecks・Finding*、DocumentModel+Forks・+RuleSet・+Settings・+Classes | ForkEditingTests、ForkTreeTests、RelaySpecificationTests、ClassEditingTests、CourseChecksRuleSetTests、FindingDestinationsTests、FindingStagesTests、FindingSummaryTests、NorthLineNoticeTests、EveryCourseFindingsTests |
| W3d マスク・シート・分割 | マスクの編集、シートと窓、分割範囲、記号を隠す | CourseEditor の Mask*・Sheet*・Split*・SymbolHiding*・PrintArea*、DocumentModel+MaskTools・+Sheets・+SymbolHiding | MaskEditingTests、MaskLinesTests、SheetEditingTests、SheetPaperPressTests、SheetSpecificationTests、SplitEditingTests、SplitSpecificationTests、SymbolHidingListTests、PrintAreaHandlesTests、SheetStateTests |

- テストは「Swift 版のテストの書き写し」の決まりでメソッド単位に振り分ける。例えば CourseEditorTests には曲線・隙間・緯度経度の登録のメソッドがあり、MapMenuTests には分岐の操作、MaskUndoTests にはマスクの編集がある。これらは W3a で保留にし、W3b・W3c・W3d が引き取る
- 押した物の規則は Swift 版（マウスとトラックパッド）のまま書き写す。タッチ向けに変えるのは WM で行う

### WC コースの描画

| 項目 | 内容 |
|---|---|
| 届けるもの | コースをパスの列にする層（W1 の地図と同じく、三角形とベクターの両方に使う）。それを使って地図の上のコース（円・レッグ・番号・他の分岐・クラスの札・カスタムのオブジェクト・磁北線・マスクの白・シートの枠・検査の印）を WebGL で描く層と、画面の座標から押した物を求める処理。W5a の PDF は同じパスの層を使う。選択の取っ手と＋（LegHandle・LegPlus・PrintAreaHandles）は W4b・W4d が、この層の上に描く |
| Swift 版のファイル | Export のうちコースを描く部分（CourseMapComposer の CoursePainter・CustomObjectPainting・MaskPainting・DrawnNorthLinePainting・ClassLabel）、OmstrApp/Canvas（CanvasScene・CanvasOverlay*・TileCompositor など約 2,100 行）のうち取っ手と＋を除く部分、DocumentModel+CanvasWhite |
| Swift 版から取り出す正解 | 画面の基準 PNG（`Tests/OmstrAppTests/Fixtures/canvas-unmasked` の 9 枚）と、その入力のプロジェクト（`SyntheticProject`・`CanvasPictures` が作るもの）を書き出したもの |
| 機械で判定 | 基準 PNG と、文字を含むので WT と同じ条件で一致する。押した物の判定が W3a の規則と同じ結果になる |
| 持ち主の確認点 | コースを重ねても、PC のブラウザで滑らかに動く |
| 許容の追記（WC-1） | コースの正解（`fixtures/course-paint/`）の比べ。色の成分 1e-12、見本の色 1/255、幅・破線の長さ・磁北線の端点 1e-9、`extent` 1e-6、墨は面積 0.1% か 0.001 mm² の大きい方・対称差の平均幅 0.05 mm・向きのハウスドルフ 0.35 mm、札の幅 0.05 mm、置き場の原点 1e-9、カスタムの文字の枠の中心 1 mm。許容は `omstr-export/tests/support/course_paint_tolerances.rs` の定数で、比べから外す項目は `tests/course_paint_exclusions.json` だけに書く（WC-1 では 0 件。コースの項目は外せない）。正解の線の墨は、経路を 100 倍に広げて破線と太らせをかけてから戻す（mm のままだと CoreGraphics が半径 0.15 mm の丸い角を切り落とし、コリドーの縁の面積が 0.4% 減る）。墨は Swift と Rust の両方を winding で正規化してから比べ、番号の項目は墨でなく枠で比べる。画面の層の比べ方（番号の枠は Rust の物、コースの層の世代は比べない、no-course の順）は WC-2 の基準 PNG の比べでも同じに扱う |
| 許容の追記（WC-2） | 画面の絵の比べは W1-2 の `judge` で、差の大きい画素の割合だけを広げた。9 枚の基準 PNG（`fixtures/canvas-unmasked/`）は 3.5%、31 場面（`fixtures/canvas-scenes/`）は 4%。色の差 16、縁の無い所 0.1%、8 画素の塊 0.5% は変えない。値は `web/tests/support/canvasTolerances.ts` の定数（`fails` は引数一つ）。Swift の 3 画素/mm の絵は 4 画素/mm のタイルを線形で縮めた物で、Web 版は直接描くので細い線の縁の濃さが違う（0.5 mm の黒線で Swift 43・Web 版 63）。差は全部が縁にある。測った最大は 9 枚で 3.11%（`ocad-insert-overview-RA`）、場面で 3.80%（`drawn-whole-below-map-up`）で、上限まで 0.4%・0.2% しか余裕が無い。この比べは色の誤りに鈍い（コースの墨の G を +25/255 ずらしても 3.5% を超えるのは 9 枚中 1 枚）。層の濃さを物ごとにかける誤りは絵の比べでは落ちず、手作りのテストだけが受け持つ。文字の所は 8 画素/mm の絵で WT-3 の `textCheck.ts` の比べ。札の文の幅は同梱の書体で測り、Swift の幅の 15% 以内（測った差は −3.0〜+6.4%）。比べから外す項目は `web/tests/fixtures/canvas-exclusions.json` だけに書き、比べのテストが今も合わないことを確かめる。WC-2 で 6 件: `drawn-whole-above-true-north` の縁の無い所 0.16% と 8 画素の塊 0.84%（Swift の画面は描いた北線が印刷範囲の上の端から約 2.3 mm で切れる。理由は W5a で確かめる）、8 画素/mm の 4 場面の番号「1」（Arimo の「1」には下の横棒があり、右の辺が 1.27 画素ずれる。許容 1.10 画素）。採らなかった案: OCAD の層だけ 4 画素/mm で描いて縮める（Web 版でタイルを作って合わせることになる） |

### W4 画面

各段の初めに、Playwright で通す操作の流れを `docs/test-port/<段>.md` に一覧にしてから作る。流れの元は次の二つで、その段の範囲に入るものは全部、流れに対応づけるか、理由を書いて除外する。

- ux1〜ux3 の報告（`../omstr/docs/ux1-report.md`〜`ux3-report.md`）の操作と規則の表の各行
- W3 で「W4 の Playwright で置き換え」にしたテストのメソッドと、Swift 版の UI テスト（OmstrAppTests のうち画面を使うもの）

W4b・W4c・W4d は W4a の骨格の上に作る。移植元の画面のコードは Sidebar 約 4,300 行・App 約 2,200 行・Window 約 1,300 行。

| 段 | 届けるもの | 機械で判定 | 持ち主の確認点 |
|---|---|---|---|
| W4a 骨格と地図の段階 | 段階の切り替え、左の目次と 1 ページずつのサイドバー、ツールの台、地図の段階のページ、下絵の追加 | 一覧の元の全部が流れか除外の理由に対応づいている。流れが Playwright の WebKit と Chromium で通る | PC の Chrome と Safari で、Swift 版と同じ操作ができる |
| W4b コースの段階 | コントロールとレッグの配置・カード・定義の記号の格子・曲線の編集・レッグの取っ手と＋ | 同上 | 同上 |
| W4c 分岐・リレー・クラス | 分岐の編集、リレーの割り当て、クラス、検査の結果の案内 | 同上 | 同上 |
| W4d マスク・シート・分割 | マスクの編集、シートと窓、分割範囲、記号を隠す、印刷範囲の取っ手 | 同上 | 同上 |

### W5 出力

出力は画面（W4）を待たない。モデル（W2・W3）とコースのパスの層（WC）ができていれば進められる。出力の操作を画面に出すのは W4 の各段が行う。ExportTests（181 メソッド）は、中身に応じて W5a と W5b に振り分ける。

| 段 | 届けるもの | Swift 版のファイル | Swift 版から取り出す正解 | 機械で判定 | 持ち主の確認点 |
|---|---|---|---|---|---|
| W5a PDF | コース地図・定義表・シート・分割範囲の PDF。日本語は部分フォントを埋め込む（pdf-writer は切り出しをしないので、切り出しの crate を合わせて選ぶ） | Export の CoursePDF・DescriptionPDF・DescriptionSheet・SheetPainter・MapSheets・UnderlayRendering など、OmstrApp/Model の +PDFExport・+Print・+SheetExport・PaperPictures | 見本のプロジェクトから出した PDF を 200dpi にした画像 | 書き写すと決めたメソッドが通る。PDF の画像は W1 と同じ条件（文字は WT の条件）で一致する | 印刷して見る |
| W5b IOF XML と .ocd | IOF XML 3.0 の CourseData、OCAD 2018 の .ocd（コースだけを書き、地図は背景テンプレートとして参照する） | Export の IOFCourseData・IOFCourseDataValidator・Ocad*、OmstrApp/Model の +Ocad・+NorthLines | IOF XML、.ocd を読み直した中身 | 書き写すと決めたメソッドが通る。XML は内容が一致し、開発時に XSD で検証が通る。.ocd は読み直した中身が一致する | OCAD 2018 で開く |

### W6 配布

| 項目 | 内容 |
|---|---|
| 届けるもの | 本番の配信、更新の通知、第三者の権利表示の画面。ライセンスの確認は作らない（確認 7） |
| 機械で判定 | 古い版のキャッシュから新しい版へ更新しても、端末内のデータが読める。権利表示に、同梱した全部の第三者の告知が出る |
| 持ち主の確認点 | 知人に URL を渡せば、PC のブラウザで使える |

### WM モバイル

優先度を下げた段（2026-12-01 の持ち主の指示）。W6 で PC 向けを配ったあとに行う。

| 項目 | 内容 |
|---|---|
| 届けるもの | iPad の Safari とホーム画面のアプリで使えるようにする。タッチの操作（タップの許容幅・長押し・ホバーが無いことへの代わり。押した物の規則のうちタッチ向けに変えるもの）、iPad の画面の大きさに合わせた配置、ファイルアプリからの取り込みと共有シートでの書き出し（確認 6 の決定で、出力も出す）、iPad での OPFS と `persist()` のデータが残る条件の確かめ |
| 最初の手順 | タッチ向けに変える規則の一覧と理由を報告に書く（元は `../omstr/docs/ux1-report.md` の「iPad に向けて」）。変えた規則のテストは Swift 版と期待値が違ってよく、理由と一緒に報告の「計画への追記」に書き、司令塔がこの文書の末尾の「Swift 版と違えた規則」に写す |
| 機械で判定 | Playwright の WebKit で iPad を模し（タッチあり）、W4 の流れが通る。PC の流れも変わらず通る |
| 持ち主の確認点 | iPad 実機で、HTTPS の配信先をホーム画面に追加して機内モードで起動できる。ファイルアプリから実地図を開き、共有シートで書き出せる。実地図 3 枚を開き直して拡大縮小を 10 分続けてもタブが落ちず、毎秒 60 フレームを保つ。PDF の下絵を開いても落ちない。数日使ってもデータが残る |

## Swift 版の変更の持ち込み

Swift 版は並行して開発を続けるので、移植元が動く。次の手順で追いかける。

- 各段は、始めるときに追いつく Swift 版のコミット（X とする）を決める
- その段の移植元のパスについて、下の表の記録から X までの変更を範囲に入れる
- X の選び方は司令塔のスキル（SKILL.md の手順 2）に従う。この段の移植元が上流のいちばん新しい記録から変わっていなければ、X をその記録にそろえる。変わっていれば X を Swift 版の main にする。どちらでも、上流の領域の記録が X より古く、その間に変わっていれば、記録から X までの変更をこの段で先に持ち込む。上流が古いままだと、X で作り直した正解と書き写したテストが通らないからだ。持ち込みが大きすぎて段の範囲を超えるなら、司令塔が上流の領域を追いつかせる段（`<上流の段>-sync`）を先に挟む。持ち主には聞かない
- 正解は、X の Swift 版から W0c の仕組みで作り直す
- 段が終わったら、下の表に領域（段の名前）ごとに 1 行ずつ、追いついたコミットと正解を作ったコミットを書く。その段で追いつかせた上流の領域の行も書き直す。`<段>-sync` などは元の段の領域の行を書き直す
- ux4（隙間の切り取り）は Web 版では後回しにした（確認 3）。ux4 のコミットは持ち込みの範囲から外し、外したコミットを下の表の「ux4」の行に書き足していく。テストと正解は、ux4 を戻した使い捨てのコピーから取る。戻せないときや、ux4 と混ざったコミットの扱いは、司令塔のスキルの `references/constraints.md` の「ux4 の扱い」に従い、持ち主には聞かない
- 保存形式の版を Swift 版で上げたら、W2a に移行の処理を足す。zip の中の project.json は Swift 版の版の番号に従うので、番号は衝突しない（Decisions の「zip 形式と版の番号」）

| 領域 | 追いついた Swift 版のコミット | 正解を作ったコミット |
|---|---|---|
| すべて | c066669（`web-port-base`） | c066669（W0c の `scripts/swift-goldens.sh`） |
| W0a | c066669（Swift 版から移すパスは無い） | ―（正解を使わない段） |
| W0b（Geometry） | c066669 | c066669（`fixtures/geometry/`、W0c の仕組みを待たずに手で一度書き出した） |
| W0c | c066669（Swift 版から移すパスは無い） | c066669（`fixtures/ocad/`・`fixtures/canvas-unmasked/` を作り、`fixtures/geometry/` を同じスクリプトで作り直して一致した） |
| V | c066669（Swift 版から移すパスは無い） | ―（W0c の合成の .ocd を使い、新しい正解は作らない） |
| W1（OCADKit は W1-1、MapRender は W1-2） | c066669 | c066669（`fixtures/ocad-read/`。MapRender は W0c の文字なしの基準 PNG と比べ、新しい正解は作っていない） |
| W2a（形式は W2a-1、分岐は W2a-2、版 9 は W2a-3） | cda3f2c（W2a-3。W2a-1・W2a-2 は c066669） | cda3f2c（W2a-3 が `fixtures/project-format/`・`fixtures/forking/` を作り直した）、c066669（W2a-1 の `fixtures/geodesy/`。cda3f2c で作っても同じ） |
| W2b（配置とマスクは W2b-1、シートと分割は W2b-2） | ddcd252（W2b-2。W2b-1 は cda3f2c。29bef2a の CourseModel の部分と 79cdb4a の `SheetLayout.swift` の 1 行を入れ、7d2b7da と 29bef2a・79cdb4a の CourseEditor の部分、951ce90 は入れていない） | ddcd252（W2b-2 が `fixtures/sheet-layout/` を作り、W2b-1 の三つのフォルダも ddcd252 で作り直して同じ中身）、cda3f2c（W2b-1 が `fixtures/mask/`・`fixtures/course-layout/`・`fixtures/number-glyphs/` を作った）。ux4 の出力は書かない |
| WT（フォントと字形は WT-1、題と文字の並びは WT-2、画面の文字は WT-3） | ddcd252（WT-1・WT-2・WT-3。持ち込んだコミットは無い） | ddcd252（WT-1 が `fixtures/text/`・`fixtures/sheet-title/` を作り、作り直しが一致した。WT-2・WT-3 は新しい正解を作らなかった。ux4 を戻す物は無かった） |
| W2c（Rules） | ddcd252（5c0f792 と 4269adc の Rules・RulesTests の部分を入れた。`Sources/omstr-course-check/` と CourseEditor の `CourseChecks*`・`Finding*` は入れていない） | ddcd252（`fixtures/rules/` を作った。ux4 を戻す物は無かった） |
| WU（下絵） | ddcd252（持ち込んだコミットは無い） | ddcd252（`fixtures/underlay/` を作り、0ca3e93 のあとの作り直しが一致した。ux4 を戻す物は無かった） |
| W2d（端末内の保存） | cda3f2c（持ち込んだコミットは無い。保存まわりのファイルは ddcd252 まで変わっていない） | ―（Swift 版を動かす正解は無い。版 1 の置き方の見本 `web/tests/fixtures/device-layout-v1/` を作った） |
| W3a（押した物の規則は W3a-1、文書の状態と取り消しは W3a-2） | ddcd252（W3a-1。c066669 の形に c801c8b・4269adc のコースを取る形・5c0f792・56e79a9 と da7f754 のマスク区間の 1 行を手で足した。e2fc20d は入れていない。W3a-2。c066669 の形に aa482bc の `perform`/`attempt`・c801c8b の二つの旗・4269adc のコースを取る形を手で足した。0d6c284・7206ee1・0badc35 は W3d、652292d は WX、465f7ad・7d2b7da・79cdb4a は W3c・W5a） | ―（Swift 版を動かす正解は無い。テストの期待を c066669 のテストのソースから写した） |
| W3b（コース・レッグ・曲線） | ddcd252（c066669 の形に 4269adc のコースを取る形と 5c0f792 を手で足した。0badc35 は W3d、e2fc20d は ux6 で入れていない） | c066669 の使い捨てのコピー（`core/crates/omstr-edit/tests/fixtures/trace-fits/` の書き出し。なぞりの当てはめの結果と SplitMix64 の u64 の列） |
| W3c（分岐・リレー・クラス） | ddcd252（c066669 の形に 4269adc のコースを取る形、465f7ad・79cdb4a の CourseEditor の部分、79cdb4a の `findingRows` の紙の行と `go(to:)` の `.printArea` の腕を足した。e2fc20d は ux6、652292d は WX で入れていない） | ―（Swift 版を動かす正解は無い。テストの期待を c066669 と 79cdb4a のテストのソースから写した） |
| W3d（マスク・シート・分割） | ddcd252（c066669 の形に 0d6c284・7206ee1・0badc35 と 79cdb4a の `emptyWindowCenter`・`totalNotices` の紙の知らせを足した。4269adc のコースを取る形は W3a から。652292d の窓とコリドーの直径は WX、7d2b7da と紙の絵は W5a で入れていない） | ―（Swift 版を動かす正解は無い。テストの期待を c066669 と ddcd252 のテストのソースから写した） |
| WC（コースの描画。Rust の層は WC-1、WebGL は WC-2） | ddcd252（WC-1。c066669 の形に c1de1cd のコースの層の濃さ、7d2b7da の `canvasPrintArea` の 2 行、0badc35 の区間の輪郭の求め方、4269adc のコースを取る形を足した。WC-2 は 0badc35 の `CanvasOverlay+MaskList` と 951ce90 の `drawPrintPreview` の 5 行を足した。652292d の窓の直径は WX、7d2b7da の残りは W5a で入れていない） | ddcd252（WC-1 が `fixtures/course-paint/` の場面 32 を作り、作り直しが一致した。ux4 を戻す物は無かった。正解の読み込みでは 652292d を入れていないので、窓の `radius` を半分にしてから白を作る。WC-2 が `fixtures/canvas-unmasked/` の 9 枚と `fixtures/canvas-scenes/` の 31 場面を 52c67d2 ほかで作り、作り直しが一致した） |
| W4a（画面の骨格。W4a-1 が前半、W4a-2 が後半） | ddcd252（W4a-1。移す正は c066669 の形に e40045d を足した物。W4a-2。c066669 の形に 79cdb4a の `.printArea` → 印刷範囲のページの 1 行を足した物。951ce90・652292d・0d6c284 は W4d・WX） | ddcd252（W4a-2 は新しい正解を作らず、検査の地物を `fixtures/rules/` の Swift の出力と比べた） |
| W4b（コースの段階。W4b-1 が前半、W4b-2 が後半） | ddcd252（W4b-1・W4b-2。c066669 の形に持ち込みの表の ux4 でないコミットの変更を手で足した物。W4b-2 は 5c0f792 のテストの読み替え 2 行だけを入れた） | ddcd252（W4b-1 はカードの置き場所の候補の並びを、W4b-2 はなぞりの許容ごとの曲げ点の数をテストの側で Rust の `LegTrace` に当てて求める。新しい正解のファイルは作っていない） |
| W4c（分岐・リレー・クラス・検査の案内） | ddcd252（持ち込んだコミットは無い。ddcd252 の後の ux8 の 11 コミットは W4c の画面に触れず、W4d・W5・WX に回す） | ddcd252（新しい正解のファイルは作っていない。期待は ddcd252 のテストのソースから写した） |
| W4d（マスク・シート・分割。W4d-1 が前半、W4d-2 が後半） | e1a0687（W4d-1。c066669 の形に ux8 の 11 コミット（ddcd252..e1a0687）のうち白・記号を隠す・円の中の地図・地図の縮尺・記号の大きさ・版 11 の部分を手で足した物。652292d に頼る新しい区間の既定の大きさは WX。W4d-2 は e1a0687 の形から分割範囲・印刷範囲と定義表・シート・紙で見る画面を移し、印刷範囲は持ち主の決定（確認 13）で用紙の枠を動かすだけにした） | e1a0687（W4d-1 は v11 の見本を Swift の見本から写し、Rust と画面の期待は e1a0687 のテストのソースから写した。W4d-2 は紙の注意の札の正解 `tags-paper-own-marks` を ddcd252 の使い捨てのコピーで書き出した。札の置き方のファイルは ddcd252 から e1a0687 まで変わっていない） |
| W5a（PDF。W5a-1 がコース地図、W5a-2 が定義表とシート） | e1a0687（W5a-2-fix は持ち込みも新しい正解も無い。W5a-1。持ち込みは feaada2 の CourseMapComposer・CoursePDF・SymbolHidingPainting と e1a0687 の MaskPainting の 2 行。ux4 は手で除いた。SheetPainter の 4 行は W5a-2 が取り込んだ、a7fc868・d43ea2e の .ocd は W5b） | e1a0687（W5a-1 は `goldens/swift/ExportTests/GoldenCoursePDFTests.swift` を e1a0687 の使い捨てのコピーで流し `fixtures/course-pdf/` を、W5a-2 は定義表・シート・割り当て・PDF の下絵の正解を `fixtures/sheet-pdf/`（55 場面）に書き出した。作り直しは一致） |
| ux4（持ち込まない） | 64e3e00、02bf39c、4bd81a0、f7842e4、efbd005、813bbde、4269adc、6f0919a、a57163e、47d4cb8 | ― |

### ux4 と混ざって持ち込めなかった変更

ux4 のコミットに混ざっていて、まるごと戻したために持ち込めなかった ux4 以外の変更。司令塔が書き足し、最後の報告で持ち主に見せる。

| コミット | ファイル | 要約 |
|---|---|---|
| 4bd81a0 | `Sources/OmstrApp/Model/DocumentModel.swift`・`DocumentModel+Status.swift` ほか | 説明の枠のホバーの行が、別の描き直しが起きるまで出なかった不具合の直し（押した物が変わったら一度だけ描き直しを知らせる）。段階 2 で Delete でレッグをまっすぐにしたとき、消した物を状態の行で伝える |
| f7842e4 | `Sources/OmstrApp/App/WindowSnapshot.swift` | 写しを撮るときに、ホバーのあと説明の枠の描き直しを待ってから撮る |
| efbd005 | `Sources/CourseEditor/CutPicking.swift`・`Sources/OmstrApp/Model/DocumentModel+Cut*.swift` ほか 26 ファイル | ux6: 線の切り取りと継ぎを、選択の道具から専用のはさみの道具（G）に移す。何も選ばずに、指した線をなぞって切り、隙間の中をなぞって継ぐ |
| 813bbde | `Sources/OmstrApp/Model/DocumentModel+Cut.swift` ほか 20 ファイル | ux6: レッグのメニューから、レッグの形をほかのコースへ写す（「この形をほかのコースへ写す…」） |
| 4269adc | `Sources/CourseModel/LegGeometry.swift`・`CourseLayout.swift`・`Event.swift` ほか 60 ファイル | ux6 の下ごしらえ: レッグを読む・変える関数の全部に、どのコースのレッグかを渡す（振る舞いは変えない）。この上にある 5c0f792（レッグの形をコースごとに持ち、保存形式を版 9 にする）は ux4 のファイルに触らないが、4269adc を戻した木には当たらない。ux4 でない部分と 5c0f792 は W2a-3 が手で移す（「着手前に持ち主へ確かめること」の 8） |
| 6f0919a | `Sources/CourseEditor/CutPicking.swift`・`Sources/CourseModel/LegGeometry.swift` ほか | ux6: はさみの道具の切り取りの選び方。ux4 でない部分は `LegGeometry` の形の関数を公開にする 2 行だけで、Rust では W2a-2 が既に公開にしている（W2a-3 が確かめる） |
| a57163e | `Sources/OmstrApp/Model/DocumentModel+Cut.swift`・`Sources/CourseEditor/LegSplitting.swift` ほか | ux6: レッグにコントロールを差し込む（LegSplitting）。CourseEditor の部分は W3 の領域。この上の e2fc20d（レッグをつなぐ LegJoining）は ux4 のファイルに触らないが、a57163e の LegSplittingTests を変える |
| 47d4cb8 | `Sources/CourseEditor/LegSplitting.swift`・`LegShapeCopy.swift`・`MapMenu.swift`・`Sources/OmstrApp/Model/DocumentModel+Cut.swift` ほか 25 ファイル | ux6: レッグの形を変えたあとに、ほかのコースへの写しを申し出る。レッグへの差し込みの残り。CourseEditor の部分は W3 の領域 |

## 決めたこと（Decisions）

| 論点 | 決めたこと | 採らなかった案と理由 |
|---|---|---|
| 状態の持ち主 | 文書（コース・取り消しの履歴）は Rust が持つ。TypeScript は表示と入力の受け渡しだけをする | TypeScript で状態を持つ案。編集の規則の正本が二つの言語に割れる |
| 画面の状態の持ち主 | 編集の規則が読む状態（選択・段階・道具・カード・Esc の順・置きかけの点）は Rust が持つ。規則が読まない表示の状態（サイドバーのページ・目次の開閉・窓の配置・台の表示）は TypeScript が持つ | すべて TypeScript に持たせる案。押した物の規則が段階と道具を読むので、規則が二つの言語に割れる |
| 取り消し | Swift 版と同じく、編集のたびに文書全体を控える。控える数には上限を設ける。見本の文書は JSON で約 26KB で、控えても重くない | 操作ごとに逆の操作を書くコマンド方式。編集の種類ごとに逆の処理が要り、Swift 版のテストとも対応しなくなる |
| 地図とコースの表現 | 地図の記号（W1）もコース（WC）も、いったんパスの列にし、そこから三角形（画面）とベクター（PDF・SVG）を作る | 試作のように三角形へ直接変換する案。PDF の出力に使えず、W5a で W1 と WC をやり直すことになる |
| パスの部品 | W0b で一つ選び、他の段はそれを使う。Swift 版との点単位の一致は求めず、面積の差とハウスドルフ距離で比べる | 自作。精度を自分で保証するのは重い。CGPath は曲線のまま演算するので、点単位では元から一致しない |
| メモリ | 図形化・出力・PDF の読み込みは Worker で行い、終わったら Worker ごと捨てる | 本体の WebAssembly ですべて行う案。WebAssembly のメモリは一度伸びると縮まず、開き直すたびに最大値が上がる |
| 欧文フォント | Arial と字幅が同じフォント（Liberation Sans か Arimo）を同梱する。どちらにするかは WT で決める。WT-1 で Arimo に決めた（送り幅・カーニング・hhea が Arial と同じで、予約フォント名が無い）。日本語は BIZ UDGothic（ASCII と JIS X 0208 の第 1・第 2 水準）。どちらも OFL-1.1 | Arial を同梱する案。配布の許諾がない |
| Mac と Windows | まず PWA で配る。Chrome と Edge では File System Access で元のファイルに上書き保存できる。Tauri は、収益化やファイルの関連付けが必要になった時点で見直す | 最初から Tauri で包む案。Mac で警告なしに配るには Apple の年会費と公証が要り、Windows も署名なしでは警告が出る。WKWebView と WebView2 の二つでテストを回す手間も増える |
| PDF | pdf-writer で Rust から書く | ブラウザの印刷機能。紙の寸法と色の再現を制御できない |
| Swift 版との突き合わせ | 正解は、使い捨てのコピーのテストターゲットに書き出し用のテストを足して書き出す（「Swift 版から正解を取り出す」）。段ごとに追いつくコミットで作り直す。編集の規則は XCTest をメソッド単位で Rust に書き写す | 正解の入力の作り方を別の Swift パッケージに写す案。テストの中の作り方は `@testable import` で内部の API を使っていて、写すと Swift 版の変更に追いつけない。`../omstr` に書き出し用の CLI を足す案は、並行して開発中の Swift 版に移植のための変更を混ぜることになる |
| 配信 | GitHub の公開リポジトリ `ynitami/omstr-web` を Cloudflare Pages の `omstr` に Git 連携でつなぐ。main への変更はすべて PR を通し、GitHub Actions の CI（配信のビルドと全テストのスクリプト）が通ったコミットだけを main に入れる。司令塔は段の完了ごとに、手元で同じ中身をビルドして実地図が入らないことを確かめてから、段の名前のブランチに push して PR を作り、CI が通ったら main を早送りで進める。Cloudflare はブランチをプレビュー（段の時点の版）として配る。本番は、main で CI が通ったときだけ CI が Cloudflare の deploy hook を叩いてビルドさせ、main への push による自動の本番のビルドは切る。Cloudflare の GitHub アプリは、このリポジトリだけに許可する。誰も Cloudflare の API トークンを持たない（deploy hook の URL は本番のビルドを始められるだけで、GitHub の secret にだけ置く） | main に直接 push し、Cloudflare がそれを受けてすぐ本番をビルドする案（はじめのやり方）。テストが落ちたコミットも本番に出る。GitHub のブランチ保護か ruleset で CI を必須にする案。非公開リポジトリでは有料のプランが要り、持ち主は無料のままにすると決めた。司令塔が `wrangler login` で配る案。OAuth の許可がアカウント全体に及び、権限が広すぎる（持ち主が却下）。GitHub Actions から wrangler で配る案。secrets に置く API トークンが、アカウントの他の Pages のプロジェクトも書き換えられる。司令塔が確かめたビルドを持ち主がダッシュボードから上げる案。実機で確かめるたびに持ち主の手が要る |
| zip 形式と版の番号 | zip の中に、Swift 版と同じ形の project.json（版の番号も Swift 版に従う）と地図のファイルと、zip 形式の版を書いた目録を入れる。版 9 は名乗らない | Web 版が project.json の版 9 を名乗る案。並行して開発する Swift 版が版を上げると番号が衝突し、そのたびに持ち主に決めてもらうことになる |
| 実地図 | git に入れない。テストは W0c で作る合成の .ocd で行い、実地図は環境変数で渡したときだけ使う | 実地図をコミットする案。他人の地図で、権利の確認が要る |

## 着手前に持ち主へ確かめること

戻すと手戻りが大きいので、該当する段を始める前に確かめる。2026-12-01 にすべて決めた（8 は 2026-12-03 に足した）。新しく出た論点は、移行の司令塔（`.claude/skills/port-conductor`）の決まりで扱う。

1. **開発と試用の HTTPS の配信先（W0a の配置の前）**: 決定（2026-12-01）。Cloudflare Pages を使う。持ち主は o-training リポジトリでも Cloudflare Pages で配信している。採らなかった案は GitHub Pages（非公開リポジトリからの配信に有料の契約が要るかもしれない）と、LAN で mkcert の証明書を使う案（iPad に証明書を入れて信頼させる手間がある）
2. **保存形式と保存の方式（W2a と W2d の前）**: 決定（2026-12-01）。地図ごと一つの zip ファイルにする形と、端末内（OPFS）のプロジェクトの一覧を、取り込みと書き出しでファイルとやりとりする形の組み合わせ。Swift 版の版 0〜8 のフォルダは取り込める。Swift 版へ戻す書き出しは作らない。持ち主は、いずれマイページ（サーバー側の保存）を用意したいので、保存先は差し替えられるようにしておく。採らなかった案は、Web 版から版 8 のフォルダも書き出す案（作業が増え、版 8 の書式に Web 版が縛られる）と、地図を同梱しない案（iPad で毎回 2 つのファイルを選ぶことになる）
3. **ux4（Swift 版で進行中の隙間の切り取り）の扱い（W0b と W2a の前）**: ux4 は Geometry（`PathFollower`）、CourseModel（`CourseLayout`・`SheetLayout`）、CourseEditor、OmstrApp/Model（`MapPress`）とそのテストを変えている。決定（2026-12-01）。Web 版では後回しにし、持ち込みの範囲から外す。Swift 版だけで進める。採らなかった案は、Swift 版で終えてから各段が持ち込む案（W0b と W2b が ux4 の完了を待つことになる）
4. **日本語フォントの配り方（WT の前）**: 決定（2026-12-01）。JIS 第 1・第 2 水準の字に絞ったフォントを同梱し、PWA を入れたときに Service Worker が端末に保存する。PDF には、その文書で使った字だけを切り出して埋め込む。採らなかった案は、初回に全部の字を取得する案（初回の通信が太さごとに数 MB 以上になり、取得前に通信が切れると日本語が出ない）
5. **PDF の下絵を出力でどう扱うか（WU と W5a の前）**: 決定（2026-12-01）。Swift 版と同じく、ベクターのまま出力の PDF に取り込む。取り込めない PDF のときだけ画像にして重ねる。採らなかった案は、いつも画像にする案（細い線がにじみ、PDF が大きくなる）
6. **iPad で出力を見せるか（WM の前）**: 決定（2026-12-01）。iPad でも出力を出し、ファイルは共有シートかダウンロードで渡す。以前の「iPad は出力なし」は取りやめる。採らなかった案は、iPad で隠す案（端末で画面を分ける分岐とテストが増える）
7. **収益化（W6 の前）**: 決定（2026-12-01、持ち主の答えを待たずに推奨で決めたもの）。当面は無料で配り、W6 ではライセンスの確認を作らない。有料にするときは、マイページ（確認 2）と合わせて、そのとき決める。戻すのは容易なので、移行の途中では聞かない
8. **Swift 版の保存形式の版 9（W2b の前）**: 決定（2026-12-03）。Swift 版の ux6 が、レッグの形をコースごとに持つ形にして保存形式を版 9 に上げた（5c0f792）。下ごしらえの 4269adc が ux4 のファイルに触るので、ux4 の規則のままでは持ち込めない。W2a-2 のあとに、版 9 の形（Course がレッグを持つ、版 8 から 9 への移行、レッグを読む関数がコースを取る）だけを手で移す段 W2a-3 を足し、W2b はその上に作る。はさみの道具など ux4・ux6 の操作は入れない。正解は ux4 を戻せない main から取るので、形式のテストだけを main の使い捨てのコピーで作る。採らなかった案は、Web 版を版 8 のまま進める案（Swift 版の版 9 のフォルダを取り込めず、W2b・W3a が版 8 の形で作った後に作り直しになる）と、ux4 の完了を待って持ち込む案（W2b 以降が ux4 の完了を待つことになる）
9. **編集の画面の入口・キー・メニュー（W4a の前）**: 決定（2026-12-09）。(a) 編集の画面は新しいページ `editor.html?project=<id>`（配信では `/editor?project=<id>`）にし、一覧の「開く」から入る。今の `<id>` は端末内（OPFS）のプロジェクトの id で、ほかの利用者のプロジェクトはそもそも端末に無いので見えない。この緩いルートは今の段階だけの形で、持ち主の方針は最終的に REST の形（例: `/projects/<id>`）にすること。サーバー側の保存（マイページ）を足す段で、利用者ごとの認可を付けて REST の形に移し、古い URL を転送する。それまでも、URL の `<id>` だけで端末の外のプロジェクトを読む口を作らない。(b) Swift 版のキーのうちブラウザが先に取るもの（段階の ⌘1〜4 など）は、地図の画面でのキー 1〜4 と目次の段階の行に置き換え、置き換えた一覧を「Swift 版と違えた規則」に書く。(c) メニューバーは作らず、Swift 版のメニューの項目を画面の帯・右クリックのメニュー・キーに振り分け、対応表を段の報告に書く。採らなかった案: index.html を一つのページのアプリにする（W6 の作業を前に出す）、一覧のページの中で開く（W2d の保存のテストとロックに手が入る）、Swift 版と同じ ⌘ のキー（Chrome と Safari のタブの切り替えとぶつかる）、ページの上のメニューバー（作る量が増え、WM で作り直す）
10. **試作のデータの片付け（W4a-2 の前）**: 決定（2026-12-10）。試作のページ（`vertical.html`）を消すとき、利用者の端末の OPFS に残る `v-prototype/` は黙って消す。書き出しは促さない。試作で開いた地図の元の .ocd は利用者の手元にあるため。採らなかった案: 一度知らせて書き出しを促す（作業とテストが増える）、消さずに残す（誰も読まないデータが残る）
11. **実機の確認で「不可」になった細かい見た目の直し（W4b-1 のあと）**: 決定（2026-12-14、持ち主の言葉「一旦すぐに直さなくていいわ。一通りの流れが実装完了してから、細かい完成度を上げよう」）。実機の確認の「不可」のうち、流れを止めない見た目の細部（置き場所・表の詰まり・文言）は、その場で `<段>-fix` を足さず、全段の流れ（W5b まで）が終わってから、WX の前に足す直しの段でまとめて直す。SKILL.md の手順 1 の「-fix を先に」より優先する。操作ができない・データを誤る「不可」は今までどおり `-fix` を先に走らせる。今まとめて直す物は `docs/owner-checks.md` の「不可（持ち主の判断で、一通りの流れができてから直す）」の行
12. **速さの線（W4b-2 の PR の CI のあと）**: 決定（2026-12-14、持ち主の言葉「16msじゃなくても良いよ。一旦安定して開発しきろう。パフォチューは後でも良い。」）。速さを測るテストの線は、CI の Linux で揺れずに通る値にしてよい（16 ms に固定しない）。線を上げたときは、CI で見た値・壊したときに見逃す重さを段の報告に書く。速さを詰めるのは、確認 11 の直しの段と同じく、全段の流れ（W5b まで）が終わってから
13. **印刷範囲の決め方（W4d-2 の途中）**: 決定（2026-12-16、持ち主の言葉「印刷範囲だけど、A5, A4(規定）, A3 の3サイズの縦横のみで、その枠を移動できるだけでいいと思う。長方形選択をする意味はないかなー」）。印刷範囲は A5・A4・A3 の縦横の 6 つの用紙の枠で、印刷の縮尺で地図に写した大きさのまま動かすだけにする。長方形を描く・取っ手で大きさを変える操作は作らない。最初の枠は A4 で、コースが入る向き（縦が入れば縦、だめなら横）。選んだ用紙に入らないコースは検査の知らせにする。Swift 版で作った、どの用紙にも合わない長方形は、入る一番小さい用紙の枠に直して見せ、枠を動かすまでファイルは変えない。保存の形は変えず、`print_area` に用紙ちょうどの長方形を書き、用紙と向きは大きさから読む。持ち主が選んだのは三つとも推奨。採らなかった案: A4 縦に固定（横長のコースで毎回替える手間）、入る一番小さい用紙を自動で選ぶ（A4 を規定にする持ち主の言葉と合わない）、用紙と向きを project.json の別の欄に持つ（Swift 版と形が分かれる）

## 移さない・後回しにするもの

- Swift 版の開発用 CLI（ocad-bench・ocad-compare・ocad-dump・ocad-render・ocad-course-import・omstr-* など）。必要になった時点で Rust の examples に作る
- `Sources/omstr-course-check/`（検査をコマンドラインで流す道具）も上の開発用 CLI に含める。W2c で `omstr-rules` を作ったので、要るときは examples に作れる
- OCAD のコース設定の取り込み（`Sources/OCADCourseImport` とそのテスト）。アプリからは使われず、開発用 CLI だけが使う
- Swift 版でも未完成のもの（両面の刷り分け、分割範囲ごとの定義表、シート上の定義表、窓ごとの縮尺、多角形の窓、OCAD へのシートの書き出し）。Web 版で同じ機能に追いついてから考える
- Swift 版の既知の不具合（色の表によっては紫の差し込みが崩れる、など）は、移植の途中で再現したら直す。わざわざ再現させない
- ux4（隙間の切り取り）。Swift 版だけで進め、Web 版で扱うかは後で決める（確認 3）
- IOF XML の XSD 検証は、Swift 版と同じく開発時だけ行う。アプリには入れない
- 依存ライブラリの版の整備（古い版の更新と脆弱性の確認）。持ち主の TODO、優先度は低い。移行の段では扱わず、全段の完了後か W6 の前に持ち主と決める

## 権利

- Purple Pen から移植した OCAD の読み書き・番号の配置と、定義記号のデータは BSD 3 条項。WebAssembly で配っても、著作権表示とライセンス文をアプリの中に出す。宣伝に Purple Pen の名前は使えない
- 同梱するフォント（欧文・日本語）の告知も同じ画面に出す

## Swift 版と違えた規則

WM の報告の「計画への追記」から、司令塔がタッチ向けに Swift 版と違えた規則をここに写す（まだない）。ほかの段が Swift 版と違えた規則も、段の報告の「計画への追記」からここに写す。

- W1-1: 値の文字列のフィールドの種類は、Swift 版では先頭の 1 書記素。Rust は依存を足さず「先頭の文字と、続く結合の文字の小さな表」で近づけた。`\r\n`、表に無い結合の文字（SpacingMark など）、字母で組んだハングルの音節、地域の指示の文字の組、肌の色の修飾は、Swift 版と区切りが違う。実際の種類は ASCII 一文字なので、地図の読み方には効かない
- W1-2: 模様の升が 0.6 画素より小さいと塗りで近似する規則は移さなかった。Web 版は一度だけ三角形にするので描く倍率が無い。升の数が 400,000 を超えるときだけ、Swift 版の `approximateWithTint` と同じ濃さの塗りにする（塊ごとの不透明度で表す）
- W1-2: Swift 版に無い繰り返しの上限を足した。線の破線の数や記号の数が 100,000 を超える線は、破線をやめて実線にするか記号を置かず、`notes` に数える。壊した地図でとても長い線に細かい破線が付くと、頂点が尽きないほど増えたため
- W1-2: タイルは作らない。WebGL で毎フレーム描き、25 mm の塊を見える範囲で間引く
- W1-2: 色は ICC の `ColorConversion.rgb` を移さず、常に `naiveRGB` で描く（Swift 版の画面も ICC を使っていない）
- W1-1: Swift 版の書き出しが範囲の外の値で止まる所（`preconditionFailure` や整数の変換）は、Rust では止めずに範囲の端に寄せるかエラーで返す。書けない記号の種類（線の文字と四角）は `OcadWriteError::UnsupportedSymbolKind` を返す
- W2a-1: `SymbolHiding.swift` の `Set` と `sorted()`。Swift の `String` は正準等価で等しさを決めるので、Rust は NFC にした文字列を鍵にしてまとめ、NFC の鍵の UTF-8 のバイト順で並べた。正準等価な値が二つあるとき Rust は最初の値を残す（Swift の `Set` は決まっていない）。記号の番号は ASCII なので実際のファイルでは違いは出ない
- W2a-1（意図しない違い。W2a-1 の確かめ役が Swift で確かめた）: シート名の前後の空白を除く所（`Sheet.swift` 201 行目）は Rust の `trim()` で、U+200B（幅 0 の空白）を除かない。Swift の `whitespacesAndNewlines` は除く。シート名の衝突の鍵の小文字化（`Sheet.swift` 170 行目）は Rust の `to_lowercase()` で、語末の Σ を ς にし、Swift は σ にする。定義記号の検索の小文字化と空白も同じ。どちらも W2b でシートを扱うときに Swift に合わせる（`docs/progress.md` の W2b の備考）。W2b-2 で Swift に合わせ、この違いは無くなった
- W2a-1（意図しない違い。手で直したか別の道具が書いたファイルだけに効く）: 次の形を Swift 版は読み、Rust は断る。整数の欄の `10000.0`・`10000e0`、値を持つ enum のオブジェクトに混じったケース名でないキー、`CourseElement`・`DescriptionDimensions` の使わないキー、余りのビットが 0 でない base64 の `bookmark`。Swift 版はこの形を書かない。W2d でファイルの取り込みを作るときに、合わせるか断ることをテストで固定するかを決める
- W2a-2: Swift の `Set` とキーが String でない辞書を `BTreeSet`・`BTreeMap` にした。呼ぶ側に順が見えるのは `ForkNeighbours` の前後（`None` が先、コントロールは id のバイト順）、`RelayPlan.loopBranchCounts`（周回の id の順）、`FairnessReport.legCounts`（チームの id の順、区間は出発・到着の id の順）。`DirectedLeg` の `<` は id のバイトの比べ（ASCII の id では Swift と同じ順）
- W2a-2: Swift 版が止まる所（枝が 0 の分岐での `%`、変化が 0 の割り当て、同じ id の競技者、`RelayPlan.period` の桁あふれ、番号の足し算の桁あふれ、選んだ枝が無いときの `!`）は、Rust では `None`・飛ばす・頭打ち・作らないで扱う。表は `docs/reports/W2a-2.md` の「Swift が止まる所の扱い」
- W2a-2: `VariationEnumerator` は周回の並べ方を一つずつ作り、先へ進めない木（枝の無い分岐が奥にある）をたどらない。結果は Swift と同じで、Swift 版が終わらない木でも終わる
- W2a-3: 版 8→9 の移行で、コースの `elements` が null・数・文字列など配列でないとき、Swift は `JSONSerialization.data(withJSONObject:)` が捕まえられない例外で落ちる。Rust は `UndecodableEvent` で断る。`forks` が配列でないときも Swift は同じ例外で落ちる。Rust は分岐が読めないときとして全部のコースを主線の組にする（続く Event の読み込みが断る）
- W2a-3: 同じ分岐を多くの枝が指す木や、素通りの分岐の入れ子では、Swift の `LegPairWalk` は分岐をたどり直すたびに手間が倍になり、40 段では終わらない。Rust は分岐ごとに入口とひな形を記号で作り、同じ組を同じ順で返して終わる
- W2b-1: MaskGeneration は 652292d の前の形（`MaskSection` は半径の `radius`、既定 75m・100m）で写した。MaskGenerationTests の 7 メソッドは 652292d の前の期待。WX で直す
- W2b-1: CourseLayout の `hit` は c066669 の形（ux4 の `wholeCutLegs` と `rimDistance` を入れない）
- W3a-2: 取り消しの履歴は 100 段まで（やり直しも同じ）。超えたら古い方から捨てる。Swift の UndoManager は既定で上限が無い（`levelsOfUndo = 0`）が、Decisions の「メモリ」に合わせた
- W3a-2: Swift の UndoManager の一つのイベントのまとめ（`groupsByEvent`）の代わりに、一つの公開の操作の中の `perform` を `in_one_operation` で一つの段にまとめ、名前は最後の物にした
- W3b: 選んだなぞりの許容を、Swift の型の static（全文書で共有）でなく文書の状態ごとに持つ（既定 normal）。wasm の中核に大域の可変状態を置かないため
- W3b: なぞりの跡の書き出し（`record(_:)`、`OMSTR_TRACE_RECORD_DIR`）は移さない。開発者の道具で利用者の操作ではない。`TraceRecord` のファイル名の時刻は UTC（Swift は端末の時刻の帯）
- W3b: なぞりの見本は `goldens/swift/`・`fixtures/` でなく `core/crates/omstr-edit/tests/fixtures/trace-fits/`・`traces/` に置いた。読むのが `omstr-edit` のテストだけなので
- W3c: 編集で入れ子が 100 段を超える分岐を断る（`insert_fork`・`insert_existing_fork`・`RelaySpecification::build`、`ForkEditError::NestedTooDeep`）。読む側が 100 段で断るので、編集で作れると保存した文書を読み直せなくなるため
- W3c: 全コースの検査を止める問いを引数（`should_stop`）で受ける。Rust に `Task` が無く、大域の旗は文書を二つ開いたときに取り違えるため
- W3c: 所見と知らせを `DocumentState` に持たない。検査に下絵の地物が要り、それを読み込むのが W4a のため
- W3c: 知らせの型と計算（`MaskNotice`・`SheetNotice`・`SplitNotice`）は、計画では W3d のファイルだが W3c で移した。W3d はそれを使う
- W3c: 周回を 24 段以上重ねた文書は、serde_json の再帰の上限で読み直せない。Swift の周回の上限が 5 段なので編集では起きない。読む側に上限を足すかは、次に `omstr-model` に触る段で決める
- W3d: `SheetSpecification` の「分割範囲が無い」の誤りは、シートの番号を指す。Swift は分割範囲の番号を入れる（`if let number = window.range` が引数を隠す）が、利用者に違うシートを指さないため
- W3d: `MaskLines` で Swift が止まる入力（`":1,2"` のように配列の外を読む、有限でない値や範囲の外の値の `Int(Double)`）は、止めずにその行の誤りにする。16 進の浮動小数（`0x1p3`）は Swift のとおり読む
- W3d: JSON の整数の欄の小数の形（`"range": 2.0`・`"at": 2.0`）は断る。Swift 版が書かない形なので、W2a-1 の `10000.0` と同じく断ってテストで固定した
- W3d: `SplitSpecification` の JSON の鍵が正準等価で同じ二つ（NFC と NFD）のとき、Swift の辞書は一つにまとめ、Rust は二つに分ける。Swift 版が書かない形なので合わせていない
- W3d: 記号の名前の検索は、正準化したうえで言語に寄らない小文字化（`omstr_model::text::lowercased`）で比べる。Swift の `localizedCaseInsensitiveContains` は利用者の言語の設定に従うが、Web 版は端末の言語で結果が変わらないようにした
- WC-1: クラスの札は Helvetica-Bold でなく同梱の Arimo で組む。札の高さは 5 mm でなく 5.5859375 mm になり、札の原点は y で 0.5859375 mm ずれる。ASCII でない札の文字（日本語や一部の記号）は Arimo に字形が無く、幅が Swift と大きく違う（W5a で日本語の書体へ落とす道を作る）
- WC-1: カスタムのオブジェクトの書体の置き換えの名前は、書体ファイルの名前（拡張子を除く）にした。同梱の Arimo は可変書体から切り出した物で、name 表の PostScript 名が太字でも Arimo-Regular のままのため
- WC-1: 印刷範囲が紙と交わらないとき、画面の白を空にする。Swift の `maskGeometry` は空の枠でも白を足す編集を足すので、白を足す編集がある場面では Swift と違う可能性がある（ソースを読んだ推論で、Swift では確かめていない。WC-2 で確かめる）
- WC-2: タイルを作らない（W1-2 と同じ）。層ごとに描き先に描いて重ねる
- WC-2: 地図の窓の札と重ね描きの文字を、Swift のシステムの書体（10・11 ポイント）でなく同梱の書体（Arimo・BIZ UDGothic）で測って描く。札の描く箱と当たりの箱を同じ書体から決めるため
- WC-2: 重ね描きは Rust が描く物の列を返し、TypeScript が WebGL の canvas の上の 2D の canvas に描く。`NSColor.system*` は macOS のライトの見た目の値に固定した（ダークの見た目は持たない）
- WC-2（WC-1 の上の行の確かめ）: 紙は印刷範囲の中心に置かれるので、紙と交わらない印刷範囲は作れず、その場面は確かめられなかった。代わりに A3 に入らない大きい印刷範囲（`printed_area` が `frame` と違う形）で白を足す場面（`white-add-edit`）を撮り、Swift と合った
- W2b-1: 番号の字形の表に無い字は、送り幅 0・墨の矩形無し。Swift は CoreText が字形を出す。WT-1 で Arimo の字形と送り幅に差し替え、この違いは無くなった
- W2b-1: 正解は cda3f2c の使い捨てのコピーから取り、ux4 の出力（`disc`・`wholeCutLegs`・`drawnRange`）を書かず比べなかった。ux4 を戻したコピーから取るという持ち込みの決まりの読み替え。ux4 は描く形を変えないので、外した出力だけで比べれば ux4 の振る舞いは入らない
- W2c: 道のりのサンプルの数に上限 1,000,000 を足した。超えたレッグは交差と直角の判定を飛ばす。Swift 版は上限が無く、とても長いレッグでメモリを食う
- WT-1: 文字と番号は Mac の書体でなく同梱の Arimo と BIZ UDGothic で描く。Mac の日本語・中国語・韓国語のファミリーは全部 BIZ UDGothic に寄せるので、明朝や丸ゴシックの違いは消える。番号の `1` は Arimo の足のある形になる
- WT-1: 一行の字の書体は「欧文の書体を先に、無ければ日本語の書体」の一つの決まりで選び、CoreText の切り替えの表は真似ていない。日本語の書体を頼んだ行の ASCII は、Swift では Hiragino の欧文、Rust では Arimo で組む。10pt の題の行で約 2 mm、6pt の長い題の行で約 4 mm 短くなる。WT-2 は選び方を直さず、この差を許容に入れた
- WT-1: どちらの書体にも無い字と、日本語の書体が渡されていないときの日本語の字は、描かずに `missing` に残す（CoreText は別の書体で描くか豆腐にする）。斜体の日本語は直立で描く
- WT-2: 日本語の書体を頼んだ行（題の行の全部を含む）の ASCII は Arimo で組む。題は用紙の右に寄せるので、題の原点の x と `bounds` も最大 3.5 mm 動く。採らなかった案: ASCII も BIZ UDGothic で組む（0.5 em の固定幅で Hiragino の欧文からもっと離れる）、Hiragino の欧文の送り幅を差し込む（描く字形と送り幅が食い違う）
- WT-2: 日本語の書体を渡していない `FontLibrary` で日本語の run の原点を決めるときは、欧文の書体の寸法を使う（Swift は常に Hiragino の寸法を持つ）
- WT-2: `OcadFontsTests` は上流の一覧で W5a・W5b に回っていたが、WT-2 が書き写した
- WU: CoreGraphics の `drawPDFPage` は MediaBox で切らないが、Web は MediaBox の大きさの絵に描くので、MediaBox の外の墨は描かない（見本の円は MediaBox の中に収めた）
- WU: 一つの下絵の画素を 16M までにした。超えたら縦横の比を保って縮め、画面に出す。Swift 版はタイルを拡大に合わせて描き直すので上限が無い
- WU: PDF の下絵は 12 px/mm で一度だけ描き、拡大しても描き直さない（Swift 版は拡大に合わせてタイルを描き直す）
- W2d: 分岐の入れ子は 100 段までにした。それより深い project.json は、移行の前に生の forks を数えて `ForksNestedTooDeeply` で断る（Swift 版は上限を持たず、深いとスタックが溢れる）。`ProjectFormat::encode` はこの上限を確かめないので、分岐を編集する段（W3c）は 100 段を超える入れ子を作らせない（または `encode` で断る）
- W2d: zip の中の地図の合計を 1 GiB までにし、同じ項目を二度指す目録、`archiveVersion` が 1 より小さい目録、下絵に無い id を持つ目録を断る
- W2d: 自動保存は端末内（OPFS）に書き、元のファイルには利用者が「上書き保存」を押したときだけ書く（Swift 版は元のファイルそのものに自動保存する。ブラウザは元のファイルに黙って書けない）
- W2d: 下絵の地図は hash だけで比べる（Swift 版は範囲が同じなら hash が違っても読めたとする。`DocumentModel.swift` 228〜234 行）。Web 版は取り込みのときに範囲を読まないため。自動で見つけた地図にもあとで足した地図にも同じ比べをかけ、違えば使うかを聞く。拡張子から決まる種類が下絵の種類と違えば断る
- W2d: 足した地図の `relativePath` は、フォルダの部分を残してファイル名を足したファイルに替え、`bookmark` を空にする（Swift 版は足したファイルへの相対パスと bookmark に書き換える。Web 版にはファイルの場所が分からない）
- W2d: 上書き保存の書き潰しの検査は、前に書いたときの `lastModified` と大きさで見分ける（Swift 版の NSDocument は更新時刻で見分ける）
- W4a-1: 段階のキーは Swift の ⌘1〜⌘4 でなく、地図の画面の 1〜4 と目次の段階の行。⌘1〜⌘4 はブラウザがタブの切り替えに取る（持ち主の決定 9 の (b)）
- W4a-1: 全体を表示は Swift の ⌘9 でなく、地図の画面の 9。⌘9 はブラウザが最後のタブに取る
- W4a-1: メニューバーは作らない。項目は上の帯・右クリックのメニュー・キーに振り分けた（持ち主の決定 9 の (c)。対応表は `docs/test-port/W4a-1.md`）
- W4a-1: ピンチは Chrome では ⌃ 付きの `wheel`、Safari では `gesturestart`・`gesturechange` の `scale` で受け、指した点の周りに拡大してページの拡大を止める（Swift は `magnify`）
- W4a-1: 段階とコースの記憶は UserDefaults でなく `localStorage`（鍵は計画の id）
- W4a-1: クリックの回数は `PointerEvent.detail` で、0 のときは自前で数える（500 ms・4 CSS px）。Chromium の `pointerdown` の `detail` はいつも 0
- W4a-1: 閉じる・新規・開く・複製・別名で保存（Swift の ⌘W・⌘N・⌘O ほか）は一覧のページの物を使う
- W4a-1: 押しの注記が出ている間は、光らせる物に添える文（`hoverNote`）を出さない。omstr-edit を変えずに求める形のため
- W4a-1: 端での送り（`EdgeScroll`）は W4b に回した。Swift でも曲線の道具でなぞる `.trace` のときだけ動く
- W4a-2: 縮めて描いた下絵の行に「画素が多すぎるので、W×H 画素に縮めて描きました」と出す（Swift 版に無い）。Web 版はテクスチャの上限の中に縮めて描くため
- W4a-2: 下絵の変換が恒等でない場面の検査の正解は、`fixtures/rules/findings.json` の `crossing/shifted-map` に OCAD の下絵（`crossing-map.ocd`、`toReference` は場面の `features` の値）を足した文書で比べる。所見の位置の許容は Rust のテストで 0.001 mm、画面の流れで 0.2 mm（押した画素から変換を作るため）
- W4b-1: 下絵のファイルの見張りは常には行わない。ブラウザは手元のファイルの変化を知らせず、Safari には File System Access のハンドルも無いので、下絵のファイルを選び直したときとページを開いたときにハッシュを比べる。選び直す口として、下絵の行のメニューに「ファイルを選び直す…」を足した（Swift 版は Finder で置き換えたファイルを見張るので、この口が無い）
- W4b-1: ファイルを読み直したときの文は「下絵が更新されたので読み直しました」。Swift 版の「…読み直し、検査をやり直しました」から検査の句を外した。全コースの検査は Worker で別に流れ、読み直しと同時には終わらないため
- W4b-1: 保存した版に戻す（Swift 版の NSDocument の revert）の戻る先は、上の帯の保存か ⌘S で最後に保存した版で、自動保存の版ではない。上の帯の「保存の状態 ▾」のメニューに「保存（⌘S）」と「保存した版に戻す…」（キーなし）を置いた
- W4b-2: 端での送りは、なぞりを離したときに加えて Esc でなぞりをやめたときにも止める。Swift 版の送りは離すまで続く。送りの 1 回ごとになぞっている間かを見て、なぞっていなければ止める
- W4b-2: 選んだなぞりの許容は、編集のページを開いている間だけ持ち、次のなぞりに使う。Swift 版は窓をまたいで持つ。保存形式にも端末の設定にも書かない
- W4c: 規則セットの知らせを閉じたことは、編集のページを開いている間だけ持つ。Swift 版も開き直すと戻すので、見える違いは窓をまたがないことだけ
- W4c: Web 版に新しいプロジェクトを作る口が無いので、「新しいプロジェクトは今の規則セット」は今の規則セットの計画を取り込んで確かめた
- W4c: クラスの名前の欄を確定せずに離れると、文書の名前に戻す（Swift 版は描き直したときに戻る）。分岐・周回・クラス・規則セットの操作に足したメニューの置き場所の対応表は `docs/reports/W4c.md` の「計画への追記」
- W4d-1: 台の白の欄は、Swift の「選んだ道具をもう一度押すと出る一覧」を、白の道具を持っている間いつも出す欄にした（Web の台に一覧の仕組みが無い）
- W4d-1: 磁北線のページの入口は、Swift のシートの窓（W4d-2）の代わりにページの選びから開く
- W4d-1: 新しい区間の既定の大きさ（ux8 の `MaskSection.defaultSize`・`init(sizedFor:)`）は 652292d の直径の読み方に頼るので持ち込まず WX に回した。白の残しと白の範囲の余白はコースの印刷縮尺から決める（ux8 のとおり）
- W4d-1: 開いたときの縮尺の食い違いの知らせは、基準の OCAD を初めて読んだときだけ出す。取り込みの経路は縮尺を基準の OCAD に揃えるので、取り込んだ直後には出ない
- W4d-1: 足したキー: 探す ⌘F（Windows・Linux は Ctrl+F、地図の記号のページだけ）、白のページの行の ↑↓・Shift+↑↓・Enter・Delete・Backspace・Esc、地図の記号の木の ↑↓←→・Tab・Shift+Tab・Space。隠した記号も描くは地図の左下のバッジ、ほかのコースへ写す・すべてやめるは地図の記号のページの … のメニュー（キーなし）
- W4d-2: 印刷範囲は確認 13 のとおり用紙の枠を動かすだけにした。Swift の手で描く長方形・取っ手・自動の用紙の選び・大きい範囲の暗さは作らない。まだ決めていない最初の枠は、コントロールを引いている間は引く前の用紙・向き・中心のまま、離すと作り直す（Swift の `previewOrigin` と同じ）。決定の項目ごとの入れ方と縛るテストは `docs/reports/W4d-2.md` の「Swift 版と違えた規則」の表
- W4d-2: 情報の吹き出しはサイドバーの幅で出し、押しを下のボタンに通す（Swift はボタンに付くポップオーバー。Web のサイドバーは狭く、右端で切れるため）。写す窓を開くと見える所までスクロールする
- W4d-2: 磁北線のページは Swift と同じくシートの窓の欄から入る。W4d-1 のページの選びから開く道も残した
- W4d-2: 足したキー: 紙で見る画面の V・O（選ぶ道具・窓の道具）、↑↓←→（1 mm）・Shift+↑↓←→（10 mm）、Delete・Backspace（窓を消す）、Esc（1 回目で窓の選び、2 回目で道具）。キーの無い操作の置き場所の対応表は `docs/reports/W4d-2.md` の「計画への追記」
- W5a-1: Swift の PDF との画素の比べの差の大きい画素の割合の線は 0.015（W1 の SVG は 0.01）。白で隠す切り抜きを Swift は曲線、Web は `omstr-model` の region の足し引きの折れ線で書くので、Linux で縁の 1 画素が変わる。縁の無い所 0.001・塊 0.005・色の差 16 は変えていない。文字と番号の除く範囲の上限 3% は印刷範囲の全画素に対して測る
- W5a-1: 全コースの zip で名前が重なるときは、後のコースに「（2）」を付ける。Swift は同じ名前のファイルを上書きして前のコースが落ちる
- W5a-1: 書き出しの失敗の文の「…」は、Swift の列挙の印字でなく日本語の文にした
- W5a-1: PDF の下絵は書き出しに載せない（W5a-2 がベクターで取り込むまで）。Swift は載せる。W5a-2 でベクターで載るようにした
- W5a-1: 足したキー: このコースを PDF に書き出す ⌘E、全コースを PDF に書き出す ⇧⌘E（どちらも「書き出す ▾」のメニュー）
- W5a-2: 紙・割り当ての書き出しの成功の知らせは info の色で出す（Web 版に成功の種類が無い）
- W5a-2: 番号に合わせる窓の大きさは同梱の書体の墨で決まり、Swift から箱の高さの差の半分だけ違う（試した 2 窓で上下 0.126 mm ずつ小さい）。画素の比べはテストの中だけ Swift の番号の箱を使い、縮み方は Rust で 1e-6 で確かめる
- W5a-2（許容の追記）: 文字を描かずに比べる頁でも、輪郭で描いた文字（紙の題と窓の札の数字）は、文字の箱を除く頁と同じく比べから外す。箱は PDF を書くときの組みの結果から取り、3 画素ふくらませ、外す範囲の合計に印刷範囲の 3% の線を当てる。位置は Rust の 1e-6 の比べが見張る。採らなかった案: 線を上げる（ほかの誤りを隠す）、題を Swift の形で描く（同梱しない書体を使うことになる）
- W5a-2-fix: 紙の絵を作り直している間、Swift は前の仕事を取り消す。Web は Worker の仕事を止めずに、届いた古い答えを捨てる。画面に出る絵の順は Swift と同じ
- W5a-2-fix: 紙の絵の鍵の「下絵の世代」は、下絵を読み込んだときと読み込み直したときにだけ変わる。下絵の白黒・薄くは Web では大会のデータに入るので、文書の版が変わって作り直す（Swift でも作り直す）
- W5a-2-fix（許容の追記）: Linux の WebKit は画面の canvas の縁を粗い段で描く。画面の canvas と PDF の画素の比べ（紙の絵・印刷の下見の表）は、Linux の WebKit でだけ飛ばし、Mac の WebKit と Linux の Chromium の比べで代える（`web/tests/support/coarseCanvasEdges.ts`）。採らなかった案: 閾値を広げる（差の割合 0.298 を許すと比べの意味が無くなる）

## 参照

- 各段の報告: `../omstr/docs/m0-report.md`〜`m6-report.md`、`ux1-report.md`〜`ux3-report.md`
- 保存形式: `../omstr/Sources/CourseModel/ProjectFormat.swift` と `Version*Migration.swift`
- 同梱データと権利: `../omstr/THIRD_PARTY_NOTICES.md`
- 日本語フォントの対応: `../omstr/Sources/Export/OcadFonts.swift`
- iPad 操作の代替案（WM で使う）: `../omstr/docs/ux1-report.md` の「iPad に向けて」
- 外部の設計書: ryusui-seikuken の `docs/mvp-design.md`（コミット 468f53e）
