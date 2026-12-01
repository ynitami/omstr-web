# omstr-web 計測用試作

Web 版 omstr（オリエンテーリングのコース設定ソフト）が「軽さ」の要件を満たせるかを、iPad 実機の Safari で確かめるための計測ページです。製品の画面ではありません。

OCAD 地図（.ocd）の読み込みと三角形への分割を Rust で書いて WebAssembly にし、WebGL2 で描きます。画面側は TypeScript と Vite だけの最小構成です。

## 構成

| 場所 | 役割 |
|---|---|
| `core/` | Rust。.ocd を読み、記号を色ごとの三角形の列にする。Swift 版 `Sources/OCADKit` と `Sources/MapRender` を移植元にした |
| `web/` | 計測ページ。WebGL2 で描き、計測値を表示する |
| `scripts/build-wasm.sh` | `core/` を WebAssembly にして `web/src/pkg/` へ出力する |
| `scripts/link-maps.sh` | 実地図を `web/public/maps/` に名前を変えてリンクする（git 管理外） |
| `scripts/bench-mac.sh` | Mac の Chrome と Safari で 3 枚を自動計測する |
| `scripts/results-table.mjs` | 計測結果（`web/results/results.jsonl`）を Markdown の表にする |

描画の方式は次のとおりです。

- 読み込み時に地図全体を一度だけ三角形にし、地図座標（mm）のまま一本の頂点バッファで GPU に送る
- 移動と拡大縮小は変換の値を変えるだけで、図形を作り直さない
- 色の層ごとに描画命令を 1 回出す（OCAD の色表の下から順）
- 線は中心点と太さ方向の量を頂点に持たせ、縮小しても 0.5 px より細くならないようシェーダーで太らせる

記号の見た目は完全には再現していません。面・線・点・ハッチ・模様（点の並び）・二重線・破線は描きます。文字、副記号の隙間、二重線の側線の破線は描かず、計測ページの「notes」に件数を出します。

## 必要なもの

- Rust（`cargo`）と `wasm32-unknown-unknown` ターゲット
- `wasm-bindgen-cli` 0.2.130（`core/Cargo.toml` の wasm-bindgen と同じ版）
- Node.js と pnpm

```bash
rustup target add wasm32-unknown-unknown
```

```bash
cargo install wasm-bindgen-cli --version 0.2.130
```

```bash
cd web && pnpm install
```

## Mac で開く

地図は git に入れていません。Swift 版の `tmp/` にある実地図を、ページから名前で開けるようリンクします。

```bash
scripts/link-maps.sh
```

```bash
cd web && pnpm dev
```

`http://localhost:5173/` を開き、「ファイルを選択」で .ocd を選ぶと描けます。リンク済みの地図は URL でも開けます。

```text
http://localhost:5173/?map=jynkanvuori.ocd
```

| URL の引数 | 意味 |
|---|---|
| `map=<名前>` | `web/public/maps/` の地図を開く（`jynkanvuori.ocd`・`rautaniemi.ocd`・`puijo.ocd`） |
| `bench=1` | 読み込み後すぐに自動計測を始める |
| `label=<名前>` | 結果に付ける環境名（例 `ipad-safari`） |
| `snapshot=<名前>` | 初回描画の画像を `web/results/<名前>-<地図>.png` に保存する |

操作はマウスのドラッグとホイール、トラックパッドのピンチ、タッチのパンとピンチです。

## 計測値の意味

| 表示 | 中身 |
|---|---|
| 読み込み合計 | ファイル読み出しから初回描画の GPU 完了までの時間。内訳はファイル・解析・図形化・GPU 転送・初回描画 |
| フレーム 平均 / 最悪 | 続けて描いたフレームの間隔（直近 120 フレーム）。画面の更新間隔が上限になる |
| WASM メモリ | WebAssembly の線形メモリの大きさ。一度伸びると縮まないので、読み込み時の最大値を表す |
| JS ヒープ | Chrome だけが返す。Safari では「取得不可」 |
| GPU バッファ | GPU に送った頂点バッファの合計 |

