# 段が終わったときの確かめ、記録、PR と main

段が動いていない（セッションが手を止めた）ことを確かめてから始める。どこかで落ちたら、SKILL.md の手順 7 の直しの流れに移る。テストは一度に一組だけ流し、並列はコア数の半分まで。

## 1. コミットと作業ツリー

- `docs/progress.md` に書いた起こしたときのコミットから HEAD までに、段のコミットがある
- `git status --short` が空（`tmp/` は無視される）。`docs/owner-checks.md` だけが変わっていれば、持ち主の書き込みとみなして差分を `tmp/owner-inbox.md` に控え、`git checkout -- docs/owner-checks.md` で戻してから続ける（6 の記録で表に写す）
- 段が `../omstr` を変えていない: `tmp/stages/<段>-omstr-before.txt` と今の形を比べる。問題にするのは、増えた worktree のうち場所が omstr-web か `tmp/` の下を指すもの、増えたブランチのうち名前に段の名前か `port` を含むもの、増えた stash だけ。持ち主の Swift 版の作業（ほかの worktree・ブランチ・コミット）は見ない

## 2. テスト

- `docs/progress.md` の「全体の決まり」にある全テストのスクリプトを流す（W0a のときは、報告の「全体の決まり」にあるもの）。「知られた失敗」のほかに落ちるテストが無いこと
- 流したあと、`git status --short` がまだ空であること。生成物が残ったら、`.gitignore` に足すよう段のセッションに直しを頼む（知らない変更として扱わない）
- 段のゴールプロンプトの完了条件のうち、コマンドで判定できるものを自分で流す。「わざと壊すと落ちる」の条件は、報告に壊し方と落ちたテストが書かれていることを確かめる（壊して試すのは確かめ役）
- 落ちたテストは出力の要点を控える
- 直しを頼んで戻ってきたあとは、絞らない全テストを流し直さない。直しのコミットが触った spec を `OMSTR_SPECS` に渡して `scripts/test.sh` を 1 回流し（Rust・lint・ビルドは絞らずに流れる）、残りは 7 の CI に任せる。PR の CI は Chromium だけなので、直しが WebKit の spec を触ったときも `OMSTR_SPECS` の実行が両方のブラウザを流す。直しが spec に触らず画面の部品を変えたときは、その部品を使う spec を `grep -l` で拾って渡す

## 3. 確かめ役

テストが流れ終わってから、`review-prompts.md` の「段の結果の確かめ役」に頼む（`model: "sonnet"`）。2 で控えた結果の要点を頼みの文に貼り、同じコマンドを流し直させない。blocker と major は直しを頼む対象にする。指摘は、根拠を自分で開いて確かめてから渡す。

## 4. PC のブラウザで一度開く（画面に触る段だけ）

`docs/progress.md` の「全体の決まり」の開発サーバーの起動のコマンドを、Bash の `run_in_background` で起動する。Playwright（`mcp__plugin_playwright_playwright__browser_navigate` と `browser_snapshot`、`browser_console_messages`）で `http://localhost:<port>/` を開き、段の流れの入口がアクセシビリティの木に出ていて、コンソールにエラーが無いことを見る。スクリーンショットは撮らず、`tmp/` の画像も Read で開かない。画像は 1 枚で数万トークンになり、圧縮まで司令塔の文脈に残るからだ。見た目の崩れは、段のセッションが撮った写し（`tmp/<段>/screens/`）を確かめ役が見る。終わったら起動した開発サーバーを止める（`TaskStop`）。崩れていれば確かめ役の指摘と同じく直しを頼む。

## 5. 配信の前の確かめ（W0a が完了してから）

配信は Cloudflare Pages が行う。司令塔は GitHub の公開リポジトリ `ynitami/omstr-web` に段のブランチを push して PR を作り、CI が通ったら main を進めるだけで、Cloudflare にはログインしない。`wrangler` も API トークンも使わない。push する前に、Cloudflare が作るのと同じ中身を手元でビルドし、地図が入らないことを確かめる。

