---
id: "ADR-17206832-efe9-4f2c-aeb4-92bba28dfd52"
type: adr
name: "追加した採点の軸の値の読み方は適用先の製品が自身の規範に書く"
description: "追加した採点の軸の値をどう選ぶかは mitodoke の規範に持たず、軸を追加した製品が自身の規範に書く。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定"
justifies:
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
references:
  - "ADR-4d6b855b-e9de-42c3-99e5-b25c97ac7f25"
  - "ADR-1a02013e-c57b-4079-9c72-8e9fe99e499a"
  - "ADR-7d91a497-b4bf-4792-8f26-811cce97d30c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:03:51+09:00"
---
# 追加した採点の軸の値の読み方は適用先の製品が自身の規範に書く

- ステータス: stable
- 日付: 2026-11-29
- 関連: [適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md), [複数の失敗方向を持つ risk は最も重い方向で採点する](risk-heaviest-direction.md), [自動検証の形骸化は守っていた対象の impact を引き継ぎ、引き継ぎ元をリンクで名指しする](check-decay-inherits-guarded-impact.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定

## 背景

適用先の製品は、risk の独自のフィールドを採点の軸に追加できる
（[適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md)）。
組み込みの軸 `likelihood` と `impact` は、値の選び方を mitodoke の規範が決めている。最も重い向きで
採点する規則（[複数の失敗方向を持つ risk は最も重い方向で採点する](risk-heaviest-direction.md)）と、
自動検証の形骸化が引き継ぐ規則
（[自動検証の形骸化は守っていた対象の impact を引き継ぎ、引き継ぎ元をリンクで名指しする](check-decay-inherits-guarded-impact.md)）
も、組み込みの軸に当てる規則である。追加した軸の値の選び方を誰が決めるかを決めなければならない。

## 決定

追加した採点の軸の値の読み方は、軸を追加した適用先の製品が自身の規範に書く。mitodoke の規範には
持たない。最も重い向きで採点する規則を追加した軸にどう当てるかも、この読み方に含める。

組み込みの採点の規則は変えない。

## 根拠

追加した軸は製品の独自のフィールドで、その意味を mitodoke は知らない。読み方を決めずにおくと、並列に
書く人がそれぞれ自前の尺度を作り、item 群が順位を付けなくなる。そのため読み方は要るが、書けるのは軸の
意味を知る製品である。

最も重い向きの規則は、向きごとに `impact` の行へ当てる形である。追加した軸ごとに重い向きが違うとき、
どの向きの組で `level` を引くかは軸の意味に依るので、これも製品の規範に任せる。

## 棄却した代替案

### よくある軸の読み方を mitodoke の規範が持つ

沈黙性のようなよくある軸の読み方を、mitodoke の規範が先に持つ案。軸の意味は製品の領域で決まる。
mitodoke が先に持つと、製品ごとの見直しが mitodoke の規範の変更になる。

### 最も重い向きの規則をすべての軸に及ぼす

軸ごとに重い向きが違うとき、どの向きの組で `level` を引くかの決まりが別に要る。
