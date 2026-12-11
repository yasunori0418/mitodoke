---
id: "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
type: requirement
name: "テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する"
description: "technique を持つ test_condition と同じ slug の対の JSON について、孤立した JSON、JSON の欠け、technique の不一致、JSON として読めないこと、Schema に合わないことを構造の契約の違反とする。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:41:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:20:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:28+09:00"
---
# テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する

## 仕様

mitodoke は、`test_condition` の置き場所にある `<slug>.test-design.json` を、同じディレクトリにある同じ slug の
`test_condition` の対の JSON として扱う。`technique` を持つ `test_condition` は、因子をこの対の JSON に書く。
対は同じディレクトリの同じ slug だけで決め、`test_condition` の ID を JSON から読まない。

次の 5 つはそれぞれ構造の契約の違反になる。

- 孤立した JSON: 同じディレクトリに同じ slug の `test_condition` が無いか、その `test_condition` が
  `technique` を持たない
- JSON の欠け: `technique` を持つ `test_condition` に対の JSON が無い
- `technique` の不一致: JSON の `technique` が対の `test_condition` の `technique` と違う
- JSON として読めないファイル
- テスト設計の因子の Schema に合わない JSON

違反は `mitodoke check` で失敗になり、強さはほかの検査と同じく設定で変えられる。JSON の中の名前同士の
照合（`transitions` の `from` が `states` にあるか、など）は、この要件では定めない。

## 出典

根拠の決定は次の ADR が持つ。

- [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](../adr/test-design-factors-in-paired-json.md)
- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、follows の先がすべて deprecated の test_case を含めて列挙を閉じる](../adr/default-strength-with-closed-lists-including-test-cases-under-deprecated-plans.md)
