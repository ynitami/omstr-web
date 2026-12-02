# V 縦通し試作の報告

## 引き継ぎ

終わった。完了条件 1〜9 はすべて満たした。Safari と Chrome の実機での確認は「持ち主の確認」に、文書で確かめられなかったことは「未検証の一覧」に回した。

## 完了条件ごとの結果と根拠

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1 保存の下調べ | 満たした | 下の「下調べの結果」。新しい空の出力先 `tmp/V-fresh-probe` で流しても 4 つの JSON ができた |
| 2 縦通し | 満たした。WebKit でも skip せずに通った | 持続するコンテキストで OPFS と `createWritable` が動いたため |
| 3 座標の確かめ | 満たした（Chromium と WebKit） | 既知の点 2 つが 0.5 mm 以内。devicePixelRatio は WebKit 2、Chromium 1 |
| 3b 転送と Service Worker | 満たした（Chromium と WebKit） | 直す前の版は 588119f（`test.fail()` 付き）。下の「直す前の落ち方」 |
| 4 配信のビルドから始める | 満たした | 縦通しのテストは `urls.preview`（`vite preview`、4273）の入口を開き、リンクで試作へ移る |
| 5 コミット済みの中身からのビルド | 満たした | 終了コード 0、`find` は何も出さない、`vertical.html` がある。成果物は 296KB・13 ファイル |
| 6 全テスト | 満たした | `exit 0`、「すべて通った」。WebKit 14 通過・3 skip（ブラウザに依らない検査を一度だけ流す既存の 3 つ）、Chromium 17 通過 |
| 7 写し | 満たした | `tmp/V/screens/` に 2 ブラウザ × 3 枚 |
| 8 報告 | このファイル | |
| 9 未コミットの変更なし | 満たした | `git status --short` が空 |

条件 5 と 6 のコマンドは次の通り。

```bash
mkdir -p tmp/V/deploy && git archive HEAD | tar -x -C tmp/V/deploy && (cd tmp/V/deploy && scripts/build-deploy.sh)
find tmp/V/deploy/web/dist -iname '*.ocd' -print
OMSTR_TEST_OUT="$PWD/tmp/V" scripts/test.sh
```

全テストのログは `tmp/V/test-run.log`、配信のビルドのログは `tmp/V/deploy.log`。

### テストのファイル

| ファイル | 中身 |
|---|---|
| `web/tests/storage-probe.spec.ts` | 保存の下調べ（届けるものの 1） |
| `web/tests/vertical.spec.ts` | 縦通し（届けるものの 3） |
| `web/tests/vertical-coordinates.spec.ts` | 座標の確かめと、OPFS が使えないときの表示（届けるものの 4） |
| `web/tests/pwa-redirects.spec.ts` | 配信先の転送と Service Worker（届けるものの 5、優先 C の自動更新も含む） |
| `core/crates/omstr-symbolize/tests/scene.rs` | 合成の地図の絶対の範囲が (5, 3)〜(98, 97) mm で、原点が (51.5, 50) になること |

補助は `web/tests/support/storageProbe.ts`（下調べと、縦通しのテストの中で使う OPFS の確かめ）。

### 下調べの結果

Playwright 1.64.1。値は `ok` のときの `value`、そうでなければ `error`。読み戻しの一致は 64 バイトで確かめた。

| 項目 | Chromium 156 既定 | Chromium 156 持続 | WebKit 27.2 既定 | WebKit 27.2 持続 |
|---|---|---|---|---|
| `getDirectory` | 動いた | 動いた | `UnknownError` | 動いた |
| `createWritable`（読み戻し一致まで） | 動いた | 動いた | 調べられない（`getDirectory` が失敗） | 動いた |
| Worker の `createSyncAccessHandle`（読み戻し一致まで） | 動いた | 動いた | `UnknownError` | 動いた |
| IndexedDB（読み戻し一致まで） | 動いた | 動いた | 動いた | 動いた |
| `persist()` | false | false | false | false |
| `persisted()` | false | false | false | false |
| `estimate()` の quota | 10.0 GiB | 10.0 GiB | 1000 MiB | 19.2 GiB |

WebKit の既定のコンテキストの `UnknownError` は、Playwright の私的なコンテキストで起きる現象で、Safari で OPFS が使えないことを示すものではない。同じ WebKit で、持続するコンテキストでは全部動いた。

