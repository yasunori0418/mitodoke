---
id: "ADR-42c60872-87e2-4b5a-8fc7-f0cd994d844e"
type: adr
name: "check は、test_case と supersedes の契約で、どちらの側の item に書いた relation も同じに数える"
description: "check は、test_case の covers と follows の契約と supersedes の先の契約で、反対の側の item に逆向きの名前で書いた relation も、張る側の item に書いた relation と同じに数える。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-3f258649-995e-404f-8bda-52fba8c0281d"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-3ce405ab-fc58-4267-98fa-e2197943a48e"
  - "ADR-869eb0c8-d2a2-4e2f-9016-2e9a0c55e627"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:45:50+09:00"
---
# check は、test_case と supersedes の契約で、どちらの側の item に書いた relation も同じに数える

- ステータス: stable
- 日付: 2026-12-25
- 関連: [gap は上流と下流のどちらの item に書いた辺も同じに数える](gap-counts-edges-written-from-either-side.md), [test_case は covers と follows をそれぞれ 1 本以上持つ](test-case-requires-covers-and-follows.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

sara-core は、`covers` を test_condition の側に `is_covered_by` で、`supersedes` を古い ADR の側に `superseded_by` で書いても、
同じ辺として読む。[gap は上流と下流のどちらの item に書いた辺も同じに数える](gap-counts-edges-written-from-either-side.md) は `gap` の数え方だけを決めていて、構造の契約の
「test_case の `covers` と `follows`」と「`supersedes` の先」が、反対の側に書いた辺を数えるかは決まっていなかった。

## 決定

`check` は、次の 2 つの契約で、どちらの側の item に書いた relation も同じに数える。

- test_case の `covers` と `follows`: test_condition の `is_covered_by` と test_plan の `is_followed_by` で書いた辺も、test_case が
  持つものとして数える
- `supersedes` の先: 古い ADR の `superseded_by` で書いた辺も調べる

## 根拠

sara-core が受け付けた辺は、書いた側に依らず同じ 2 つの item のつながりを表す。`check` と `gap` が同じ辺を同じに数えれば、
2 つの結果が食い違わない。

## 棄却した代替案

### test_case 自身に書いた relation だけを数える

`gap` の判定と食い違う。

### superseded_by で書いた辺を調べない

sara-core が読む辺の違反を見逃す。
