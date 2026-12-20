---
id: "ADR-fa618b74-977d-4aac-9479-9953fe3e6eaa"
type: adr
name: "ADR の justifies の対象を requirement・design・infrastructure・quality・test_plan にする"
description: "adr の justifies の対象を、規範を持つ requirement・design・infrastructure・quality・test_plan の 5 型にする。"
section: graph-model
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-1d295034-9bab-4e30-9ead-173e5f56c396"
references:
  - "ADR-108834af-8bf2-40f7-9ccd-2c46bf50c5b8"
  - "ADR-66929fa6-592d-4abd-8fcb-d46cad085c59"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:25:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:04+09:00"
---
# ADR の justifies の対象を requirement・design・infrastructure・quality・test_plan にする

- ステータス: stable
- 日付: 2026-12-20
- 関連: [テスト計画と品質方針を別々の型で受け、どちらも solution を親にする](test-plan-and-quality-as-separate-types-under-solution.md), [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), GitHub Issue #303, `docs/model.yaml`
- 起点: issue #303 の計画（2026-12-20）で確定。ADR の justifies 対象を specification を持つ全型に広げる ADR を書き直した

## 背景

ADR は、決めた規範を持つ item へ `justifies` で接続する。規範を持つ型は `requirement` / `design` /
`infrastructure` のほかに、`quality` と `test_plan` もある
（[テスト計画と品質方針を別々の型で受け、どちらも solution を親にする](test-plan-and-quality-as-separate-types-under-solution.md)）。
`justifies` の対象にどの型を含めるかを決める必要がある。

## 決定

`adr` の `justifies` の対象を `requirement` / `design` / `infrastructure` / `quality` / `test_plan` の
5 型にする。規範を item のどこに書くかは
[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md) が決める。

## 根拠

ADR は「なぜその規範にしたか」を残し、規範そのものは `justifies` の先の item が持つ。品質方針やテスト計画の
規範も決定から生まれるので、その決定を記録した ADR から辿れる必要がある。

## 棄却した代替案

### 対象を `requirement` / `design` / `infrastructure` のまま据え置く

`quality` と `test_plan` の規範を決める ADR が、その item へ接続できない。
