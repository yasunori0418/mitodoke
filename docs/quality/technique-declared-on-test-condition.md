---
id: "QA-d40ee9e1-0c84-415c-bd3b-ea3c590d4f97"
type: quality
name: "テスト設計の技法は test_condition の technique で宣言し、因子は対の JSON に書く"
description: "test_condition は展開に使うテスト設計の技法を任意の technique に 1 つだけ書き、因子は同じ slug の対の JSON に書く。technique の無い test_condition は欠けとして報告しない。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T22:01:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T21:58:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:25:17+09:00"
---
# テスト設計の技法は test_condition の technique で宣言し、因子は対の JSON に書く

## 仕様

`test_condition` は「この条件をこの技法で展開する」という予定を、任意の `technique` に 1 つの値で書く。
値は因子の表を持つ 6 つの技法（`equivalence_partitioning`・`boundary_value_analysis`・`decision_table`・
`state_transition`・`combinatorial`・`cfd`）のどれか 1 つに限る。2 つの技法で展開したい条件は `test_condition` を分ける。人が最終的に
合否を判断する条件でも、因子の表から手順書のケースを展開することがあるので、`human_judgement` を持つ
`test_condition` にも書ける。

`technique` を持つ `test_condition` は、同じディレクトリに同じ slug の対の JSON `<slug>.test-design.json` を持つ。
因子・遷移・規則は frontmatter に書かず、`test_condition` と同じディレクトリに置く同じ slug の
`<slug>.test-design.json` に書く。対は同じディレクトリの同じ slug だけで決め、JSON には
`test_condition` の ID を書かない。JSON は `technique` に、対の `test_condition` と同じ値を持つ。対の JSON は、その技法の因子を
`dev/schemas/test-design.schema.json` の形で持つ。

`technique` を持たない `test_condition` は欠けではないので、未カバーとしても情報としても一覧にしない。

## 出典

根拠の決定は次の ADR が持つ。

- [test_condition に、テストケースへ展開するテスト設計の技法を technique で持たせる](../adr/test-condition-technique.md)
- [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](../adr/test-design-factors-in-paired-json.md)
