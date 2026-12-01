# W0a 土台の報告

## 引き継ぎ

終わった。完了条件 1〜13 はすべて満たした。Cloudflare の実際のビルド環境での通しと、実機での確認は「持ち主の確認」と「未検証」に回した。

## 全体の決まり

### 全テストのスクリプト

```bash
scripts/test.sh
```

次を順に流し、どれかが落ちたら 0 以外で終わる。出力は `tmp/W0a/`（`OMSTR_TEST_OUT` で変えられる）に出る。並列の数はコア数の半分（Mac は `sysctl -n hw.ncpu`、Linux は `nproc`）。

1. `cargo test --workspace --locked`
2. `cargo build --workspace --locked --target wasm32-unknown-unknown`
3. 境界の crate の WebAssembly のビルド（`scripts/build-wasm.sh`）
4. `pnpm install --frozen-lockfile` と型検査（`tsc --noEmit` を画面・Worker・Node の三つの設定で）
5. 第三者の告知の照合（`node scripts/third-party-list.mjs --check`）
6. ダミーの `.ocd` を `OMSTR_MAPS_DIR` に渡した `web/dist` のビルド
7. 自動更新のテスト用に、ビルドの印を変えた 2 回のビルド（`tmp/W0a/update-a/`・`tmp/W0a/update-b/`）
8. Playwright の WebKit、続けて Chromium

Playwright が立てるサーバーは固定のポートで、`reuseExistingServer` を使わない。

| サーバー | ポート |
|---|---|
| 開発サーバー（実地図の環境変数なし） | 5273 |
| 開発サーバー（ダミーの実地図あり） | 5274 |
| `vite preview`（`web/dist`） | 4273 |

Vite 8 は同じプロジェクトの開発サーバーを二つ立てると止めるので、テストの開発サーバーは `--bypass-lock` を付けて立てる。WebKit は Playwright 1.64.1 の物がこの macOS で動いたので、スクリプトから外していない。

### 開発サーバー

```bash
pnpm --dir web dev
```

ポートは 5173。入口のページは `http://localhost:5173/`。WebAssembly をビルドしてから Vite を起動する。試作の計測ページは開発サーバーだけで `http://localhost:5173/bench.html` に残した（使い方は `docs/bench.md`）。

### 配信の成果物

`web/dist` からの相対で、manifest は `manifest.webmanifest`、Service Worker は `sw.js`。告知は `third-party-notices.txt`。

### 配信のビルド

```bash
scripts/build-deploy.sh
```

出力先は `web/dist`。`git archive HEAD` で取り出した中身だけから、Rust の取得・WebAssembly のビルド・npm の依存の取得を含めて通る。Rust が無ければ rustup で `rust-toolchain.toml` の 1.100.0 と `wasm32-unknown-unknown` を入れる。`wasm-bindgen` CLI 0.2.130 は、配布元のビルド済みの物を OS と `uname -m` で選び、固定した SHA-256 で照合して取る。手元に同じ版があれば入れ直さない。pnpm は `npx pnpm@10.33.0`（`web/package.json` の `packageManager`）で呼ぶ。

Cloudflare Pages の画面に打ち込む値は次のとおり。

| 項目 | 値 |
|---|---|
| ビルドのコマンド | `scripts/build-deploy.sh` |
| ビルドの出力先のディレクトリ | `web/dist` |
| ルートのディレクトリ | 空（リポジトリの根） |
| 環境変数 | `NODE_VERSION` = `24` |

ビルドの印は `CF_PAGES_COMMIT_SHA` の先頭 7 文字、無ければ `git rev-parse --short=7 HEAD`、git が無ければ「開発版」。Cloudflare Pages は `CF_PAGES_COMMIT_SHA` を自分で渡すので、追加の環境変数は要らない。

### 実地図

実地図のフォルダを `OMSTR_MAPS_DIR` で渡すと、開発サーバーだけが `/maps/<ファイル名>` で配る。`vite build` と `vite preview` は配らず、成果物にも入らない。`web/public/maps/` は使わない。

```bash
OMSTR_MAPS_DIR=/path/to/maps pnpm --dir web dev
```

