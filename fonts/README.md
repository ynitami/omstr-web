# 同梱するフォント

地図の文字・コース番号・シートの題の字形に使うフォントを、字を絞って置いている。`scripts/subset-fonts.sh` が元のフォントから作る。ライセンスと著作権表示は `THIRD_PARTY_NOTICES.md` の「Bundled fonts」の節にある。

## 元のフォント

| 書体 | 版 | ライセンス | 予約フォント名 | 取得元 | SHA-256 |
|---|---|---|---|---|---|
| Arimo（可変、太さ 400〜700） | 1.341 | SIL Open Font License 1.1 | 無し | https://raw.githubusercontent.com/google/fonts/main/ofl/arimo/Arimo%5Bwght%5D.ttf | `e43898b143ec826ac8cb4034816458a7047fbe0836558de2a1f8c6223ae3e0ca` |
| Arimo Italic（可変、太さ 400〜700） | 1.341 | SIL Open Font License 1.1 | 無し | https://raw.githubusercontent.com/google/fonts/main/ofl/arimo/Arimo-Italic%5Bwght%5D.ttf | `a80fc54fd0233c1dfe298577c4d00f5ae81d5bb83510975e473c47e699b7f4ed` |
| BIZ UDGothic Regular | 1.05 | SIL Open Font License 1.1 | 無し | https://raw.githubusercontent.com/google/fonts/main/ofl/bizudgothic/BIZUDGothic-Regular.ttf | `709fcd41e3209fb765da750472f55ccdf925653e9fa7e1eb007cb65c8f749c75` |
| BIZ UDGothic Bold | 1.05 | SIL Open Font License 1.1 | 無し | https://raw.githubusercontent.com/google/fonts/main/ofl/bizudgothic/BIZUDGothic-Bold.ttf | `98a528b6b638463041968783cc0f63adaf4cdc26f5398afed68bab712d1113f3` |

ライセンスの文は、同じフォルダの `OFL.txt`（https://raw.githubusercontent.com/google/fonts/main/ofl/arimo/OFL.txt と https://raw.githubusercontent.com/google/fonts/main/ofl/bizudgothic/OFL.txt）から写した。どちらの `OFL.txt` にも予約フォント名（Reserved Font Name）の宣言は無いので、切り出した物の name テーブルは元の名前のまま残している。元のフォントは `tmp/fonts-src/`（`FONTS_SRC` で変えられる）に置き、無ければスクリプトが上の URL から取得して SHA-256 を確かめる。

## 切り出し

```bash
scripts/subset-fonts.sh
OUT="$PWD/tmp/fonts-check" scripts/subset-fonts.sh
```

道具は HarfBuzz の `hb-subset`（15.1.0 で作った）。どのファイルもヒンティングを外し（`--no-hinting`）、レイアウトの機能を全部残し（`--layout-features='*'`。Arimo の `GPOS` の `kern` が残る）、name テーブルを全部残す。

| ファイル | 元 | 太さ | 字の集合 | 大きさ（バイト） |
|---|---|---|---|---|
| `Arimo-Regular.ttf` | Arimo | `--variations=wght=400` | 欧文 | 25,864 |
| `Arimo-Bold.ttf` | Arimo | `--variations=wght=700` | 欧文 | 26,068 |
| `Arimo-Italic.ttf` | Arimo Italic | `--variations=wght=400` | 欧文 | 28,160 |
| `Arimo-BoldItalic.ttf` | Arimo Italic | `--variations=wght=700` | 欧文 | 28,332 |
| `BIZUDGothic-Regular.ttf` | BIZ UDGothic Regular | 静的 | 日本語 | 2,371,784 |
| `BIZUDGothic-Bold.ttf` | BIZ UDGothic Bold | 静的 | 日本語 | 2,361,436 |

Arimo の四つは可変フォントを太さで固定した物（instancing）。name テーブルは元の可変フォントの既定の値を引き継ぐので、`Arimo-Bold.ttf` の副ファミリー名は「Regular」、`Arimo-BoldItalic.ttf` は「Italic」のままになっている。太さは字形と送り幅で決まっていて、送り幅とカーニングは Arial Bold と同じになる。

欧文の字の集合: U+0020〜007E、U+00A0〜017F（Latin-1 と Latin Extended-A）、U+0192、U+0218〜021B、U+02C6・02C7・02D8〜02DD、U+2013・2014・2018〜201A・201C〜201E・2020〜2022・2026・2030・2039・203A・20AC・2122・2212。

日本語の字の集合: U+0020〜007E と、JIS X 0208 の非漢字（1〜8 区）・第 1 水準（16〜47 区）・第 2 水準（48〜84 区）。13 区（NEC 特殊文字）は入れない。字の一覧は、同じ区点を `iconv` で EUC-JP と CP932 の両方で読んだ字の和で、`jis-x0208.txt`（列は範囲・区点・符号位置）に書く。同じ区点が二つの読みで別の字になる物は 7 つある（1-29 U+2014/U+2015、1-33 U+301C/U+FF5E、1-34 U+2016/U+2225、1-61 U+2212/U+FF0D、1-81 U+00A2/U+FFE0、1-82 U+00A3/U+FFE1、2-44 U+00AC/U+FFE2）。

| 範囲 | 字数 |
|---|---|
| 非漢字 | 531 |
| 第 1 水準 | 2965 |
| 第 2 水準 | 3390 |
| 和 | 6886 |

元の BIZ UDGothic は、この一覧の字を全部持つ。
