# omstr-web

Swift 版の omstr を Web 版に移している。進め方の正本は `docs/migration-plan.md`、進み具合は `docs/progress.md`。

## main に入れるとき

- main への変更は、すべて PR を通す。main に直接コミットして push しない
- main に入れてよいのは、そのコミットで CI（`.github/workflows/ci.yml` の `test`）が通ったものだけ。`docs/`・`.claude/`・`CLAUDE.md`・`README.md` だけを変えるときは CI が流れないので、PR のまま持ち主がマージする
- PR の本文は `.github/pull_request_template.md` の形で書く。持ち主はコードを読まず、プレビューの画面と PR の本文で決める
- マージするのは持ち主。例外は移行の段で、司令塔が `.claude/skills/port-conductor/references/verify.md` の 7 の手順で、CI が通ってから main を早送りで進める
- 本番は、main で CI が通ったときだけ、CI の `deploy` が Cloudflare Pages にビルドを頼む
- テストを緩める・消す・例外を足すときは、PR の本文の「足した・変えたテスト」に理由を書く

## 移行の段のセッション

司令塔（`.claude/skills/port-conductor`）が起こした段のセッション（`tmp/stages/<段>-session.txt` に id があるもの）は、持ち主が見ていない前提で最後まで走る。

- `AskUserQuestion` を使わない。聞くことがあれば、質問を最後のメッセージにしてターンを終える。司令塔が受け取り、必要なら持ち主に聞く
- 計画の Decisions と「着手前に持ち主へ確かめること」の決定は、段の範囲の中では持ち主の事前の確認とみなす
- dev-workflow・unitflow・autocycle など、承認を待つワークフローのスキルを使わない
- 制約と止まって聞く条件は、ゴールプロンプト（`tmp/stages/<段>-goal-prompt.md`）に従う

## コードの決まり

コードそのものを決まりの見本にする。決まりは lint とテストで守らせ、コメントで説明しない。

- Rust の lint はワークスペースの `[workspace.lints]`（`core/Cargo.toml`）で決める。新しい crate は `[lints] workspace = true` を持つ
- `scripts/test.sh` は `cargo clippy -- -D warnings` を通す。警告を残したまま終えない
- lint を外すときは `#[expect(…, reason = "…")]` に理由を書く。`#[allow]` は、テストの共有部品のように外れ方が束ごとに変わるときだけ使い、これも理由を書く
- `!(a > b)` は NaN を弾くための書き方なので、`a <= b` に直さない
- コメントは書かない。名前・型・テストの名前で意図を表す

## 構成図

`docs/architecture.md` は `node scripts/architecture.mjs` がコードから作る。crate や `web/src` の部品を足す・消す・頼る先を変えたら作り直す。`scripts/test.sh` が食い違いと部品の決まりを確かめる。

## コメント

コードにコメントを書かない。意図は名前・型・テストの名前で表す。`scripts/check-comments.mjs` が確かめ、出どころの表示のような例外は理由と一緒にその中の一覧に置く。

## 依存・地図・Purple Pen の表示

`scripts/check-repository-rules.mjs`（`scripts/test.sh` から流れる）が確かめる。

- 依存に足してよいのは、`allowedLicenses` のライセンスのもの（フォントは `allowedFontLicenses`）。MPL-2.0 は手を加えずに使う。縛るのは直接足す依存と配信の成果物に入る物だけで、ビルドとテストの道具の推移的な依存は縛らない
- 版を固定する。Rust は `core/Cargo.toml` の `[workspace.dependencies]` に `=x.y.z`、npm は `web/package.json` に `x.y.z`
- 配信に入る依存とフォントは `THIRD_PARTY_NOTICES.md` に書く（`scripts/third-party-list.mjs --check` も確かめる）
- 地図のファイル（`mapDataSuffixes`）は、`fixtures/` の下の合成の見本だけをコミットする。`.gitignore` の `*.ocd` と `!fixtures/**/*.ocd` を残す。`web/dist` には .ocd を入れない（`web/tests/maps.spec.ts`）
- Purple Pen から移植したファイルは、冒頭の著作権表示・ライセンス文・取得元（リポジトリとコミット）を残し、`THIRD_PARTY_NOTICES.md` の「Which notice covers which files」に挙げる

## 判断で守る決まり

機械では見分けられないので、ここで守る。

- GPL・LGPL・AGPL のソースコード（OpenOrienteering Mapper、ocad2geojson など）は読まない。wiki やマニュアルなど、コードではない文書は読んでよい
- 実地図から作ったもの（PNG・PDF・切り出し・写したプロジェクト）もコミットせず、`web/dist` にも入れない。`tmp/` に置き、報告からはパスで指す
- 報告・コミット・PR の本文に人名を書かない。入力のファイル名に含まれる人名も書かない
- 画面の文言は日本語にする
- 実際に印刷しない
- 宣伝や画面に Purple Pen の名前と作者名を使わない（`docs/migration-plan.md` の「権利」）
- フォントを同梱するときは計画の確認 4 の決定に、保存形式に触れるときは確認 2 の決定と Decisions の「zip 形式と版の番号」に従う（`docs/migration-plan.md`）

## Rust と TS の境目

- `web/src/editor/wasmTypes.ts` は Rust の `omstr-wasm/src/canvas/views.rs` から作る。手で直さない。型を変えたら `OMSTR_WRITE_WASM_TYPES=1 cargo test -p omstr-wasm --lib`（`core/` で）で作り直す。食い違うと `cargo test` が落ちる
- 編集画面が wasm の JSON を読むのは `web/src/editor/sessionAnswers.ts` だけ。`JSON.parse(...) as 型` を他に書かない