JSON は `tmp/V/storage-probe-<chromium|webkit>-<default|persistent>.json`。

### 縦通しのテストで確かめたこと

コンテキストは `launchPersistentContext` で、userDataDir は走らせるたびに `tmp/V/profiles/vertical-<ブラウザ>-XXXXXX` を新しく作る。

1. 入口のページで OPFS と `createWritable` が動くかを調べる（動かなければ理由と下調べの JSON のパスを書いて skip。今回は両方とも動いた）
2. 入口のリンクで試作のページへ移り、見出しに「試作」が出る
3. 合成の .ocd（文字あり）を渡し、地図の名前・物の数 12・描いた層の数が 0 より大きいことを確かめる
4. 3 か所をクリックし、コントロール 3・レッグ 2 が出る
5. 「端末に保存」で、`persist()` の結果が画面に出て、OPFS の `v-prototype/` の下に `course.json` と `map.ocd`（元のファイルと同じ大きさ）がある
6. 「ファイルに書き出す」のダウンロードの名前が `.v-prototype.json` で終わり、中身が画面のコースと同じ
7. 読み込み直して一覧から開き直すと、地図の名前・物の数・コントロールの数と順と座標が同じ
8. 優先 B: コンテキストを閉じ、同じ userDataDir で開き直して、一覧から同じ内容が開ける

### 座標の確かめ

点記号の物 (52, 82) mm と (20, 52) mm の画面の位置を、テストの中で範囲と canvas の大きさから計算してクリックした。期待値は `Camera.screenToMap` を使わずに作った。試作が `data-extent` に出す範囲は、Rust のテストで固定した独立の値 (5, 3)〜(98, 97) mm と小数 4 桁まで一致することを先に判定した。

この範囲は `extent_of_objects` の規則（点記号は最初の座標だけ、それ以外は曲線の制御点も含む全部の座標）に従う。x の最大の 98 は水域の曲線の制御点、y の最大の 97 は文字「合成の池」の基準点から来る。文字の物も範囲に入ることを、この段の Rust のテストで確かめて固定した。

テストが誤りを見逃さないことも、わざと誤りを入れて確かめた。

| 入れた誤り | 結果 |
|---|---|
| 原点を足さない | Chromium で (0.5, 32.0) mm になり、71.8 mm ずれて落ちた |
| devicePixelRatio を掛けない | WebKit（dpr 2）で (22.1, 90.8) mm になり、31.2 mm ずれて落ちた |

### 直す前の落ち方

588119f の上で流した結果を `tmp/V/pre-fix-failures.txt` に残した。一度開いて Service Worker が制御したあとに開き直すと、次のように落ちた。

| 開いた URL | Chromium | WebKit |
|---|---|---|
| `/` | `net::ERR_FAILED` | `Response served by service worker has redirections` |
| `/index.html` | `net::ERR_FAILED` | 同上 |
| `/vertical.html` | `net::ERR_FAILED` | 同上 |
| `/vertical` | `chrome-error://chromewebdata/` へ移る | 開けた（ネットワークがあるとき） |

588119f の `pwa-redirects.spec.ts` は、入口から試作へリンクで移るところで両方のブラウザが落ち、`test.fail()` によってスイートは通る。直したのは 12e80b3 で、そこで `test.fail()` を外した。

## 保存の方式の材料

W2d が、端末内の保存を OPFS にするか IndexedDB にするかを決めるための材料。Playwright で試したことと、文書で調べたことを分ける。

### Chrome

