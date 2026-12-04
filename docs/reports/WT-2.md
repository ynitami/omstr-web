# WT-2 報告（シートの題と文字の並び）

## 引き継ぎ

終わった（区切り 4 まで）。

## 持ち込み

| 項目 | 値 |
|---|---|
| 追いついた Swift 版のコミット | ddcd252（`ddcd25260cbc4d7b2027c7f5e3f7f4296efa89e7`） |
| 持ち込んだコミット | 無し |
| 持ち込まなかった物 | ux4（10 のコミットは WT のファイルとテストに触らない） |
| 正解を作ったコミット | 作っていない（WT-1 の `fixtures/text/`・`fixtures/sheet-title/` を使った。どちらも ddcd252） |

## 完了条件

始めのコミットは `8b40050`（`tmp/WT-2/start-sha`）。この段のあいだに司令塔のコミットは入っていない。`N` はコア数の半分（5）。

| # | 結果 | 根拠 |
|---|---|---|
| 1 | 満たした | 下の「1. テストの名前」 |
| 2 | 満たした | 下の「2. 許容と予想される差」 |
| 3 | 満たした | `docs/test-port/WT-2.md` の 11 行は「書き写した」5 と「不要」6。書き写した 5 つの名前は `cargo test -- --list` にある |
| 4 | 満たした | `git diff --quiet "$START" HEAD -- core/crates/omstr-ocad core/crates/omstr-path core/crates/omstr-rules core/crates/omstr-wasm core/crates/omstr-edit core/crates/omstr-text fixtures goldens web scripts` は 0。`omstr-symbolize/src`・`omstr-model/src` の差に消した行は無い（`grep -E '^-[^-]'` は何も出さない）。`tests/symbolize.rs` は変えていない（差は 0 行） |
| 5 | 満たした | 下の「コミット」の変更したファイルが全部。許した範囲に収まる |
| 6 | 満たした | `OMSTR_TEST_OUT="$PWD/tmp/WT-2" scripts/test.sh` が 0 で終わり、そのあと `git status --short` は空（`tmp/WT-2/test-1.log`） |
| 7 | 満たした | この報告の見出し |
| 8 | 満たした | 報告のコミットのあと、コミットされていない変更は無く、main のまま |
| 9 | 満たした | 下の「9. わざと壊すと落ちる」 |
| 10 | 満たした | 下の「10. 告知と WebAssembly の大きさ」 |

### 1. テストの名前

- `cargo test --manifest-path core/Cargo.toml --workspace` は 0 で終わる（全テストのスクリプトの中で流した）。
- 始めの名前 346（`tmp/WT-2/start-tests.txt`。対象は `omstr-model`・`omstr-symbolize`・`omstr-export`・`omstr-text`）は全部ある。
- `every_swift_text_run_matches`・`every_swift_glyph_position_is_within_tolerance`・`every_swift_title_layout_matches` がある。
- ignore の増えは無い（`tmp/WT-2/ignored-diff.txt` は空）。三つの比べ、`OcadFonts` の 5 つ、届けるもの 5 と 6 の単体テストは `--list --ignored` に出ない。
- 件数の確かめ（テストの中で `assert_eq!`。正解から数えた値）:

| テスト | 確かめる件数 |
|---|---|
| `every_swift_text_run_matches` | 地図 2、物 48 と 2、run 51 |
| `every_swift_glyph_position_is_within_tolerance` | 地図 2、物 48 と 2、行 53、字 478 |
| `every_swift_title_layout_matches` | 場面 2、用紙 3 と 6、行 48 |

### 2. 許容と予想される差

#### 予想される差（コードを書く前、区切り 1 でコミット）

- 書体: Mac の `/System/Library/Fonts/Supplemental/Arial*.ttf`（Regular・Bold・Italic・Bold Italic）と `fonts/Arimo-*.ttf`。欧文の行に混ざる日本語の字は、Mac の側を Hiragino Sans W3・W6、同梱の側を BIZ UDGothic にした。
- 寸法: `hb-info --list-metrics` の `cpht`（capHeight）と `hasc`（ascent）の差を em で。
- 字の位置と行の幅: `hb-shape` の送り幅（カーニングを含む）を足し合わせ、原点（基準線と送り幅の始まり）を揃えて比べた。墨の箱では揃えていない。
- 対象: `fixtures/text/runs.json` で Arial に決まった run の行の全部（33 行）。
- スクリプト: `tmp/WT-2/measure_text_differences.py`。流すコマンドは `python3 -I tmp/WT-2/measure_text_differences.py`。
- 表: `core/crates/omstr-symbolize/tests/support/text_expectations.rs` の `EXPECTED_TEXT_DIFFERENCES`（Swift − 同梱、em）。

