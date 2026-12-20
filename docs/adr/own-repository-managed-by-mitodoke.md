---
id: "ADR-ab095494-ecad-4d21-abdc-53dae5194c4f"
type: adr
name: "mitodoke のリポジトリ自身を mitodoke で管理し、規範と文書管理の決定をその item として持つ"
description: "mitodoke のリポジトリ自身を mitodoke で管理し、solution を mitodoke、文書管理の規範をこのリポジトリの quality item、文書管理の決定をこのリポジトリの adr として持つ。"
section: product-scope
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "QA-ae2f173b-e4b1-412b-8b1f-bcdc38b46170"
supersedes:
  - "ADR-d252b2c6-d54a-40a7-9d0b-3658b333d1dc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:33:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:01+09:00"
---
# mitodoke のリポジトリ自身を mitodoke で管理し、規範と文書管理の決定をその item として持つ

- ステータス: stable
- 日付: 2026-12-20
- 関連: [適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md), [mitodoke の文書は mitodoke 自身で管理する](../quality/own-docs-managed-by-mitodoke.md), [製品は CLI・モデル・文書管理の規範・スキル・欠陥運用の規範を含む](../requirements/product-contents.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。規範は mitodoke のリポジトリ自身で管理し、適用先は写さず参照する ADR の「決定」節のうち、mitodoke のリポジトリ自身を mitodoke で管理する決定と、規範と文書管理の決定の置き場所の決定を書き直した

## 背景

製品には文書管理の規範を含める。何が規範に入るかは、要件 [製品は CLI・モデル・文書管理の規範・スキル・欠陥運用の規範を含む](../requirements/product-contents.md) が定める。この規範と、
文書管理の決定の記録を、どこに置くかを決める必要がある。

## 決定

mitodoke のリポジトリ自身を mitodoke で管理する。solution は mitodoke、文書管理の規範は mitodoke の quality item、
文書管理の決定は mitodoke の adr にする。

適用先の製品が規範をどう扱うかは、[適用先の製品は mitodoke の規範を写さず、mitodoke の文書として参照する](norms-referenced-not-copied-by-adopting-products.md) が決める。

## 根拠

mitodoke 自身を mitodoke で管理すれば、規範を含めた実際のグラフで、最初から CLI を確かめられる。

## 棄却した代替案

### mitodoke 自身は mitodoke で管理しない

実際のグラフで CLI を確かめる機会が得られない。

### 規範を item にせず、README などの散文の文書として持つ

規範が mitodoke のグラフの item にならないので、規範を含めた実際のグラフで CLI を確かめることができない。
