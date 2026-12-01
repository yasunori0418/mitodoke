---
id: "UBQ-656c6c16-75cc-449b-993a-65070afe0f68"
type: ubiquitous_term
name: "test design technique"
description: "test_condition をテストケースへ展開するときに使う手法。technique のフィールドで 6 つの値から 1 つを選ぶ。"
name_ja: "テスト設計の技法"
avoid:
  - "テスト技法"
  - "設計技法"
section: graph
status: stable
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T12:19:40+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:16:18+09:00"
---
# test design technique

## Definition

A technique with a table of factors, used to derive test cases from a
[test condition](test-condition.md). Its identifier is `technique`, an optional field of
`test_condition` that holds one value. The values and their names are as follows.

| Value | Name |
|---|---|
| `equivalence_partitioning` | Equivalence partitioning |
| `boundary_value_analysis` | Boundary value analysis |
| `decision_table` | Decision table testing |
| `state_transition` | State transition testing |
| `combinatorial` | Combinatorial testing |
| `cfd` | CFD method |

CFD stands for Cause Flow Diagram. The names of the values follow the technique names of
ISTQB; the CFD method is the only one taken from outside ISTQB. The factors used for the
derivation are written in the paired JSON with the same slug, placed next to the
`test_condition`.

## Avoid

- テスト技法: a short Japanese name for the same concept. Write テスト設計の技法.
- 設計技法: a short Japanese name for the same concept, confused with techniques of software design. Write テスト設計の技法.

## 定義

[テスト条件](test-condition.md)をテストケースへ展開するときに使う、因子の表を持つ手法。識別子は
`technique` で、`test_condition` の任意のフィールドとして 1 つの値を書く。値と日本語名の対応は次のとおり。

| 値 | 日本語名 |
|---|---|
| `equivalence_partitioning` | 同値分割法 |
| `boundary_value_analysis` | 境界値分析 |
| `decision_table` | デシジョンテーブルテスト |
| `state_transition` | 状態遷移テスト |
| `combinatorial` | 組み合わせテスト |
| `cfd` | CFD 法 |

CFD は Cause Flow Diagram（原因流れ図）の略である。値の名前は ISTQB の技法名に合わせ、ISTQB の外からは
CFD 法だけを採る。展開に使う因子は `test_condition` の隣に置く同じ slug の対の JSON に書く。

## 避ける表現

- テスト技法: 同じ概念の短い呼び名。テスト設計の技法と書く。
- 設計技法: 同じ概念の短い呼び名で、ソフトウェアの設計の手法と紛れる。テスト設計の技法と書く。