| 書体 | capHeight の差 | ascent の差 |
|---|---|---|
| Regular | 0.0283203125（1467 − 1409） | 0 |
| Bold | 0.02783203125（1466 − 1409） | 0 |
| Italic | 0.02783203125（1466 − 1409） | 0 |
| BoldItalic | 0.02734375（1465 − 1409） | 0 |

字の位置と行の幅の差は、33 行の全部の字で 0 em。

表がコードより先にあること:

```text
A=746e2e024ada0cd28469c8418e8100bd8f5577ae  （表のファイルを足したコミット）
B=213295d276a000ff04f87ff77fb24ebaace6d7d9  （omstr-model/src か omstr-symbolize/src を変えた最初のコミット）
[ "$A" != "$B" ] && git merge-base --is-ancestor "$A" "$B"  → 0
git diff --quiet "$A" HEAD -- core/crates/omstr-symbolize/tests/support/text_expectations.rs  → 0
```

測り直し（区切り 4。`compare_expectations.py` がスクリプトをもう一度流し、表の値と比べる）:

```text
$ python3 -I tmp/WT-2/compare_expectations.py
rows: metrics 4, lines 33; largest difference from the table: 5.000e-10
$ shasum -a 256 tmp/WT-2/measure_text_differences.py
e2d24dc24712b89b5bbd662971bb8f461cec510551f8ce45c4e74de8a52fe176  tmp/WT-2/measure_text_differences.py
```

SHA-256 は `A` のコミットメッセージに書いた値と同じ。

#### 許容の表

道 (a)（Swift の送り幅・カーニング・寸法を `TableMeasures` に渡して並べる）は、三つの比べの全部の値が 1e-6 で一致する。物の基準点（`anchor`）と角度は、道 (a)・(b) とも 1e-6 で一致する。題の y・番号札の中心の y・`bounds` の高さも両方の道で 1e-6。

道 (b)（同梱の書体）の許容。値は mm。「使った値」は測った最大 × 1.1 と上限の小さい方で、テストの `MEASURED` と同じ値から計算する。

| テスト | 書体の種類 | 比べる物 | 測った最大 | × 1.1 | 上限 | 使った値 |
|---|---|---|---|---|---|---|
| `every_swift_text_run_matches` | 欧文 | `origin` の y | 0.04995388 | 0.05494927 | 0.5 | 0.05494927 |
| `every_swift_glyph_position_is_within_tolerance` | 欧文 | 字の x | 3.552714e-15 | 3.907985e-15 | 0.5 | 3.907985e-15 |
| `every_swift_glyph_position_is_within_tolerance` | 欧文 | 行の幅 | 7.105427e-15 | 7.815970e-15 | 0.5 | 7.815970e-15 |
| `every_swift_text_run_matches` | 日本語 | `origin` の y | 0.001522732 | 0.001675005 | 6 | 0.001675005 |
| `every_swift_glyph_position_is_within_tolerance` | 日本語 | 字の x | 3.641609 | 4.005770 | 6 | 4.005770 |
| `every_swift_glyph_position_is_within_tolerance` | 日本語 | 行の幅 | 3.897387 | 4.287126 | 6 | 4.287126 |
| `every_swift_title_layout_matches` | 日本語 | 行の原点の x | 3.471758 | 3.818934 | 6 | 3.818934 |
| `every_swift_title_layout_matches` | 日本語 | 行の幅 | 3.63584 | 3.999424 | 6 | 3.999424 |
| `every_swift_title_layout_matches` | 日本語 | 番号札の中心の x | 3.471758 | 3.818934 | 6 | 3.818934 |
| `every_swift_title_layout_matches` | 日本語 | `bounds` の x | 3.471758 | 3.818934 | 6 | 3.818934 |
| `every_swift_title_layout_matches` | 日本語 | `bounds` の幅 | 3.471758 | 3.818934 | 6 | 3.818934 |