`scripts/link-maps.sh` は、地図へのリンクを `tmp/maps/` に作り、上のコマンドを表示する形に直した（この段では流していない）。

### crate

| crate | 役割 | 今の中身 |
|---|---|---|
| `omstr-ocad` | OCAD の読み込み | Purple Pen から移植した `ocd.rs` |
| `omstr-path` | パスと幾何 | 空 |
| `omstr-symbolize` | 地図の記号化 | 試作の三角形への直接の変換（`geometry.rs`・`scene.rs`）。W1 が置き換える仮のもの |
| `omstr-model` | モデル | 空 |
| `omstr-edit` | 編集 | 空 |
| `omstr-export` | 出力 | 空 |
| `omstr-wasm` | WebAssembly の境界 | `core_version()` と試作の `MapDocument`・`MapMesh`。`wasm-bindgen`・`js-sys` に依存するのはこの crate だけ |

ワークスペースの根は `core/`、crate は `core/crates/` の下。版・edition・ライセンス・外部の依存の版はワークスペースの `[workspace.dependencies]` で固定した。

### Worker の仕組みの使い方

重い処理は 1 回ごとに Worker を起こし、結果を受け取ったら `terminate()` で捨てる。後の段が処理を足すときは三か所を触る。

1. `web/src/heavy/protocol.ts` の `HeavyTasks` に、処理の名前と入力・出力の型を足す
2. `web/src/workers/heavyWorker.ts` の処理の表に、同じ名前で中身を足す（Worker の中では WebAssembly の `init()` が済んでいる）
3. 画面の側から `runInWorker("<名前>", 入力)` を呼ぶ。返り値は出力の型の Promise で、失敗は `HeavyTaskError` で返る

生きている Worker の数は `liveWorkerCount()` で数えられる。

## 完了条件ごとの結果と根拠

| # | 結果 | 根拠 |
|---|---|---|
| 1 | 満たした | `scripts/test.sh` が 0 で終わった。cargo test 12 件、型検査、告知の照合、WebKit 7 件通過と 3 件の飛ばし（下記）、Chromium 10 件通過が出力に出る。流したあと `git status --short` は空 |
| 2 | 満たした | `cargo metadata` の `omstr-` の名前は七つ（edit・export・model・ocad・path・symbolize・wasm）。`cargo tree ... -i wasm-bindgen` の確かめのコマンドは `omstr-wasm` の 1 行だけを出す |
| 3 | 満たした | `web/tests/worker.spec.ts` の「重い処理を Worker で行い、結果を受け取ったら Worker を捨てる」が WebKit と Chromium で通る。結果の文字列と、処理のあとの `liveWorkerCount()` が 0 であること、Playwright が Worker の終了を受け取ることを見る |
| 4 | 満たした | `web/tests/pwa.spec.ts` の describe「インストールとオフライン」の 4 件が Chromium で通る。WebKit でも、manifest の項目の 1 件（ファイルを読むだけなので Chromium だけで流す）を除く 3 件が通る。manifest に `name`・`start_url`・`display`・192px と 512px のアイコンがある。`git ls-files web/public` にアイコンの PNG 二つと favicon が出る |
| 5 | 満たした | `web/tests/maps.spec.ts` の describe「実地図はビルドに入らない」の 2 件が全テストのスクリプトに入っていて通る。`git ls-files \| grep -ci '\.ocd$'` は 0 |
| 6 | 満たした | `cargo test --manifest-path core/Cargo.toml -p omstr-ocad` で 6 件通る。移した `ocd.rs` の冒頭に `Ported from Purple Pen`、取得元のコミット `bcd20c43c15a1f7746c68fa1ea9c881228ea5aee`、BSD 3 条項の全文が残っている |
| 7 | 満たした | `web/tests/entry.spec.ts` の「入口のページが中核の版とビルドの印を出す（開発サーバー）」と「…（preview）」が WebKit と Chromium で通る |
| 8 | 満たした | `node scripts/third-party-list.mjs --check` が通る。Rust は 14 crate、npm の本番の依存は 0 件（下記） |
| 9 | 満たした | Mac で完了条件 9 のコマンドが 0 で終わり（約 25 秒）、`tmp/deploy/web/dist/index.html` ができ、`.ocd` は無い。git が無いので印は「開発版」になった。Linux は下の表 |
| 10 | 満たした | `entry.spec.ts` の開発サーバーと preview の 2 件が、PC の画面（1280×800）で `tmp/W0a/screens/` に写しを撮る（`chromium-dev.png`・`chromium-preview.png`・`webkit-dev.png`・`webkit-preview.png`） |
| 11 | 満たした | `docs/test-port/` は無い |
| 12 | 満たした | この報告 |
| 13 | 満たした | 最後のコミットのあと `git status --short` は空 |