| 論点 | Playwright で試したこと（Chromium 156） | 文書に書いてあること |
|---|---|---|
| OPFS | `getDirectory`・`createWritable`・Worker の `createSyncAccessHandle` が、既定と持続の両方のコンテキストで動いた | 3 つとも HTTPS などの安全なコンテキストだけで使える。`createSyncAccessHandle` は専用の Worker の中だけ（MDN、下の 6〜8）。`createWritable` は「Baseline 2025」（7） |
| `persist()` | 両方のコンテキストで false。許可の窓は出なかった | 窓は出さない。サイトが重要と判断されれば自動で許可し、そうでなければ黙って断る。判断の材料は、サイトとの関わりの強さ、インストールかブックマークの有無、通知の許可。断られても後で呼び直せて、同じ基準で決め直す（2）。ユーザーの操作に結びつけて、保存が要るときに呼ぶのを勧めている（2） |
| 容量 | quota は約 10 GiB（この機械で） | ブラウザ全体でディスクの 80% まで、一つのオリジンは 60% まで（1・3）。シークレットモードでは約 5% に減る（1） |
| 消える条件 | 未検証 | 既定（ベストエフォート）のデータは、ディスクが足りなくなると、最も長く使っていないオリジンから消す。`persist()` が許可されたオリジンは対象から外れる（1・3）。守られるのは Cache API・Cookie・localStorage・File System・IndexedDB・Service Worker（2） |
| インストールしたアプリとタブの共有 | 未検証 | 調べた文書には書いてない。データはオリジンごとに持つ（3） |

### Safari（WebKit）

| 論点 | Playwright で試したこと（WebKit 27.2） | 文書に書いてあること |
|---|---|---|
| OPFS | 持続するコンテキストでは 3 つとも動いた。既定のコンテキストでは `getDirectory` と `createSyncAccessHandle` が `UnknownError`（私的なコンテキストの現象として扱う） | macOS 12.2・iOS 15.2 から OPFS が使える。2022 年の記事の時点では、書く手段は `createSyncAccessHandle` だけだった。私的ブラウズでは OPFS が使えない（9）。`createWritable` が入った Safari の版は、取得したページから読み取れなかった |
| `persist()` | 両方のコンテキストで false | ホーム画面の Web アプリとして開いているかなどの規則で許可を決める（4）。Safari と Chromium 系は、ユーザーとサイトの関わりの履歴から自動で許可か拒否を決め、窓を出さない（3） |
| 容量 | quota は持続で約 19.2 GiB、既定で 1000 MiB（この機械で） | macOS 14・iOS 17 からのブラウザのアプリでは、一つのオリジンが約 60%、全体が 80%。埋め込みの WebView などは 15%・20%（3・4）。Safari 17.0 からは容量を増やす確認の窓を出さない（4。古い web.dev の記事（1）には確認を出すとあるが、新しい WebKit の記事を正とした） |
| 7 日の決まり | 未検証 | Safari を使っている日のうち 7 日、サイトに操作が無いと、スクリプトが書ける保存（IndexedDB・localStorage・sessionStorage・Service Worker の登録とキャッシュなど）を消す（5）。サーバーが設定した Cookie は対象外（3） |
| ホーム画面や Dock に入れたアプリ | 未検証 | iOS のホーム画面に入れたアプリは 7 日の決まりの対象外で、自分の使った日数を数える（5、1 も同じ）。ホーム画面と macOS の Dock に入れた Web アプリは、ブラウザのアプリと同じ容量の規則を使う（4）。Dock のアプリが 7 日の決まりの対象外かは、取得した文書に書いてない |
| タブとインストールしたアプリの共有 | 未検証 | iOS のホーム画面のアプリは新しい保存場所を持ち、Safari と何も共有しない（1）。macOS の Dock のアプリが Safari と共有するかは、取得した文書に書いてない |

### W2d への示唆

- Playwright の持続するコンテキストでは、Chromium も WebKit も OPFS（`createWritable` を含む）が動いた。計画の W2d の前提「Safari で OPFS が使えないと分かったら IndexedDB に替える」を動かす事実は、この段では出ていない
- Safari の私的ブラウズでは OPFS が使えない（9）。試作と同じく、使えないときに理由を出して、書き出しで逃がせる作りが要る
- `persist()` は、Chrome も Safari もインストールや関わりの強さで決まり、窓を出さない。インストールしていないタブでは false のことが多いと見込み、書き出しを促す仕組み（計画の W2d の届けるもの）を持つ
- iOS のホーム画面のアプリは Safari のタブとデータを共有しない（1）。タブで作ったプロジェクトをインストールしたアプリで開くには、書き出しと取り込みが要る（WM の範囲）

### 出典