`formattedText` の `origin` の x は書体に依らないので、道 (b) でも 1e-6 で比べた。

欧文の道 (b) で、予想される差を引いた残りの最大（テストが 0.05 mm で止める）:

| 比べる物 | 残りの最大（mm） |
|---|---|
| `origin` の y | 8.8e-10 |
| 字の x | 3.6e-15 |
| 行の幅 | 7.1e-15 |

欧文の `origin` の y の差 0.04995 mm は、揃え 4〜6 の行の capHeight の差（0.0283 em × 3.53 mm ÷ 2）そのもの。字の位置と行の幅は、Arimo の送り幅とカーニングが Arial と同じなので、浮動小数の誤差だけが残る。

未検証の表（`UNVERIFIED`）は空。場面は文字の物 50 と題の用紙 9 の 59 で、0 件。

### 9. わざと壊すと落ちる

`tmp/WT-2/break.sh` が、一つずつ壊してテストを流し、`git checkout -- <ファイル>` で戻す。出力は `tmp/WT-2/break-<名前>.txt`。戻したあとの全テストのスクリプトは 0 で終わった（完了条件 6）。壊した変更はコミットしていない。

| 壊し方 | 流したテスト | 落ちたテスト |
|---|---|---|
| 揃え 4〜6 の `origin.y` で capHeight を ascent に替える | `text_golden` | `every_swift_text_run_matches` |
| formattedText の物の基準点を座標の 0 番にする | `text_golden` | `every_swift_text_run_matches` |
| カーニングを外す（`omstr-text` の `layout.rs` で 0 を掛ける。一時的に変えて戻した） | `text_golden` | `every_swift_glyph_position_is_within_tolerance` |
| 縁取りの run の色番号を本体の色にする | `text_golden` | `every_swift_text_run_matches`・`every_swift_glyph_position_is_within_tolerance` |
| 同じ | `text_run` | `a_framed_text_returns_the_framing_run_before_the_body`・`the_map_drops_a_run_whose_color_is_not_in_the_table_and_keeps_the_other` |
| 題の `LINE_GAP_FACTOR` を 0.55 にする | `sheet_title_golden` | `every_swift_title_layout_matches` |
| 番号札の中心の y の係数を 0.36 から 0.4 にする | `sheet_title_golden` | `every_swift_title_layout_matches` |
| 太字の題の書体を Regular にする | `sheet_title_golden` | `every_swift_title_layout_matches`（道 (a) は送り幅の表が太字のままで通るが、書体の比べで落ちる） |
| `OcadFonts` の CJK の範囲から 0x3000–30FF を外す | `ocad_fonts` | `the_font_tables_and_cjk_ranges_match_the_swift_source`（U+3000 で落ちる） |
| `OcadFonts` の CJK の最後の範囲の上端を 0xFFEE にする | `ocad_fonts` | `the_font_tables_and_cjk_ranges_match_the_swift_source` |
| `OcadFonts` の日本語の既定の名前を `MS Gothic` にする | `ocad_fonts` | `japanese_text_gets_a_japanese_windows_font_with_a_notice`・`the_font_tables_and_cjk_ranges_match_the_swift_source` |

0x3000–30FF を外しても書き写した 4 つのテストは落ちない（使う字が漢字だけ）。範囲の全部の確かめのテストがそれを拾う。

### 10. 告知と WebAssembly の大きさ

`omstr-symbolize` が `omstr-text` に依存したので、`cargo tree -p omstr-wasm -e normal,no-proc-macro --target wasm32-unknown-unknown` に `omstr-text` と `ttf-parser 0.25.1` が新しく出た。第三者の crate は `ttf-parser` だけ。

- `THIRD_PARTY_NOTICES.md` の最初の表（WebAssembly に入る物）に `ttf-parser` の行とライセンス文を移し、「`omstr-text` が持ち込む予定」の節を消した。
- `omstr-model` の節の「`ttf-parser` は次の節にある」を、最初の表にある、に直した。
- `node scripts/third-party-list.mjs --check` は 0 で終わる。

WebAssembly の大きさ（`cargo build --release --target wasm32-unknown-unknown -p omstr-wasm`。前は `git archive 8b40050` を `tmp/WT-2/start-src` に展開して建てた）:

| | バイト |
|---|---|
| 前（`8b40050`） | 956,715 |
| 後 | 956,948（+233） |

