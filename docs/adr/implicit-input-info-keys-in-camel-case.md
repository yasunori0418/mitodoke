---
id: "ADR-33e50cd5-177d-41dd-978f-29a59de43b0d"
type: adr
name: "info のキーのキャメルケースの綴りは、トップレベルの info に置く暗黙の入力の記録に限る"
description: "トップレベルの `info` に置く、設定ファイルのパスと暗黙の入力の記録のキーをキャメルケースにし、この綴りの規則を `result.info` のキーには当てない。"
section: json-output
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-ecc41a24-b465-4ab9-ba1b-e56dc5f8a17c"
supersedes:
  - "ADR-79c6a5d6-ee56-4516-a61b-98c611da9082"
references:
  - "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
  - "ADR-36a75f02-d577-4831-910f-8cf60eb34f68"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:53+09:00"
---
# info のキーのキャメルケースの綴りは、トップレベルの info に置く暗黙の入力の記録に限る

- ステータス: stable
- 日付: 2026-12-23
- 関連: [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), [更新漏れを検査しなかったことと、欠けたグラフで働かせなかった契約の名前を、result.info の 2 つのキーに分けて記録する](update-check-skip-and-contracts-not-run-recorded-in-result-info.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定。作業ディレクトリは workingDirectory に出し、設定ファイルのパスは常に info に記録する ADR の「決定」節のうち、`info` のキーの綴りの決定を、暗黙の入力の記録に限る形に書き直した

## 背景

エンベロープには `info` が 2 か所にある。トップレベルの `info` には、読んだ設定ファイルのパスと暗黙の入力を記録する。
`result.info` には、`gap` の情報の一覧と到達率や、更新漏れを検査しなかったことの記録のような、サブコマンドの結果を置く。

`gap` の要件は、`result.info` のキーを `exempt`・`exempt_quality`・`human_judgement`・`reach` と定めている。
どの `info` のキーをキャメルケースで綴るかを決める必要がある。

## 決定

トップレベルの `info` に置く、設定ファイルのパスと暗黙の入力の記録のキーは、outturn のフィールドに合わせてキャメルケースに
する。この綴りの規則は `result.info` のキーには当てない。`gap` の `result.info` のキーは、要件のとおりスネークケースにする。

## 根拠

暗黙の入力の記録は outturn が求める記録なので、outturn のフィールドの綴りに揃える。`gap` の `result.info` のキーは
`human_judgement` のようなモデルのフィールドの名前に対応するので、モデルと同じ綴りなら、結果を読む側が対応を変換せずに
たどれる。

## 棄却した代替案

### `result.info` のキーもキャメルケースにする

モデルのフィールドの名前との対応が切れる。スネークケースの `generated_update_check_skipped` を決めた ADR とも割れ、直す ADR と
要件が多い。
