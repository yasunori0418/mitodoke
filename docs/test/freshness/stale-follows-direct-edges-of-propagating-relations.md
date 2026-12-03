---
id: "TC-8a727dee-ed45-46ea-bfae-00a3c4ba053f"
type: test_condition
name: "再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る"
description: "再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る"
technique: decision_table
status: stable
mitigates:
  - "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
  - "RISK-a13b5a14-d002-403c-8aed-fd1409fd6350"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:43:46+09:00"
---
# 再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る

## 検証のテーマ

再確認待ちの判定が、
[下流の item の基準時刻より上流の generated.at が新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
の組み込みの 7 つの relation と、
[独自の relation は、再確認待ちを伝播させるかを設定で宣言する](../../requirements/staleness-propagation-declared-for-custom-relations.md)
で伝播させると宣言した独自の relation の、直接の辺だけを辿ることを確かめる。

拾う失敗の向きは次の 2 つの risk にある。

- [基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](../../risks/stale-item-missed-or-overreported.md)
  の 2 つめ（7 つの relation の一部を辿らないか、`justifies` や peer の relation を辿る）と 3 つめ（直接の辺を
  越えて上流の上流まで比べる）。この risk は 7 つの relation の一部を辿らずに見逃す向きで採点している
- [独自の型・relation・フィールドを設定に書けないか、契約と再確認待ちの伝播が独自の定義に及ぶ範囲を誤る](../../risks/custom-definitions-rejected-or-out-of-scope.md)
  の 3 つめ（伝播させると宣言した独自の relation を辿らないか、宣言していない relation を辿る）

## テスト設計

技法はデシジョンテーブルにする。辿るかは、辺の relation の種類と、比べる相手が直接の辺の先にあるかで
決まる。宣言していない独自の relation は上流を向いていても辿らないので、relation が上流を向いているかを
条件に置き、その場合を規則に分けた。

条件と規則は、組み込みの relation の要件の仕様の 2・3・5 つめの項目と、独自の relation の要件の仕様から
取った。各規則の中では relation ごとに test_case を分ける。

- 辿る組み込みの relation: `refines`・`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・
  `follows`。risk が採点した向きを拾うため、7 つのすべてを選ぶ
- 辿らない組み込みの relation: 上流を向く `justifies` を規則 3 で、peer の `depends_on`・`supersedes`・
  `references` を規則 4 で選ぶ
- 辿らない独自の relation: 伝播を宣言していない、上流を向く独自の relation を規則 3 で選ぶ

「上流を向いている」は、組み込みの relation と同じく、relation を宣言している item が下流で、指されている
item が上流であることを指す。独自の relation でどちらの端を下流にするかは要件が決めていないので、独自の relation
を選ぶ規則の test_case には、組み込みの relation と同じ向きの辺を選ぶ。