### テストの名前

`cargo test` に渡せる名前:

| crate | ファイル | テスト |
|---|---|---|
| `omstr-ocad` | `core/crates/omstr-ocad/tests/parse.rs` | `empty_version_12_file_has_no_symbols_objects_or_colors`、`missing_ocad_mark_is_rejected`、`versions_before_12_are_rejected`、`truncated_header_is_rejected_instead_of_panicking`、`block_pointer_past_the_end_is_rejected`、`block_chain_that_loops_is_rejected` |
| `omstr-symbolize` | `core/crates/omstr-symbolize/tests/scene.rs` | `file_without_objects_yields_no_vertices_or_layers` |
| `omstr-symbolize` | `core/crates/omstr-symbolize/src/geometry.rs`（試作から移った単体テスト） | `geometry::tests::polyline_location_interpolates_along_length`、`geometry::tests::stroke_of_one_segment_is_two_triangles`、`geometry::tests::scanline_inside_a_square_spans_its_width`、`geometry::tests::square_with_hole_fills_the_ring_only` |
| `omstr-wasm` | `core/crates/omstr-wasm/tests/version.rs` | `core_version_is_the_workspace_version` |

`playwright test --grep` に渡せる名前:

| ファイル | テスト | 流すブラウザ |
|---|---|---|
| `web/tests/entry.spec.ts` | 入口のページが中核の版とビルドの印を出す（開発サーバー） | 両方 |
| `web/tests/entry.spec.ts` | 入口のページが中核の版とビルドの印を出す（preview） | 両方 |
| `web/tests/entry.spec.ts` | 入口のページから第三者のライセンスの告知を開ける（preview） | 両方 |
| `web/tests/worker.spec.ts` | 重い処理を Worker で行い、結果を受け取ったら Worker を捨てる | 両方 |
| `web/tests/maps.spec.ts` | 実地図の環境変数を渡してビルドしても、成果物に .ocd が一つも無い | Chromium |
| `web/tests/maps.spec.ts` | 実地図は開発サーバーだけが /maps/ で配り、preview は中身を返さない | Chromium |
| `web/tests/pwa.spec.ts` | 成果物に manifest と Service Worker があり、manifest にインストールに要る項目がある | Chromium |
| `web/tests/pwa.spec.ts` | Service Worker が成果物の全部のファイルを先に保存する | 両方 |
| `web/tests/pwa.spec.ts` | 一度開いたあとは、ネットワークを切っても入口のページと Worker の処理が動く | 両方 |
| `web/tests/pwa.spec.ts` | 新しいビルドを配ると、次に開いたときに新しい版へ切り替わる | 両方 |

WebKit で飛ばす 3 件は、ファイルを読むかサーバーに問い合わせるだけでブラウザに関係しないので、Chromium の 1 回だけで判定する。

オフラインのテストは、ネットワークを切ったあと先に保存していないパスを取りに行くと失敗することも見て、本当に切れていることを確かめている。自動更新のテストは、`listen(0)` で立てた静的配信のサーバーで a を開き、Service Worker が制御するのを待ってから、同じオリジンのまま配るフォルダを b に替えて開き直し（2 回まで）、印が b のものになることを見る。

### 第三者の告知の一覧の作り方

```bash
node scripts/third-party-list.mjs
```

```bash
node scripts/third-party-list.mjs --check
```

前者は一覧を出し、後者は `THIRD_PARTY_NOTICES.md` に抜けがあると落ちる。全テストのスクリプトは後者を流す。