Arimo の埋め込みは入っていない（`glyf`・`Arimo` の文字列は無い）。境界の crate はまだ文字の run を呼ばないので、`FontLibrary` と埋め込みのバイト列は使われず、リンクのときに落ちる。WT-3 が `symbolizer.rs` から文字の run を呼ぶと、Arimo の 4 書体（約 108KB）が入る見込み。

## Swift 版と Rust の対応

| Swift | Rust |
|---|---|
| `SheetTitle.regularFontName`・`boldFontName` | `SheetTitle::REGULAR_FONT_NAME`・`BOLD_FONT_NAME`（`omstr-model` の `sheet_title.rs`） |
| `SheetTitle.font(size:bold:)` | `SheetTitle::font(size, bold)` が `TitleFont { face, size }` を返す。書体は `postscript_face` で決める |
| `SheetTitle.width(of:size:bold:)` | `SheetTitle::width(text, size, bold, &FontLibrary, &TitleMeasures)` |
| `SheetTitle.layout(event:sheet:)` | `SheetTitle::layout(event, sheet, &FontLibrary, &TitleMeasures)` |
| `SheetTitleLine`・`SheetTitleBadge`・`SheetTitleLayout` | 同じ名前の型。行は組んだ `BundledFace` と `LineLayout`（`glyphs`）も持つ |
| `TextRun`（`MapScene.swift` 47 行目） | `omstr_symbolize::text_run::TextRun`。CTFont の代わりに `ResolvedFont` と色番号を持つ |
| `TextRun.alignmentFactor` | `TextRun::alignment_factor` |
| `Symbolizer.addText`・`addLineText` | `text_runs(object, symbol, &mut FontResolver, &TextSetting)`（物一つ） |
| `Symbolizer.append` の色の表の確かめと、地図の `substitutedFonts`・`notes` | `map_text(file, &TextSetting)` が返す `MapText` の `objects`・`notes`・`substitutions` |
| `CTFontCopyFamilyName(run.font)` | `TextRun::family`（Mac のファミリー名の綴りに直す。`arial` → `Arial`） |
| `CTFontGetAscent`・`CTFontGetCapHeight` | `TextSetting::metrics`（`FaceMeasures` が返す `Measures` の寸法） |
| `OcadFonts`（`Export/OcadFonts.swift`） | `omstr_export::ocad_fonts`（`JAPANESE`・`FALLBACK`・`mac_to_windows`・`JAPANESE_WINDOWS_FONTS`・`Choice`・`windows_name`・`contains_cjk`。CJK の範囲は `CJK_RANGES`） |

## ux4 を外した所

無し。WT のファイルとテストに ux4 の物は無い。

## 作った正解

無し（WT-1 の物を使った）。

## 推奨案で決めたこと

| 決めること | 決めたこと | 採らなかった案と理由 |
|---|---|---|
| 題の measures の渡し方 | `TitleMeasures { regular, bold }`。`TitleMeasures::BUNDLED` が同梱の書体 | 一つの `Measures`（W3 と W6 で同じ字の送り幅が違う）。書体ごとの trait（題は二つの書体しか使わない） |
| 文字の run の measures の渡し方 | `TextSetting { library, measures: &dyn FaceMeasures }`。`BundledMeasures` が同梱の書体、比べでは書体ごとの `TableMeasures` | 閉包（返す `Measures` の寿命が読みにくい） |
| run の中の行の並べ方 | run は行の文字列だけを持ち、`TextRun::layout_lines(&TextSetting)` で並べる | run を作るときに並べて持つ（Swift は描くときに並べる。WT-3 が描く所で呼べばよい） |
| 地図の入口が拾う物 | 見える物のうち文字と線の文字の記号の物だけ。記号の無い物と隠した記号の物は注記を付けずに飛ばす | Symbolizer と同じ注記を付ける（それは WT-3 で `symbolizer.rs` が付ける。二重になる） |
| 日本語の書体を渡していない `FontLibrary` での原点 | 同じ字の太さの欧文の書体の寸法を使う | `None` で落とす（欧文だけの地図で日本語の書体名を頼まれると run が作れなくなる） |
| 欧文と日本語の分け方 | run が Arial に決まったら欧文、ほかは日本語。物 24（`HiraginoSans-W3` を頼み、Swift も Arial に置き換えた行）は欧文 | 頼んだ名前で分ける（Swift はその行を Arial で組むので、欧文の差で比べるのが正しい） |
| ファミリー名の綴り | `TextRun::family` が `MAC_FONT_FAMILIES` の綴りを返す（Swift の `CTFontCopyFamilyName` と同じ） | `ResolvedFont::family` をそのまま比べる（頼んだ綴りのまま `arial` になる。`omstr-text` は変えない） |
| 道 (a) の送り幅の表 | 正解の行から、カーニングが付かない所（行の末尾と書体が替わる所）の送り幅を基にし、残りをカーニングの組にする。同じ字・同じ組で 1e-9 em を超えて食い違えば落とす。補助は `omstr-model/tests/support/swift_text_measures.rs` に置き、`text_golden` は道で読む | Mac の書体から基の送り幅を取る（テストが Mac の書体に依る） |
| `OcadFonts` の置き場 | `omstr-export` の `ocad_fonts` | ― |
| `ClassLabel.fontName` | テストの中の定数 `Helvetica-Bold` | `ClassLabel` を移す（W5 の範囲） |

