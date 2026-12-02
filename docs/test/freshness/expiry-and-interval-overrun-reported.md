---
id: "TC-aa4caf81-230f-48c4-ade1-bedb462d9512"
type: test_condition
name: "fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする"
description: "fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする"
technique: decision_table
status: stable
mitigates:
  - "RISK-522048a1-0b1a-456c-9e65-dd673038d421"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-02T23:38:29+09:00"
---
# fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする

## 検証のテーマ

[fresh は、人の確認の無い solution と use_case、期限切れ、期限の間隔の超過を報告する](../../requirements/fresh-reports-unverified-validation-and-expiry.md)
のとおり、`fresh` が `stale_after` が現在時刻より前の有効な item を期限切れとし、間隔を設定した型の有効な
item だけで、起点に間隔の日数を加えた時刻より先の `stale_after` を間隔の超過とすることを確かめる。起点の
決め方は
[人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める](human-verification-counted-by-actor-and-time.md)
が確かめる。

拾う失敗の向きは、
[人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
の 4 つめの後半（間隔を設定していない型を検査する）と、期限切れと間隔の超過の判定そのものの誤りである。
間隔を設定のどこに書くかは要件が決めていないので、この test_condition では型に間隔があるかだけを条件にする。
`stale_after` を持たない item の扱いも要件が決めていないので、この test_condition では `stale_after` を
持つ item だけを扱う。

## テスト設計

技法はデシジョンテーブルにする。期限切れと間隔の超過は別々に判定され、1 つの item が両方に当たることも
あるので、3 つの条件の組で報告の組を決める。

条件と規則は要件の仕様の 2 つめと 3 つめの項目から取った。間隔の日数は型ごとの設定で、要件に数値が無い
ので、境界値分析ではなくデシジョンテーブルにした。時刻がちょうど同じものは「より前」「より先」を N とし、
規則の中で test_case を選ぶ。
