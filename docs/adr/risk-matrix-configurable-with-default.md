---
id: "ADR-a5c029eb-7e48-488b-a14f-d1a793a3bbe5"
type: adr
name: "level の導出表を設定で変えられるようにし、設定が無ければ既定の表を使う"
description: "risk の level を導く表を設定で差し替えられるようにし、設定に表が無ければ規範が持つ既定の表を使う。"
section: model-config
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。level の導出表を設定で変えられるようにし、値の集合は固定する ADR を書き直した"
justifies:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
supersedes:
  - "ADR-df3de1e7-fccf-48f2-9810-0553434bb7be"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:12:47+09:00"
---
# level の導出表を設定で変えられるようにし、設定が無ければ既定の表を使う

- ステータス: stable
- 日付: 2026-11-29
- 関連: [level の導出表を設定で変えられるようにし、値の集合は固定する](risk-matrix-configurable-values-fixed.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。level の導出表を設定で変えられるようにし、値の集合は固定する ADR を書き直した

## 背景

risk の `level` は、採点の軸の値の組から表で導く。既定の表は `likelihood` と `impact` がそれぞれ
low・medium・high の 9 通りの組に `level` を対応させ、規範
[risk の level は likelihood と impact から導き、手で決めない](../quality/risk-level-derived-from-likelihood-and-impact.md)
が持つ。導いた `level` は、test_condition の優先度と、人の確認が無い `level` が high の risk の報告に使う。

この表を製品で固定するか、適用先の製品が設定で変えられるようにするかを決めなければならない。

## 決定

risk の `level` を導く表を、設定で変えられるようにする。設定に表が無ければ、規範が持つ既定の表を使う。

## 根拠

製品によっては likelihood 以外の採点の観点がある。表を製品で固定すると、適用先の製品の採点を縛る。
適用先の製品が採点の軸を足すと、表の行がそもそも変わるので、表を設定で持てることが
[適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md) の前提になる。

設定に表が無ければ既定の表を使うので、設定を書かない製品の判定は既定の表のまま変わらない。値の集合を
固定する理由は [採点の軸と level の値を low・medium・high に固定する](risk-score-values-fixed-to-three.md) が持つ。

この決定では、次の代償を受け入れた。表を変えると、既存の risk の `level` が導出と食い違い、検査が
失敗する。表を変える変更で、`level` も書き直すことになる。

## 棄却した代替案

### 製品で固定する

表を製品で固定し、既定の表だけを使う案。製品によって likelihood 以外の採点の観点があり、固定すると
適用先の製品を縛る。
