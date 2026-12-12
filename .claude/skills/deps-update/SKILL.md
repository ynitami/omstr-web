---
name: deps-update
description: omstr-web の依存（Rust の crate とツールチェーン、web の npm と pnpm）の脆弱性と遅れを調べ、安全と判断できる更新だけを上げて main への PR にする。週 1 回の定期実行（routine）から `/deps-update --pr` で呼ぶ。手元で `/deps-update` と呼ぶと PR を作らずに作業ツリーに残す。メジャーの更新や出力が変わる更新は上げずに PR 本文に挙げる。移行の段の作業や、依存の追加・置き換えには使わない。
---

# deps-update

依存の面倒を週 1 回まとめて見る。脆弱性の修正を最優先にし、そのうえでパッチと、調べて安全と判断したマイナーを上げる。持ち主が見るのは PR だけ。

## 使い方

```
/deps-update [--pr]
```

- `--pr`: ブランチ・コミット・push・PR まで行う。routine からは必ず付ける
- 付けないとき: 作業ツリーに変更を残して終わる。コミットしない

定期実行（routine）は持ち主の質問に答えられない。手順に基準の無い判断は、上げない側に倒して PR 本文に書く。

## 対象

| 種類 | どこで決まるか | 調べ方 |
|---|---|---|
| Rust の直接の依存 | `core/Cargo.toml` の `[workspace.dependencies]`（`=` で版を固定） | `https://crates.io/api/v1/crates/<名前>` の `max_stable_version` |
| Rust の推移の依存 | `core/Cargo.lock` | `cargo update --dry-run --manifest-path core/Cargo.toml` |
| Rust のツールチェーン | `rust-toolchain.toml` の `channel` | `https://static.rust-lang.org/dist/channel-rust-stable.toml` の `[pkg.rust]` |
| npm の直接の依存 | `web/package.json`（版を固定） | `pnpm outdated` |
| npm の推移の依存 | `web/pnpm-lock.yaml` | `pnpm audit` |
| pnpm | `web/package.json` の `packageManager` | `npm view pnpm@<今のメジャー> version` の最後 |
| 脆弱性 | | `cargo audit`（`core/` で）と `pnpm audit`（`web/` で） |

crates.io などへの問い合わせの User-Agent には、持ち主の名前やメールを入れない（例: `deps-update (omstr-web)`）。

## 手順

### 0. 前提

1. `git status --porcelain` が空でなければ止まる
2. `--pr` のとき: `gh api repos/{o}/{r} --jq .full_name` が通ることを確かめる。GitHub の操作は `gh api`（REST）だけで行う。`gh pr` などは使わない
3. 道具をそろえる。どれも公式の配布元から、版を指定して入れる
   - `rust-toolchain.toml` の版の Rust と `wasm32-unknown-unknown`（rustup）
   - `cargo-audit`（`cargo install cargo-audit --locked`）
   - `wasm-bindgen-cli`（`core/Cargo.toml` の `wasm-bindgen` と同じ版。`cargo install wasm-bindgen-cli --version =<版> --locked`）
   - Node.js 24 以上と、`packageManager` の版の pnpm（`npx --yes pnpm@<版>` で呼ぶ。PATH の pnpm が別の版なら、その版を呼ぶ小さな包みを PATH の先に置く）
4. 未マージの PR のうち、head のブランチが `deps-update/` で始まるものを探す（`gh api "repos/{o}/{r}/pulls?state=open&per_page=100"`）
   - 無い: `origin/main` から `deps-update/<YYYY-MM-DD>` を切る
   - ある: 新しい PR は作らない。そのブランチに乗り、`origin/main` を merge してから（rebase しない）、以降の手順で見つかった更新を足す。PR 本文も足した分で書き直す

### 1. 調べる

上の表の方法で、今の版・最新の版・脆弱性を一覧にする。`cargo audit` の警告（unmaintained・yanked）も拾う。

### 2. 上げるかを決める

| 種類 | 扱い |
|---|---|
| 脆弱性の修正 | 直る最小の版まで上げる。0.x のマイナーをまたいでもよい。メジャーをまたぐときは上げずに PR 本文の先頭に書く |
| yanked | `cargo update -p <名前>` で同じメジャーの最新へ |
| パッチ（0.x では 3 番目の数） | 上げる |
| マイナー（0.x では 2 番目の数） | 変更履歴（crate のソースの `CHANGELOG.md`・`RELEASE-NOTES.md`、GitHub のリリース）を読み、破壊的変更も出力の変化も無ければ上げる。新しい既定の feature が増えたら、今の使い方に要らないものは切る（例: base64 0.23 の `simd-unsafe`） |
| メジャー | 上げない。PR 本文に「見送り」として挙げる |
| Rust のツールチェーン | stable の最新へ上げる。`README.md` の版の記述も合わせる。`core/Cargo.toml` の `rust-version` は、依存がそれを求めるときだけ上げる |
| pnpm | 今のメジャーの最新へ。メジャーをまたぐ更新はロックファイルの形と配信のビルドが変わるので見送る |

