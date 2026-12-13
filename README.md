# omstr-web

omstr（オリエンテーリングのコース設定アプリ）の Web 版です。Swift 版から移している途中で、進め方は `docs/migration-plan.md`、進み具合は `docs/progress.md` にあります。

中核は Rust で書いて WebAssembly にし、画面は TypeScript と Vite で作ります。PC のブラウザ（Chrome・Edge・Safari）向けの PWA として、Cloudflare Pages から配ります。

## 構成

| 場所 | 役割 |
|---|---|
| `core/` | Rust のワークスペース。crate は `core/crates/` の下 |
| `web/` | 画面（Vite・TypeScript）。入口のページは `web/index.html` |
| `web/build/` | Vite のプラグイン（ビルドの印・実地図・告知・Service Worker） |
| `web/tests/` | Playwright のテスト |
| `scripts/` | ビルドとテストのスクリプト |
| `THIRD_PARTY_NOTICES.md` | 第三者の告知。配信では `/third-party-notices.txt` に写す |
| `docs/bench.md` | 試作の計測ページ（`web/bench.html`、開発サーバーだけ）の使い方と結果 |

| crate | 役割 |
|---|---|
| `omstr-ocad` | OCAD（.ocd）の読み込み。Purple Pen からの移植 |
| `omstr-path` | パスと幾何（W0b が作る） |
| `omstr-symbolize` | 地図の記号化。記号をパスの列（`MapScene`）にし、そこから WebGL 用の三角形と確かめ用の SVG を作る。記号化と紫の差し込みは Purple Pen からの移植。地図の文字の物から、`omstr-text` で書体を選んだ文字の run と書体の置き換えの表を作る（描くのは WT-3） |
| `omstr-model` | 大会（Event）の型、Swift 版の保存形式（版 0〜9）の読み込みと版 9 の書き出し、地図ごと一つの zip の読み書き、ジオリファレンスと座標系（Geodesy）、コースと定義の記号のデータ（Symbology）。定義記号のデータは Purple Pen から変換したもの。分岐と周回の列挙（変化の名前・コード・長さ）と形の決まりの確かめ、リレーのチームと個人の競技者への変化の割り当てと公平さの確かめ。コースの配置（円・レッグ・特設記号・回廊の縁）、番号の配置（Purple Pen から移したもの）、マスクの生成。シートと窓の配置（回した地図・窓の大きさ・番号札）、用紙の題の並べ方（`omstr-text` で組む）、分割範囲（範囲ごとの配置・番号・白）、記号を隠す規則、磁北線を描かない規則、コースの用紙と分岐の重ね描き。番号の字形は `omstr-text` の同梱の欧文の書体（Arimo）の輪郭で描き、送り幅とカーニングは Swift 版から書き出した表を使う。`omstr-wasm` は下絵の関数のために、下絵の型（`Underlay`）と座標の型だけを使う |
| `omstr-text` | 文字の中核。同梱のフォント（欧文は Arimo を埋め込み、日本語は BIZ UDGothic を渡して読む）の読み込み、Mac のフォント名から同梱の書体への二層の選び方、一行の並べ方（送り幅とカーニング。差し替えの形で表の値に替えられる）、寸法、字形の輪郭（`omstr-path` のパス）。`omstr-symbolize` を通して `omstr-wasm` の依存に入るが、境界の crate はまだ文字を呼ばない |
| `omstr-underlay` | 画像と PDF の下絵のうち画面に依らない所。範囲（`native_bounds`・`reference_bounds`）、画像の解像度の読み取り（ImageIO と同じ規則）、JPEG の向きの書き換え、PDF の頁の箱（MediaBox と回転）の読み取り、ファイルの種類と相対パス、読み込みの状態、下絵を重ねる順 |
| `omstr-rules` | 交差・分岐・コントロールの検査と、規則セット v1・v2。下絵の OCAD から検査に使う地物を取り出す。まだ `omstr-wasm` にはつながない |
| `omstr-edit` | 編集の規則と操作。押した物の規則、選択とピック、差し込む位置、まとめて選ぶ、地図のメニューと、それらが呼ぶ文書の編集の関数。まだ `omstr-wasm` にはつながない |
| `omstr-export` | 出力（W5 が作る）。今は書き出す .ocd の書体の名前（Mac の名前から Windows の名前への置き換え）だけ |
| `omstr-track` | GPS の軌跡の分析（G1-1〜G1-3）。GPX の読み込みと掃除、地図の座標への変換、走りごとの平行移動の補正、コントロールの通過（分岐と蝶型を含む）、区間の指標と 1 秒ごとの列、ブレや止まりの候補、走り同士の比較。下絵の地物を渡すと、最も走りやすいルート、遅れの分解（ルート選びの損・走り方の損）、候補の理由（causes-1）。ルートの候補と本人のルートプラン、実際に回ったコントロールの並び、プランを基準にした脱出・途中・アタック・コントロールでの時間のミスの 1 行（causes-2）、等高線から作る高さと傾斜の手間。大会からは `PublishedCourse` として受け取る。使い方は `docs/gpx-route-analysis.md`。まだ `omstr-wasm` にはつながない |
| `omstr-wasm` | WebAssembly の境界。`wasm-bindgen` に依存するのはこの crate だけ |

