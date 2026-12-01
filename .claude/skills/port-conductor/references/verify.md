# 段が終わったときの確かめ、配信用のビルド、記録

段が動いていない（セッションが手を止めた）ことを確かめてから始める。どこかで落ちたら、SKILL.md の手順 7 の直しの流れに移る。テストは一度に一組だけ流し、並列はコア数の半分まで。

## 1. コミットと作業ツリー

- `docs/progress.md` に書いた起こしたときのコミットから HEAD までに、段のコミットがある
- `git status --short` が空（`tmp/` は無視される）。`docs/owner-checks.md` だけが変わっていれば、持ち主の書き込みとみなして差分を `tmp/owner-inbox.md` に控え、`git checkout -- docs/owner-checks.md` で戻してから続ける（6 の記録で表に写す）
- 段が `../omstr` を変えていない: `tmp/stages/<段>-omstr-before.txt` と今の形を比べる。問題にするのは、増えた worktree のうち場所が omstr-web か `tmp/` の下を指すもの、増えたブランチのうち名前に段の名前か `port` を含むもの、増えた stash だけ。持ち主の Swift 版の作業（ほかの worktree・ブランチ・コミット）は見ない

## 2. テスト

- `docs/progress.md` の「全体の決まり」にある全テストのスクリプトを流す（W0a のときは、報告の「全体の決まり」にあるもの）。「知られた失敗」のほかに落ちるテストが無いこと
- 流したあと、`git status --short` がまだ空であること。生成物が残ったら、`.gitignore` に足すよう段のセッションに直しを頼む（知らない変更として扱わない）
- 段のゴールプロンプトの完了条件のうち、コマンドで判定できるものを自分で流す
- 落ちたテストは出力の要点を控える

## 3. 確かめ役

テストが流れ終わってから、`review-prompts.md` の「段の結果の確かめ役」に頼む。blocker と major は直しを頼む対象にする。指摘は、根拠を自分で開いて確かめてから渡す。

## 4. iPad のシミュレーターで一度開く（画面に触る段だけ）

このセッションが最初のターンでシミュレーターの `attach` に通っているときだけ行う（SKILL.md の手順 0）。それ以外は飛ばし、記録のコミットの本文にそう書く。

`docs/progress.md` の「全体の決まり」の開発サーバーの起動のコマンドを、Bash の `run_in_background` で起動する。`mcp__Claude_Code_iOS_Simulator__control` で iPad を `attach` し、`open_url` で `http://localhost:<port>/` を開き、段の流れの入口を一度 `screenshot` で見る。終わったら起動した開発サーバーを止める（`TaskStop`）。崩れていれば確かめ役の指摘と同じく直しを頼む。

## 5. 配信用のビルド（W0a が完了してから）

司令塔は Cloudflare にログインせず、配信もしない。`wrangler login` も API トークンも使わない。配信は持ち主が、ここで確かめたビルドをダッシュボードから上げる。

コマンドが 0 以外で終わったら、そこで止め、記録のコミットの本文に止まった所と出力の要点を書く。段の完了は妨げない。

1. コミット済みの中身だけからビルドする。作業ツリーの無視されたファイル（`web/public/maps/` の実地図）を入れないためだ

```bash
rm -rf tmp/deploy && mkdir -p tmp/deploy && git archive HEAD | tar -x -C tmp/deploy
```

続けて、`docs/progress.md` の「配信のビルドのコマンド」を `tmp/deploy` の中で流す（依存の取得を含む）。

2. 成果物に地図が入っていないことを確かめる。次のコマンドが何も出さないこと。出たら 3 へ進まない

```bash
find tmp/deploy/web/dist -iname '*.ocd' -print
```

続けて、成果物の中の zip（`*.zip`・`*.omstr*`）を `find tmp/deploy/web/dist \( -iname '*.zip' -o -iname '*.omstr*' \) -print` で探し、あれば `unzip -l` で中に `.ocd` が無いことを確かめる。成果物の中の画像と PDF（`*.png`・`*.jpg`・`*.webp`・`*.pdf`）の名前が、`git ls-files web` に同じ名前のファイルとしてあることを確かめる。無い物があれば、ビルドが作った物か（アイコンの生成など）を見て、地図から作った物なら 3 へ進まない。

大きさとファイルの数も控える。前の段より 10MB 以上増えていたら、`find tmp/deploy/web/dist -size +1M` で増えた物を見て、地図やその変換物でないことを確かめる。ダッシュボードから上げられるのは 1 ファイル 25MiB・1000 ファイルまでなので、超えたら要対応にする。

```bash
du -sh tmp/deploy/web/dist && find tmp/deploy/web/dist -type f | wc -l && find tmp/deploy/web/dist -size +25M -print
```

3. 手元で開いて確かめる。`python3 -m http.server <空いたポート> --bind 127.0.0.1 --directory tmp/deploy/web/dist` を Bash の `run_in_background` で起動し、トップ・manifest・Service Worker のファイルが `curl -sS -o /dev/null -w '%{http_code}'` で 200、`/maps/x.ocd` が 404 であること。Playwright（`mcp__plugin_playwright_playwright__browser_navigate` と `browser_console_messages`）でトップを一度開き、コンソールにエラーが出ないこと。終わったらサーバーを止める（`TaskStop`）。落ちたら確かめ役の指摘と同じく直しを頼む
4. 確かめたビルドを残す。持ち主がその段の時点の版を上げられるようにするためだ

```bash
rm -rf tmp/deploy-ready/<段> && mkdir -p tmp/deploy-ready/<段> && cp -R tmp/deploy/web/dist tmp/deploy-ready/<段>/dist
```

5. この段の実機の確認の行の「開き方と操作」に、`/Users/yuki56/ghq/github.com/ynitami/omstr-web/tmp/deploy-ready/<段>/dist` を上げてから開くことを書く（上げ方は `docs/owner-checks.md` の「配信のしかた」）

上げた先の URL は、知っている人なら誰でも開ける。実地図を入れないのはそのため。

## 6. 記録

- `docs/progress.md`: 段を「完了」にし、セッションの id、追いついた Swift 版のコミット（X）、完了のコミット、配信用のビルドの結果（大きさ・ファイルの数）を書く。W0a のときは、報告の「全体の決まり」を「全体の決まり」の節に写す
- 計画の「Swift 版の変更の持ち込み」の表: 領域の行を書き直す（追いついたコミット X、正解を作ったコミット）。書き直すのは、この段の領域と、この段で追いつかせた上流の領域。`<段>-sync`・`<段>-fix`・`<段>-1` などは元の段の領域の行を書き直し、自分の行を作らない
- 計画への追記: 報告の「計画への追記」を、計画の該当する段の表か「Swift 版と違えた規則」に写す
- `docs/owner-checks.md`: 報告の「持ち主の確認」と、計画の段の表の「持ち主の確認点」を行にして足す。`tmp/owner-inbox.md` の控えを表に写し、控えを空にする。`<段>-fix` が完了したら、元の行の結果を「直した（<段>-fix、<コミット>）。もう一度確かめてほしい」に書き直す
- 報告の「次の段へ」で、まだ始めていない段に効くものは、`docs/progress.md` のその段の備考に一行で書く
- `git commit --only` で、書いたファイルだけを 1 つのコミットにする。件名は「Record <段> as done」の形で、本文に確かめた結果（テスト・確かめ役の件数・シミュレーター・配信用のビルド）と、直しを頼んだ経緯を書く
