---
id: "TC-7a0bce70-66f1-4ff9-91eb-387b9b64d830"
type: test_condition
name: "人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める"
description: "人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める"
technique: decision_table
status: stable
mitigates:
  - "RISK-522048a1-0b1a-456c-9e65-dd673038d421"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:16+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:03+09:00"
---
# 人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める

## 検証のテーマ

[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../../requirements/fresh-reports-unverified-validation-and-expiry.md)
の人の確認の定義で、`by` が `human:` で始まり、`at` が `generated.at` 以降（同じ時刻を含む）の
`verified` の要素だけを人の確認に数え、期限の間隔の起点もその要素から決めることを確かめる。あわせて、
[OKF の定義に重ねて 5 つの制約を持つ](../../requirements/constraints-on-top-of-okf.md)
のとおり、数えない要素を持つ item を構造の契約の違反にしないことを確かめる。

拾う失敗の向きは、
[人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
の 1〜3 つめ（`human:` 以外の `verified` を数える、`generated.at` より前の `verified` を数える、それらを
間隔の起点に使う）である。risk は数えてはいけない `verified` を数えて見逃す向きで採点している。

## テスト設計

技法はデシジョンテーブルにする。数えるかは、要素の `by` と `at` の 2 つの条件の組で決まる。

条件と規則は、fresh の要件の仕様の 1 つめと 3 つめの項目と、OKF に重ねる制約の要件の数え方の規則から
取った。`human:` 以外の actor の `verified` を受け付けて人の確認に数えないことは、
[下流の item の基準時刻より上流の generated.at が新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
の仕様の 7 つめの項目から取った。起点は数えた要素のうち最も新しい時刻で、数える要素が無ければ `generated.at` になる。test_case
では数える要素と数えない要素を同じ item に混ぜて、起点が数えた要素から決まることを確かめる。
