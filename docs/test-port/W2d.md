# W2d のテストの書き写し

W2d に割り当てた Swift 版のテストファイルは無い。書き写したメソッドも、保留したメソッドも無い。

Swift 版の保存は `NSDocument`（`Sources/OmstrApp/Document/ProjectDocument.swift`）に任せていて、保存そのものを確かめる Swift のテストは無い。`OmstrAppTests` の多くのクラスは `ProjectDocument` を作るが、それは画面の操作の確かめの足場で、保存の振る舞いを確かめてはいない。それらは元の割り当て（W3a〜W5b）のままにする。

Swift 版の参照は cda3f2c。保存まわりのファイルは cda3f2c から Swift 版の main（ddcd252）まで変わっていない。

## Swift 版の保存の振る舞いと、受け持つ Web 版のテスト

| Swift 版の振る舞い | 所 | Web 版で受け持つテスト | ファイル |
|---|---|---|---|
| `autosavesInPlace` が true（変えると、利用者が保存を押さなくても元の場所に書く） | `ProjectDocument.swift` | `取り込んだプロジェクトは、閉じて開き直しても一覧と中身が同じ`・`変えた直後にページが隠れると、待つ時間の前に書き切る` | `web/tests/projects-storage.spec.ts` |
| `write` は `.atomic` で書き、途中で止まっても前の版が残る | `ProjectDocument.swift` | `自動保存が二つのファイルの間で止まっても、開き直すと最後にきちんと書けた版を読む`・`地図を書いている途中で取り込みが止まると、そのプロジェクトは一覧に出ず、端末にも残らない` | `web/tests/projects-storage.spec.ts` |
| 保存の失敗を利用者に知らせ、変更が残ったままになる | `NSDocument` の既定 | `自動保存の失敗は日本語で出て、保存していない状態が残り、次の操作で書き直す` | `web/tests/projects-storage.spec.ts` |
| `read` は版 1〜9 を読み、読めない版は誤りにする | `ProjectDocument.swift`・`ProjectFormat` | `Swift 版の版 1〜9 の見本を取り込み、書き出し、取り込み直しても文書が等しい（一つは地図ごと）`・`壊れたファイルや読めない版を取り込むと、端末に何も足さず、種類ごとに決めた日本語の文を出す` | `web/tests/projects-import.spec.ts` |
| 下絵の相対パスはパッケージの親を起点に解く | `UnderlayRendering.swift`・`DocumentModel.swift` | `下絵の相対パスはパッケージの親から解き、地図はバイトで等しく、下絵の欄を書き換えない` ほか、Swift 版のフォルダの取り込みの 7 のテスト | `web/tests/projects-import.spec.ts` |
| 下絵を付け直すと `relativePath` と `bookmark` を書き換える（relink） | `DocumentModel.swift` | `拡張子の違う地図を足すと relativePath のファイル名を足したファイルに替え、書き出した zip の名前と中身が食い違わない` | `web/tests/projects-import.spec.ts` |
| 元のファイルがほかで変えられていたら書き潰さない | `NSDocument` の既定 | `上書きする先のファイルがほかで変えられていたら、書き潰さずに知らせる`（Chromium だけ） | `web/tests/projects-save-file.spec.ts` |
| 同じ書類を二つの窓で開かない | `NSDocumentController` の既定 | `同じプロジェクトを二つのページで開くと書けるのは一つだけで、二つ目が変えても端末に書かない`・`書けるタブを閉じると、読むだけのタブが鍵を受け取り、端末から読み直してから書く` | `web/tests/projects-storage.spec.ts` |
| `revert`（保存した版に戻す） | `ProjectDocument.swift` | 受け持たない。Web 版には「保存した版に戻す」操作がまだ無い。取り消し（undo）と一緒に、編集の画面を作る W4a に回す | — |

## Swift 版に無いテストとして足した物

| テスト | ファイル | 中身 |
|---|---|---|
| 分岐の鎖・目録の守り・Swift 版が読み Rust が断る形の 10 のテスト | `core/crates/omstr-model/tests/import_guards.rs` | 取り込みの守りの 1〜3 と、10 件の見本の往復 |
| `ProjectFile`・`ArchiveContents`・`ArchiveBuilder` の 6 のテスト | `core/crates/omstr-wasm/tests/project_file.rs` | wasm の口の往復と誤りの種類 |
| 置き方の版の 5 のテスト | `web/tests/projects-layout.spec.ts` | 版 1 の見本・古い project.json・新しすぎる版・開いたあとに版が上がったとき・端末内に保存できないとき |
| 取り込みの 13 のテスト | `web/tests/projects-import.spec.ts` | 確かめの 1・8・10〜15 |
| 端末内の保存の 10 のテスト | `web/tests/projects-storage.spec.ts` | 確かめの 2〜4・6・9・16・18〜20・22 |
| 上書き保存と書き出しの記録の 6 のテスト | `web/tests/projects-save-file.spec.ts` | 確かめの 7・17・23 |
| `Rust の誤りの全部の種類に、その種類だけの日本語の文がある` | `web/tests/projects-messages.spec.ts` | 確かめの 24 |
| `大文字小文字だけが違うファイルが二つあれば、どちらも選ばず「一つに決められない」とし、完全に一致する名前があればそれを使う` | `web/tests/projects-swift-folder.spec.ts` | 確かめの 13 の曖昧な側 |
