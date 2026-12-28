---
id: "ADR-9c5f010a-2e7c-46fc-9c66-2a5136a95d6b"
type: adr
name: "追加した採点の軸の値を持たない risk を、level の導出の違反にする"
description: "check は、設定の導出表が名指す追加の採点の軸の値を持たない risk を、risk の level の導出の違反にする。"
section: model-config
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
references:
  - "ADR-4d6b855b-e9de-42c3-99e5-b25c97ac7f25"
  - "ADR-17206832-efe9-4f2c-aeb4-92bba28dfd52"
  - "ADR-29119264-b765-43b9-a0c5-795f20092b84"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:52+09:00"
---
# 追加した採点の軸の値を持たない risk を、level の導出の違反にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md), [追加した採点の軸の値の読み方は適用先の製品が自身の規範に書く](added-axis-reading-in-product-norm.md), [level をすべての採点の軸の値の組を並べた 1 つの表で導く](risk-level-from-all-axis-combinations.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

適用先の製品は、`risk` の独自のフィールドを採点の軸に加えられる。加えるフィールドは必須でなくてよいので、軸の値を持たない
risk も item になる。[level をすべての採点の軸の値の組を並べた 1 つの表で導く](risk-level-from-all-axis-combinations.md) は、`level` をすべての軸の値の組から導くと決めているが、値が
欠けた risk の扱いは決まっていなかった。

## 決定

`check` は、導出表に追加した軸の値を持たない risk を、risk の `level` の導出の違反にする。

## 根拠

軸の値の組が揃わないと、導出表から `level` を導けない。違反にすれば、軸を加えたあとに採点し直していない risk を見つけられる。

## 棄却した代替案

### 軸の値の欠けを検査しない

根拠の無い `level` を違反にしない。

### 軸にするフィールドを必須にさせる

欠けが読み飛ばしになり、軸を 1 つ加えただけで、既存の risk を直し終えるまで `gap` や `new` が止まる。
