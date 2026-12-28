---
id: "RISK-b62f399e-1a4e-4d2f-a238-62d492474a50"
type: risk
name: "gap が免除の欄と対象外の品質特性の宣言を読み誤り、品質特性の報告を誤る"
description: "gap が免除の欄と対象外の品質特性の宣言を読み誤り、品質特性の報告を誤る"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: inspection
status: stable
threatens:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:29:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:46:07+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:19+09:00"
---
# gap が免除の欄と対象外の品質特性の宣言を読み誤り、品質特性の報告を誤る

## リスク

`gap` が、免除の欄と人が判断する印の欄、対象外の品質特性の宣言を読み誤り、つながりの欠けか情報の一覧を
誤る懸念である。[gap は、要件の無い要求、廃止した要求の下の要件、リスクを持たない品質特性を報告し、人が判断するテスト条件を一覧にする](../requirements/gap-reports-upstream-and-quality-characteristic-gaps.md) は、`risk_exempt` を持つ `requirement` を欠けとして報告せずに一覧にすること、3 つの欄の
空の値を欄を持たないものとして扱うこと、宣言した品質特性を報告しないこと、9 つの品質特性をその並びの順に出すことを
求める。失敗の向きは次の 6 つある。

- `risk_exempt` を持つ `requirement` を `threatens` されない `requirement` として報告するか、`risk_exempt` を持つ
  有効な `requirement` を一覧から落とす
- `risk_exempt`・`infrastructure_exempt` の値が長さ 0 の文字列か null の item を免除とみなし、欠けを見逃す。
  値が空の `human_judgement` を持つ `test_condition` を一覧に出す。空白だけの値を空とみなし、免除か一覧から外す
- 対象外の宣言を読み誤り、宣言した特性を報告するか、宣言していない特性を外す。宣言が無いときか、宣言の一覧が
  空のときに、特性を外す
- 9 つの品質特性の一部しか見ず、有効な `risk` を持たない特性を報告しない
- 有効な `risk` を持たない品質特性を、9 つの並びと違う順に出す
- item が 0 件のグラフで、対象外に宣言していない品質特性を報告せず、exit code 0 で終わる

最も重い向きは、空の値を免除とみなす向き、宣言していない特性を外す向き、9 つの一部しか見ない向きのように、
欠けを見逃す向きで、この risk はこの向きで採点する。見逃された欠けは報告に出ないので、誤りは表に出ない。
不正な宣言を拒まずに受け付ける向きは
[不正な設定を受け付け、誤った前提で検査する](invalid-config-accepted.md)
が持ち、`deprecated` の `risk` しか持たない品質特性を報告しない向きは
[gap が deprecated の item や片方の端が deprecated の辺を数え、欠けを見逃すか余分に報告する](gap-miscounts-valid-items-and-edges.md)
が持つ。

## 実現性

likelihood は medium とした。変わりやすさは高い。3 つの欄、空の値の 2 つの形、対象外の宣言、9 つの品質特性と
その順と、判定する箇所が多い。見逃しやすさは低い。写した契約テストは、空の値の `risk_exempt`・
`infrastructure_exempt`・`human_judgement`、宣言した特性を出さないこと、宣言が空かファイルが無いときに
対象外が無いこと、品質特性の配列の順を確かめている。

impact は medium とした。読み誤った報告は出荷物の誤動作だが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
