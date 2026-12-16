# 構成図

`node scripts/architecture.mjs` がコードから作る。手で直さない。`scripts/test.sh` が、コードと食い違っていないかと、下の決まりを守っているかを確かめる。

## Rust の部品（core/crates）

矢印は「頼っている」向き。上の段の部品は下の段の部品にだけ頼れる。ほかの部品を通して届く矢印は省いている。

```mermaid
flowchart TD
  subgraph layer0[" "]
    direction LR
    omstr_path["omstr-path"]
    omstr_ocad["omstr-ocad"]
  end
  subgraph layer1[" "]
    direction LR
    omstr_text["omstr-text"]
  end
  subgraph layer2[" "]
    direction LR
    omstr_model["omstr-model"]
  end
  subgraph layer3[" "]
    direction LR
    omstr_rules["omstr-rules"]
    omstr_symbolize["omstr-symbolize"]
    omstr_underlay["omstr-underlay"]
  end
  subgraph layer4[" "]
    direction LR
    omstr_edit["omstr-edit"]
    omstr_track["omstr-track"]
  end
  subgraph layer5[" "]
    direction LR
    omstr_export["omstr-export"]
  end
  subgraph layer6[" "]
    direction LR
    omstr_pdf["omstr-pdf"]
  end
  subgraph layer7[" "]
    direction LR
    omstr_wasm["omstr-wasm"]
  end
  omstr_edit --> omstr_rules
  omstr_export --> omstr_edit
  omstr_export --> omstr_symbolize
  omstr_export --> omstr_underlay
  omstr_model --> omstr_text
  omstr_pdf --> omstr_export
  omstr_rules --> omstr_model
  omstr_rules --> omstr_ocad
  omstr_symbolize --> omstr_model
  omstr_symbolize --> omstr_ocad
  omstr_text --> omstr_path
  omstr_track --> omstr_rules
  omstr_underlay --> omstr_model
  omstr_wasm --> omstr_export
  omstr_wasm --> omstr_track
```

| 部品 | 役目 |
| --- | --- |
| omstr-wasm | Web から Rust を呼ぶ境目 |
| omstr-pdf | コース地図の PDF を書く |
| omstr-export | 画面と書き出しのための描画 |
| omstr-edit | 編集の操作と、元に戻せる編集の状態 |
| omstr-track | GPX の走った跡を区間ごとに調べ、地図があれば遅れの理由の候補を挙げる（試作） |
| omstr-rules | コースの決まり（交差や分かれ道など）を確かめる |
| omstr-symbolize | 地図の記号を描ける形にする |
| omstr-underlay | 下絵（PDF や画像）を扱う |
| omstr-model | 大会・コース・コントロールなどの中身と、その置き方 |
| omstr-text | 文字の形と並べ方（フォント） |
| omstr-path | 線や面の形（パス）と、その計算 |
| omstr-ocad | OCAD の地図ファイルを読み書きする |

## Web の部品（web/src）

画面は HTML から読み込まれる部品。画面の部品をほかから読み込まない。

```mermaid
flowchart TD
  subgraph pages["画面"]
    analysis["analysis"]
    app["app"]
    bench["bench"]
    canvasCheck["canvasCheck"]
    editor["editor"]
    pdfCheck["pdfCheck"]
    projects["projects"]
    renderCheck["renderCheck"]
  end
  subgraph shared["共有の部品"]
    canvas["canvas"]
    fonts["fonts"]
    heavy["heavy"]
    routes["routes"]
    storage["storage"]
    sw["sw"]
    workers["workers"]
  end
  pkg[["pkg（omstr-wasm）"]]
  analysis --> canvas
  analysis --> fonts
  analysis --> heavy
  analysis --> pkg
  analysis --> routes
  analysis --> storage
  app --> heavy
  app --> pkg
  bench --> fonts
  bench --> heavy
  bench --> pkg
  canvas --> bench
  canvas --> fonts
  canvas --> heavy
  canvas --> pkg
  canvas --> storage
  canvasCheck --> canvas
  canvasCheck --> fonts
  canvasCheck --> heavy
  canvasCheck --> pkg
  editor --> app
  editor --> canvas
  editor --> fonts
  editor --> heavy
  editor --> pkg
  editor --> routes
  editor --> storage
  heavy --> storage
  heavy -. Worker を起こす .-> workers
  projects --> app
  projects --> heavy
  projects --> pkg
  projects --> routes
  projects --> storage
  renderCheck --> bench
  renderCheck --> fonts
  renderCheck --> heavy
  renderCheck --> pkg
  storage --> pkg
  workers --> heavy
  workers --> pkg
  workers --> storage
```

| 部品 | 役目 |
| --- | --- |
| analysis | GPX の走りを振り返る画面 |
| app | 入口の画面と、Service Worker の登録 |
| bench | 描画の速さを測る画面。地図を描く部品の一部もまだここにある |
| canvas | 地図をキャンバスに描く部品 |
| canvasCheck | 地図の窓を Swift 版と照らし合わせる画面 |
| editor | コースを編集する画面 |
| fonts | 日本語フォントの読み込み |
| heavy | 重い計算を Worker に頼む口 |
| pdfCheck | PDF を Swift 版と照らし合わせる画面 |
| pkg | omstr-wasm から作られる、Rust を呼ぶ境目 |
| projects | プロジェクトの一覧の画面 |
| renderCheck | 描画を Swift 版と照らし合わせる画面 |
| routes | 画面のアドレス |
| storage | 端末への保存 |
| sw | オフラインで使うための Service Worker |
| workers | Worker の中で動く重い計算 |

### 決まりの例外（直す予定）

| 読み込み | いつまで |
| --- | --- |
| canvas → bench | bench の Camera と描画の部品を canvas へ移すまでの間 |
| editor → app | Service Worker の登録を共有の部品へ移すまでの間 |
| projects → app | Service Worker の登録を共有の部品へ移すまでの間 |
| renderCheck → bench | bench の Camera と描画の部品を canvas へ移すまでの間 |
