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

## analysis（分析のページの見本）

分析のページ（G2-1）の Playwright と `omstr-wasm` の `TrackSession` のテストが比べる相手。`core/crates/omstr-wasm/tests/track_session.rs` の `the_analysis_fixtures_are_written_by_the_cli_path_byte_for_byte` が、CLI と同じ道（`PublishedCourse::from_event` → `MapFeatures::from_ocad_for_course` → `plan_from_candidates` → `analyze_on_map`）で書く。書き直すコマンドは次の通り（`core/` で）。

```bash
OMSTR_TRACK_BLESS=1 cargo test -p omstr-wasm --test track_session
cargo test -p omstr-wasm --test track_session
```

| ファイル | 中身 |
|---|---|
| `analysis/project.json` | `synth::event()` を `ProjectFormat` で書いた企画。下絵 `map`（OCAD）の地図は写さず、zip を組むときに `mapped/synthetic.ocd` を `maps/map.ocd` として入れる |
| `analysis/run.gpx` | `synth::mapped_runners()` の 4 本目。コース `mapped` を走り、64 と 65 の間で 25 秒止まる |
| `analysis/shifted.gpx` | `run.gpx` の走りを GPS のずれごと右に 70 m 平行移動したもの。自動のずれの推定（上限 40 m）では通過が外れ、手でずれを直すと戻る |
| `analysis/far.gpx` | `run.gpx` の走りを GPS のずれごと下に 120 m 平行移動したもの。自動のずれは推定できず、通過が外れて S2-61 を含むどの区間にも区間タイムが出ない（判定が「コントロールの近くを 2 つ以上通っていない」になる）。並びの案は出るので走りとして足せ、ずれを直す場面で戻すと通過が戻る |
| `analysis/missed.gpx` | `run.gpx` の走りで、63 の円（30 m）に入らずに 40 m 手前の (1700, 260) m で折れて 64 へ向かうもの。63 の通過が取れず、62→63 と 63→64 に区間タイムが無い。いちばん近い点を 63 の通過に直すと、ほかの通過は疑わしくならずに取れたまま |
| `analysis/expected.json` | 並びの案の記号と出どころ（`known`・`stop` は `Report` の語）、外す点（`u1`）、外したあとの並び、区間ごとの候補の種類、1 区間（S2-61）だけと全区間を `easiest` で選んだときの区間の表・ミスの行・プラン待ちの並び。`runPassages` は `run.gpx` を外したあとの並びで判定したときの自動のずれと通過の時刻、`shifted`・`far`・`missed` は 3 つの走りの本当の通過時刻（並びの番号と ISO 8601）と、足した平行移動の量（m）・外したコントロールの記号と番号 |

区間の表の `expectedS` はプランの見込み（プランの無い区間は最も走りやすいルートの見込み）、`delayS` は区間タイムとの差を 0.1 秒に丸めたもの。
