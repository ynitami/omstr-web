# 移行の進み具合

司令塔（`.claude/skills/port-conductor`）だけが書く。状態は 未着手・準備中・実行中・確認中・完了・要対応 のどれか。段の順と依存は `docs/migration-plan.md` の図が正本。

| 段 | 状態 | セッション | 起こしたときのコミット | 追いついた Swift 版のコミット | 完了のコミット | 備考 |
|---|---|---|---|---|---|---|
| W0a | 完了 | local_52556f53-c0e4-4500-a383-132eed9315d8 | 18fb8a9 | c066669 | 16fb465 | 配信のビルドは 268KB・10 ファイル。一つ前の配信は無い（最初の push）。報告は `docs/reports/W0a.md` |
| W0b | 完了 | local_498f0dee-0e33-4477-860f-b9e65976932f | 9b7e485 | c066669 | 96bb7dd | 部品は `clipper2-rust` 1.3.0。配信のビルドは 272KB・10 ファイル（`omstr-path` はまだ WebAssembly に入らない）。一つ前の配信は Cloudflare 未接続で結果なし。報告は `docs/reports/W0b.md` |
| W0c | 完了 | local_0fcc7463-f0b5-4e52-a4ac-5315cd1af6fc | cc74c16 | c066669 | bd42126 | 正解は `scripts/swift-goldens.sh` 一つで作り直せる（使い方は報告の「正解の仕組みの使い方」）。配信のビルドは 272KB・10 ファイル。一つ前の配信は Cloudflare 未接続で結果なし。報告は `docs/reports/W0c.md` |
| V | 完了 | local_1280c5cd-6efd-495f-b034-0ec1f4d3948b | 211def0 | c066669 | 7e4162c | 合成の .ocd（`fixtures/ocad/`）は `omstr-ocad` の `OcdFile::parse` で読める（版 2018、色 6、記号 11、物は文字ありで 12・文字なしで 10、診断は空）。文字の記号は `SymbolKind::Text`。配信のビルドは 296KB・13 ファイル（`vertical.html` が増えた）。一つ前の配信は Cloudflare 未接続で結果なし。保存の下調べの結果と W2d への材料は報告の「保存の方式の材料」。報告は `docs/reports/V.md` |
| W1 | 完了 | （W1-1・W1-2） | | c066669 | e79540a | W1-1 と W1-2 がどちらも完了した。持ち主の確認点（実地図 3 枚を Chrome と Safari で 10 分）は `docs/owner-checks.md`。始める前の備考: 文字なしの基準 PNG は `naiveRGB`（`Color::rgba` と同じ式）の色で描いてあり、画素と地図の座標の対応は `fixtures/ocad/README.md`。二重線は `dblMode` 1 で中心の線の幅は 0。Swift 版の書き出しの部品は `rectangle`（四角）を書けないので合成の .ocd に無い。四角と線の文字の読み込みは、W1-1 が Swift 版の正解（`fixtures/ocad-read/fixture-line-text-and-rectangle`）で確かめた。`omstr-symbolize` の `geometry.rs`・`scene.rs` は試作の三角形への直接の変換で、置き換える前提の仮のもの。計測ページ（`web/bench.html`・`web/src/bench/`）がこれと境界の crate の `MapDocument`・`MapMesh` を使うので、新しい記号化に合わせるか、比べ終わったら捨てる。輪郭化は `Path::stroked`。Swift 版の `ctx.setMiterLimit(4)` は `StrokeStyle::miter_limit(4.0)` で渡す（上限を超える角は bevel、既定の上限は 10）。粗い細かさは `StrokeStyle::tolerance`・`Fill::tolerance` で渡す。面の演算と輪郭化の結果の点は 2^-20 の格子に乗る V が `Scene` に `origin` を、`MapMesh` に `origin()` を足した（頂点と `extent` は原点からの相対のまま）。記号化を置き換えるときは、本番の画面が絶対の mm を得る形（原点を返すか、頂点を絶対で持つか）を決め、試作だけが使う `MapMesh::origin()`・`Scene.origin` と `omstr-symbolize/tests/scene.rs` の原点のテストを残すか片づけるかもここで決める。Worker の中で三角形を `slice()` して転送している。実地図での写しの時間とメモリを測るとよい |
| W1-1 | 完了 | local_4b325da0-419c-4052-8813-cc5bf2fa66fc | 50ee6b9 | c066669 | 21a45f3 | OCADKit を `omstr-ocad` に書き写し、W0a の `OcdFile` と置き換えた。OCADKitTests の 31 メソッドを書き写し、Swift 版で読んだ結果と書き直したバイトの正解（`fixtures/ocad-read/`）と完全に一致する。確かめ役の指摘（記号の多くのフィールドが 0 でしか確かめられていない）で、全部のフィールドに 0 でない値を持つ `fixture-rich-symbols` を足した。書き出しは WebAssembly に入らない。配信のビルドは 324KB・13 ファイル。一つ前の配信は Cloudflare 未接続で結果なし。報告は `docs/reports/W1-1.md` |
| W1-2 | 完了 | local_1dcc3ce8-7cdc-4a82-adc3-0d86d26bded8 | b5ae9f2 | c066669 | e79540a | MapRender を `omstr-symbolize` に書き写し、記号化から WebGL の三角形（`MapScene::triangulate`）と SVG（`MapScene::svg`）の二つを作る形にした。基準 PNG との画素の差は WebGL 0.023〜0.024（閾値 0.03）、SVG 0.0003〜0.0038（閾値 0.01）。Swift 版の正解（優先 B の 1）は作っていない。確かめ役の指摘（壊れた入力のテストが W1-1 のファズの地図を通していない、ほか軽い 4 件）で直してもらった。配信のビルドは 508KB・13 ファイル（記号化が WebAssembly に入った）。一つ前の配信は Cloudflare 未接続で結果なし。報告は `docs/reports/W1-2.md`。始める前の備考: W1 を分けた後半。MapRender（記号化・破線・二重線・紫の差し込み・面の差し引き・画面外の省略・タイル）と MapRenderTests の 6 ファイル、基準 PNG との比べ、計測ページ。W1-1 が完了してから。W1-1 から: 記号化は `OcadFile::visible_objects()`（`objects` は隠した物も含む）と `symbols_by_number()`（同じ番号は先の記号。呼ぶたびに作るので一度作って持つ）を使う。単純な CMYK→RGB は `omstr-symbolize/src/color.rs` の `rgba` に移したが、α が不透明度で Swift 版の naiveRGB（α = 1）と違うので、合わせるかをここで決める。記号の全部のフィールドの読み方の基準は `fixtures/ocad-read/`（とくに `fixture-rich-symbols`・`fixture-line-text-and-rectangle`・`fixture-object-states`）。Rust の型と関数の名前は `docs/reports/W1-1.md` の「次の段へ」。境界の crate の `object_count` は見える物の数。 |
| WT | 未着手 | | | | | 「字の位置（基準点と幅）0.05mm 以内」は PNG では判定できない（200dpi の 0.4 画素）。Swift 版の字の基準点と幅を JSON に書き出す正解を `goldens/swift/MapRenderTests/` に足す。W0c の文字は書式なしの 2 つ・10pt だけなので、揃え・大きさ・複数行を持つ文字の地図も足す。`fixtures/ocad/` は W1 の基準と共有なので変えず、別のフォルダに置く。`lineText`（線に沿う文字）は Swift 版の書き出しの部品が書けない。Service Worker は成果物の全部のファイルを先に保存する。フォントを足すときは、先に保存する量が初回の読み込みにどう効くかを見る W1-2 から: 文字の操作は `map_scene.rs` の `DrawOp`（Swift 版の `.text`）と `symbolizer.rs` の文字の分岐に足す。`notes` の文字のキー 2 つ（影・四角の枠、線の文字）も一緒に足し、`synthetic_maps_leave_no_notes_and_text_adds_no_ops` を見直す。文字ありの基準 PNG は確かめのページ（`web/render-check.html`）に地図と PNG の組を足せば、`render-check.spec.ts` の三つの判定でそのまま比べられる（詳しくは `docs/reports/W1-2.md` の「次の段へ」） |
| WU | 未着手 | | | | | Service Worker は成果物の全部のファイルを先に保存する。PDF の読み込みの部品を足すときは、先に保存する量が初回の読み込みにどう効くかを見て、遅らせて取る仕組みが要るか決める。色の表の順は `OcadColor::table_position`（W1-1） W1-2 から: 記号で絞る形は `Symbolizer::scene_only_symbols(file, &HashSet<i64>)`、物で絞るなら `build_including`。色は `omstr_symbolize::color::naive_rgb`。`SymbolCategory` は移していない |
| W2a | 未着手 | | | | | CourseModelTests の書き出しのテストは `goldens/swift/CourseModelTests/` に置けば、スクリプトを直さずに流れる（`Bundle.module` の `Fixtures` も読める）。出力のフォルダは `courses/` などに分ける |
| W2a-1 | 実行中 | | | | | W2a を分けた前半。保存形式（版 0〜8 の読み込みと移行）・Event の型・zip 形式・Geodesy・Symbology と、その正解（`fixtures/project-format/`・`fixtures/geodesy/`）。decode に要る W2b のファイルの部分（Codable の型と normalize など）もここで写す |
| W2a-2 | 未着手 | | | | | W2a を分けた後半。Forking・Variations・Relay・Individual・ShapeRules と、分岐とリレーの性質テストの正解（`fixtures/forking/`）。W2a-1 が完了してから |
| W2b | 未着手 | | | | | `lineSubtracting` は `Path::line_subtracting`（閉じる辺も切り、始点をまたぐ片は 1 本）。点で接する形では成分と穴の数が CoreGraphics と違うことがあるので、面積と輪郭の位置も見る。比べる補助は `core/crates/omstr-path/tests/support/` にある |
| W2c | 未着手 | | | | | 合成の .ocd に 520（面）・201（線）・301（面）の物がある。307・515・518・529 は無いので、要るなら別のフォルダ（例 `fixtures/ocad-rules/`）に自分の合成の地図を足す。`fixtures/ocad/` は W1・WT の基準 PNG と共有なので変えない。依存の図に W1 からの矢印は無いが、`omstr-ocad` の新しい API（W1-1）を使うので、W1-1 が完了してから走らせる。`OcadFixture` の書き写しは `omstr-ocad/tests/support/fixture.rs` にあり、ほかの crate からは使えない（写すか feature で公開するかを決める） |
| W2d | 未着手 | | | | | V の結果: Playwright の持続するコンテキストでは Chromium も WebKit も OPFS（`createWritable` と Worker の `createSyncAccessHandle` を含む）が動いた。計画の「Safari で OPFS が使えないなら IndexedDB」に当たる事実は出ていない。Safari の私的ブラウズでは OPFS が使えないので、使えないときは理由を出して書き出しで逃がす。`persist()` は Playwright では常に false（インストールや関わりで決まり、窓は出ない）。iOS のホーム画面のアプリは Safari のタブとデータを共有しない。保存先の境界は試作の `PrototypeStore`（save・list・load）程度で足りた。試作のデータは OPFS の `v-prototype/` にあり、移行の仕組みは見分けて捨ててよい。材料の全文は `docs/reports/V.md` の「保存の方式の材料」。持ち主の実機での `persist()` の結果は `docs/owner-checks.md` の V の行に入る |
| W3a | 未着手 | | | | | V の試作のクリックとドラッグの区別（押してから 4 CSS px）と、画面の点から地図の座標への変換（devicePixelRatio を掛け、`MapMesh::origin()` を足す）は参考にしてよい W1-2 から: 原点は `MapMesh::origin()`（頂点・塊の範囲・`extent()` は原点からの相対の mm）。塊の省略は `MapRenderer.draw` の `visible` で効き、`skippedChunks` で数が分かる。試作の線の最小の幅（0.5 画素）はやめたので、縮小すると細い線が薄くなり、動かすとちらつく見込みがある（MSAA は 4 で頭打ち）。直すならここ。実地図 1 の読み込みは webkit で 1.2 秒（試作は 0.7 秒） |
| W3b | 未着手 | | | | | |
| W3c | 未着手 | | | | | |
| W3d | 未着手 | | | | | `MaskNotices.hasArea` は `Path::has_area`（面積が正か）ではなく、`Path::bounding_box` の幅と高さが `noticeSliver` を超えるかで書き写す（CourseEditor の `MaskNotices` を持つ段が使う） |
| WC | 未着手 | | | | | 窓を開いて撮るテストは許可を求めず約 2 秒で撮れた。残りの 8 枚は `GoldenCanvasUnmaskedTests` の `underlay` と `view` を全部回す形に広げる。白の変わった範囲は `Path::symmetric_difference` で求めても細い切れ端が出ない（変わらない輪郭が同じ点列で出る） W1-2 から: 差し込みの位置は `MapDocument::purple_split()`（Rust は `PurpleInsertion::estimate`）。`MapMesh::draw_inserting(split)` の 4 つの数を下と上の範囲にし、下・コース・上の順に `MapRenderer.draw` へ `clear: false` で重ねる（確かめのページの `renderWebglBands` が手本）。コースの層は `SceneLayer::new(OcadColor, …)` で作る必要があり少しぎこちない。`NorthLineDetector` のテスト 2 つは保留のまま WC に送った |
| W4a | 未着手 | | | | | 画面のテストは V の `web/tests/vertical-coordinates.spec.ts` の作り方（期待値を画面の側の変換と別に計算し、わざと誤りを入れて落ちることを確かめる）が使える。V の試作（`web/vertical.html`・`web/src/vertical/`）を消すときの一覧は `docs/reports/V.md` の「次の段へ」。そのとき `vertical.spec.ts` の WebKit 向けの skip の条件がブラウザで分かれていない点（Chromium でも skip しうる）も直す W1-2 から: 実地図 1 の読み込みは webkit で 1.2 秒・chromium で 1.6 秒（試作は 0.7 秒）、頂点は 96〜278 万。ヘッドレスの chromium は描画が遅く、拡大縮小 60 回に 4.5〜8.8 秒かかるので、テストの時間の見積もりに入れる |
| W4b | 未着手 | | | | | |
| W4c | 未着手 | | | | | |
| W4d | 未着手 | | | | | |
| W5a | 未着手 | | | | | W1-2 から: PDF の入口は `Symbolizer::scene` が返す `MapScene`。層ごとの `DrawOp::ink` の輪郭がそのまま PDF のパスになり、層を選んで書く手本は `MapScene::svg` |
| W5b | 未着手 | | | | | `omstr-path` の輪の向きは確かめていない。.ocd の書き出しで向きが要るなら、入れ子の深さから決めるか、向きのテストを足す。依存の図に W1 からの矢印は無いが、`omstr-ocad` の新しい API（W1-1）を使うので、W1-1 が完了してから走らせる。`OcadFixture` の書き写しは `omstr-ocad/tests/support/fixture.rs` にあり、ほかの crate からは使えない（写すか feature で公開するかを決める）。書き出しは線の文字と四角を書けず、`bytes()` が `OcadWriteError::UnsupportedSymbolKind` を返す。記号の隠しは `OcadFile::bytes_hiding_symbols`。Swift 版と同じバイトを書く基準は `fixtures/ocad-read/rewrite-*.ocd`。書き出しの範囲の計算の `f64::hypot` は WebAssembly で値が変わりうる（W1-1 の未検証） W1-2 から: 記号で絞る形は `Symbolizer::scene_only_symbols`・`build_including`（WU と同じ）。 |
| WX | 未着手 | | | | | 全領域を最新の Swift 版（ux4 を除く）に追いつかせる。W6 と WM を除く全部の段が完了してから走らせる。W6 は WX の後 |
| W6 | 未着手 | | | | | |
| WM | 未着手 | | | | | モバイル（iPad）。優先度を下げた段。W6 の後 |

