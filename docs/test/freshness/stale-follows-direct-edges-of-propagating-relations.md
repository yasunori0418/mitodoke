---
id: "TC-8a727dee-ed45-46ea-bfae-00a3c4ba053f"
type: test_condition
name: "再確認待ちは、refines の直接の辺だけを辿る"
description: "再確認待ちは、refines の直接の辺だけを辿る"
technique: decision_table
status: stable
mitigates:
  - "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:50:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:03+09:00"
---
# 再確認待ちは、refines の直接の辺だけを辿る

## 検証のテーマ

再確認待ちの判定が、
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
のとおり、`refines` の直接の辺だけを辿ることを確かめる。

拾う失敗の向きは
[基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](../../risks/stale-item-missed-or-overreported.md)
の次の 3 つである。この risk は `refines` の辺を辿らずに見逃す向きで採点している。

- 2 つめ: `refines` を辿らないか、`refines` のほかの組み込みの relation を辿る
- 3 つめ: 直接の辺を越えて、上流の上流まで比べる
- 5 つめ: 独自の型の item が張る `refines` の辺を辿らないか、伝播を宣言した独自の relation を辿る

`refines` のほかの伝播する relation の下流を見直しの候補に挙げることは
[見直しの候補は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation の直接の辺だけを辿る](review-candidates-follow-direct-edges-of-other-propagating-relations.md)
が確かめる。

## テスト設計

技法はデシジョンテーブルにする。辿るかは、辺の relation が `refines` であるかと、比べる相手が直接の辺の先にあるかで
決まる。

条件と規則は、要件の仕様の 2・3・5 つめの項目から取った。各規則の中では、次のとおり test_case を分ける。

- `refines` の規則 1: 組み込みの型の `use_case` が `solution` を指す辺と、独自の型の item が張る辺を選ぶ
- `refines` でない規則 2: 伝播するほかの組み込みの `derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・
  `follows` の 6 つ、`justifies`、peer の `depends_on`・`supersedes`・`references`、伝播を宣言した独自の relation、
  宣言していない上流を向く独自の relation のすべてを選ぶ
- 直接の辺の先でない規則 3: `refines` の辺が 2 段続き、上流の上流だけが新しいものを選ぶ