1. https://web.dev/articles/storage-for-the-web
2. https://web.dev/articles/persistent-storage
3. https://developer.mozilla.org/en-US/docs/Web/API/Storage_API/Storage_quotas_and_eviction_criteria
4. https://webkit.org/blog/14403/updates-to-storage-policy/
5. https://webkit.org/blog/10218/full-third-party-cookie-blocking-and-more/
6. https://developer.mozilla.org/en-US/docs/Web/API/File_System_API/Origin_private_file_system
7. https://developer.mozilla.org/en-US/docs/Web/API/FileSystemFileHandle/createWritable
8. https://developer.mozilla.org/en-US/docs/Web/API/FileSystemFileHandle/createSyncAccessHandle
9. https://webkit.org/blog/12257/the-file-system-access-api-with-origin-private-file-system/

## 推奨案で決めたことと、採らなかった案

| 決めたこと | 採らなかった案と理由 |
|---|---|
| OPFS の `v-prototype/` の下に、地図の名前ごとのフォルダ（`encodeURIComponent` した名前）を作り、`map.ocd` と `course.json` を置く。同じ地図を保存し直すと上書きする | 保存のたびに新しい項目を作る案。一覧が増えるだけで、確かめたいこと（保存して開き直す）は変わらない |
| 書き出す JSON は `{format: "omstr-v-prototype", mapName, mapByteLength, controls: [{order, x, y}]}` | 地図のバイト列も入れる案。ゴールプロンプトが要らないとしている |
| コントロールとレッグは WebGL の上に重ねた 2D の canvas に描く | WebGL で描く案。捨てる試作には重い。コースの描画は WC が作る |
| 「最後のコントロールを消す」ボタンだけ置いた | 取り消しや選択を作る案。Swift 版の操作は W3a・W4a が作る。持ち主が実地図で試すときに、置き間違いを戻せる最小の手段として置いた |
| クリックとドラッグは、押してから 4 CSS px 動いたかで分ける | 押している時間で分ける案。マウスでは距離の方が取り違えにくい |
| 試作のページも Service Worker を登録する（入口の登録の関数を呼ぶ） | 入口だけが登録する案。持ち主が試作のページを直接開いたときにオフラインで開けない |
| 縦通しのテストの WebKit の skip は、同じコンテキストで OPFS を書いて読み戻して決める（`probeOpfs`） | 下調べの JSON を読む案。並列で走り、前の回のファイルも残る |
| Worker の処理は `{ output, transfer }` を返す形にした。`coreVersion` は `{ output }` を返す | 処理の表とは別に転送の一覧を返す関数を持つ案。処理と転送する物が離れる |
| 地図の三角形だけを転送する。層の範囲と色は写して渡す | 全部の配列を転送する案。小さいので差が無く、ゴールプロンプトの「三角形だけ」に合わせた |
| テストのサーバーの転送は `pagesRedirects` の切り替えで足した。`/x.html` が実在するときだけ 308 で `/x` へ送り、拡張子なしの `/x` には `x.html` を返す | 常に転送する案。既存の自動更新のテストの振る舞いが変わる |
| Service Worker は、先に保存するときに自分で取得し、転送を経た応答だけを本体・状態・ヘッダーから作り直して保存する。応答するときは、`/` で終わるパスを `index.html` に、拡張子なしのパスを `.html` の鍵に引き当てる | 拡張子なしの URL も先に保存する一覧に足す案。一覧は成果物のファイルの一覧と同じという既存のテストと食い違い、`vite preview` は `/vertical` を配らない。画面の移動ではキャッシュを使わない案。オフラインで開けなくなる |
| 入口のリンクは `/vertical.html` | `/vertical` にする案。`vite preview` と開発サーバーが拡張子なしを配らない。配信先では転送され、直した Service Worker はどちらも鍵に引き当てる |
| 新しい依存は足していない | |

## 持ち主の確認

開く場所はどれも「段のプレビュー」（URL は司令塔が書く）。PC の Chrome と Safari の両方で行う。Safari は私的ブラウズでない窓で行う。地図は手元の実地図を使う。

### 1. 実地図を開く

1. 段のプレビューの入口のページを開く
2. 「縦通しの試作を開く」のリンクを押す
3. 「ファイルを選択」で実地図の .ocd を選ぶ
4. 見るもの: 地図が描かれる。左に地図の名前と物の数が出る。ドラッグで動き、ホイールで拡大縮小できる。クリックでコントロールが置かれ、番号とレッグが出る。左の一覧に座標（mm）が出る

