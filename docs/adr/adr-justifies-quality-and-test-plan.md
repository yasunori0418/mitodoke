---
id: "ADR-1d295034-9bab-4e30-9ead-173e5f56c396"
type: adr
name: "ADR の justifies 対象を specification を持つ全型に広げる"
section: graph-model
status: deprecated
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
    at: "2026-11-28T21:22:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:09+09:00"
---
# ADR の justifies 対象を specification を持つ全型に広げる

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `adr` の `justifies` の対象を `requirement` / `design` / `infrastructure` / `quality` / `test_plan` にする → [ADR の justifies の対象を requirement・design・infrastructure・quality・test_plan にする](adr-justifies-requirement-design-infrastructure-quality-test-plan.md)
> - `specification` を持つ型には、どれにも ADR から接続できる → 後継なし（前提のフィールド `specification` は [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md) で撤回した）

- ステータス: deprecated
- 日付: 2026-11-03
- 関連: [テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md), [model.yaml で組み込みモデルを全面置換し、汎用の型名を使う](model-yaml-full-replacement.md), GitHub Issue #583, #237, #203, `docs/model.yaml`
- 起点: epic #203 の grilling セッション（2026-08-08）で確定。ADR-0049 §5 を書き直した

## 背景

`adr` の `justifies` は、`requirement` / `design` / `infrastructure` だけを対象にしていた。quality と
test_plan を設けた（[テスト計画と品質方針を別々の型で受ける](test-plan-and-quality-as-separate-types.md)）ことで、規範の文を持つ型が増えた。

## 決定

`adr` の `justifies` の対象を `requirement` / `design` / `infrastructure` / `quality` / `test_plan` にする。
`specification` を持つ型には、どれにも ADR から接続できる。

## 根拠

ADR は「なぜその規範にしたか」を残し、規範そのものは `justifies` の先の item が持つ。品質方針やテスト計画の
規範も決定から生まれるので、その決定を記録した ADR から辿れる必要がある。

## 棄却した代替案

### 対象を `requirement` / `design` / `infrastructure` のまま据え置く

quality と test_plan の規範を決める ADR が、その item へ接続できない。
