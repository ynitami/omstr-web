# W2d 報告（端末内の保存）

## 引き継ぎ

終わった。区切り 3 まで全部コミットした。完了条件 1〜14 の結果は「完了条件」の節にある。優先 B のうち `file_handlers`、`opt-level` と描く速さの比べ、実際のプロジェクトでの時間は行っていない（「未検証」と「次の段へ」）。

## 持ち込み

| 項目 | 値 |
|---|---|
| 追いついた Swift 版のコミット | cda3f2c |
| 持ち込んだコミット | 無し |
| 持ち込まなかった物 | ux4 |
| 正解を作った元 | 無し（この段では Swift 版を動かさない） |

保存まわりの Swift 版のファイルは、cda3f2c から Swift 版の main（ddcd252）まで変わっていない。上流の取り込みは無い。

## 完了条件

### 結果

| 条件 | 結果 | 根拠 |
|---|---|---|
| 1 Rust のテスト | 満たす | `scripts/test.sh` の中の `cargo test` が通った（616 通過・17 ignore）。始めの名前は全部ある（二行目は何も出さない）。増えた ignore は無い（`tmp/W2d/ignored-diff.txt` が空） |
| 2 画面のテストを消していない | 満たす | 一つ目と二つ目のコマンドは何も出さない。`playwright test --list` の出力は始めの一覧を全部含む。始めに無い行は件数の行（`Total: 90 tests in 13 files`）だけ |
| 3 両方のブラウザ | 満たす | `scripts/test.sh` の中で WebKit と Chromium の両方で通った。受け持ちは下の「確かめ 1〜24 の受け持ち」 |
| 4 わざと壊す | 満たす | 下の「わざと壊した確かめ」。壊した変更はコミットしていない。戻したあとの `scripts/test.sh` が通った |
| 5 範囲の外 | 満たす | 一つ目は 0 で終わる。消した行は 10（下の表）。`omstr-model/src` で変えたのは `forking.rs`・`project_archive.rs`・`project_format.rs` の三つ（`leg_pairs.rs` は変えていない。深い入れ子は移行の前に断る） |
| 6 許した範囲 | 満たす | 何も出さない。`core/Cargo.toml` は変えていない（`serde_json` は `omstr-wasm/Cargo.toml` に足した。`Cargo.lock` は 1 行） |
| 7 全テスト | 満たす | `OMSTR_TEST_OUT="$PWD/tmp/W2d" scripts/test.sh` が 0 で終わった（Rust 616 通過・17 ignore、Playwright WebKit 69 通過・10 skip、Chromium 75 通過・4 skip）。ログは `tmp/W2d/test-sh-4.log`。報告のコミット（a31a4ee）のあとに 2 回流した。1 回目は前の段の `縦通し: 入口から試作を開き、置いて保存し、開き直して書き出す` が WebKit で一度だけ落ちた（`sw.js` の読み込みが「access control checks」で失敗。`tmp/W2d/test-sh-5.log`）。このテストを WebKit で一つずつ 5 回流すと全部通り、2 回目の全テストは 0 で終わった（`tmp/W2d/test-sh-6.log`、数は上と同じ）。そのあと `git status --short` は空。確かめの指摘を直したあとにもう一度流し、0 で終わった（Rust 616 通過・17 ignore、Playwright WebKit 71 通過・12 skip、Chromium 79 通過・4 skip。`tmp/W2d/test-sh-7.log`） |
| 8 告知の一覧 | 満たす | `node scripts/third-party-list.mjs --check` が 0 で終わる。足した依存は `serde_json`（既に `omstr-model` が使っていて、告知の表にある）。11・13 行目の古い文は、`omstr-wasm` が保存形式と zip のために `omstr-model` を使う形に直した |
| 9 配信のビルド | 満たす | `tmp/W2d/deploy.irrYsT` で流した。見本と正解は無い（二つ目は何も出さない）。`projects.html` が `web/dist` にあり、`sw.js` の前もって保存する一覧に入る。新しい部品（`projects-*.js`・`omstr_wasm-*.js`・`underlays-*.js`）も一覧にある。新しいページは、テストごとに `startSwitchableServer(dir, { pagesRedirects: true })` で立てたサーバーで開く（`web/tests/support/projects.ts` の `launchProjects`）。表 2 |
| 10 測った物 | 満たす | 下の表 1〜3 |
| 11 テストの書き写し | 満たす | `docs/test-port/W2d.md` |
| 12 参照用のコピー | 満たす | `git -C tmp/swift/cda3f2c status --short` が空、HEAD は cda3f2c |
| 13 報告の見出し | 満たす | 見出しの確かめが何も出さない |
| 14 コミット | 満たす | 変更は全部コミットした。ブランチは `main` のまま |

### 確かめ 1〜24 の受け持ち

ブラウザの欄の「両方」は WebKit と Chromium。テストの名前は `test(...)` の文字列。