- Rust: `cargo tree -p omstr-wasm -e normal,no-proc-macro --target wasm32-unknown-unknown --prefix none` から、`omstr-` で始まる行と `(*)` の付いた行を除いたもの。今は 14 crate（cfg-if・earcutr・either・futures-core・futures-task・futures-util・itertools・js-sys・num-traits・pin-project-lite・slab・unicode-ident・wasm-bindgen・wasm-bindgen-shared）
- npm: sourcemap 付きで `tmp/W0a/third-party-sourcemap/` にビルドし、Service Worker を含む全部の `*.map` の `sources` に出る `node_modules/<パッケージ>` を集めたもの。`pnpm licenses list --prod` の一覧も合わせて出す。今はどちらも 0 件（Service Worker は手書きで、`wasm-bindgen` が作る JavaScript はリポジトリの中の `web/src/pkg` から入るため）

### Linux での配信のビルド

素の `node:24` のイメージ（Rust・pnpm・rustup なし）で、`git archive HEAD` を取り出した `tmp/deploy-linux` を読み取り専用で渡し、容器の中で写してから流した。

| アーキテクチャ | 結果 | かかった時間 |
|---|---|---|
| arm64（aarch64、colima の既定） | 通った。`web/dist/index.html` があり、`.ocd` は無い | ビルドのスクリプトは 47 秒。イメージの取得を含めて 97 秒 |
| x86_64（`--platform linux/amd64`） | 通った（2 回目）。1 回目は pnpm の依存の取得の途中で `Segmentation fault`（終了コード 139）で落ちた。同じイメージで `node` と `npx pnpm@10.33.0 --version` は単体で動き、流し直すと通ったので、arm64 の上で x86_64 を真似る仕組みの不安定さと見ている | 2 回目はビルドのスクリプトが 231 秒（WebAssembly のコンパイルが 2 分 26 秒）、全体で 233 秒。真似る仕組みの上なので、実際の x86_64 より遅い |

ログは `tmp/W0a/deploy-linux-arm64.log`、`tmp/W0a/deploy-linux-amd64.log`（1 回目）、`tmp/W0a/deploy-linux-amd64-retry.log`（2 回目）。x86_64 でも、配布元のビルド済みの `wasm-bindgen`（`x86_64-unknown-linux-musl`）の取得と SHA-256 の照合、実行まで通った。

## 推奨案で決めたことと採らなかった案

| 決めたこと | 採らなかった案と理由 |
|---|---|
| `geometry.rs`・`scene.rs` を `omstr-symbolize` に「W1 が置き換える仮のもの」として移し、計測ページも開発サーバーだけで残した | 計測ページと一緒に捨てる案。W1 が新しい記号化を作るときに、同じ地図で速さを比べる基準が無くなる |
| 計測ページは `web/bench.html` にして、配信のビルドの入口から外した | 計測ページを捨てる案（上と同じ理由）。計測の記録は `docs/bench.md` に移した |
| Service Worker を手書きにした。ビルドの最後に成果物の全部のファイル（`sw.js` と sourcemap を除く）を並べ、中身のハッシュを版にして `sw.js` を作る | Workbox と vite-plugin-pwa。先に保存して取り出すだけなら要らず、Workbox の実行時の部品が成果物に入って告知が増える。vite-plugin-pwa は Vite 8 に合わせる手間も増える |
| 更新は `skipWaiting` と `clients.claim` で新しい Service Worker をすぐ有効にし、制御が替わったらページを一度だけ読み直す | 更新を知らせて利用者に読み直させる案。計画の「新しいビルドを配ったら、次に開いたときに新しい版へ」に合わせた |
| 実地図の環境変数の名前は `OMSTR_MAPS_DIR` | 環境変数でなく設定ファイルで渡す案。ビルドに入らないことを、環境変数の有無だけで確かめられる方が単純 |
| `web/public/maps/` を使わない | 計画の W0a の表どおり `web/public/maps/` を開発用に残す案。Vite は `web/public/` をまるごと成果物に写すので、ビルドに地図が入る危険が残る |
| テストの開発サーバーを `--bypass-lock` で二つ立てる | 実地図のありなしを一つの開発サーバーで切り替える案。環境変数で配るかどうかが決まるので、サーバーを分ける方がテストが素直 |
| Service Worker のテスト（オフライン・先に保存する一覧・自動更新）を WebKit でも流す | Chromium だけで流す案。Playwright の WebKit がこの macOS で Service Worker と `setOffline` を扱えたので、両方で確かめた |
| `wasm-bindgen` CLI は配布元のビルド済みの物を SHA-256 で照合して取る | 毎回 `cargo install` でソースから作る案。Cloudflare Pages のビルドの上限（約 20 分）の中で数分を使う |
| pnpm は `npx pnpm@<版>` で呼ぶ | corepack。`corepack enable` が要り、ビルド環境の Node の設定に頼る |
| アイコンは `scripts/make-icons.mjs` で一度作った合成の PNG をコミットした | ビルドで毎回作る案。ゴールプロンプトが「ビルドで生成しない」と決めている |

