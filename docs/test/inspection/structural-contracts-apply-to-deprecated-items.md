---
id: "TC-6acf986f-f330-4f53-afa9-f1ee59236733"
type: test_condition
name: "check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる"
description: "check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる"
status: stable
mitigates:
  - "RISK-ebcb52c9-5184-4b17-b952-d92b097a5c54"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:28+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:29:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:03:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:49:54+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:41:14+09:00"
---

# check は構造の契約を、status が deprecated の item にも有効な item と同じく働かせる

## 検証のテーマ

`check` が構造の契約を、`status` が `deprecated` の item にも、有効な item と同じく働かせることを確かめる。
[検査の既定の強さは、構造の契約を失敗、つながりの欠けと見直しの義務を報告とし、設定で変えられる](../../requirements/default-inspection-strength.md) は、「test_case とテスト資産の 1:1」の項目を除いて、構造の契約を `deprecated` の item にも働かせることを求める。

1:1 の項目は例外で、有効な test_case だけを数える。`deprecated` の test_case を数えないことは
[外した資産を除くすべてのテスト資産は resource で自身を指す test_case をちょうど 1 本持ち、matrix の対応表に載る](test-case-and-asset-one-to-one.md)
が確かめるので、ここでは扱わない。「テスト資産の重複」の項目は item を見ないので、ここでは展開しない。

拾う失敗の向きは、[check が構造の契約の違反を見逃すか、deprecated の item に構造の契約を働かせない](../../risks/structural-violation-passes-check.md) のうち、`gap` と `fresh` が `deprecated` の item を数えないことに引きずられ、
`check` も `deprecated` の item を外す向きである。この risk はこの向きで採点されている。外すと、`deprecated`
の item の壊れた frontmatter はどの検査にも掛からない。

違反のクラスは
[check は構造の契約の各項目の違反を既定の強さで失敗の指摘にし、違反でないと定めた形を違反にしない](check-fails-each-structural-contract-violation.md)
から 1:1 とテスト資産の重複を除いたもので、ここでは違反を `deprecated` の item に置いた fixture で同じ判定になることを確かめる。`status` の値は
違反の扱いを変えず、valid の区別を持つクラスにならないので、テスト設計を持たない。
