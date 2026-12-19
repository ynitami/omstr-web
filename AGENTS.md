# omstr-web（Claude Code 以外のエージェント向け）

このリポジトリの決まりの正本は `CLAUDE.md` で、下に取り込んでいる。Claude Code 以外のエージェント（Gemini・Antigravity など）も同じ決まりを守る。食い違ったら `CLAUDE.md` に従い、この節には Claude Code との道具の違いだけを書く。

@[CLAUDE.md](CLAUDE.md)

## Claude Code の道具が無いときの読み替え

`CLAUDE.md` と `.claude/skills/port-conductor/` の手順は、Claude Code の道具の名前で書いてある。無い道具は次のように読み替える。読み替えられない手順は飛ばさず、飛ばした理由を報告に書く。

| 手順に出てくる物 | 読み替え |
|---|---|
| `start_session`・`SendMessage`・`notify_when_idle`（段を別のセッションに任せる） | 一つのセッションで、段の作業と司令塔の確かめを順に行う。段の作業を終えたら報告を書いてコミットし、そのあとで司令塔の手順（`references/verify.md`）に入る |
| 確かめ役（`Agent`、Sonnet） | 使えるならサブエージェントに `references/review-prompts.md` の「段の結果の確かめ役」の文で頼む。使えなければ、段の差分を最初から読み直す確かめを自分で 1 回行い、報告と記録に「確かめ役は同じエージェントが行った」と書く |
| `AskUserQuestion`・`PushNotification` | 質問を最後のメッセージにしてターンを終える |
| Playwright の MCP（`mcp__plugin_playwright_*`） | `web/` の Playwright（`pnpm exec playwright`）か、エージェントのブラウザの道具で開く。スクリーンショットは読まなくてよい |
| `run_in_background`（CI の見張り） | `push-and-watch-ci.sh` を前で流して終わるまで待つ。待たずにターンを終えない |
| `git commit` の署名 | `Co-Authored-By` の行は付けない |

## 持ち主の手でしか行わないこと

- `rm -rf` でフォルダを消すこと。消したい物は `tmp/cleanup-*.sh` に書き足し、持ち主に流してもらう
- `git push --force`、Cloudflare へのログイン（`wrangler login`・API トークン）
- PR のマージ。例外は `CLAUDE.md` の「main に入れるとき」の、移行の段の早送り
