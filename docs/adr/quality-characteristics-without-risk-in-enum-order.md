---
id: "ADR-19dfac95-03eb-43dd-ac2a-bf32848bd0eb"
type: adr
name: "有効な risk を持たない品質特性は、モデルの enum の順に並べる"
description: "gap が報告する、有効な risk を持たない品質特性は、モデルの quality_characteristic の enum の順（ISO/IEC 25010:2023 の 9 つの品質特性の並び）に並べる。"
section: inspection
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
references:
  - "ADR-9359932e-a2bd-4ea7-b039-aae160063443"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:03+09:00"
---
# 有効な risk を持たない品質特性は、モデルの enum の順に並べる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [risk に ISO/IEC 25010:2023 の品質特性を 1 つ必須で持たせる](risk-quality-characteristic.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`gap` は、有効な `risk` を 1 本も持たない品質特性を報告する。品質特性は、[risk に ISO/IEC 25010:2023 の品質特性を 1 つ必須で持たせる](risk-quality-characteristic.md) が決めた
`quality_characteristic` の enum の 9 つの値である。報告する品質特性をどの順に並べるかは、どの文書にも無かった。
写した契約テストは、JSON の配列の順まで確かめている。

結果の並び順は、`gap` と `fresh` の結果の item、`index.md` の節の中の行、`verify` の一覧、品質特性の 4 か所で
決める。この ADR は品質特性の順だけを決める。

## 決定

`gap` が報告する、有効な `risk` を持たない品質特性は、モデルの `quality_characteristic` の enum の順に並べる。
順は `functional_suitability`・`performance_efficiency`・`compatibility`・`interaction_capability`・
`reliability`・`security`・`maintainability`・`flexibility`・`safety` である。

## 根拠

並び順を定めないと、出力が実行ごとに変わりうる。写した契約テストの期待のとおりに並べれば、期待を読み替えずに済む。

品質特性は文書ではなく、ID もファイルも持たない。モデルが持つ enum の並びが、決まった 1 つの順になる。

## 棄却した代替案

### 並び順は定めず、引き継がない

出力が実行ごとに変わりうる。

### 4 か所の並び順を 1 本の ADR にまとめる

4 か所の理由は共通するが、1 か所の順だけを覆しても、ほかの順はそのまま残る。単独で覆せる決定ごとに分ける。