| 番号 | 受け持つテスト | ファイル | ブラウザ |
|---|---|---|---|
| 1 往復 | `Swift 版の版 1〜9 の見本を取り込み、書き出し、取り込み直しても文書が等しい（一つは地図ごと）`・`取り込んだ .omstrz を書き出して取り込み直すと、文書は元のファイルを読んだ物と等しく、地図はバイトで等しい。地図の無い下絵も書き出し直せる`、Rust の `every_swift_sample_survives_import_export_and_import_again`・`an_archive_without_maps_for_its_underlays_reads_with_no_maps`（`import_guards.rs`） | `projects-import.spec.ts` | 両方 |
| 2 開き直し | `取り込んだプロジェクトは、閉じて開き直しても一覧と中身が同じ` | `projects-storage.spec.ts` | 両方 |
| 3 途中で止まる | `自動保存が二つのファイルの間で止まっても、開き直すと最後にきちんと書けた版を読む` | `projects-storage.spec.ts` | 両方 |
| 4 隠れる・閉じる | `変えた直後にページが隠れると、待つ時間の前に書き切る` | `projects-storage.spec.ts` | 両方 |
| 5 古い版・新しすぎる版 | `この段のビルドが書いた置き方の版 1 の見本を入れて開くと、元の入力と同じ文書と地図が読める`・`project.json が古い Swift 版の版のまま端末内にあっても読める`・`読める版より新しい置き方のデータがあると、読まず、書かず、理由を出す` | `projects-layout.spec.ts` | 両方 |
| 6 二つのタブ | `同じプロジェクトを二つのページで開くと書けるのは一つだけで、二つ目が変えても端末に書かない` | `projects-storage.spec.ts` | 両方 |
| 7 上書き保存 | `Chrome では選んだファイルに上書き保存し、開き直しても覚えた handle で同じファイルに書く。許しを聞き直し、断られたら書かない`・`Safari（WebKit）では上書き保存の口を出さず、ダウンロードの書き出しが通る` | `projects-save-file.spec.ts` | 一つ目は Chromium、二つ目は WebKit。WebKit には `showSaveFilePicker` が無い |
| 8 誤りの文 | `壊れたファイルや読めない版を取り込むと、端末に何も足さず、種類ごとに決めた日本語の文を出す` | `projects-import.spec.ts` | 両方 |
| 9 試作のデータ | `v-prototype の試作のデータは、一覧に出ず、取り込んでも変わらない`、既にある `vertical.spec.ts` | `projects-storage.spec.ts` | 両方 |
| 10 Finder の zip | `Finder の形で固め直した .zip を、拡張子でなく中身で見分けて取り込む` | `projects-import.spec.ts` | 両方 |
| 11 元の入力と比べる | 1 の二つのテスト（1 回目を元のバイト列から作った文書と比べる）・`下絵の相対パスはパッケージの親から解き、地図はバイトで等しく、下絵の欄を書き換えない` | `projects-import.spec.ts` | 両方 |
| 12 選んだフォルダの外 | `パッケージの親を選ぶと、それより上を指す ../maps/MAP.ocd は、中の紛らわしい同じ名前のファイルを使わず「無い」になる` | `projects-import.spec.ts` | 両方 |
| 13 ファイル名の比べ方 | `ファイル名は NFC にそろえて比べ、大文字小文字だけが違う名前は一つに決まるときに使う`（両方）・`大文字小文字だけが違うファイルが二つあれば、どちらも選ばず「一つに決められない」とし、完全に一致する名前があればそれを使う`（ページを開かないので Chromium で一度だけ。macOS のディスクは大文字小文字だけが違う二つのファイルを同じフォルダに置けないので、フォルダ選択の解き方を直接呼ぶ） | `projects-import.spec.ts`・`projects-swift-folder.spec.ts` | 左に書いた |
| 14 `.omstr` が二つ | `.omstr が二つあれば、黙って一つを選ばず、両方を別々のプロジェクトとして取り込む` | `projects-import.spec.ts` | 両方 |
| 15 hash と種類 | `下絵の hash が合えば黙って使い、違えば使うかを聞く。足すときも同じ比べをかけ、種類の違うファイルは断る`・`拡張子の違う地図を足すと relativePath のファイル名を足したファイルに替え、書き出した zip の名前と中身が食い違わない` | `projects-import.spec.ts` | 両方 |
| 16 名前を変える | `名前を変えても一覧の名前だけが変わり、project.json のバイト列と大会名は変わらない。知らない付帯のキーは残る` | `projects-storage.spec.ts` | 両方 |
| 17 書き潰し | `上書きする先のファイルがほかで変えられていたら、書き潰さずに知らせる`（大きさが変わる）・`上書きする先のファイルが同じ大きさのまま時刻だけ変わっていても、書き潰さずに知らせる` | `projects-save-file.spec.ts` | Chromium（7 と同じ理由） |
| 18 鍵の受け渡し | `書けるタブを閉じると、読むだけのタブが鍵を受け取り、端末から読み直してから書く` | `projects-storage.spec.ts` | 両方 |
| 19 一覧の操作の鍵 | `別のタブで開いているプロジェクトは一覧から消せず名前も変えられない。開いているタブが消すと戻らない` | `projects-storage.spec.ts` | 両方 |
| 20 置き方の版の鍵 | `開いたあとにほかのタブが置き方の版を上げると、自動保存も名前を変える・消すも書かず、理由を出す`（書くたびに版を読み直し、上がっていたら書かない）。知らないキーを残すことは 16 のテスト。版の鍵の共有と占有は、移行が無い（版 1 だけ）ので動かして確かめていない（「未検証」） | `projects-layout.spec.ts`・`projects-storage.spec.ts` | 両方 |
| 21 版 1 の見本の中身 | 5 の一つ目（文書が元の入力と等しく、地図の sha256 が元の合成の地図と等しい） | `projects-layout.spec.ts` | 両方 |
| 22 失敗を握りつぶさない | `自動保存の失敗は日本語で出て、保存していない状態が残り、次の操作で書き直す`（3 の止め方と、容量が足りない場合を模した `QuotaExceededError`）・`地図を書いている途中で取り込みが止まると、そのプロジェクトは一覧に出ず、端末にも残らない` | `projects-storage.spec.ts` | 両方 |
| 23 書き出したことの記録 | `ダウンロードの書き出しは「始めた」として控え、保存できたと押すまで書き出していない変更の表示を消さない`・`書き出しを始めたあとに変えてから「保存できた」と押しても、書き出していない変更の表示は消さない` | `projects-save-file.spec.ts` | 両方 |
| 24 空の一覧と一般の文 | 1 の一つ目（見本が 10 件あることを確かめてから回す）・`Rust の誤りの全部の種類に、その種類だけの日本語の文がある` | `projects-import.spec.ts`・`projects-messages.spec.ts` | 一つ目は両方、二つ目はページを開かないので Chromium で一度だけ |

