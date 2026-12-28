---
id: "ADR-5dc84b6a-c503-41ce-b3e2-2f4330b6a6eb"
type: adr
name: "先の item が無い covers と follows も、test_case が持つものとして数える"
description: "check は、先の item が存在しない covers か follows だけを持つ test_case を、その relation を持つものとして数え、壊れた参照の違反だけを報告する。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-3f258649-995e-404f-8bda-52fba8c0281d"
references:
  - "ADR-869eb0c8-d2a2-4e2f-9016-2e9a0c55e627"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:33+09:00"
---
# 先の item が無い covers と follows も、test_case が持つものとして数える

- ステータス: stable
- 日付: 2026-12-25
- 関連: [test_case は covers と follows をそれぞれ 1 本以上持つ](test-case-requires-covers-and-follows.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

test_case は `covers` と `follows` をそれぞれ 1 本以上持つ。先の item が存在しない relation は壊れた参照の違反になり、
グラフに辺ができない。そうした `covers` だけを持つ test_case を、`covers` を持つものとして数えるかは決まっていなかった。

## 決定

`check` は、先の item が存在しない `covers` と `follows` も、test_case が持つものとして数える。報告するのは壊れた参照の違反だけに
する。

## 根拠

test_case は relation を書いていて、誤っているのは先の ID である。壊れた参照の指摘だけで、直す場所が分かる。

## 棄却した代替案

### グラフにできた辺だけで数える

ID の誤記 1 つが 2 件の指摘になる。
