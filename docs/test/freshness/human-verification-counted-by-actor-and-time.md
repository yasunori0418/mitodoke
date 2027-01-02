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
  at: "2027-01-02T23:03:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:58+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:50:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:05:07+09:00"
---
# 人の確認には、by が human: で始まり at が generated.at 以降の verified の要素だけを数え、間隔の起点もその要素から決める

## 検証のテーマ

[fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../../requirements/fresh-reports-unverified-validation-and-expiry.md)
の人の確認の定義で、`by` が `human:` で始まり、`at` が `generated.at` 以降（同じ時刻を含む）の
`verified` の要素だけを人の確認に数え、期限の間隔の起点もその要素から決めることを確かめる。あわせて、
[OKF の定義に重ねて 5 つの制約を持つ](../../requirements/constraints-on-top-of-okf.md)
のとおり、数えない要素を持つ item を構造の契約の違反にしないことと、人の確認の無い item として報告するのが、有効な、`level` が
high の risk と solution と use_case だけであることを確かめる。

拾う失敗の向きは、
[人の確認の無い item、期限切れ、間隔の超過の報告で、数える verified か起点を誤る](../../risks/unverified-or-expiry-report-wrong.md)
の 1〜3 つめ（`human:` 以外の `verified` を数える、`generated.at` より前の `verified` を数える、それらを
間隔の起点に使う）と、7 つめ（人の確認が要る対象を誤る）である。risk は数えてはいけない `verified` を数えて見逃す向きで採点している。

## テスト設計

技法はデシジョンテーブルにする。数えるかは、要素の `by` と `at` の 2 つの条件の組で決まり、
報告するかは、これに、要素を 1 つでも持つかと、item の対象の型の条件を加えた組で決まる。

条件と規則は、fresh の要件の仕様の 1 つめ、2 つめ、4 つめの項目と、OKF に重ねる制約の要件の数え方の規則から
取った。`human:` 以外の actor の `verified` を受け付けて人の確認に数えないことは、
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](../../requirements/staleness-judgement.md)
の仕様の 7 つめの項目から取った。起点は数えた要素のうち最も新しい時刻で、数える要素が無ければ `generated.at` になる。test_case
では数える要素と数えない要素を同じ item に混ぜて、起点が数えた要素から決まることを確かめる。

- 対象の型が Y の規則では、`level` が high の risk、solution、use_case をそれぞれ選ぶ。`verified` を 1 つも持たない item も、
  要素を持たない規則で選び、報告することを見る
- 対象の型が N の規則では、`level` が medium か low の risk、requirement のようなほかの型の item、`deprecated` の high の risk を選ぶ
