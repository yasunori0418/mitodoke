---
id: "TC-8a727dee-ed45-46ea-bfae-00a3c4ba053f"
type: test_condition
name: "再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る"
description: "再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る"
technique: decision_table
status: stable
mitigates:
  - "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:08+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:03+09:00"
---
# 再確認待ちは、組み込みの 7 つの relation と伝播を宣言した独自の relation の直接の辺だけを辿る

## 検証のテーマ

再確認待ちの判定が、
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
の組み込みの 7 つの relation と、
[独自の relation は、見直しの候補を伝えるかを設定で宣言する](../../requirements/staleness-propagation-declared-for-custom-relations.md)
で伝播させると宣言した独自の relation の、直接の辺だけを辿ることを確かめる。

拾う失敗の向きは
[基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](../../risks/stale-item-missed-or-overreported.md)
の次の 3 つである。この risk は 7 つの relation の一部を辿らずに見逃す向きで採点している。

- 2 つめ: 7 つの relation の一部を辿らないか、`justifies` や peer の relation を辿る
- 3 つめ: 直接の辺を越えて、上流の上流まで比べる
- 5 つめ: 伝播させると宣言した独自の relation を辿らないか、宣言していない独自の relation を辿る

設定が伝播の宣言を受け付けて読み取ることは
[mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む](../config-model/custom-definitions-in-model-yaml-syntax.md)
が確かめる。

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

「上流を向いている」は、relation の `direction` が `upstream` であることを指す。そのとき、組み込みの relation
と独自の relation のどちらでも、relation を宣言している item が下流で、指されている item が上流になる。
[独自の relation は、見直しの候補を伝えるかを設定で宣言する](../../requirements/staleness-propagation-declared-for-custom-relations.md)
は、伝播の宣言を `direction` が `upstream` の relation にだけ書けるとし、ほかの relation への宣言を exit code 2
で拒む。そのため、伝播を宣言した独自の relation の規則 2 では relation は上流を向いていて、上流を向かない
伝播を宣言した独自の relation の組はこの表の入力にならないので規則に置かない。
