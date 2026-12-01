# 移行の進み具合

司令塔（`.claude/skills/port-conductor`）だけが書く。状態は 未着手・準備中・実行中・確認中・完了・要対応 のどれか。段の順と依存は `docs/migration-plan.md` の図が正本。

| 段 | 状態 | セッション | 起こしたときのコミット | 追いついた Swift 版のコミット | 完了のコミット | 備考 |
|---|---|---|---|---|---|---|
| W0a | 完了 | local_52556f53-c0e4-4500-a383-132eed9315d8 | 18fb8a9 | c066669 | 16fb465 | 配信のビルドは 268KB・10 ファイル。一つ前の配信は無い（最初の push）。報告は `docs/reports/W0a.md` |
| W0b | 実行中 | | | c066669 | | |
| W0c | 未着手 | | | | | |
| V | 未着手 | | | | | |
| W1 | 未着手 | | | | | `omstr-symbolize` の `geometry.rs`・`scene.rs` は試作の三角形への直接の変換で、置き換える前提の仮のもの。計測ページ（`web/bench.html`・`web/src/bench/`）がこれと境界の crate の `MapDocument`・`MapMesh` を使うので、新しい記号化に合わせるか、比べ終わったら捨てる |
| WT | 未着手 | | | | | Service Worker は成果物の全部のファイルを先に保存する。フォントを足すときは、先に保存する量が初回の読み込みにどう効くかを見る |
| WU | 未着手 | | | | | Service Worker は成果物の全部のファイルを先に保存する。PDF の読み込みの部品を足すときは、先に保存する量が初回の読み込みにどう効くかを見て、遅らせて取る仕組みが要るか決める |
| W2a | 未着手 | | | | | |
| W2b | 未着手 | | | | | |
| W2c | 未着手 | | | | | |
| W2d | 未着手 | | | | | |
| W3a | 未着手 | | | | | |
| W3b | 未着手 | | | | | |
| W3c | 未着手 | | | | | |
| W3d | 未着手 | | | | | |
| WC | 未着手 | | | | | |
| W4a | 未着手 | | | | | |
| W4b | 未着手 | | | | | |
| W4c | 未着手 | | | | | |
| W4d | 未着手 | | | | | |
| W5a | 未着手 | | | | | |
| W5b | 未着手 | | | | | |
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
- 配信先の URL: （持ち主が Cloudflare につないだときに書く。`docs/owner-checks.md` の「配信のしかた」）

## 知られた失敗

要対応の段が残した、落ちているテスト。後の段は、これ以外に落ちるテストが無いことで判定する。

| テスト | 落とした段 | 直す段 |
|---|---|---|