取り込みの守りの 1 は、Rust の `import_guards.rs` と、Playwright の `分岐の鎖がとても長いファイルは、ブラウザの WebAssembly の既定のスタックでも落ちずに決めた誤りで断る`（両方）が受け持つ。

### わざと壊した確かめ

壊すたびにビルドし直して受け持つテストを流し、ファイルを元に戻した。出力は `tmp/W2d/break/` にある。

| 壊したもの | 壊し方 | 落ちたテスト |
|---|---|---|
| 新しすぎる版の検査 | `deviceStore.ts` の、読める版より新しければ `newerLayout` を投げる行を消した | `読める版より新しい置き方のデータがあると、読まず、書かず、理由を出す`（両方） |
| 自動保存の書き切り | 新しい世代のファイル名を作らず、今の `project-N.json` に直接書いてから `meta.json` を書く形にした。二つのファイルの間で止まると、文書は新しく、付帯の情報は古いまま食い違う | `自動保存が二つのファイルの間で止まっても、開き直すと最後にきちんと書けた版を読む`（両方） |
| `visibilitychange` と `pagehide` | 両方の受け手を外した。続けて `pagehide` だけを外した | どちらも `変えた直後にページが隠れると、待つ時間の前に書き切る`（両方） |
| 二つのタブの鍵 | 鍵の名前に毎回違う乱数を付け、どのタブも鍵を取れるようにした | `同じプロジェクトを二つのページで開くと書けるのは一つだけで、二つ目が変えても端末に書かない`（両方） |
| 取り込みの守り 2 | `refuse_repeated_or_too_large` を呼ぶ行を消した | `a_manifest_pointing_at_one_entry_twice_is_refused`・`entries_larger_than_a_gibibyte_together_are_refused_before_reading_them` |
| 取り込みの守り 3（版） | `archiveVersion` が 1 より小さいときに断る行を消した | `an_archive_version_below_one_is_refused` |
| 取り込みの守り 3（下絵） | 目録の id が下絵に無いときに断る行を消した | `a_manifest_naming_an_underlay_the_project_does_not_have_is_refused` |
| `relativePath` の起点（`.omstr` そのもの） | 起点を `.omstr` のフォルダにした | 両方で 4: `下絵の相対パスはパッケージの親から解き、地図はバイトで等しく、下絵の欄を書き換えない`・`パッケージの親を選ぶと、それより上を指す ../maps/MAP.ocd は、中の紛らわしい同じ名前のファイルを使わず「無い」になる`・`ファイル名は NFC にそろえて比べ、大文字小文字だけが違う名前は一つに決まるときに使う`・`下絵の hash が合えば黙って使い、違えば使うかを聞く。足すときも同じ比べをかけ、種類の違うファイルは断る` |
| `relativePath` の起点（選んだフォルダの根） | 起点を選んだフォルダの根にした | 両方で 3: 上の一つ目・三つ目・四つ目 |
| 書くたびに置き方の版を読み直す検査（確かめ 20） | `deviceStore.ts` の、版が今の版でなければ `layoutChangedByNewerTab` で断る行を `void found;` に替えた | `開いたあとにほかのタブが置き方の版を上げると、自動保存も名前を変える・消すも書かず、理由を出す`（両方）。projects-layout・storage・save-file・import のほかのテストは全部通った |
| 上書き保存の時刻の比べ（確かめ 17） | `saveHandles.ts` の `writeOver` から `lastModified` の比べを外し、大きさだけを比べた | `上書きする先のファイルが同じ大きさのまま時刻だけ変わっていても、書き潰さずに知らせる`（Chromium） |
| 書き出しのあとの変更（確かめ 23） | 「保存できた」で、いつも書き出していない変更を無しにする形に戻した | `書き出しを始めたあとに変えてから「保存できた」と押しても、書き出していない変更の表示は消さない`（両方） |
| 大文字小文字だけが違う二つのファイル（確かめ 13） | 大文字小文字を区別しない比べで二つ以上見つかっても、一つ目を使う形にした | `大文字小文字だけが違うファイルが二つあれば、どちらも選ばず「一つに決められない」とし、完全に一致する名前があればそれを使う` |

