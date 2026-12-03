# 緯度経度の正解データ

Swift 版の `TransverseMercator`（横メルカトル）が、公的機関の検算の点を順と逆に計算した値。Rust の `omstr-model` の `geodesy` と突き合わせる。`core/crates/omstr-model/tests/swift_golden.rs` の `agency_check_points_project_the_same_as_swift` が読む。

## 出どころ

| 項目 | 値 |
|---|---|
| 元のコミット | `fixtures/goldens-source.json` の `commit`（今は omstr の `c06666992efba8a220a3dd9fd99d70e928282ac4`） |
| 書き出したテスト | `goldens/swift/GeodesyTests/GoldenGeodesyTests.swift`（`testGoldenWriteAgencyCheckPoints`） |
| 入力 | Swift 版の `Tests/GeodesyTests/AgencyCheckPointTests.swift` の点を、書き出しのテストに写したもの |

作り直すコマンドは次の通り（リポジトリの根で）。

```bash
scripts/swift-goldens.sh --commit c066669 --out "$PWD/fixtures"
```

## agency-check-points.json の形

`{"points": [...]}` に 11 点を持つ。1 点は次の形。

| キー | 中身 |
|---|---|
| `test` | 点を持つ Swift 版のテストのメソッドの名前 |
| `direction` | `forward`（緯度経度から格子）か `inverse`（格子から緯度経度） |
| `projection` | `epsg`（座標系の目録に無い TM21 は `null`）、楕円体の `semiMajorAxis`・`inverseFlattening`、`latitudeOfOrigin`・`centralMeridian`・`scaleFactor`・`falseEasting`・`falseNorthing` |
| `latitude`・`longitude` | 度。`forward` では入力、`inverse` では Swift 版の出力 |
| `easting`・`northing` | メートル。`forward` では Swift 版の出力、`inverse` では入力 |

| テスト | 向き | 点の数 |
|---|---|---|
| TM35FIN の逆（フィンランド国土調査局の計算例） | inverse | 1 |
| TM35FIN の順 | forward | 2 |
| TM21 の逆（フィンランド運輸通信庁の報告の例。GRS80、中央子午線 21 度） | inverse | 1 |
| 日本の平面直角座標系の逆（国土地理院の計算サイトの値） | inverse | 3 |
| 日本の平面直角座標系の順 | forward | 4 |

数は Swift の `"\(value)"`（最短の表記）で書いた。読み戻すとビットまで同じになる。

```bash
jq '.points | length' fixtures/geodesy/agency-check-points.json
```

## 比べ方

`epsg` を持つ点は、Rust の座標系の目録から作った投影が `projection` の値と等しいことを確かめる。そのうえで `projection` の値から Rust の投影を作り、入力を同じ向きに計算して出力と比べる。

| 出力 | 許す差 |
|---|---|
| 緯度・経度 | 1e-12 度 |
| 東・北の座標 | `2e-15 × max(|Swift の値|, 1 m)`（f64 で約 8 ulp） |

テストは最大の差（絶対の値と ulp の数）を標準出力に出す。`--nocapture` を付けると見える。
