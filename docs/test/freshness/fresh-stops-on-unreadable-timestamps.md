---
id: "TC-469e4dd0-2954-4af2-879e-56ee46043fca"
type: test_condition
name: "fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる"
description: "fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-522048a1-0b1a-456c-9e65-dd673038d421"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:42+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:04+09:00"
---
# fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる

## 検証のテーマ

[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../../requirements/fresh-reports-unverified-validation-and-expiry.md)
の、有効な item が判定に使う `generated.at`・`verified[].at`・`stale_after` を時刻として読めないとき、
`generated` が無いとき、`verified` がリストでないときに、`fresh` が処理を始めずに exit code 2 で終わることを
確かめる。`deprecated` の item がこれらの値を持っても、`fresh` が止まらないことも確かめる。

[人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
の向きのうち、有効な item が判定に使う時刻を読めないときに止まらず、その item を判定から黙って外し、
欠けた報告を出す向きを拾う。

## テスト設計

技法は同値分割にした。結果は、判定に使う値の形と、その値を持つ item が有効かどうかの 2 つの因子で
決まる。

判定に使う値の形の因子は、要件が挙げる読めない形の 5 つと、どれも読める形に分けた。読めない形の 5 つは
`valid` を false にし、どれも読める形は true にした。item の `status` の因子は、有効な item と `deprecated` の
item に分けた。`deprecated` の item の値は `fresh` の判定に使わないので、どちらの class も `valid` は true にした。

読めない形の 5 つの class は、有効な item に 1 つずつ持たせて展開し、どれも exit code 2 で終わり、一覧を出さない
ことを確かめる。5 つのうち少なくとも 1 つは `draft` の item に持たせる。どれも読める形の class は有効な item と
組み、`fresh` が止まらないことを確かめる。`deprecated` の class は、読めない形の 1 つと組み、`fresh` が止まらない
ことを確かめる。