再帰の `visit` が 1 MiB のスタックで溢れることは、区切り 1 で直す前に確かめた（`tmp/W2d/break-recursive-visit.txt`）。

### 消した行（`src` の 10 行）

| 行 | ファイル | 理由 |
|---|---|---|
| 再帰の `visit` の本体の 8 行（引数の `id: &ForkID`、枝ごとに内側の分岐を呼ぶ 4 行、印と並びに足す 2 行） | `core/crates/omstr-model/src/forking.rs` | 取り込みの守りの 1。自前のスタックで回す形に書き直した。並べる順と誤りは同じで、既にあるテストは変えずに通る |
| `use std::collections::{BTreeMap, HashMap};` | `core/crates/omstr-model/src/project_archive.rs` | 同じ項目を二度指す目録を断るために `HashSet` を足した `use` に替えた |
| `use crate::forking::{referenced_forks, ForkingError};` | `core/crates/omstr-model/src/project_format.rs` | 入れ子の深さを数えるために `Fork` を足した `use` に替えた |

前の段の公開の関数の形は変えていない。足したのは `ForkCatalog::nesting_depth` と、誤りの variant（`ForksNestedTooDeeply`・`InvalidArchiveVersion`・`RepeatedEntry`・`TooLargeInTotal`・`UnknownUnderlay`）。

### 表 1 WebAssembly の大きさ

配信の `omstr_wasm_bg-*.wasm`。gzip は `gzip -9`。`opt-level` の比べは、fdff182 の中身で、`opt-level` ごとに `core/target` を分けて wasm だけを作り直して測った（`tmp/W2d/pkg-head-opt-*`）。三つとも同じ口（`relink_underlay` を含む）を持つ。初めに測った `s`・`z`（`tmp/W2d/pkg-opt-*`）は `relink_underlay` を足す前の中身だったので、測り直した。

| 物 | 生の大きさ | gzip |
|---|---|---|
| 始め（a8ac5ef） | 752,872 B | 303,184 B |
| 今（`opt-level = 3`、選んだ物） | 1,748,427 B（始めの 2.32 倍） | 648,921 B（2.14 倍） |
| `opt-level = "s"` | 2,312,907 B | 611,496 B |
| `opt-level = "z"` | 2,506,825 B | 609,968 B |

増えたのは、`omstr-wasm` が保存形式（版 1〜9 の移行を含む）と zip の読み書きのために `omstr-model` の `ProjectFormat`・`ProjectArchive` と `serde_json` を呼ぶようになったため。埋め込んだ JSON のデータは入っていない。始めの 2 倍を超えたので `s`・`z` を測ったが、生の大きさがかえって 32〜43% 大きくなり、gzip で 6% 小さくなるだけだった。描く速さ（`web/bench.html`）の比べは優先 B で、行っていない。`3` のままにした。

### 表 2 配信の成果物

| 物 | 始め（a8ac5ef） | 今 |
|---|---|---|
| ファイルの数 | 19 | 23 |
| 大きさの合計 | 7,883,122 B | 8,932,567 B |
| `du -sk` | 7,744 KB | 8,780 KB |

増えたファイルは `projects.html`、`assets/projects-*.js`（37,179 B）、`assets/omstr_wasm-*.js`（13,557 B）、`assets/underlays-*.js`（389 B）。後の二つは、wasm の読み込みを新しいページと Worker が分け合うために Vite が切り出した部品。どれも `sw.js` の一覧にある。

### 表 3 自動保存の時間（取り込みの守りの 4）

合成の文書（Swift 版の版 9 の見本に、コントロール 1,000 とコース 100 を足した物。project.json は 382,141 B）を、ページの中の wasm で `ProjectFile::project_json`（書くたびに読み直して比べる確かめを含む）に通した。1 回空回しをしてから 3 回測った中央値。測り方は `web/tests/projects-autosave-timing.spec.ts`（`OMSTR_MEASURE_AUTOSAVE=1` のときだけ流す）、結果は `tmp/W2d/autosave-timing/`。

| ブラウザ | 3 回 | 中央値 |
|---|---|---|
| Chromium | 5.8 ms・5.0 ms・4.6 ms | 5.0 ms |
| WebKit | 6 ms・5 ms・4 ms | 5 ms |

50 ms を大きく下回るので、読み直して比べる確かめは替えていない。WebKit の値が整数なのは、`performance.now()` の分解能が粗いため。

## Swift 版と Web 版の対応

