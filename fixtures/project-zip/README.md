# project-zip

Web 版のプロジェクトの zip を、Rust の書き出し以外の道具で作った見本。`core/crates/omstr-model/tests/project_archive.rs` の `an_archive_compressed_by_another_tool_reads` が読み、Event が版 8 の見本と等しく、地図のバイト列が元と同じことを確かめる。

## 中身

二つの見本は同じ三つのファイルをまとめたもの。

| zip の中の名前 | 元 |
|---|---|
| `project.json` | `fixtures/project-format/input/format-v8/sample.omstr/project.json`（バイトを変えない） |
| `manifest.json` | 下の目録（手で書いた） |
| `maps/underlay-map.ocd` | `fixtures/ocad/synthetic-without-text.ocd`（バイトを変えない）。版 8 の見本の下絵 `underlay-map` の地図として扱う |

```json
{
  "archiveVersion": 1,
  "maps": {
    "underlay-map": "maps/underlay-map.ocd"
  },
  "project": "project.json"
}
```

## 作り方

作業のフォルダ `sample/` に上の三つを置いてから流した（macOS 27.2）。

`zip-reordered.zip`: macOS の `zip`（Info-ZIP 3.0）で、Rust の書き出し（`project.json`・`manifest.json`・地図の順）と違う順に足した。`project.json` だけを stored、ほかを deflate にした。`-X` で拡張属性と UID などの余分な欄を省き、`-D` でフォルダの項目を作らない。

```bash
cd sample
zip -X -D ../zip-reordered.zip maps/underlay-map.ocd manifest.json
zip -X -0 ../zip-reordered.zip project.json
```

`ditto-keep-parent.zip`: Finder の「圧縮」の代わりの候補として `ditto` で固めた。`__MACOSX/` の項目が必ずできるように、`project.json` に拡張属性を一つ足してから固めた（macOS はほかのファイルにも `com.apple.provenance` を付けるため、足さなくても `__MACOSX/` はできた）。

```bash
xattr -w org.omstr.sample yes sample/project.json
ditto -c -k --sequesterRsrc --keepParent sample ditto-keep-parent.zip
```

## zipinfo で確かめた形

| 観点 | `zip-reordered.zip` | `ditto-keep-parent.zip` |
|---|---|---|
| 項目の順 | 地図・`manifest.json`・`project.json` | `sample/`・`sample/maps/`・地図・`__MACOSX/` の項目・`project.json`・`manifest.json` |
| 圧縮 | `project.json` が stored、ほかが deflate | ファイルは全部 deflate、フォルダの項目は stored |
| 上の 1 段のフォルダ | 無い | `sample/` が全部の項目の上に付く |
| `__MACOSX/` の項目 | 無い | フォルダ 3 つと AppleDouble のファイル（`._project.json` など）4 つ |
| データディスクリプタ（汎用ビットのフラグの bit 3） | 無い | ファイルの項目に有る（`zipinfo -v` の「extended local header: yes」） |
| 拡張欄 | 無い | 12 バイトの `UT`（日時） |

`ditto` の見本は、`__MACOSX/` を無視し、上の 1 段のフォルダを外して名前を引き、データディスクリプタの大きさと CRC を中央ディレクトリから読むことで読める。Finder の「圧縮」が同じ形になるかは、Finder を動かせないため確かめていない。

AppleDouble のファイルが持つのは、拡張属性の名前（`com.apple.provenance` と `org.omstr.sample`）と値だけで、利用者の名前やパスは入っていない（`strings` で確かめた）。
