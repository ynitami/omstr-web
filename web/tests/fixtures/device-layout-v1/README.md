# 端末内の置き方の版 1 の見本

W2d のビルドが OPFS の `omstr/` に書いた物を、バイトを変えずに写した見本。`web/tests/projects-layout.spec.ts` が、これを OPFS に入れてから今のビルドで開き、読めることを確かめる。後の段が置き方の版を上げても、この見本が読めることを守るテストとして残す。見本は作り直さず、変えない。

## 作り方

`web/tests/projects-layout-sample.spec.ts` の「置き方の版 1 の見本を書き出す」を、`OMSTR_WRITE_LAYOUT_SAMPLE=1` を付けて Chromium で流した。テストは次の操作をし、OPFS の `omstr/` の全部のファイルをこのフォルダに書く。

1. 新しいプロファイルで `projects.html` を開く
2. Swift 版のフォルダの見本（`web/tests/support/projects.ts` の `swiftFolder`）を取り込む。中身は次の三つ
   - `root/proj/sample.omstr/project.json`: `fixtures/project-format/input/format-v9/sample.omstr/project.json`
   - `root/maps/MAP.ocd`: `fixtures/ocad/synthetic-without-text.ocd`（合成の地図）
   - `root/proj/photo.jpg`: `fixtures/underlay/image-b.jpg`（合成の画像）
3. 下絵 `underlay-map` の `contentHash`（`sha256:0000`）が地図と違うと聞かれるので、使うと答える

```bash
OMSTR_WRITE_LAYOUT_SAMPLE=1 OMSTR_TEST_OUT="$PWD/../tmp/W2d" ./node_modules/.bin/playwright test tests/projects-layout-sample.spec.ts --project=chromium
```

（`web/` で流す。今の見本を上書きするので、置き方の版 1 の見本を作り直すときには使わない。新しい版の見本は別のフォルダに作る。）

## 中身

| 場所 | 中身 |
|---|---|
| `omstr/layout.json` | 置き方の版（`layoutVersion` が 1） |
| `omstr/projects/13ae52b4-845c-48e7-a33b-5cb23c66608d/meta.json` | Web 版だけの付帯の情報（一覧の名前・時刻・書き出しの状態・地図のファイル名・要約） |
| `omstr/projects/13ae52b4-845c-48e7-a33b-5cb23c66608d/project-1.json` | `ProjectFormat::encode` のバイト列（版 9） |
| `omstr/projects/13ae52b4-845c-48e7-a33b-5cb23c66608d/maps/map-underlay-map` | `fixtures/ocad/synthetic-without-text.ocd` と同じバイト列 |
| `omstr/projects/13ae52b4-845c-48e7-a33b-5cb23c66608d/maps/map-underlay-photo` | `fixtures/underlay/image-b.jpg` と同じバイト列 |