| Swift 版 | 所 | Web 版 |
|---|---|---|
| `autosavesInPlace` が true | `ProjectDocument.swift` | 変えてから 1.5 秒待って端末内（OPFS）に書く。ページが隠れたとき（`visibilitychange` の hidden）と `pagehide` では待たずに書く（`web/src/storage/autosave.ts`） |
| `read(from:ofType:)` | 同上 | 取り込み。`.omstrz` と `.zip` は中身で見分けて `ProjectArchive::read`、Swift 版のフォルダは `ProjectFormat::decode`（版 1〜9）。どちらも Worker の中の wasm で読む（`web/src/workers/projectFiles.ts`） |
| `write(to:…)` を `.atomic` で書く | 同上 | 世代の番号を付けた `project-N.json` を書き切ってから、付帯の情報（`meta.json`）の指し先を替える。取り込みは `meta.json` を最後に書いて確定する（`web/src/storage/deviceStore.ts`） |
| 元のファイルへの保存 | `NSDocument` の既定 | Chrome・Edge の「上書き保存」（File System Access）。覚えた handle は IndexedDB に置く。端末内への自動保存とは別で、利用者が押したときだけ元のファイルに書く |
| ほかで変えられたファイルを書き潰さない | `NSDocument` の既定 | 上書きの前に `getFile()` の `lastModified` と大きさを、前に書いたときの控えと比べる。違えば書かずに知らせる |
| `revert(toContentsOf:ofType:)` | `ProjectDocument.swift` | 移していない。Web 版には保存した版に戻す操作がまだ無い。取り消しと合わせて編集の画面の段に回す |
| `model.rebasePaths(to:)`（書く先に合わせて下絵のパスを直す） | 同上 | 移していない。端末内には下絵のパスを書き換えずに置き、地図はバイト列で持つので、書く先で直す要が無い |
| 同じ書類を二つの窓で開かない | `NSDocumentController` の既定 | Web Locks のプロジェクトごとの鍵。二つ目のタブは読むだけで開き、鍵を受け取ったら端末から読み直してから書く |

窓とメニュー（`ProjectWindowController.swift`・`ProjectDocumentController.swift`・`AppDelegate.swift` のメニューと最近使った書類）は移していない。Web 版では新しいページ `projects.html` の一覧と押しボタンがその役をする。

## ux4 を外した所

無し。保存まわりのファイルは ux4 のどのコミットも触らない。この段には書き写すテストも正解も無い。

## 推奨案で決めたこと

| 論点 | 決めたこと | 採らなかった案と理由 |
|---|---|---|
| 保存の境界の形 | `ProjectStore`（一覧・作る・読む・地図を読む・文書を保存・付帯の情報を書く・地図を置く・消す）。OPFS の実装と、OPFS が使えないときのメモリの中の実装の二つ | IndexedDB の実装も作る案。持続するコンテキストの WebKit でも OPFS が動いたので、要らない |
| 端末内の置き方 | `omstr/layout.json`（`layoutVersion: 1`）と `omstr/projects/<id>/` に `meta.json`・`project-N.json`・`maps/map-<id を URL の形に符号化した名前>` | `.omstrz` のまま置く案。自動保存のたびに地図ごと zip を作り直すことになる |
| 途中で止まっても壊れない書き方 | 新しい世代のファイルを書き切ってから `meta.json` の指し先を替え、古い世代を消す。取り込みは `meta.json` を最後に書き、それが無いフォルダは一覧に出さず、開くときに掃除する | 一つのファイルに全部まとめて書く案。地図が大きいと毎回の書き込みが重い |
| 置き方の版と移行の規則 | 版の数を一つ持ち、読める版より新しければ読まず書かない。古ければ移行の列を順に当て、最後に版を書く。移行は版の鍵を占有で取り、ふだんの読み書きは共有で取る。書くたびに版を読み直し、ほかのタブが上げていたら書かない | 版をプロジェクトごとに持つ案。置き方の全体（フォルダの名前）を変えるときに使えない |
| 自動保存の待つ時間 | 1.5 秒。隠れたときと閉じるときは待たない | 変えるたびに書く案。文字を打つたびに書くことになる |
| 二つのタブの扱い | プロジェクトごとの Web Locks の鍵を、書けるタブが開いている間持つ。二つ目は読むだけで開き、鍵を待つ。一覧の消す・名前を変えるは、鍵が空いているときだけ行う | BroadcastChannel で知らせ合う案。閉じたタブの鍵を確実に放せない |
| 促す規則 | 書き出していない変更がある間、一覧と開いたプロジェクトに「書き出していない変更があります」を出す。ダウンロードで書き出したときは「始めた」と控え、「書き出したファイルを保存できた」を押すまで表示を消さない。書き出しを始めたあとに変えていれば、押しても表示を残す（書き出した時刻は始めた時刻にする）。上書き保存と「別の名前で保存」で書き終えたときだけ書き出したことにする。初めて取り込んだときに `navigator.storage.persist()` を頼み、結果をページに出す | 決まった間隔で窓を出して促す案。編集の画面が無い今は、表示で足りる |
| 誤りの文の表 | Rust は `_` の無い `match` で種類の名前（`project.*`・`archive.*`・`encode.*`・`archiveWrite.*`）を返し、`web/` は `satisfies Record<種類, …>` で種類ごとに文を持つ。端末内の保存の誤りは DOMException の名前から種類を決める | Rust で日本語の文を作る案。文言を変えるたびに wasm を作り直すことになる |
| 取り込みの守りの上限 | 分岐の入れ子は 100 段まで。zip の中の地図の合計は 1 GiB まで（1 ファイルの上限と同じ値） | `leg_pairs` の再帰を書き直す案。尾と輪郭の扱いが細かく、実際のプロジェクトの入れ子は数段 |
| `opt-level` | `3` のまま | `s`・`z`。生の大きさがかえって 32〜43% 大きくなり、gzip で 6% 小さくなるだけだった（下の表 1）。描く速さは比べていない |
| `.omstr` が二つ以上 | 全部を別々のプロジェクトとして取り込む | 利用者に選ばせる案。選ぶ画面が要り、取り込み直せば同じになる |
| 下絵の hash | 自動で見つけた地図にも、あとで足した地図にも同じ比べをかける。一致すれば黙って使い、違えば使うかを聞く。拡張子から決まる種類が下絵の種類と違えば断る | 違えば断る案。Swift 版は範囲が同じなら hash が違っても読めたとする |
| 足した地図の `relativePath` | フォルダの部分を残してファイル名を足したファイルに替え、`bookmark` を空にする。`contentHash` は残す | 書き換えない案。拡張子が違うと、書き出した zip の名前と中身が食い違う |
| 取り込んだときの書き出しの印 | `.omstrz` からは「書き出した後の変更はない」、Swift 版のフォルダからは「書き出していない変更がある」 | どちらも「ある」にする案。`.omstrz` は手元にそのファイルがある |

