---
id: "ADR-29119264-b765-43b9-a0c5-795f20092b84"
type: adr
name: "level をすべての採点の軸の値の組を並べた 1 つの表で導く"
description: "level は軸ごとの段階に分けず、すべての採点の軸の値の組を過不足なく並べ、軸の名前を持つ 1 つの表で導く。"
section: model-config
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定"
justifies:
  - "REQ-cfa09935-9066-433a-a3ef-05ca83ad9a22"
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
references:
  - "ADR-4d6b855b-e9de-42c3-99e5-b25c97ac7f25"
  - "ADR-e4fa1734-b387-403f-84ba-f7d2f54889d8"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:11+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:12:29+09:00"
---
# level をすべての採点の軸の値の組を並べた 1 つの表で導く

- ステータス: stable
- 日付: 2026-11-29
- 関連: [適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md), [採点の軸と level の値を low・medium・high に固定する](risk-score-values-fixed-to-three.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定

## 背景

既定の導出表は、`likelihood` と `impact` の 9 通りの組のそれぞれに `level` を対応させる。適用先の
製品は採点の軸を追加でき（[適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md)）、
どの軸の値も low・medium・high に固定する
（[採点の軸と level の値を low・medium・high に固定する](risk-score-values-fixed-to-three.md)）。
軸が 3 本以上になったときに、`level` をどういう形の表で導くかを決めなければならない。

## 決定

`level` は、すべての採点の軸の値の組を過不足なく並べた 1 つの表で導く。軸が n 本なら表は 3 の n 乗行に
なる。表は、どの列をどの軸として読むかを軸の名前で持つ。

## 根拠

1 つの表なら軸を当てる順が無く、3 つ以上の軸の組でしか表せない対応も書ける。いまの表と、組の過不足を
確かめる契約テストを、軸の数を変えるだけで広げられる。

採点の軸は製品ごとに変わるので、表がどの列をどの軸として読むかを自身で名指す必要がある。軸の名前を
表のどこに書くかは書式の細目なので、この決定には含めない。

## 棄却した代替案

### 導出を段階に分ける

`likelihood` と `impact` から `level` を導き、追加した軸ごとに 9 行の表で調整する案。軸を当てる順で
結果が変わり、順の決まりが別に要る。3 つの軸の組でしか表せない対応も書けない。