## 持ち主の確認

この段には無い（WT-3 で行う）。

## 計画への追記

段の分け方と依存:

```mermaid
flowchart LR
  WT1[WT-1 字形と字の選び方] --> WT2[WT-2 題と文字の並び]
  WT2 --> WT3[WT-3 地図の文字を描く]
  WT3 --> WC[WC コース番号を地図に描く]
  WT1 -. 輪郭 .-> W5a
  WT2 -. 並び .-> W5a
```

- 許容の値: 上の「許容の表」。道 (a) と物の基準点は 1e-6。欧文の道 (b) は測った最大 × 1.1（上限 0.5 mm）と、予想される差を引いた残り 0.05 mm。日本語の道 (b) は測った最大 × 1.1（上限 6 mm）。
- 日本語の道 (b) で 0.05 mm を超えた物（止まらない。原因は、日本語の書体を頼んだ行の ASCII を Arimo で組むこと。Swift は Hiragino の欧文で組む）:

| 比べる物 | 測った最大（mm） |
|---|---|
| 地図の文字の字の x | 3.641609 |
| 地図の文字の行の幅 | 3.897387 |
| 題の行の原点の x | 3.471758 |
| 題の行の幅 | 3.63584 |
| 題の番号札の中心の x | 3.471758 |
| 題の `bounds` の x | 3.471758 |
| 題の `bounds` の幅 | 3.471758 |

  地図の文字の `origin` の y（0.0015 mm）は 0.05 mm の内。
- `OcadFontsTests` は上流の一覧（`docs/test-port/W2b-2.md`）で W5a・W5b に回っていたが、WT-2 が引き取った。
- Swift 版と違えた規則:
  - 日本語の書体を頼んだ行の ASCII は Arimo で組む（WT-1 のまま。ゴールプロンプトの「決めたこと」）。題は用紙の右に寄せるので、題の原点の x と `bounds` も最大 3.5 mm 動く。
  - 日本語の書体を渡していない `FontLibrary` で日本語の run の原点を決めるときは、欧文の書体の寸法を使う（Swift は常に Hiragino の寸法を持つ）。
  - 地図の文字の入口（`map_text`）は文字の物だけを見て、文字に関わる注記だけを数える。地図全体の注記は WT-3 の `symbolizer.rs` が合わせる。
- `omstr-symbolize` が `omstr-text` に依存した（`omstr-wasm` の依存の木に `ttf-parser` が入る）。

## 次の段へ

### WT-3

