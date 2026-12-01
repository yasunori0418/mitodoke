---
id: "ADR-f3f9491f-d6f4-4742-82da-4933ad3d8db1"
type: adr
name: "risk の親に test_plan を含めない"
section: risk-test-defect
status: stable
sources:
  - id: "issue-583"
    resource: "https://github.com/yasunori0418/layat/issues/583"
    title: "#583"
  - id: "issue-237"
    resource: "https://github.com/yasunori0418/layat/issues/237"
    title: "#237"
  - id: "issue-203"
    resource: "https://github.com/yasunori0418/layat/issues/203"
    title: "#203"
origin: "epic #203 の grilling セッション（2026-08-08）で確定。ADR-0049 §2b を書き直した"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
references:
  - "ADR-96c9e105-7468-46f2-a786-99425fc510c1"
  - "ADR-2457aa00-fab7-4c99-af53-2e6643c21c79"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T07:29:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:39:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:12:52+09:00"
---
# risk の親に test_plan を含めない

- ステータス: stable
- 日付: 2026-11-03
- 関連: [テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md), [model.yaml で組み込みモデルを全面置換し、汎用の型名を使う](model-yaml-full-replacement.md), GitHub Issue #583, #237, #203, `docs/model.yaml`
- 起点: epic #203 の grilling セッション（2026-08-08）で確定。ADR-0049 §2b を書き直した

## 背景

test_plan を設けた（[テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md)）ことで、risk の親に test_plan を加える
かどうかを決める必要があった。テスト計画はどの risk を扱うかを述べるので、両者には関係がある。

## 決定

risk の `parent_types` は `requirement` と `design` だけにし、test_plan を含めない。

## 根拠

risk の親は「そのリスクが何に対して発生しているか」を表す。リスクが発生するのは要件や設計に対してで、
テスト計画はリスクへの対処の側にある。

テスト計画がどの risk を扱うかは、下流の test_condition から `mitigates` で risk へ張る辺で既に辿れる。
親としても張ると同じ関係を二重に持つ。

## 棄却した代替案

### risk の親に test_plan を加える

リスクの発生元と対処を同じ親の辺で表すことになり、`threatens` の意味がぼやける。

### risk と test_plan の間に peer relation を新設する

テスト計画との紐付けは test_condition 経由で足りている。不足が見えないうちに relation を足さない。