## 必要なもの

- rustup（`rust-toolchain.toml` が Rust 1.100.1 と `wasm32-unknown-unknown` を指定する）
- `wasm-bindgen-cli` 0.2.130（境界の crate の `wasm-bindgen` と同じ版）
- Node.js 24 と pnpm 10.34.10（`web/package.json` の `packageManager`）

```bash
cargo install wasm-bindgen-cli --version =0.2.130 --locked
```

```bash
pnpm --dir web install --frozen-lockfile
```

Playwright のブラウザは一度だけ取得します。

```bash
web/node_modules/.bin/playwright install webkit chromium
```

## 開発サーバー

WebAssembly をビルドしてから Vite を起動します。ポートは 5173 で、入口のページは `http://localhost:5173/` です。

```bash
pnpm --dir web dev
```

実地図は git にも配信の成果物にも入れません。開発中に使うときは、地図のフォルダを `OMSTR_MAPS_DIR` で渡します。開発サーバーだけが `/maps/<ファイル名>` で配ります。

```bash
OMSTR_MAPS_DIR=/path/to/maps pnpm --dir web dev
```

## テスト

全テストを一つのスクリプトで流します。cargo test、wasm32 のビルド、型検査、第三者の告知の照合、配信のビルド、Playwright の WebKit と Chromium を順に流し、どれかが落ちたら 0 以外で終わります。出力は `tmp/W0a/` に出ます。

```bash
scripts/test.sh
```

作業中は、手元の変更（未コミットと未追跡）に関係する分だけを流します。変えた Rust の crate の cargo test、web を変えたときの型検査、変更に関係する Playwright の spec を Chromium だけで流します。並列は 2 で、`OMSTR_WORKERS` で変えられます。

```bash
scripts/test-changed.sh
```

## 配信のビルド

Cloudflare Pages の Git 連携が流すビルドです。Rust が無い環境では rustup と Rust を入れ、wasm-bindgen はビルド済みの物を SHA-256 で照合して取得します。出力先は `web/dist` です。

```bash
scripts/build-deploy.sh
```

Cloudflare Pages の設定は次のとおりです。

| 項目 | 値 |
|---|---|
| ビルドのコマンド | `scripts/build-deploy.sh` |
| ビルドの出力先 | `web/dist` |
| ルートのディレクトリ | （空。リポジトリの根） |
| 環境変数 | `NODE_VERSION` = `24` |

## ライセンス

`core/crates/omstr-ocad` の `src/file.rs`・`src/structures.rs`（OCAD の読み込み、元は OcadFileFormat.cs と OcadImport.cs）と `src/writer.rs`（書き出し、元は OcadFileFormat.cs と OcadExport.cs）は Purple Pen（BSD 3-Clause）から Swift 版 omstr を経て移植したもので、各ファイルの冒頭に元の告知を残しています。この crate は書き出しも含みますが、配信する WebAssembly に入るのは境界の crate（`omstr-wasm`）が呼ぶ部分だけで、今は読み込みです。`core/crates/omstr-symbolize` の `src/symbolizer.rs`（記号化、元は OcadFileFormat.cs と OcadImport.cs）・`src/line_layout.rs`（破線と線の記号の並べ方、元は OcadImport.cs）・`src/purple_insertion.rs`（紫の差し込みの位置、元は CoreMapUtil.cs）も同じく Purple Pen から Swift 版を経て移植したもので、冒頭に元の告知を残しています。この 3 ファイルは境界の crate が呼ぶので、配信する WebAssembly に入ります。配信する WebAssembly に入る第三者のコードの告知は `THIRD_PARTY_NOTICES.md` にあります。