## 持ち主の確認

| 確かめること | 開く場所 | 操作 | 見るもの |
|---|---|---|---|
| インストールとオフラインでの起動 | PC の Chrome で Cloudflare Pages の配信先（HTTPS） | 一度開き、アドレスバーのインストールのボタンでインストールする。ネットワークを切り（機内モードか Wi-Fi を切る）、インストールしたアプリを起動する | 入口のページが出て、「中核の版」と「Worker での処理」に `0.1.0` が出る。「動いている Worker」は 0 |
| 自動更新 | 同じ配信先 | 次の段の push のあと、開いているページかアプリを開き直す（必要なら 2 回） | 「ビルド」の欄が push したコミットの SHA の先頭 7 文字になる |
| Safari での表示 | PC の Safari で同じ配信先 | 開く | 入口のページの文言が日本語で崩れずに出て、中核の版・Worker の結果・ビルドの印が出る。告知のリンクから `third-party-notices.txt` が開く |
| 最初の Cloudflare のビルド | Cloudflare Pages のビルドのログ | 上の「全体の決まり」の値で設定して最初の push を待つ | ビルドが通り、`web/dist` が配られる（x86_64 の Linux での実際の通し） |

## 計画への追記

- W0a の表の「`web/public/maps/` は開発用の配信だけで使い」は、「実地図は `OMSTR_MAPS_DIR` で渡したフォルダを開発サーバーだけが `/maps/<名前>` で配り、`web/public/maps/` は使わない」に変えた（Decisions の「実地図」に合わせ、ビルドに地図が入る道を断つため）
- 試作の計測ページは `web/bench.html` として開発サーバーだけに残した。計測の記録は `docs/bench.md`

## 次の段へ

- W1: `omstr-symbolize` の `geometry.rs`・`scene.rs` は試作の三角形への直接の変換で、置き換える前提で移した。計測ページ（`web/bench.html`、`web/src/bench/`）がこれと境界の crate の `MapDocument`・`MapMesh` を使っているので、置き換えるときは計測ページを新しい記号化に合わせるか、比べ終わったら捨てる
- npm の本番の依存は今 0 件。配信の成果物に入るパッケージを足すときは `dependencies` に置き、`THIRD_PARTY_NOTICES.md` に書く（書かないと全テストのスクリプトの告知の照合が落ちる）
- Service Worker は成果物の全部のファイルを先に保存する。PDF の読み込みなど大きな部品を足す段では、先に保存する量が初回の読み込みにどう効くかを見て、遅らせて取る仕組みが要るか決める

## 未検証

| 項目 | 埋めるのに要るもの |
|---|---|
| Cloudflare Pages の実際のビルド環境での通し | 最初の push のあとのビルドのログ（司令塔が確かめる） |
| PC の Chrome でのインストールとオフラインでの起動、push のあとの印の切り替え、Safari での表示 | 持ち主の実機での確認（上の「持ち主の確認」） |

## コミットの件名と変更ファイルの一覧

この段のコミットは次の四つ。間の 07f9940 は司令塔のコミットで、この段のものではない。

### 2298263 Split the prototype core into a seven-crate Rust workspace