- run の型: `TextRun { color, lines, font: ResolvedFont, anchor, angle_degrees, horizontal_alignment, origin, line_spacing, outline_width }`。色番号は色の表に無くてもそのまま入っている。`symbolizer.rs` の `append` が、Swift の 87〜93 行と同じに落として注記を付ける。
- 物ごとに呼ぶ形: `symbolizer.rs` の `OcadSymbolKind::Text(_) | OcadSymbolKind::LineText(_) => {}` の分岐で、地図で一つの `FontResolver` と `TextSetting` を `Symbolizer` に持たせ、`text_runs(object, symbol, &mut self.fonts, &self.text)` を呼ぶ。返る `notes` は `self.note` に、`runs` は順に `append(DrawOp::Text(run), run.color)` に渡す（縁取り → 本体の順で返る）。
- 置き換えの表: `MapScene` に `substituted_fonts: BTreeMap<String, String>` を足し、`build_including` の終わりで `self.fonts.substitutions().clone()` を入れる（Swift の `MapScene.substitutedFonts`）。`map_text` の `substitutions` と同じ物になる。
- 字ごとの位置: `TextRun::layout_lines(&TextSetting)` が行ごとの `LineLayout` を返す。行 i の基準点は、`anchor` を原点に `angle_degrees` で回した座標で、`origin` に x を `−width × alignment_factor()`、y を `−i × line_spacing` だけ足した所（Swift の `MapScene.swift` 236〜243 行の決まり）。輪郭は `FontLibrary::line_outline(&line, origin)`。
- 描く書体: `TextSetting` に日本語の書体を渡した `FontLibrary` を持たせる。渡さないと日本語の字は `missing` に残る。
- 大きさ: 文字の run を呼ぶと、Arimo の 4 書体の埋め込み（約 108KB）が WebAssembly に入る見込み。
- 比べの材料: `text_golden.rs` の `SwiftMeasures`（書体ごとの Swift の送り幅と寸法）は、WT-3 が PNG と比べるときに描く位置を Swift に揃える道にも使える。

### W5a

- 題: `SheetTitle::layout` の行は `face` と `glyphs`（`LineLayout`）を持つ。`SheetPainter` は `FontLibrary::line_outline(&line.glyphs, baseline_origin)` で描ける（紙の y が下向きなので、輪郭の y を裏返す）。番号札の数字の書体は Swift の `SheetTitle.font(size: diameter * 0.58, bold: true)` で、`SheetTitle::font` が同じ書体を返す。
- `OcadFonts`: `omstr_export::ocad_fonts::windows_name` が使える。`ClassLabel` を移すときは、書き写したテストの `CLASS_LABEL_FONT_NAME` を `ClassLabel` の定数に替える。

### 範囲の外で見つけたこと

- `omstr-text` の `TableMeasures::metrics` は一つの書体の寸法しか持てない。混ざった行で書体ごとの寸法が要る所は今は無い（原点は run の書体の寸法だけを使う）。
- この端末の Rust の道具に `rustfmt` と `clippy` が無い（WT-1 と同じ）。

## 未検証

未検証の完了条件は無い。未検証の表（`UNVERIFIED`）も空。

| 物 | 埋めるのに要る物 |
|---|---|
| 書式（`rustfmt` がこの端末に無い） | `rustup component add rustfmt` を入れて `cargo fmt --check` を流す |

## テストの書き写し

一覧は `docs/test-port/WT-2.md`。11 メソッドのうち 5 を書き写し（`OcadFontsTests` 4、`SheetLayoutTests` の題の `layout` の所 1）、6 を不要にした（`LineLayoutTests`。W1-2 が書き写し済み）。保留は 0。Swift 版に無いテストを 13 足した（比べ 3、許容と未検証の確かめ 2、`OcadFonts` の表の全部 1、正解に無い場合分け 7）。

## コミット

| コミット | 件名 | 変更したファイル |
|---|---|---|
| 746e2e0 | Measure the expected Arial to Arimo text differences before any code | `core/crates/omstr-symbolize/tests/support/text_expectations.rs` |
| 213295d | Port OcadFonts and lay out the sheet title with omstr-text | `core/crates/omstr-export/src/lib.rs`・`src/ocad_fonts.rs`・`tests/ocad_fonts.rs`、`core/crates/omstr-model/src/sheet_title.rs`・`tests/sheet_layout.rs`・`tests/sheet_title_golden.rs`・`tests/support/swift_text_measures.rs` |
| 6a2b85f | Build text runs and the font substitution table in omstr-symbolize | `core/Cargo.lock`、`core/crates/omstr-symbolize/Cargo.toml`・`src/lib.rs`・`src/text_run.rs`・`tests/text_golden.rs`・`tests/text_run.rs` |
| （このコミット） | Report WT-2 | `README.md`（crate の表の `omstr-symbolize`・`omstr-model`・`omstr-text`・`omstr-export` の行）、`THIRD_PARTY_NOTICES.md`（`ttf-parser` の行とライセンス文の移し、`omstr-model` の節の一文）、`docs/test-port/WT-2.md`、`docs/reports/WT-2.md` |
