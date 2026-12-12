# track

`omstr-track` の地図つきの分析（G1-2）が読む合成の地図。`core/crates/omstr-track/tests/mapped.rs` が読む。

## 作り方

`omstr_track::synth::map_ocd()` が書く。地物は `synth::map_features()`、座標設定は `synth::grid_reference()`。書き直すコマンドは次の通り（`core/` で）。

```bash
OMSTR_TRACK_BLESS=1 cargo test -p omstr-track --features ocad --test mapped
```

`the_fixture_ocd_is_the_synthetic_map_byte_for_byte` が、置いた `.ocd` と `synth::map_ocd()` がバイト単位で同じことを確かめる。

## ファイル

| ファイル | 中身 |
|---|---|
| `mapped/synthetic.ocd` | 地図つきのコース `mapped`（S2・61〜65・F2）の下の合成の地図 |

## 合成の地図の中身

等高線（101）で描いた丘、抜けられない藪（410）、道（505）、崖（201）、池（301）、通れない塀（518）、立入禁止の区域（520）。崖・塀・立入禁止の区域は誰も通らない所に置く。518 と 520 は、OCAD から読むときに `omstr-rules` の規則セットの番号で通れない物になることを確かめるために置いた。