## 持ち主の確認

### 1. 数日使ってもデータが残るか

1. PC の Chrome で、W2d のプレビューの `/projects.html` を開く（URL の形は司令塔が push のあとに確かめる。入口の「プロジェクトの一覧を開く」からも行ける）。
2. Swift 版のプロジェクトのフォルダ（`.omstr` と地図のファイルが入った親のフォルダ）を「Swift 版のプロジェクト」で選ぶか、`.omstrz` を「omstr のファイル」で選ぶ。地図が見つからなかった下絵は、開いたプロジェクトの「下絵」の欄に「地図が無い」と出る。
3. ページの上に出る「端末内のデータを守る設定（永続化）」の結果を控える。
4. タブを閉じ、翌日以降に開き直して、一覧と中身（大会名・コースの数・下絵の地図の有無）が残っているかを見る。
5. ホーム画面のアプリ（PWA）として入れた場合と、入れない場合の両方で確かめる。
6. Safari でも同じことをする。Safari は 7 日使わないと消すことがあるので、7 日より短い間を空ける。

セッションが確かめた所: Playwright の持続するコンテキスト（WebKit と Chromium）で、閉じて開き直したあとに一覧と中身が同じこと。日をまたいだ保持、PWA、`persist()` が true になる場合は確かめていない。

### 2. 上書き保存

1. Chrome か Edge で、「書き出す（ダウンロード）」で `.omstrz` をダウンロードし、「書き出したファイルを保存できた」を押す。
2. 「ファイルを開く（上書き保存できる形で）」でそのファイルを開き直す（または「別の名前で保存」で保存先を選ぶ）。
3. プロジェクトの名前を変えるなどして（編集の画面はまだ無い）、「上書き保存」を押す。初めてのときはブラウザが書き込みの許しを聞く。
4. Finder でそのファイルの更新時刻が変わったこと、取り込み直して中身が変わっていることを見る。
5. ブラウザを開き直してからもう一度「上書き保存」を押し、許しを聞き直されてから書けることを見る。
6. 上書きの前に Finder でそのファイルを別の物に置き換え、「上書き保存」で「ほかで変えられています」と出て書かないことを見る。

セッションが確かめた所: Chromium で `showSaveFilePicker` を端末内（OPFS）のファイルを返す物に差し替え、上書き・開き直したあとの handle・許しの聞き直し（許す・断る）・書き潰しの検査を確かめた。実際のファイルの窓と、本物の許しの窓は通していない。名前を変えるだけでは project.json が変わらないので、手順 3 で中身の変化を見るには編集の画面（W4a）が要る。今は更新時刻で見る。

### 3. Finder の「圧縮」

1. 書き出した `.omstrz` の拡張子を `.zip` に変えて Finder で展開する。
2. 展開したフォルダを Finder の「圧縮」で `.zip` にする。
3. その `.zip` を「omstr のファイル」で取り込み、大会名と下絵の地図が元と同じかを見る。

セッションが確かめた所: `ditto -c -k --sequesterRsrc --keepParent` で作った既にある見本（`fixtures/project-zip/ditto-keep-parent.zip`）を `.zip` の名前のまま取り込めることを、両方のブラウザで確かめた。Finder そのものは通していない。

### 4. 促す表示

1. 取り込んだあとの一覧と、開いたプロジェクトに出る「書き出していない変更があります」の表示と、ページの上の永続化の結果の文を読む。
2. 「書き出す（ダウンロード）」でダウンロードしたあと、表示が「書き出しを始めましたが、保存できたかは確かめていません」に変わり、「書き出したファイルを保存できた」を押すと消えることを見る。
3. 文が分かりやすいか、出る場所が目に入るかを見る。

セッションが確かめた所: 表示の文と、書き出しの記録の変わり方を Playwright で確かめた。分かりやすさは確かめていない。