- core/Cargo.lock
- core/Cargo.toml
- core/crates/omstr-edit/Cargo.toml（追加）
- core/crates/omstr-edit/src/lib.rs（追加）
- core/crates/omstr-export/Cargo.toml（追加）
- core/crates/omstr-export/src/lib.rs（追加）
- core/crates/omstr-model/Cargo.toml（追加）
- core/crates/omstr-model/src/lib.rs（追加）
- core/crates/omstr-ocad/Cargo.toml（追加）
- core/crates/omstr-ocad/src/lib.rs（追加）
- core/src/ocd.rs → core/crates/omstr-ocad/src/ocd.rs（移動）
- core/crates/omstr-ocad/tests/parse.rs（追加）
- core/crates/omstr-path/Cargo.toml（追加）
- core/crates/omstr-path/src/lib.rs（追加）
- core/crates/omstr-symbolize/Cargo.toml（追加）
- core/examples/stats.rs → core/crates/omstr-symbolize/examples/stats.rs（移動）
- core/src/geometry.rs → core/crates/omstr-symbolize/src/geometry.rs（移動）
- core/crates/omstr-symbolize/src/lib.rs（追加）
- core/src/scene.rs → core/crates/omstr-symbolize/src/scene.rs（移動）
- core/crates/omstr-symbolize/tests/scene.rs（追加）
- core/crates/omstr-wasm/Cargo.toml（追加）
- core/src/lib.rs → core/crates/omstr-wasm/src/lib.rs（移動）
- core/crates/omstr-wasm/tests/version.rs（追加）
- rust-toolchain.toml（追加）
- scripts/build-wasm.sh
- scripts/lib/jobs.sh（追加）
- web/src/main.ts

### 91a811f Add the PWA entry page, the throwaway Worker, dev-only maps and the all-tests script

- THIRD_PARTY_NOTICES.md（追加）
- scripts/bench-mac.sh
- scripts/link-maps.sh
- scripts/make-icons.mjs（追加）
- scripts/test.sh（追加）
- scripts/third-party-list.mjs（追加）
- web/bench.html（追加）
- web/build/benchResults.ts（追加）
- web/build/buildMark.ts（追加）
- web/build/devMaps.ts（追加）
- web/build/serviceWorker.ts（追加）
- web/build/thirdPartyNotices.ts（追加）
- web/index.html
- web/package.json
- web/playwright.config.ts（追加）
- web/pnpm-lock.yaml
- web/public/favicon.png（追加）
- web/public/icons/icon-192.png（追加）
- web/public/icons/icon-512.png（追加）
- web/public/manifest.webmanifest（追加）
- web/src/app/main.ts（追加）
- web/src/app/serviceWorkerRegistration.ts（追加）
- web/src/camera.ts → web/src/bench/camera.ts（移動）
- web/src/frameStats.ts → web/src/bench/frameStats.ts（移動）
- web/src/main.ts → web/src/bench/main.ts（移動）
- web/src/renderer.ts → web/src/bench/renderer.ts（移動）
- web/src/env.d.ts（追加）
- web/src/heavy/protocol.ts（追加）
- web/src/heavy/runInWorker.ts（追加）
- web/src/sw/precache.ts（追加）
- web/src/sw/serviceWorker.ts（追加）
- web/src/workers/heavyWorker.ts（追加）
- web/tests/entry.spec.ts（追加）
- web/tests/maps.spec.ts（追加）
- web/tests/pwa.spec.ts（追加）
- web/tests/support/environment.ts（追加）
- web/tests/support/files.ts（追加）
- web/tests/support/pageProblems.ts（追加）
- web/tests/support/switchableServer.ts（追加）
- web/tests/worker.spec.ts（追加）
- web/tsconfig.json
- web/tsconfig.node.json（追加）
- web/tsconfig.worker.json（追加）
- web/vite.config.ts

### 557440f Add the deploy build that Cloudflare Pages runs from a bare checkout

- scripts/build-deploy.sh（追加）
- scripts/build-wasm.sh

### （このコミット）Rewrite the README for the workspace and move the bench notes to docs

- README.md
- docs/bench.md（追加）
- docs/reports/W0a.md（追加）
