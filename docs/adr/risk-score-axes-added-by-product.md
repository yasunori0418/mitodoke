---
id: "ADR-4d6b855b-e9de-42c3-99e5-b25c97ac7f25"
type: adr
name: "適用先の製品が risk の採点の軸を追加できるようにする"
description: "組み込みの likelihood と impact は必須のまま、製品が risk に追加した独自のフィールドを level の導出表の軸に加えられるようにする。"
section: model-config
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。level の導出表を設定で変えられるようにし、値の集合は固定する ADR を書き直した"
justifies:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
supersedes:
  - "ADR-df3de1e7-fccf-48f2-9810-0553434bb7be"
references:
  - "ADR-a5c029eb-7e48-488b-a14f-d1a793a3bbe5"
  - "ADR-c5dd9c1d-aaa0-44fd-b1d8-e0544f01b0dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:12:56+09:00"
---
# 適用先の製品が risk の採点の軸を追加できるようにする

- ステータス: stable
- 日付: 2026-11-29
- 関連: [level の導出表を設定で変えられるようにし、値の集合は固定する](risk-matrix-configurable-values-fixed.md), [level の導出表を設定で変えられるようにし、設定が無ければ既定の表を使う](risk-matrix-configurable-with-default.md), [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。level の導出表を設定で変えられるようにし、値の集合は固定する ADR を書き直した

## 背景

risk の `level` は、`likelihood` と `impact` の 2 つを採点の軸にして導出表で導く。導出表は設定で
変えられる（[level の導出表を設定で変えられるようにし、設定が無ければ既定の表を使う](risk-matrix-configurable-with-default.md)）。
設定で変えられるのを 2 つの軸の組から `level` への対応だけにするか、採点の軸そのものを適用先の製品が
増やせるようにするかを決めなければならない。

## 決定

適用先の製品は、risk の採点の軸を任意に追加できる。製品は risk に独自のフィールドを追加し、それを
`level` の導出表の軸に加えられる。

組み込みの採点の軸は `likelihood` と `impact` の 2 つで、どの製品でも必須のまま変えられない。
気付けるかどうか（沈黙性）は、追加できる軸の一例である。

## 根拠

採点の観点は製品の領域で違う。たとえば、影響を受ける利用者の範囲や、気付けるかどうかである。製品に
よっては likelihood 以外の観点があり、軸を固定すると適用先の製品を縛る。

組み込みの定義を変えずに追加だけを許すのは、
[独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md) と同じ向きである。
その決定は組み込みの型への独自のフィールドの追加を許しており、追加した軸はそのフィールドを採点に使う。

組み込みの 2 軸を必須に残すので、どの製品でも `level` と、人の確認が無い `level` が high の risk の報告の
前提は保てる。

## 棄却した代替案

### 採点の軸を likelihood と impact の 2 つに固定する

製品によっては likelihood 以外の観点があり、固定すると適用先の製品を縛る。

### 気付けるかどうかの軸 1 つだけを、選べる組み込みの軸にする

ほかの観点（たとえば影響を受ける利用者の範囲）を持つ製品が、また同じ決定の見直しを要する。
