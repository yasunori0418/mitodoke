---
id: "ADR-b4d8cc81-c663-4355-a422-5ef910cf87d0"
type: adr
name: "check は、gap の情報の一覧と到達率を結果に出さない"
description: "check は、つながりの欠けを item にするが、gap が結果の情報に置く免除の一覧・人の判断の一覧・到達率は、結果の情報にも text 出力にも出さない。"
section: json-output
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:00+09:00"
---
# check は、gap の情報の一覧と到達率を結果に出さない

- ステータス: stable
- 日付: 2026-12-25
- 関連: [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

`check` は、`gap` が報告するつながりの欠けを束ねる。`gap` は、欠けのほかに、`risk_exempt` を持つ requirement の一覧、
`human_judgement` を持つ test_condition の一覧、`infrastructure_exempt` を持つ quality の一覧と、到達率を `result.info` に
置く。これらを `check` の結果にも出すかは決まっていなかった。

## 決定

`check` は、`gap` の情報の一覧と到達率を、`result.info` にも text 出力にも出さない。

## 根拠

情報の一覧と到達率は指摘ではなく、`check` の合否に関わらない。見たいときは、`gap` を実行すれば足りる。

## 棄却した代替案

### check にも、gap の情報の一覧と到達率を出す

同じ情報が 2 つのサブコマンドに出て、`check` の text 出力が、指摘でない行で長くなる。