自動計測は 20 秒間、決まった経路で「全体表示〜32 倍」の拡大縮小を 6 秒周期で繰り返しながら地図の端から端へ移動します。結果は次の二つを分けて出します。

- **フレーム間隔**: 実際の滑らかさ。画面の更新間隔（60 Hz・120 Hz）や省電力の制限がそのまま出る
- **描画処理**: 1 フレームの描画命令を出してから GPU が終わるまでの時間（毎フレーム GPU の完了を待って測る）。更新間隔の制限を受けないので、どれだけ余裕があるかが分かる

結果はページのテキスト欄に JSON で出て、「結果をコピー」で写せます。開発サーバーにも送られ、Mac の `web/results/results.jsonl` に 1 行ずつ追記されます。

```bash
node scripts/results-table.mjs
```

## Mac での計測結果

2026-12-01、MacBook Pro（Apple M2 Pro、内蔵 120 Hz 画面）、バッテリー駆動で低電力モードがオンの状態です。Chrome は `scripts/bench-mac.sh` が専用プロフィールで起動したもの、Safari は 27.2 です。

| 環境 | 地図 | 読み込み合計 ms | 解析 / 図形化 / GPU 転送 / 初回描画 ms | 頂点数 | GPU バッファ MB | フレーム間隔 中央値 / p95 / 最悪 ms | 描画処理 平均 / p95 / 最悪 ms | WASM メモリ MB 開始→終了 | JS ヒープ MB 開始→終了 |
|---|---|---:|---|---:|---:|---|---|---|---|
| Mac Chrome 158 | Jynkänvuori（3.0 MB） | 241 | 10 / 57 / 85 / 41 | 2,158,077 | 32.9 | 8.3 / 9.3 / 341 | 5.6 / 6.8 / 259 | 89.7→89.7 | 6.6→7.4 |
| Mac Chrome 158 | Rautaniemi（1.7 MB） | 80 | 5 / 23 / 9 / 13 | 916,089 | 14.0 | 8.3 / 9.2 / 142 | 4.5 / 5.9 / 18 | 45.2→45.2 | 4.2→5.2 |
| Mac Chrome 158 | Puijo（0.9 MB） | 66 | 4 / 20 / 5 / 13 | 763,974 | 11.7 | 8.3 / 9.2 / 108 | 4.3 / 5.7 / 13 | 47.1→47.1 | 3.5→4.3 |
| Mac Safari 27.2 | Jynkänvuori（3.0 MB） | 366 | 17 / 81 / 12 / 95 | 2,158,077 | 32.9 | 33 / 35 / 108 | 3.7 / 5 / 6 | 89.7→89.7 | 取得不可 |
| Mac Safari 27.2 | Rautaniemi（1.7 MB） | 97 | 17 / 32 / 6 / 11 | 916,089 | 14.0 | 33 / 34 / 767 | 3.1 / 4 / 6 | 45.2→45.2 | 取得不可 |
| Mac Safari 27.2 | Puijo（0.9 MB） | 80 | 9 / 29 / 4 / 6 | 763,974 | 11.7 | 33 / 34 / 174 | 3.0 / 4 / 6 | 47.1→47.1 | 取得不可 |

判断の目安に照らすと次のとおりです。

| 目安 | 結果 |
|---|---|
| 移動・拡大縮小が毎秒 60 フレームに近い | Chrome は 120 Hz（8.3 ms）に張り付いた。Safari は毎秒 30 フレームだが、描画処理は平均 3〜4 ms で余裕がある。30 で止まるのは低電力モードで WebKit が描画の更新を 30 fps に間引くため。Chrome も既定のプロフィールでは同じ条件で 30 fps に止まった |
| 拡大縮小を繰り返してもメモリが増え続けない | WASM メモリは 20 秒間まったく変わらない。拡大縮小で図形を作り直さないので、増える仕組みがない。Chrome の JS ヒープは 1 MB 前後の上下で、計測用の記録の分 |
| 読み込みが数秒以内 | 最大の地図でも 0.4 秒以内 |