## 計画への追記

- X を cda3f2c にし、ux4 を戻さなかった。保存まわりの Swift 版のファイルは ux4 のどのコミットも触らず、この段には書き写すテストも正解も無い。
- 端末内の置き方（後の段が守ること）:
  - OPFS の根の `omstr/` に置く。`omstr/layout.json` の `layoutVersion` が置き方の版で、今は 1。プロジェクトは `omstr/projects/<id>/` に `meta.json`（付帯の情報）・`project-<世代>.json`（Swift 版の版 9 の project.json と同じバイト列の形）・`maps/map-<下絵の id を encodeURIComponent した名前>` を置く。
  - 書くときは新しい世代のファイルを書き切ってから `meta.json` の指し先を替える。取り込みは `meta.json` を最後に書く。`meta.json` の無いプロジェクトのフォルダは書きかけとして扱い、一覧に出さない。
  - `meta.json` を書き直すときは、知らないキーを残す。後の段が付帯の情報にキーを足すときは、版を上げずに足してよい（古いコードが残す）。
  - 置き方を変える段は `layoutVersion` を上げ、`web/src/storage/deviceStore.ts` の移行の列に、一つ前の版から移す関数を足す。移行は Web Locks の `omstr-layout` を占有で取って行い、最後に `layout.json` を書く。ふだんの読み書きは同じ鍵を共有で取り、書くたびに版を読み直して、上がっていたら書かない。読める版より新しい置き方は、読まず書かない。
  - 版 1 の見本 `web/tests/fixtures/device-layout-v1/` は、後の段で作り直さない。版 1 を読めることの確かめの元なので、置き方を変えても、この見本から移行して読めることを確かめる。
- 「Swift 版は読み、Rust は断る形」（W2a-1 の行。整数の欄の `10000.0`、値を持つ enum のオブジェクトに混じったケース名でないキー、使わないキーの不正な値、余りのビットが 0 でない base64 の `bookmark`）は断ることにした。`core/crates/omstr-model/tests/import_guards.rs` が見本で固定し、画面では「omstr が書かない形が含まれている」の文を出す。
- Swift 版と違えた規則:
  - 分岐の入れ子は 100 段までにした。それより深い project.json は、移行の前に生の forks を数えて `ForksNestedTooDeeply` で断る。Swift 版は上限を持たない（深いとスタックが溢れる）。実際のプロジェクトの入れ子は数段。`ProjectFormat::encode` はこの上限を確かめないので、101 段の文書は保存できても開き直せない。分岐を編集する段（W3c）は、100 段を超える入れ子を作らせない（または `encode` で断る）。
  - zip の中の地図の合計を 1 GiB までにし、同じ項目を二度指す目録、`archiveVersion` が 1 より小さい目録、下絵に無い id を持つ目録を断る。
  - 自動保存は端末内（OPFS）に書き、元のファイルには利用者が「上書き保存」を押したときだけ書く。Swift 版は元のファイルそのものに自動保存する。ブラウザは元のファイルに黙って書けないため。
  - 下絵の hash の比べ: Swift 版は範囲が同じなら hash が違っても読めたとし、hash は範囲が変わったときの見分けに使う（`DocumentModel.swift` 228〜234 行）。Web 版は取り込みのときに範囲を読まないので、hash だけで比べる。自動で見つけた地図にも、あとで足した地図にも同じ比べをかけ、違えば使うかを聞く。拡張子から決まる種類が下絵の種類と違えば断る。
  - 足した地図の `relativePath` は、フォルダの部分を残してファイル名を足したファイルに替え、`bookmark` を空にする。Swift 版の relink は足したファイルへの相対パスと bookmark に書き換える。Web 版にはファイルの場所が分からないので、ファイル名だけを替える。
  - 上書き保存の書き潰しの検査は、前に書いたときの `lastModified` と大きさで見分ける。Swift 版（NSDocument）は更新時刻で見分ける。
- 試作の `v-prototype/` は残し、一覧に出さない。捨てるのは `vertical.html` を置き換える W4a。

## 次の段へ

- W4a: 編集の画面から自動保存の口（`ProjectSession` の文書を変える口と `Autosaver`）につなぐこと。今はテスト用の口 `window.omstrProjectsTesting.changeEventName` だけが文書を変える。W3 の編集が作った文書を wasm の `ProjectFile` に渡す口（`Event` を丸ごと置き換える口か、変わったことを知らせる口）はまだ無いので、W4a が足す。`vertical.html` と `v-prototype/` の片付け。下絵の状態（無い・読めない）の画面と、欠けた地図を足す口を編集の画面に移すこと。`revert`（保存した版に戻す）と取り消し。
- WM: iOS のホーム画面のアプリと Safari のタブがデータを共有しないこと（V の報告）。共有シートでの書き出し。iPad では File System Access が無いので、書き出しはダウンロードか共有シートになる。
- W6・WX: 置き方の版を上げるときの決まり（「計画への追記」）。版 1 は移行の列が空なので、移行の列そのものを動かす確かめと、移行の途中で止まったときの確かめは、置き方を初めて上げる段で足す。
- 優先 B の残り: manifest の `file_handlers`（Chromium で `.omstrz` をこのアプリで開く）。`opt-level` と描く速さの比べ。`OMSTR_MAPS_DIR` の実際のプロジェクトでの取り込みと書き出しの時間。
- 範囲の外で見つけたこと:
  - WebKit の持続するコンテキストは、プロファイルのフォルダが違っても OPFS を origin ごとに共有し、閉じたあとも `~/Library/WebKit/org.webkit.Playwright/WebsiteData/Default/` に残す。固定のポートの preview（`localhost:4273`）で流すテストは、前の実行のデータを見る。この段のテストはテストごとに別のポートのサーバーを立て、開くときと閉じるときに空にする。前の段の `vertical.spec.ts` は固定のポートを使うので、ほかの物がそのポートの `v-prototype/` に書くと落ちる（この段の作り始めに書いた物を、ブラウザの API で消して直した）。
  - `README.md` の `omstr-model` の行に「`omstr-wasm` は下絵の関数のために、下絵の型と座標の型だけを使う」とあるが、今は保存形式と zip も使う。この段の許した変更は「行を足すだけ」なので直していない。

