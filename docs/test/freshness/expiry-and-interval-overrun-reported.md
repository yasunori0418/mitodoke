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
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:17+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:13+09:00"
---
# fresh は、stale_after が現在時刻より前の item を期限切れとし、間隔を設定した型の item だけで、起点に間隔を加えた時刻より先の stale_after を間隔の超過とする

## 検証のテーマ

[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../../requirements/fresh-reports-unverified-validation-and-expiry.md)
のとおり、`fresh` が `stale_after` が現在時刻より前の有効な item を期限切れとし、間隔を設定した型の有効な
item だけで、起点に間隔の日数を加えた時刻より先の `stale_after` を間隔の超過とすることを確かめる。起点の
決め方は
[人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める](human-verification-counted-by-actor-and-time.md)
が確かめる。

拾う失敗の向きは、
[人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
の 4 つめの後半（間隔を設定していない型を検査する）と、期限切れと間隔の超過の判定そのものの誤りである。
間隔は設定ファイルが型ごとに持つので、この test_condition では型に間隔を設定しているかを条件にする。
`stale_after` を持たない item は、期限切れと間隔の超過のどちらでも検査しないことも確かめる。

## テスト設計

技法はデシジョンテーブルにする。期限切れと間隔の超過は別々に判定され、1 つの item が両方に当たることも
あるので、4 つの条件の組で報告の組を決める。

条件と規則は要件の仕様の 3 つめから 6 つめの項目から取った。`stale_after` を持たない item は、ほかの条件に
依らず報告しないので、残りの条件を「-」にした規則を 1 つ置く。この規則の test_case には間隔を設定した型の
item を選び、期限が無いことを間隔の超過と読む誤りを拾う。間隔の日数は型ごとに設定で変わる値なので、
境界値分析ではなくデシジョンテーブルにした。時刻がちょうど同じものは「より前」「より先」を N とし、
規則の中で test_case を選ぶ。
