---
id: "TC-c3ccb7a5-4a2f-4a4c-a459-2da9556bf30b"
type: test_condition
name: "fresh はすべての節で、有効な item と両端が有効な辺だけを数える"
description: "fresh はすべての節で、有効な item と両端が有効な辺だけを数える"
technique: combinatorial
status: stable
mitigates:
  - "RISK-7c88c702-81f4-4424-b82a-ff9f3e978a7a"
  - "RISK-522048a1-0b1a-456c-9e65-dd673038d421"
  - "RISK-d540e9a3-d52e-48b4-905b-fd6fe7311d8d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:50:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:30:21+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:04:45+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:25+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:15+09:00"
---
# fresh はすべての節で、有効な item と両端が有効な辺だけを数える

## 検証のテーマ

[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
の「有効な item」の規則で、`fresh` がすべての節で、有効な item（`status` が `deprecated` でないもの。
`draft` を含む）と、両端が有効な辺だけを数えることを確かめる。

拾う失敗の向きは次の 3 つの risk にある。

- [基準時刻、辿る relation、直接の辺、deprecated の扱いを誤り、再確認待ちを見逃すか余分に報告する](../../risks/stale-item-missed-or-overreported.md)
  の 4 つめ（`deprecated` の item を上流か下流として数える）
- [人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
  の 4 つめの前半（`deprecated` の item を報告する）
- [見直しの候補を見逃すか余分に挙げ、または再確認待ちや exit code に混ぜる](../../risks/review-candidate-missed-or-mixed-with-stale.md)
  の 2 つめ（`deprecated` の item を上流か下流として数える）

## テスト設計

技法は組み合わせテストにする。因子は `fresh` の節での役割と item の `status` の 2 つで、強さ 2 は 2 つの
因子の全組み合わせの 27 通りになる。どの節も同じ規則で数えることを、節ごとに 3 つの `status` で確かめる。

- 節での役割:
  [検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md)
  の見直しの義務の一覧から取り、
  [fresh は、refines のほかの伝播する relation で上流が新しくなった下流を、見直しの候補として列挙する](../../requirements/review-candidates-listed-by-fresh.md)
  の見直しの候補を加えた。再確認待ちと見直しの候補は上流と下流に分けた
- `status`: 有効な item の規則から取った