### 2. ファイルに書き出す

1. コントロールを 3 つほど置く
2. 「ファイルに書き出す」を押す
3. 見るもの: `<地図の名前>.v-prototype.json` がダウンロードされる。中身にコントロールの座標が順に入っている

### 3. 端末に保存して、ブラウザを閉じて開き直す

1. 「端末に保存」を押す
2. 見るもの: 「persist()」の欄に「許可された（true）」か「許可されなかった（false）」が出る。この結果をブラウザごとに控えて司令塔に伝えてほしい（W2d の材料になる）。「端末に保存した物」に地図が出る
3. ブラウザを終了して（Safari は ⌘Q）、もう一度起動する
4. 段のプレビューの入口のページを開き、リンクで試作のページへ移る
5. 見るもの: 「端末に保存した物」に地図が残っている。押すと、同じ地図と同じコントロールが出る
6. 続けて、ネットワークを切ってから入口のページを開き直し、試作のページへ移る。入口と試作のページが開き、保存した物を開ける

「端末内の保存（OPFS）は使えません」と出たときは、その理由の文を控えて伝えてほしい。

### 前の版を開いたことがあるとき

W0a〜W0c の版を段のプレビューか本番で一度開いたブラウザでは、直す前の Service Worker が残っていて、開き直すと失敗することがある。開けないときは、そのサイトのデータを消してから（Chrome は「サイトの設定」の「データを削除」、Safari は「設定」の「プライバシー」の「Web サイトデータを管理」）、もう一度開く。

## 計画への追記

- V の表の「最初の手順」の結果: Playwright の WebKit 27.2 では、持続するコンテキストで OPFS（`createWritable` を含む）が動いた。機械の判定は Chromium と WebKit の両方で行い、WebKit での保存を持ち主の確認点に移す必要は無かった。既定のコンテキストで `getDirectory` が `UnknownError` になるのは Playwright の私的なコンテキストの現象として扱う
- 共通の決まりに足す候補: 配信先（Cloudflare Pages）は `.html` を拡張子なしの URL へ転送する。ページを足す段は、`web/tests/pwa-redirects.spec.ts` と同じく、転送ありのテストのサーバー（`startSwitchableServer(dir, { pagesRedirects: true })`）で、開き直しとオフラインを確かめる

## 次の段へ

- W0a の持ち主の確認（インストールとオフラインでの起動、自動更新）は、V の Service Worker の直し（12e80b3）より前の版では、配信先の転送のせいで 2 回目から落ちる。V 以降の版で確かめる
- Service Worker は、先に保存する応答が転送を経ていたら作り直す。拡張子なしのパスと `/` で終わるパスは `.html`・`index.html` の鍵に引き当てる。ページを足しても Service Worker を直す必要は無い
- W2d: 保存先を差し替えられる境界は、試作の `PrototypeStore`（`save`・`list`・`load`）程度の形で足りた。`persist()` は保存のボタンを押したとき（ユーザーの操作の中）に呼んだ。Playwright では常に false
- W2d: 試作のデータは OPFS の `v-prototype/` の下にある。本番の配信にも試作のページが載るので、端末内のデータを新しい版へ移す仕組みは `v-prototype/` を見分けて捨ててよい
- W3a・W4a: 試作のクリックとドラッグの区別（4 CSS px）と、画面の点から地図の座標への変換（devicePixelRatio を掛け、`MapMesh::origin()` を足す）は、作り直すときの参考にしてよい。座標のテスト（`vertical-coordinates.spec.ts`）の作り方（期待値を画面の側の変換と別に計算する）は本番の画面のテストにも使える
- W1: `Scene` に `origin` を足し、`MapMesh::origin()` を足した。頂点と `extent` は原点からの相対のまま。W1 が記号化を置き換えるときは、本番の画面が絶対の mm を得られる形（原点を返すか、頂点を絶対で持つか）を決める
- Worker から三角形を受け取る形: `MapMesh::vertices_view()` は WebAssembly のメモリを指すので、Worker の中で `slice()` してから転送した。処理は `{ output, transfer }` を返す。入力の地図のバイト列は転送せずに写した（本体が保存に使うため）。合成の地図では差は測れないので、実地図での写しの時間とメモリは W1 で測るとよい
- 試作のページを消すときに一緒に消すもの: `web/vertical.html`、`web/src/vertical/`、`web/vite.config.ts` の入力の `vertical`、`web/tsconfig.json` の include の `src/vertical`、入口のページのリンク（`vertical-link`）、`web/tests/vertical.spec.ts`・`vertical-coordinates.spec.ts`、`web/tests/pwa-redirects.spec.ts` のうち試作のページを開く部分（転送の確かめ自体は残す）、`HeavyTasks` の `openMap` と `heavyWorker.ts` の中身、端末内の OPFS の `v-prototype/`
- 下調べのテスト（`storage-probe.spec.ts`）は、W2d が保存の方式を決めたあとも、ブラウザの版を上げたときの確かめとして残してよい

