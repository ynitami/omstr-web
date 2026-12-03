# セッションの起こし方

## ツールの読み込み

次のツールは deferred のことが多い。使う前に `ToolSearch` の `select:` で 1 回にまとめて読み込む。すでに読み込まれているものは結果に出なくてよい。`PushNotification` が無い環境では、知らせを省く。

```
select:mcp__ccd_session__start_session,mcp__ccd_session_mgmt__list_sessions,mcp__ccd_session_mgmt__get_session,mcp__ccd_session_mgmt__list_events,mcp__ccd_session_mgmt__set_session_effort,mcp__ccd_host__request_keep_awake,mcp__ccd_session__dismiss_task,SendMessage,ListAgents,PushNotification,AskUserQuestion
```

## 起動前の確かめ

1. `git status --short` が空（`tmp/` は無視される）。SKILL.md の手順 6 で、報告なしで止まった段の続きの変更と分かったものは通す。司令塔が書くファイル（SKILL.md の「守ること」の一覧）の変更なら `git add` と `git commit --only` でコミットしてから起こす。`docs/owner-checks.md` だけの変更は持ち主の書き込みとみなし、差分を `tmp/owner-inbox.md` に控えてから、司令塔が表に写してコミットする。それ以外の変更なら起こさず、誰の変更かを `list_sessions` と `list_events` で調べる。持ち主の変更なら「持ち主に聞く場面」の 4 として聞く。自分で stash・reset・削除しない
2. 実行中の段のセッションが無い（`docs/progress.md` の「実行中」の行と、`linked` を付けない `list_sessions`）
3. ゴールプロンプトのレビューが通っている
4. 権限: `get_session {"session_id": "self"}` で権限モードを見る。起こすセッションはこのモードを引き継ぐ。確認のたびに止まりうるモードなら、最初の段を起こすときに一度だけ「途中で権限の確認で止まることがある」と利用者に伝える（モードを上げる案内はしない）

## 呼び方

| 引数 | 値 |
|---|---|
| `initiation` | `"user_asked"`（利用者が「通しで進めて」「続けて」と頼んだ流れの中で起こすとき）。「状況は」と聞かれただけのときは起こさない。拒まれたら `"own_initiative"` のカードに回す（SKILL.md の手順 5） |
| `title` | 段の名前と一言（60 字未満。例:「W1 地図の描画を移す」） |
| `name` | 段の名前を小文字にし `-port` を付けたもの（例: `w1-port`、`w2b-sync-port`）。通らず、アプリが付けた名前（例: `w0a`）になることがあるので、あとで名前では探さない |
| `context` | `"fresh"` |
| `use_worktree` | `false`。同じチェックアウトの main で進める。worktree を使うと結果が別のブランチに載り、つなぐたびに持ち主の許しが要る |
| `permission_mode` | 渡さない（司令塔と同じモードを引き継ぐ。違うモードだと、司令塔からのメッセージが承認待ちになる） |
| `effort` | `"medium"`（持ち主の決定、2026-12-03）。司令塔が medium 未満なら省いて起こし、直後に `set_session_effort` で `medium` にして、`get_session` で確かめる |

`prompt` の型:

```
`tmp/stages/<段>-goal-prompt.md` を最初から最後まで読み、そのとおりに <段> を進めてください。omstr-web の main ブランチのまま作業し、push・PR の作成・配信はしません。終わりは、プロンプトの完了条件をすべて満たして（満たせないものは理由つきで「未検証」として）ローカルにコミットし、`docs/reports/<段>.md` に報告を書いたときです。止まって聞く条件に当たったら、`AskUserQuestion` は使わず、質問を最後のメッセージにして手を止めてください。計画の Decisions と持ち主の決定は、持ち主の事前の確認とみなしてかまいません。承認を待つワークフローのスキル（dev-workflow・unitflow・autocycle）は使いません。
```

`background` の型（会話を見ていない人に向けて書く）:

- omstr はオリエンテーリングのコース設定アプリで、Swift 版（`../omstr`）を Web 版（Rust→WebAssembly・WebGL・TypeScript、PWA）に移している最中であること
- 今の到達点（完了した段と最新のコミット）
- この段で解くことと、ゴールプロンプトが正本であること（レビュー済み）
- 持ち主の決定のうち、この段に効くものの要約
- 主な制約（`constraints.md` の「制約: いつも」の要約）

## 起こしたあと

- 「[タイトル](#<session_id>) を立ち上げました」とだけ言う。続けて `SendMessage` に `notify_when_idle: true` を付けて送り、止まったときの知らせを受ける形にする
- `SendMessage` の `to` は session_id では受け付けられない。`ListAgents` に出る「名前 [ref]」の形（例: `W0a 土台を作る [803456]`）で送る。行の名前はタイトルになることがある。`tmp/stages/<段>-session.txt` の id を `get_session` で引いてタイトルを得て、`ListAgents` でそのタイトルの行を探す。同じタイトルの行が二つあれば、`get_session` の開始時刻と行の started で見分ける
- 段のセッションを探すときは、いつも `tmp/stages/<段>-session.txt` の id を正にする。`start_session` の `name` は通らないことがあるので、名前では探さない
- ポーリングしない。セッションが手を止めると知らせが届く
- 続きや直しを頼むときは、新しいセッションではなく同じセッションに、上の宛先の形で `SendMessage`
- 走っている間は、セッションをアーカイブしない（アーカイブは持ち主の承認が要り、承認を待って止まるため）。終わった段のセッションは、最後の `docs/reports/summary.md` に一覧にし、持ち主がアーカイブする
