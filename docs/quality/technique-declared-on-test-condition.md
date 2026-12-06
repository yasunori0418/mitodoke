---
id: "QA-d40ee9e1-0c84-415c-bd3b-ea3c590d4f97"
type: quality
name: "テスト設計の技法は test_condition の technique で宣言し、因子は対の JSON に書く"
description: "test_condition は展開に使うテスト設計の技法を任意の technique に 1 つだけ書き、因子は同じ slug の対の JSON に書く。technique の無い test_condition は欠けとして報告しない。"
specification: "A `test_condition` MAY carry, in `technique`, the [test design technique](../ubiquitous-language/test-design-technique.md) used to derive its test cases, whether or not it carries `human_judgement`. When `technique` is written, it SHALL be exactly one of `equivalence_partitioning`, `boundary_value_analysis`, `decision_table`, `state_transition`, `combinatorial` and `cfd`, and a condition to be derived with two techniques SHALL be split into two test conditions. A `test_condition` that carries `technique` SHALL have a paired JSON `<slug>.test-design.json` with the same slug in the same directory. The paired JSON SHALL hold the factors of that technique in the shape of `dev/schemas/test-design.schema.json`, and SHALL NOT hold the ID of the `test_condition`. A `test_condition` without `technique` SHALL NOT be reported as a gap."
specification_ja: "`test_condition` は、テストケースへ展開する[テスト設計の技法](../ubiquitous-language/test-design-technique.md)を、`human_judgement` の有無に関わらず `technique` に書いてもよい。`technique` を書くときは `equivalence_partitioning`・`boundary_value_analysis`・`decision_table`・`state_transition`・`combinatorial`・`cfd` のどれか 1 つを書かなければならず、2 つの技法で展開する条件は `test_condition` を分けなければならない。`technique` を持つ `test_condition` は同じディレクトリに同じ slug の対の JSON `<slug>.test-design.json` を持たなければならない。対の JSON はその技法の因子を `dev/schemas/test-design.schema.json` の形で持たなければならず、`test_condition` の ID を持ってはならない。`technique` を持たない `test_condition` を、欠けとして報告してはならない。"
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:53:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T21:58:39+09:00"
---
# テスト設計の技法は test_condition の technique で宣言し、因子は対の JSON に書く

## 仕様

`test_condition` は「この条件をこの技法で展開する」という予定を、任意の `technique` に 1 つの値で書く。
値は因子の表を持つ 6 つの技法（`equivalence_partitioning`・`boundary_value_analysis`・`decision_table`・
`state_transition`・`combinatorial`・`cfd`）のどれか 1 つに限る。2 つの技法で展開したい条件は `test_condition` を分ける。人が最終的に
合否を判断する条件でも、因子の表から手順書のケースを展開することがあるので、`human_judgement` を持つ
`test_condition` にも書ける。

因子・遷移・規則は frontmatter に書かず、`test_condition` と同じディレクトリに置く同じ slug の
`<slug>.test-design.json` に書く。対は同じディレクトリの同じ slug だけで決め、JSON には
`test_condition` の ID を書かない。JSON は `technique` に、対の `test_condition` と同じ値を持つ。対の JSON は、その技法の因子を
`dev/schemas/test-design.schema.json` の形で持つ。

`technique` を持たない `test_condition` は欠けではないので、未カバーとしても情報としても一覧にしない。

## 出典

根拠の決定は次の ADR が持つ。

- [test_condition に、テストケースへ展開するテスト設計の技法を technique で持たせる](../adr/test-condition-technique.md)
- [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](../adr/test-design-factors-in-paired-json.md)