コマンドが 0 以外で終わったら、そこで止めて push しない。記録のコミットの本文に止まった所と出力の要点を書く。段の完了は妨げない。

1. コミット済みの中身だけからビルドする。作業ツリーの無視されたファイル（`web/public/maps/` の実地図）を入れないためだ

```bash
rm -rf tmp/deploy && mkdir -p tmp/deploy && git archive HEAD | tar -x -C tmp/deploy
```

続けて、`docs/progress.md` の「配信のビルドのコマンド」を `tmp/deploy` の中で流す（依存の取得を含む）。

2. 成果物に地図が入っていないことを確かめる。次のコマンドが何も出さないこと。出たら push しない

```bash
find tmp/deploy/web/dist -iname '*.ocd' -print
```

続けて、成果物の中の zip（`*.zip`・`*.omstr*`）を `find tmp/deploy/web/dist \( -iname '*.zip' -o -iname '*.omstr*' \) -print` で探し、あれば `unzip -l` で中に `.ocd` が無いことを確かめる。成果物の中の画像と PDF（`*.png`・`*.jpg`・`*.webp`・`*.pdf`）の名前が、`git ls-files web` に同じ名前のファイルとしてあることを確かめる。無い物があれば、ビルドが作った物か（アイコンの生成など）を見て、地図から作った物なら push しない。

大きさとファイルの数も控える。前の段より 10MB 以上増えていたら、`find tmp/deploy/web/dist -size +1M` で増えた物を見て、地図やその変換物でないことを確かめる。Cloudflare Pages は 1 ファイル 25MiB・2 万ファイルまでなので、超えたら要対応にする。

```bash
du -sh tmp/deploy/web/dist && find tmp/deploy/web/dist -type f | wc -l && find tmp/deploy/web/dist -size +25M -print
```

3. 手元で開いて確かめる。`python3 -m http.server <空いたポート> --bind 127.0.0.1 --directory tmp/deploy/web/dist` を Bash の `run_in_background` で起動し、トップ・manifest・Service Worker のファイルが `curl -sS -o /dev/null -w '%{http_code}'` で 200、`/maps/x.ocd` が 404 であること。Playwright（`mcp__plugin_playwright_playwright__browser_navigate` と `browser_console_messages`）でトップを一度開き、コンソールにエラーが出ないこと。終わったらサーバーを止める（`TaskStop`）。落ちたら確かめ役の指摘と同じく直しを頼む
4. 一つ前の push の配信を確かめる（待たない。push の直後ではなく、次の段のこの手順で見る）。`gh api repos/ynitami/omstr-web/commits/<一つ前の完了のコミット>/check-runs --jq '.check_runs[] | {name, conclusion}'` で、CI の `test` と `deploy`、Cloudflare Pages の結果を見る。`deploy` が `success` でなければ、その `details_url` を記録に書いて要対応にする。Cloudflare Pages が `failure` なら、`gh api` の `details_url` を記録に書き、ビルドのコマンドの直しを頼む段（`W0a-fix`）を起こす。本番の URL が `docs/progress.md` にあれば、`curl -sS -o /dev/null -w '%{http_code}'` でトップ・manifest・Service Worker が 200、`/maps/x.ocd` が 404 か本文がトップの `index.html` と同じであること。Cloudflare のプロジェクトがまだ無いうち（check-runs が空）は飛ばす

配信先の URL は、知っている人なら誰でも開ける。実地図を入れないのはそのため。

## 6. 記録

