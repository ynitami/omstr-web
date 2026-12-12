# track

`omstr-track` の地図つきの分析（G1-2）が読む合成の地図。`core/crates/omstr-track/tests/mapped.rs` と、`ocad` の機能があるときの `tests/synthetic.rs`（直線・分岐・蝶型のコースを地図つきで流すテスト）が読む。

## 作り方

`omstr_track::synth::map_ocd()` が書く。地物は `synth::map_features()`、座標設定は `synth::grid_reference()`。書き直すコマンドは次の通り（`core/` で）。

```bash
OMSTR_TRACK_BLESS=1 cargo test -p omstr-track --features ocad --test mapped
cargo test -p omstr-track --features ocad
```

`the_fixture_ocd_is_the_synthetic_map_byte_for_byte` が、置いた `.ocd` と `synth::map_ocd()` がバイト単位で同じことを確かめる。書き直しと読む側のテストが並んで走るので、書き直した後にもう一度普通に流す。

## ファイル

| ファイル | 中身 |
|---|---|
| `mapped/synthetic.ocd` | 合成の大会の地図。地図つきのコース `mapped`（S2・61〜65・F2）の下と、直線・分岐・蝶型のコース（S・31〜42・F）の下の地物 |

## 合成の地図の中身

`mapped` の下: 等高線（101）で描いた丘、抜けられない藪（410）、道（505）、崖（201）、池（301）、通れない塀（518）、立入禁止の区域（520）、通れない植生（411）。崖・塀・立入禁止の区域・通れない植生は誰も通らない所に置く。518 と 520 は、OCAD から読むときに `omstr-rules` の規則セットの番号で通れない物になることを、411 は森ではなく通れない面になることを確かめるために置いた。

直線・分岐・蝶型の下: S-31 の上の小さな丘（等高線 2 本）、35-F に沿った道、分岐の 42-32 の上の歩く藪（408）、蝶型の 36-37 の上の走りにくい植生（406）。植えた癖の理由を変えない所に置き、地図が区間に効くことを確かめる。