次のものは、マイナーやパッチでも出力を変えうるので、変更履歴に動きの変化が書いてあれば見送る。

- `clipper2-rust`（面の演算・輪郭化。Swift 版の正解と比べる土台）
- `earcutr`（三角形への分割）
- `ttf-parser`・`unicode-normalization`（字の形と並び）
- `serde_json`（`float_roundtrip` の数の読み書き）

`wasm-bindgen` と `js-sys` は組で上げる。上げるときは、`scripts/build-deploy.sh` の `wasm_bindgen_version` と、`prebuilt_wasm_bindgen` の SHA-256 の表（GitHub のリリースの tar.gz から計算）と、`README.md` の版も同じコミットで直す。SHA-256 を取れないなら上げずに見送りに書く。

新しい crate や npm の部品が成果物に入る更新（`third-party-list.mjs` の一覧に新しい名前が出るもの）は、告知の文と許諾の判断が要るので見送る。

### 3. 上げる

- Rust の直接の依存: `core/Cargo.toml` の `=版` を書き換え、`cargo update --manifest-path core/Cargo.toml -p <名前>`
- Rust の推移の依存: `cargo update --manifest-path core/Cargo.toml -p <名前> --precise <版>`。一括の `cargo update` は、差分を見て巻き添えがパッチだけなら使ってよい
- npm: `pnpm add --save-exact <名前>@<版>`（開発用は `-D`）。`pnpm update` は関係の無い部品を解き直すことがあるので使わない
- 上げたあと、ロックファイルの差分を見て、頼んでいない部品のマイナー以上の変化（巻き添え）があれば、その更新を外す

### 4. 告知の一覧を合わせる

`node scripts/third-party-list.mjs --check` を流す。足りないと言われた版について、`THIRD_PARTY_NOTICES.md` の表と見出しの版を書き換える。古い版と新しい版の許諾のファイル（`LICENSE*`・`COPYING`）を `~/.cargo/registry/src/` で比べ、著作権の行や本文が変わっていれば告知の本文も直す。もう一度 `--check` が通ることを確かめる。

### 5. 確かめる

`scripts/test.sh` と同じ順に流す。ブラウザを入れられない環境（`PLAYWRIGHT_DOWNLOAD_HOST` が塞がれている、`playwright install` が失敗する）では、Playwright の手前まで流し、PR 本文に「Playwright は未実行」と書く。

失敗したら、`origin/main` の作業ツリー（`git worktree add`、別の `CARGO_TARGET_DIR`）で同じテストだけを流す。

- main でも同じ値で落ちる: この更新のせいではない。PR 本文に名前と「main でも落ちる」を書いて進む
- main では通る: 原因の更新を一つずつ外して特定し、外して見送りに書く。テストを飛ばしたり緩めたりしない

### 6. PR（`--pr` のとき）

- コミットは Rust と web で分ける。メッセージは英語で、上げたものと直した脆弱性の ID を書く
- push は `git -c push.negotiate=true push -u origin <ブランチ>`
- タイトル: `依存の更新 <YYYY-MM-DD>`。脆弱性の修正を含むときは先頭に `[security] `
- 本文: 次の順に日本語で書く
  1. Before / After の 2 段落
  2. 直した脆弱性（ID・部品・内容を一行ずつ）
  3. 上げたもの（表: 依存・前・後・メモ）
  4. 見送ったもの（名前・今・最新・理由）
  5. 確かめたこと（通ったもの、main でも落ちるもの、未実行のもの）
- 変える物が何も無ければ PR を作らず、ブランチを消して、何も無かったことだけを報告する
- マージはしない

### 7. 報告

最後のメッセージは短く: PR の URL、直した脆弱性、見送ったものの数と主なもの、持ち主が確かめること（Playwright を手元で流す、など）。

## してはいけないこと

- main への直接の push、PR のマージ、承認
- テストを飛ばす・緩める・正解を作り直して通す
- `docs/migration-plan.md`・`docs/progress.md` の書き換え（移行の司令塔の持ち物）
- 依存の追加や別の部品への置き換え（見送りに書くだけ）