## 全体の決まり

詳しくは `docs/reports/W0a.md` の「全体の決まり」。

- 全テストのスクリプト: `scripts/test.sh`。出力は `tmp/W0a/`（`OMSTR_TEST_OUT` で変えられる。変えるときは `OMSTR_TEST_OUT="$PWD/tmp/<段>"` のように絶対パスで渡す。相対だと Playwright が `web/` からの相対で解いて落ちる）。並列はコア数の半分。Playwright が立てるサーバーのポートは、開発サーバー 5273（実地図なし）・5274（ダミーの実地図あり）、`vite preview` 4273
- 開発サーバーの起動のコマンドとポート: `pnpm --dir web dev`、ポート 5173、入口は `http://localhost:5173/`。計測ページは開発サーバーだけで `/bench.html`（記録は `docs/bench.md`）
- 配信のビルドのコマンドと出力先: `scripts/build-deploy.sh`、出力先は `web/dist`。Cloudflare Pages の設定は、ルートのディレクトリが空、環境変数が `NODE_VERSION` = `24`。成果物の中の manifest は `manifest.webmanifest`、Service Worker は `sw.js`、第三者の告知は `third-party-notices.txt`
- 実地図を渡す環境変数: `OMSTR_MAPS_DIR`（`OMSTR_MAPS_DIR=/path/to/maps pnpm --dir web dev`）。開発サーバーだけが `/maps/<ファイル名>` で配り、ビルドには入らない。`web/public/maps/` は使わない
- Rust の crate: `core/crates/` の下の七つ（omstr-ocad・path・symbolize・model・edit・export・wasm）。`wasm-bindgen`・`js-sys` に依存するのは omstr-wasm だけ。外部の依存の版は `core/Cargo.toml` の `[workspace.dependencies]` で固定する
- 重い処理: `web/src/heavy/protocol.ts` の `HeavyTasks` に型を足し、`web/src/workers/heavyWorker.ts` に中身を足し、画面から `runInWorker` で呼ぶ。処理のたびに Worker を起こして捨てる
- 第三者の告知: 配信の成果物に入る npm のパッケージは `dependencies` に置き、`THIRD_PARTY_NOTICES.md` に書く（全テストのスクリプトが `node scripts/third-party-list.mjs --check` で照合する）
- Swift 版の正解: `scripts/swift-goldens.sh --commit <X> [--revert <SHA>]... --out "$PWD/fixtures"` で作り、`--compare <絶対パス>` で比べる。書き出しのテストは `goldens/swift/<ターゲット>/Golden*.swift` に足す。作った元は `fixtures/goldens-source.json`。次にこのスクリプトを直す段は、W0c の確かめで出た小さな穴も埋める: `--skip` したターゲットの記録を前の `goldens-source.json` から引き継ぐ、`--skip` の名前が `goldens/swift/` に無ければ 1 で終える、`.DS_Store` などの隠しファイルを比べない
- ページを足す段: 配信先（Cloudflare Pages）は `/x.html` を `/x` へ転送する。V で Service Worker を直し、拡張子なしのパスと `/` で終わるパスを `.html`・`index.html` の鍵に引き当てるので、ページを足しても Service Worker を直す必要は無い。足したページは、転送ありのテストのサーバー（`startSwitchableServer(dir, { pagesRedirects: true })`、例は `web/tests/pwa-redirects.spec.ts`）で、開き直しとオフラインを確かめる
- 配信先の URL: （持ち主が Cloudflare につないだときに書く。`docs/owner-checks.md` の「配信のしかた」）

## 知られた失敗

要対応の段が残した、落ちているテスト。後の段は、これ以外に落ちるテストが無いことで判定する。

| テスト | 落とした段 | 直す段 |
|---|---|---|
