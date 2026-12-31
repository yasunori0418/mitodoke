---
id: "TC-0bbb7fca-72eb-4e4b-9f4c-a1f7117c5868"
type: test_condition
name: "check は、判定に使う時刻を読めない有効な item を見直しの義務の判定で数えず、構造の契約の違反としてだけ報告する"
description: "check は、判定に使う時刻を読めない有効な item を見直しの義務の判定で数えず、構造の契約の違反としてだけ報告する"
technique: equivalence_partitioning
status: stable
mitigates:
  - "RISK-522048a1-0b1a-456c-9e65-dd673038d421"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:00+09:00"
---
# check は、判定に使う時刻を読めない有効な item を見直しの義務の判定で数えず、構造の契約の違反としてだけ報告する

## 検証のテーマ

[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
のとおり、`check` が、有効な item の `generated.at`・`verified[].at`・`stale_after` のどれかを時刻として読めないとき、
`generated` が無いとき、`verified` がリストでないときに、その item を見直しの義務の判定で数えず、その item を端に持つ辺も
再確認待ちの判定で比べないことを確かめる。その誤りが構造の契約の違反として出ることと、ほかの item の見直しの義務の指摘が
消えないことも確かめる。

拾う失敗の向きは、
[人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
の 6 つめの、`check` が、時刻を読めない有効な item を見直しの義務の判定で数え、1 つの誤りを直せば消える指摘としても出す向きである。
単体の `fresh` が同じ入力で止まることは
[fresh は有効な item の判定に使う時刻を読めないとき、generated が無いとき、verified がリストでないときに、結果を出さずに exit code 2 で終わる](fresh-stops-on-unreadable-timestamps.md)
が確かめる。

## テスト設計

技法は同値分割にした。結果は、判定に使う値の形と、値を読めればその item が当たるはずの見直しの義務の 2 つの因子で決まる。
条件は前記の要件から取った。

判定に使う値の形の因子は、要件が挙げる読めない形の 5 つと、どれも読める形に分けた。読めない形の 5 つは `valid` を false にし、
どれも読める形は true にした。読めない形の 5 つの class は、有効な item に 1 つずつ持たせて展開する。どの形でも、読めなかった値とは
別の値から、見直しの義務の 1 つ以上に当たる item を選び、その item が見直しの義務のどの契約の指摘にも出ず、構造の契約の違反には出ることを見る。5 つのうち少なくとも 1 つは `draft` の item に持たせる。

見直しの義務の因子の class は、読めない形の 1 つと組む。たとえば、`stale_after` を
読めない high の risk に人の確認を持たせず、人の確認の無い high の risk として出ないことを見る。

- 再確認待ちは、読めない item が下流の端になる辺と、上流の端になる辺をそれぞれ選ぶ。上流の端になるときは、下流の item にほかの
  新しい上流を持たせず、下流が再確認待ちに出ないことを見る
- 更新漏れは、基準のリビジョンを渡し、本文を変えた item の作業ツリーの側に読めない形を持たせる
- どの class でも、同じ見直しの義務に当たる、どの値も読める item を同じグラフに置き、その指摘が出ることを見る