## 未検証の一覧

| 項目 | 埋めるのに要るもの |
|---|---|
| 実機の Chrome と Safari での OPFS・`persist()`・閉じて開き直したあとの保存 | 持ち主の確認の 3 |
| `persist()` が true になる条件（インストールした PWA、通知の許可など）を Playwright で作ること | Playwright ではインストールも関わりの強さも作れない。持ち主がインストールした PWA で試す |
| Safari で `createWritable` が使えるようになった版 | MDN の互換表は取得したページの文に含まれず、読み取れなかった。持ち主の Safari で試作の保存が動けば足りる |
| macOS の Dock に入れた Web アプリが 7 日の決まりの対象外か、Safari のタブとデータを共有するか | 文書に無い。持ち主が Dock に入れて保存の一覧が見えるかを試す |
| Chrome のインストールした PWA とタブがデータを共有するか | 文書に無い。持ち主がインストールした窓とタブの両方で一覧を見る |
| ブラウザが容量で消す条件と 7 日の決まりを機械で確かめること | 日数と容量の不足を Playwright で作れない |
| Cloudflare Pages の実際の転送の状態番号（308 か 301 か） | テストのサーバーは 308 にした。どちらでも応答は「転送された」印を持つので直し方は変わらない。段のプレビューで `curl -I <プレビュー>/vertical.html` を見れば確かめられる |
| 前の版の Service Worker が残ったブラウザが、新しい版へ自分で切り替わるか | 前の版は 2 回目に開くとページの取得そのものが失敗するので、ページから更新を呼べない。ブラウザが画面の移動のときに Service Worker の更新を自分で確かめるかは試していない。持ち主の確認の「前の版を開いたことがあるとき」に手順を書いた |

## テストの割り当て

割り当てたテストファイルが無いので `docs/test-port/V.md` は作らない。

## コミットの件名と変更ファイルの一覧

### 3392284 Probe OPFS, IndexedDB and persist() in both Playwright browsers

- `web/tests/storage-probe.spec.ts`（新規）
- `web/tests/support/storageProbe.ts`（新規）

### 2801388 Add the vertical prototype page: open, place, save to OPFS, reopen, export

- `core/crates/omstr-symbolize/src/scene.rs`
- `core/crates/omstr-symbolize/tests/scene.rs`
- `core/crates/omstr-wasm/src/lib.rs`
- `web/index.html`
- `web/src/heavy/protocol.ts`
- `web/src/vertical/course.ts`（新規）
- `web/src/vertical/main.ts`（新規）
- `web/src/vertical/mapView.ts`（新規）
- `web/src/vertical/prototypeStore.ts`（新規）
- `web/src/workers/heavyWorker.ts`
- `web/tests/vertical-coordinates.spec.ts`（新規）
- `web/tests/vertical.spec.ts`（新規）
- `web/tsconfig.json`
- `web/vertical.html`（新規）
- `web/vite.config.ts`

### 588119f Reproduce the Service Worker failure behind Pages' .html redirects

- `web/tests/pwa-redirects.spec.ts`（新規、`test.fail()` 付き）
- `web/tests/support/switchableServer.ts`

### 12e80b3 Store redirect-free precache copies and map extensionless paths to .html

- `web/src/sw/precache.ts`
- `web/src/sw/serviceWorker.ts`
- `web/tests/pwa-redirects.spec.ts`

### （このコミット）Report V

- `docs/reports/V.md`（新規）
