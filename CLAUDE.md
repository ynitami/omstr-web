# omstr-web

Swift 版の omstr を Web 版に移している。進め方の正本は `docs/migration-plan.md`、進み具合は `docs/progress.md`。

## 移行の段のセッション

司令塔（`.claude/skills/port-conductor`）が起こした段のセッション（`tmp/stages/<段>-session.txt` に id があるもの）は、持ち主が見ていない前提で最後まで走る。

- `AskUserQuestion` を使わない。聞くことがあれば、質問を最後のメッセージにしてターンを終える。司令塔が受け取り、必要なら持ち主に聞く
- 計画の Decisions と「着手前に持ち主へ確かめること」の決定は、段の範囲の中では持ち主の事前の確認とみなす
- dev-workflow・unitflow・autocycle など、承認を待つワークフローのスキルを使わない
- 制約と止まって聞く条件は、ゴールプロンプト（`tmp/stages/<段>-goal-prompt.md`）に従う

## Rust と TS の境目

- `web/src/editor/wasmTypes.ts` は Rust の `omstr-wasm/src/canvas/views.rs` から作る。手で直さない。型を変えたら `OMSTR_WRITE_WASM_TYPES=1 cargo test -p omstr-wasm --lib`（`core/` で）で作り直す。食い違うと `cargo test` が落ちる
- 編集画面が wasm の JSON を読むのは `web/src/editor/sessionAnswers.ts` だけ。`JSON.parse(...) as 型` を他に書かない
