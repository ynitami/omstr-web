# GPX ルート分析（omstr-track）

設計書「omstr GPXルート分析 設計」の G1-1（計算の部品のうち、地図の特徴を使わない所）。crate は `core/crates/omstr-track`。地図の特徴（等高線・植生・道）、楽なルート、ミスの原因の語彙（causes-1）は G1-2 で足す。画面（G2）、サーバー（G3・G4）、`omstr-wasm` への公開はまだ無い。

## 流れ

1. コース: 大会（`omstr-model` の `Event`）から `PublishedCourse::from_event` で取り出す。コントロールの地図の位置（mm）、座標設定（`paperToGrid` と投影）、分岐と蝶型を展開した変化（最大 64）を持つ。分析はこれだけを受け取る
2. 走り: GPX のテキスト（`RunInput`）。手で直すもの（平行移動 `offset`、変化 `variation`、通過 `passages`）を一緒に渡せる
3. 軌跡: 時刻順に並べ、12 m/s を超える飛びを落とし、1 秒ごとに補い、前後 3 秒で平滑する。計算は地図の mm に縮尺をかけた m（上が北ではなく地図の上）で行う
4. 通過: コントロールの円（既定 30 m）に入るたびに候補を 1 つ出し、コース順の動的計画法で選ぶ。コントロールは最接近の時刻（線分の上で補う）。そこで止まっていたら着いた時刻。スタートは円を出る前の、フィニッシュは円に入った後の生の点で「中心からの距離と時刻」に直線を当てて距離 0 の時刻。届かなかったコントロールは欠けとして残る
5. 平行移動: 通過の前後 10 秒の生の点にそれぞれ直線を当て、コントロールがその直線に乗るように走りごとのずれを最小二乗で求める。最初は半径を 2 倍にして拾い、3 回まで繰り返す（上限 40 m）。向きの違う区間が 2 つ以上あれば解ける
6. 変化: 変化を指定しなければ、すべての変化で通過を求めて費用（最接近の距離の和と飛ばしの罰）の小さいものを採る
7. 区間: 区間タイム、走った距離と直線距離、巡航の速さ、止まった秒、直線からの横のずれ、方位のずれ、上りと下り、心拍、曲がり（100 m あたりの角度、曲がりの数、折り返し）、出の向き、アタック。候補として、方位のずれ（`off_direction`）、減速（`slowdown`）、止まり（`stop`）、引き返し（`reversal`）、迷い（`hesitation`）を区間の始まりからの秒で出す
8. 比較: 同じ `legKey`（コントロールの記号を `-` でつないだもの。同じ走りで 2 度目は `#2`）を走った人どうしで、順位、トップとの差、基準（速い 3 分の 1 の中央値）との比、走りの速さの係数（比の中央値）から見た損、ルートの組（道すじを 20 点にそろえ、平均の距離 30 m 以内をつなぐ）

## 出力

`Analysis::report()` が `Report`（`schema: "omstr-track/1"`）を返す。形は `core/crates/omstr-track/tests/fixtures/report-shape.txt` に固定してある。

- `course`: コントロール（記号、役割、地図の mm と緯度経度）、変化（並びと `legKeys`）、半径
- `runs[]`: 変化、スタート時刻、合計、平行移動（`estimated`・`manual`・`none`）、通過（`index`・時刻・経過・最接近の距離・`detected`/`manual`/`missing`・疑わしさ）、区間（`summary` は欠けた区間で null、候補、比較）
- `legs[]`: 区間ごとの比較（走った人、トップ、基準、ルートの組）
- `problems[]`: 読めなかった走り。ほかの走りはそのまま分析する

`Analysis::series(run)` は 1 秒ごとの列（経過、区間とその中の秒、位置、累積距離、速さ、進む向き、次への方位とずれ、横のずれ、次までの距離、止まり、標高、心拍、ケイデンス）。数は丸めてある（秒と m は 0.1、緯度経度は 7 桁）。

通過を手で直すときは、`runs[].passages[].index` と時刻（ISO 8601）を `RunInput.passages` に入れて分析し直す。直した通過の前後では速さの上限を見ない。

## 開発用の道具

```bash
cd core
cargo run -p omstr-track --bin track-synth -- /tmp/synth                       # 合成のコースと GPX
cargo run -p omstr-track --features ocad --bin track-course -- course.ocd       # コースの一覧（.ocd かプロジェクトの zip）
cargo run -p omstr-track --features ocad --bin track-course -- course.ocd --course "Men-1" > course.json
cargo run -p omstr-track --features ocad --bin track-course -- course.ocd --visited run.gpx > course.json
cargo run -p omstr-track --bin track-analyze -- course.json a.gpx b.gpx --series /tmp/series > report.json
```

`--visited` は決まったコースを走っていない練習のために、近くを通ったコントロールを通った順に並べたコースを作る。OCAD のコース設定からは分岐を読まない。分岐のあるコースは omstr のプロジェクトから取り出す。

## 確かめ

- `cargo test -p omstr-track`: 合成の大会（直線・分岐・蝶型）と 7 人の走りで、通過が 1 秒以内（GPS の揺れが 4 m の走りのスタートとフィニッシュだけ 2 秒）、飛ばしたコントロールが欠けになること、手で直した通過、平行移動が 2 m 以内、指定した変化、植えた癖（大きくそれる、25 秒止まる、ジグザグ、引き返し）が植えた区間に出ること、比較、1 秒ごとの列、壊れた GPX、JSON の形
- 実データは入れない。`OMSTR_TRACK_COURSE`（`track-course` が書いた JSON）と `OMSTR_TRACK_GPX`（GPX のパスを `:` で区切る）を渡すと `tests/real_data.rs` が 1 本ごとに 2 秒以内に終わるかを見る
- `cargo build -p omstr-track --lib --target wasm32-unknown-unknown`（`--features ocad` でも）

## 分かっていること

- 前後 3 秒の平滑で、止まりの両端が数秒ずつ削れる。25 秒の止まりは 20 秒前後に見える
- 候補は重なって出る（止まりと減速など）。まとめて原因を付けるのは G1-2
- 方位のずれは直線の方位を基準にしている。道や回り込みのルートでも出るので、ルートの違いと見分けるのは G1-2
- 平行移動は走りごと。コース全体の相似変換は G3