フレーム間隔の「最悪」には 100〜800 ms の外れ値が 1〜数回あります。20 秒で 1,000 フレーム以上のうちの数回で、描画処理の最悪値（Safari は 6 ms）とは結び付いていません。ブラウザかシステム側の一時停止と見ていますが、原因は確かめていません。

iPad で気にすべき点は次の二つです。

- **WASM メモリが最大の地図で約 90 MB**。図形化の途中で、色ごとの頂点列と連結後の頂点列を同時に持つため、頂点データ（33 MB）の 2 倍以上になる。WebAssembly のメモリは縮まないので、GPU に送ったあとも 90 MB のまま残る。足りなければ、最初から一本の列に書く・頂点を 16 バイトから 12 バイトに詰める・図形化を Worker で行って終わったら Worker ごと捨てる、で減らせる
- **毎フレーム地図全体を描いている**。画面外の図形も描くので、拡大時に無駄がある。iPad の GPU で足りなければ、区画ごとに分けて画面外を省けば減る

## iPad で計測する手順

Mac と iPad を同じ Wi-Fi につなぎます。

1. Mac で開発サーバーを LAN に公開して起動する

   ```bash
   scripts/link-maps.sh
   ```

   ```bash
   cd web && pnpm lan
   ```

   `Network: http://192.168.x.x:5173/` の行が iPad から開くアドレスです。macOS のファイアウォールが受信を尋ねたら許可します。

2. iPad の準備をする
   - 設定 →「バッテリー」→「低電力モード」をオフにする（オンだと Safari が毎秒 30 フレームに間引く）
   - 電源につなぐ。計測中は画面に触れない

3. iPad の Safari で、地図ごとに次の URL を開く（アドレスは手順 1 の Network の値に置き換える）

   ```text
   http://192.168.x.x:5173/?map=jynkanvuori.ocd&bench=1&label=ipad-safari
   http://192.168.x.x:5173/?map=rautaniemi.ocd&bench=1&label=ipad-safari
   http://192.168.x.x:5173/?map=puijo.ocd&bench=1&label=ipad-safari
   ```

   読み込み後すぐに 20 秒の自動計測が始まります。終わるとページに JSON が出て、Mac の `web/results/results.jsonl` にも保存されます。1 枚ごとに新しいタブで開くか、前のタブを閉じてから開きます。

4. 手で動かして確かめる。`?map=jynkanvuori.ocd` だけで開き、指でパンとピンチを繰り返して、パネルの「フレーム 平均 / 最悪」を見る。「ファイルを選択」から iPad の「ファイル」に置いた .ocd も開ける

5. Mac で表にする

   ```bash
   node scripts/results-table.mjs
   ```

タブが落ちて再読み込みされたら、メモリ上限を超えた印です。そのときの地図と、パネルに出ていた WASM メモリと GPU バッファの値を控えてください。ページ全体のメモリは、Mac の Safari の「開発」メニューから iPad を選び、Web インスペクタの「タイムライン」→「メモリ」で見られます。

## Mac で計測し直す

開発サーバーを起動した状態で実行します。Chrome は隠れたウィンドウでも描画を止めないよう、専用のプロフィールと起動オプションで別に立ち上げます。Safari はウィンドウが隠れると描画が止まるので、計測中は前面に出したままにします。

```bash
caffeinate -dis scripts/bench-mac.sh
```

## ライセンス

`core/src/ocd.rs` は Purple Pen（BSD 3-Clause、Copyright (c) 2006-2008, Peter Golde）から Swift 版 omstr を経て移植したもので、ファイル冒頭に元の告知を残しています。
