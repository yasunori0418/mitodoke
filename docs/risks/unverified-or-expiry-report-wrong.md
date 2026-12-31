---
id: "RISK-522048a1-0b1a-456c-9e65-dd673038d421"
type: risk
name: "人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る"
description: "人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る"
likelihood: medium
impact: medium
level: medium
quality_characteristic: functional_suitability
section: freshness
status: stable
threatens:
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:49:56+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:52:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:18:59+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:02:31+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:55:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:04:41+09:00"
---
# 人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る

## リスク

[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../requirements/fresh-reports-unverified-validation-and-expiry.md)
の報告で、数える `verified` か期限の起点を誤る懸念である。失敗の向きは次の 7 つある。

- `human:` 以外の actor の `verified` を人の確認に数え、人の確認の無い high の risk と solution と use_case を見逃す
- `at` が `generated.at` より前の `verified` を人の確認に数え、同じく見逃す
- 期限の間隔の起点に、`generated.at` より前の確認や `human:` 以外の確認を使う
- `deprecated` の item を報告するか、間隔を設定していない型を検査する
- 有効な item が判定に使う時刻を読めないときに止まらず、その item を判定から黙って外し、欠けた報告を出す
- `check` が、判定に使う時刻を読めない有効な item を見直しの義務の判定で数え、構造の契約の違反 1 つを、直せば消える見直しの義務の
  指摘としても出す。その item を端に持つ辺を、再確認待ちの判定で比べる向きも含む
- 人の確認が要る対象を誤り、`level` が high の有効な risk を見逃すか、high でない risk やほかの型の item を余分に報告する

[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../requirements/default-inspection-strength.md)
への辺は、6 つめの向きを指す。単体の `fresh` は同じ入力で止まるので、この向きは `check` だけにある。

[OKF の定義に重ねて 5 つの制約を持つ](../requirements/constraints-on-top-of-okf.md)
への辺は、人の確認として数えるのは `at` が `generated.at` 以降の `verified` の要素だけで、それより前の要素は
違反にしないという数え方の規則を指す。この規則を違反の条件と取り違えると、前の要素を持つ item を `check` が
失敗にする。

最も重い向きは、数えてはいけない `verified` を人の確認に数えて見逃す向きで、この risk はこの向きで
採点する。古い確認やエージェントの確認が人の確認の代わりに通り、誤りは表に出ない。

## 実現性

likelihood は medium とした。変わりやすさは高い。人の確認の数え方は actor と時刻の 2 つの条件を持ち、
期限切れと間隔の超過にそれぞれの規則があり、間隔は型ごとの設定に依る。同じ数え方を `fresh` と `check` の
見直しの義務が共有する。見逃しやすさは低い。写した `dev/tests/sara-fresh.sh` は、エージェントの
確認だけの item、`generated.at` より前と同じ時刻の人の確認、`deprecated` の item、期限切れ、起点が人の確認で
進むこと、間隔を設定していない型を検査しないことを確かめている。

impact は medium とした。誤った報告は出荷物の誤動作だが、直した版で再実行すれば回復できる。

この採点は CLI のコードが無い時点での読み替えによるもので、実装が進んだら採点し直す。