## 未検証

| 項目 | 埋めるのに要る物 |
|---|---|
| 実際の Chrome・Edge での上書き保存（本物のファイルの窓と許しの窓、ブラウザを開き直したあとの `prompt`） | 持ち主の確認の 2 |
| 日をまたいだ保持、PWA、`persist()` が true になる場合、Safari の 7 日の決まり | 持ち主の確認の 1 |
| 容量が本当に足りないときの振る舞い | 容量の小さい端末。テストでは `QuotaExceededError` を投げる口で模した |
| Finder の「圧縮」が作る zip | 持ち主の確認の 3 |
| `pagehide` の中の非同期の書き込みを、ブラウザが本当に閉じる前に終えるか | 実機でタブを閉じる確かめ。テストは `pagehide` を起こして、待つ時間の前に書き切ることを確かめた |
| 置き方の版の鍵（移行は占有、読み書きは共有）を動かす確かめ | 版 1 には移行が無い。置き方を初めて上げる段。書くたびに版を読み直して断ることは、テストで確かめた |
| 読むだけのタブが、書けるタブの書き換えの途中で古い世代を読む競合 | 推測で、確かめていない。読むだけのタブは読み直すときに `meta.json` の指し先を読むが、指し先を読んだあとに古い世代が消されると読めない。起きたら読み直しを一度やり直す形にする |
| `opt-level` を替えたときの描く速さ | 優先 B。`web/bench.html` の自動計測を 3 通りで流す |
| 実際のプロジェクトでの取り込みと書き出しの時間 | `OMSTR_MAPS_DIR` が無かった |
| 前の段の `vertical.spec.ts` が全テストの中で WebKit で一度だけ落ちた（`sw.js` が「access control checks」で読めない）原因 | 一度きりで、一つずつ 5 回流すと通った。固定のポートの preview を WebKit の持続するコンテキストどうしで同時に使うことと関わるかは確かめていない。続けて起きるなら、テストごとにポートを分ける |
| 一覧の描き直しが重なって同じ項目が二度並ぶ不具合の確かめ | 直した。重なりは負荷が高いときの WebKit でだけ起き、決まって起こすテストを書けなかったので足していない。往復のテスト（20 件を数える）が負荷の高いときに落ちていた |

## テストの書き写し

`docs/test-port/W2d.md` に書いた。割り当てた Swift 版のテストファイルは無い。Swift 版の保存の振る舞い（自動保存・`read`・`write`・書き潰さない・二つの窓）を受け持つ Web 版のテストを表にした。`revert` は受け持つテストが無く、編集の画面の段に回した。

## コミット

| 件名 | 変更ファイル |
|---|---|
| Guard project imports and expose project files to WebAssembly | `THIRD_PARTY_NOTICES.md`、`core/Cargo.lock`、`core/crates/omstr-model/src/{forking,project_archive,project_format}.rs`、`core/crates/omstr-model/tests/import_guards.rs`、`core/crates/omstr-wasm/{Cargo.toml,src/lib.rs,src/project_file.rs,tests/project_file.rs}` |
| Keep projects on the device and exchange them as files | `web/index.html`、`web/projects.html`、`web/src/heavy/protocol.ts`、`web/src/projects/main.ts`、`web/src/storage/*.ts`（13 ファイル）、`web/src/workers/{heavyWorker,projectFiles}.ts`、`web/tests/fixtures/device-layout-v1/*`、`web/tests/projects-{autosave-timing,import,layout-sample,layout,messages,save-file,storage}.spec.ts`、`web/tests/support/{largeProject,layoutSample,projects,zipFiles}.ts`、`web/tsconfig.json`、`web/vite.config.ts` |
| Report W2d | `docs/reports/W2d.md`、`docs/test-port/W2d.md` |
| Record the final test runs in the W2d report | `docs/reports/W2d.md` |
| Pin the layout recheck and keep the reminder after later changes | `web/src/projects/main.ts`、`web/src/storage/projectSession.ts`、`web/tests/projects-{layout,save-file,storage,swift-folder}.spec.ts` |
| Update the W2d report after the check | `docs/reports/W2d.md`、`docs/test-port/W2d.md` |
