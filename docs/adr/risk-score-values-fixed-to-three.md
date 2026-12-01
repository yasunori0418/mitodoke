---
id: "ADR-e4fa1734-b387-403f-84ba-f7d2f54889d8"
type: adr
name: "採点の軸と level の値を low・medium・high に固定する"
description: "組み込みの軸・追加した軸・level の値の集合を low・medium・high に固定し、設定では変えさせない。"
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
    at: "2026-12-01T22:13:03+09:00"
---
# 採点の軸と level の値を low・medium・high に固定する

- ステータス: stable
- 日付: 2026-11-29
- 関連: [level の導出表を設定で変えられるようにし、値の集合は固定する](risk-matrix-configurable-values-fixed.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。level の導出表を設定で変えられるようにし、値の集合は固定する ADR を書き直した

## 背景

risk の `level` を導く表は設定で変えられ、適用先の製品は採点の軸を追加できる
（[適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md)）。
組み込みの軸 `likelihood`・`impact` と `level` の値は low・medium・high である。追加した軸の値と、
組み込みの値の集合を、設定で変えられるようにするかを決めなければならない。

## 決定

採点の軸と `level` の値の集合を low・medium・high に固定し、設定では変えられないようにする。組み込みの
軸 `likelihood`・`impact`、適用先の製品が追加した軸、`level` のすべてに当てる。

## 根拠

人の確認が無い `level` が high の risk の報告は、`level` の値 `high` を前提にする。

すべての軸の値を固定すれば、導出表に並ぶ組の数は軸の数だけで決まる（軸が n 本なら 3 の n 乗）。表の
組の過不足の確かめ方が 1 つで済む。

## 棄却した代替案

### 追加した軸の値の集合を製品が自由に決める

値の集合ごとに表の行数と確かめ方が変わり、契約テストと CLI の実装が複雑になる。必要が出たら、
新しい ADR でこの決定を置き換えて広げられる。
