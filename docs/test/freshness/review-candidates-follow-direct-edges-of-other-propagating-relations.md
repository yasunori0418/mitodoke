---
id: "TC-fe04bab7-1f92-4c75-9966-4096b7312739"
type: test_condition
name: "見直しの候補は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation の直接の辺だけを辿る"
description: "見直しの候補は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation の直接の辺だけを辿る"
technique: decision_table
status: stable
mitigates:
  - "RISK-d540e9a3-d52e-48b4-905b-fd6fe7311d8d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:45:44+09:00"
---
# 見直しの候補は、refines のほかの組み込みの 6 つの relation と、伝播を宣言した独自の relation の直接の辺だけを辿る

## 検証のテーマ

見直しの候補の判定が、
[fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](../../requirements/review-candidates-listed-by-fresh.md)
の組み込みの 6 つの relation と、
[独自の relation は、見直しの候補を伝えるかを設定で宣言する](../../requirements/staleness-propagation-declared-for-custom-relations.md)
で伝播を宣言した独自の relation の、直接の辺だけを辿ることを確かめる。

拾う失敗の向きは
[見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる](../../risks/review-candidate-missed-or-mixed-with-stale.md)
の次の 4 つである。この risk は、辿る relation を落として候補を見逃す向きで採点している。

- 1 つめ: 6 つの relation か宣言した独自の relation を辿らないか、ほかの relation を辿る
- 3 つめ: 直接の辺を越えて、上流の上流まで比べる
- 4 つめ: 基準時刻を、再確認待ちの判定と違う規則で決める
- 5 つめ: `refines` の上流だけが新しい item を候補に入れるか、`refines` のほかの上流だけが新しい item を再確認待ちに入れる

設定が伝播の宣言を受け付けて読み取ることは
[mitodoke.yaml は、sara の model.yaml として成り立つ独自の型・relation・フィールドの書き方を YAML のタグを含めて受け付け、成り立たない書き方を誤りとして拒む](../config-model/custom-definitions-in-model-yaml-syntax.md)
が、`deprecated` の item を数えないことは
[fresh はすべての節で、有効な item と両端が有効な辺だけを数える](fresh-counts-only-active-items.md)
が確かめる。

## テスト設計

技法はデシジョンテーブルにする。辿るかは、辺の relation の種類と、比べる相手が直接の辺の先にあるかで決まる。条件と規則は、
2 つの要件の仕様から取った。各規則の中では relation ごとに test_case を分ける。

- 辿る組み込みの relation の規則 1: `derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` の 6 つのすべてを選ぶ
- 辿る独自の relation の規則 2: 伝播を宣言した独自の relation を選ぶ。宣言は `direction` が `upstream` の relation にだけ書けるので、
  上流を向かない組は置かない
- 辿らない relation の規則 3: `refines`、`justifies`、peer の `depends_on`・`supersedes`・`references`、伝播を宣言していない上流を向く
  独自の relation を選ぶ。`refines` の test_case では、item が再確認待ちにだけ挙がることも確かめる
- 直接の辺の先でない規則 4: 辿る relation の辺が 2 段続き、上流の上流だけが新しいものを選ぶ

辿る 2 つの規則では、次のことも確かめる。

- 候補に挙がった item が、`refines` の新しい上流を持たなければ、再確認待ちの `stale_item` に挙がらない
- 上流の `generated.at` が下流の基準時刻と同じか古ければ、候補に挙がらない
- 下流が `generated.at` 以降の `verified` を持つときは、actor を問わず、そのうち最も新しい時刻と比べる
