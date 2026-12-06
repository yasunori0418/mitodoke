---
id: "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
type: requirement
name: "テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する"
description: "technique を持つ test_condition と同じ slug の対の JSON について、孤立した JSON、JSON の欠け、technique の不一致、JSON として読めないこと、Schema に合わないことを構造の契約の違反とする。"
specification: "mitodoke SHALL treat a file `<slug>.test-design.json` in the location of `test_condition` items as the paired JSON of the `test_condition` with the same slug in the same directory, and SHALL NOT read the ID of the `test_condition` from the JSON. Each of the following SHALL be a violation of a structural contract: an orphaned JSON (no `test_condition` with the same slug exists in the same directory, or that `test_condition` lacks `technique`), a missing JSON (a `test_condition` that carries `technique` has no paired JSON), a mismatch between the `technique` of the JSON and that of the `test_condition`, a file that cannot be read as JSON, and a JSON that does not conform to the schema of the test design factors."
specification_ja: "mitodoke は `test_condition` の置き場所にある `<slug>.test-design.json` を、同じディレクトリにある同じ slug の `test_condition` の対の JSON として扱わなければならず、`test_condition` の ID を JSON から読んではならない。次のものはそれぞれ構造の契約の違反としなければならない。孤立した JSON（同じディレクトリに同じ slug の `test_condition` が無いか、その `test_condition` が `technique` を持たない）、JSON の欠け（`technique` を持つ `test_condition` に対の JSON が無い）、JSON と `test_condition` の `technique` の不一致、JSON として読めないファイル、テスト設計の因子の Schema に合わない JSON。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:54:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:53+09:00"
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
- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、テスト設計の対の JSON を含めて列挙を閉じる](../adr/default-strength-with-closed-lists-including-test-design-pair.md)