- `docs/progress.md`: 段を「完了」にし、セッションの id、追いついた Swift 版のコミット（X）、完了のコミット、ビルドの大きさとファイルの数、一つ前の配信の結果を書く。段の結果の確かめの件数（1 回目の blocker・major・minor）、段のセッションに直しを頼んだ回数、ゴールプロンプトのレビューの回数（黙って誤る穴の確かめを足したかどうかも）と、ゴールプロンプトの字数も書く。SKILL.md の手順 4 の「品質が落ちたら戻す」はこの件数で判定する。W0a のときは、報告の「全体の決まり」を「全体の決まり」の節に写す
- 計画の「Swift 版の変更の持ち込み」の表: 領域の行を書き直す（追いついたコミット X、正解を作ったコミット）。書き直すのは、この段の領域と、この段で追いつかせた上流の領域。`<段>-sync`・`<段>-fix`・`<段>-1` などは元の段の領域の行を書き直し、自分の行を作らない
- 計画への追記: 報告の「計画への追記」を、計画の該当する段の表か「Swift 版と違えた規則」に写す
- `docs/owner-checks.md`: 報告の「持ち主の確認」と、計画の段の表の「持ち主の確認点」を行にして足す。`tmp/owner-inbox.md` の控えを表に写し、控えを空にする。`<段>-fix` が完了したら、元の行の結果を「直した（<段>-fix、<コミット>）。もう一度確かめてほしい」に書き直す
- 報告の「次の段へ」で、まだ始めていない段に効くものは、`docs/progress.md` のその段の備考に一行で書く
- この段の実機の確認の行の「開き方と操作」に、プレビューの URL（`https://<段の小文字>.o-mastery.pages.dev` の形。実際の形は持ち主が初めて接続したときに `docs/progress.md` に書いたもの）を書く
- `git commit --only` で、書いたファイルだけを 1 つのコミットにする。件名は「Record <段> as done」の形で、本文に確かめた結果（テスト・確かめ役の件数・ブラウザで開いた結果・ビルドの確かめ）と、直しを頼んだ経緯を書く

## 7. PR と CI と main（W0a が完了してから）

5 の 1〜3 がすべて通ったときだけ行う。`git status --short` が空で、HEAD が 6 の記録のコミットであること。force push はしない。push が拒まれたら止めて要対応にし、持ち主に聞く場面 4 として扱う。

1. 段の名前を小文字にしたブランチ（例: `w1`）に push し、PR が無ければ作る。ブランチごとに Cloudflare がプレビューの URL（`<段の小文字>.o-mastery.pages.dev` の形）を作るので、持ち主はその段の時点の版を開ける。PR の本文は `.github/pull_request_template.md` の形で `tmp/stages/<段>-pr.md` に書き、「画面で確かめること」には 6 で `docs/owner-checks.md` に足したこの段の行を写す

```bash
.claude/skills/port-conductor/scripts/push-and-watch-ci.sh <段の小文字> "<段>" tmp/stages/<段>-pr.md
```

2. CI の結果を待つ。1 の push と PR の作成と CI の見張りは、`.claude/skills/port-conductor/scripts/push-and-watch-ci.sh <段の小文字> "<段>" tmp/stages/<段>-pr.md` の 1 本にまとめてあり、Bash の `run_in_background` で流す。CI が終わるとこのタスクが終わり、その知らせで司令塔が起きる。見張りのタスクが動いていない状態で「CI 待ち」と言ってターンを終えない。誰にも起こされず、CI が落ちても止まったままになる（W4b-2 では 1 時間半止まった）。直しのあとに同じブランチへ push するときも、同じスクリプトを使う

3. すべて通ったら、main を早送りで進める。HEAD は PR の先頭と同じコミットなので、GitHub は PR をマージ済みにする。main で CI がもう一度流れ、通ると `deploy` が本番のビルドを頼む

```bash
git push origin main
```

4. 落ちたら main を進めない。`gh run view <実行の id> --log-failed` の要点を記録に控え、SKILL.md の手順 7 の直しの流れで直しを頼む。直しのコミットが入ったら 5 からやり直し、同じブランチに push する（同じ PR で CI が流れ直す）。直しを待つ間に依存しない段を先に進めてよいが、その段の PR も同じ失敗で落ちるので、main は直しが通るまで進まない
