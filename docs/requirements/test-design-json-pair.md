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
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T21:59:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:20:22+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:23+09:00"
---
# テスト設計の対の JSON は、test_condition との対と Schema への適合を構造の契約として検査する

## 仕様

mitodoke は、`test_condition` の置き場所にある `<slug>.test-design.json` を、同じディレクトリにある同じ slug の
`test_condition` の対の JSON として扱う。`technique` を持つ `test_condition` は、因子をこの対の JSON に書く。
対は同じディレクトリの同じ slug だけで決め、`test_condition` の ID を JSON から読まない。

`check` は、対の JSON を、設定の区分のディレクトリの直下と、`test_condition` の item が実際にあるディレクトリの直下だけで探す。

次の 5 つはそれぞれ構造の契約の違反になる。

- 孤立した JSON: 同じディレクトリに同じ slug の `test_condition` が無いか、その `test_condition` が
  `technique` を持たない
- JSON の欠け: `technique` を持つ `test_condition` に対の JSON が無い
- `technique` の不一致: JSON の `technique` が対の `test_condition` の `technique` と違う
- JSON として読めないファイル
- テスト設計の因子の Schema に合わない JSON

オブジェクトを配列で書いた JSON、`guard` を null にした JSON、選択肢の値を対応で書いた JSON（`"Y"` と書く所を `{"Y": null}` と
書く）は、Schema に合わない JSON である。Schema に合わない JSON には、Schema では受け付ける次の 2 つも数える。

- 同じキーが 2 回ある JSON。規則の条件（`when`）の中も含む
- `strength` を `2.0` のように、整数でない書き方で書いた JSON

1 つの対が 2 つ以上の違反に当たるとき、JSON として読めないファイルはその違反だけを、ほかは当たる違反をすべて報告する。違反を
どの item で表すかは [check・gap・fresh の item は契約と文書の組を単位とする](result-item-unit.md) が定める。権限が無いなどの入出力の失敗は、違反にせず、入力や環境の誤りと
して exit code 2 で終わる。

違反は `mitodoke check` で失敗になり、強さはほかの検査と同じく設定で変えられる。JSON の中の名前同士の
照合（`transitions` の `from` が `states` にあるか、など）は、この要件では定めない。

## 出典

根拠の決定は次の ADR が持つ。

- [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](../adr/test-design-factors-in-paired-json.md)
- [対の JSON は、区分のディレクトリと test_condition のあるディレクトリの直下だけで探す](../adr/paired-json-searched-directly-under-category-and-test-condition-directories.md)
- [対の JSON が Schema に合うかは、JSON を Rust の型で読んで確かめる](../adr/paired-json-schema-checked-by-reading-into-rust-types.md)
- [読めない対の JSON はその違反だけを、読める対の JSON は当たる違反をすべて報告する](../adr/all-violations-of-readable-paired-json-reported.md)
- [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](../adr/default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md)
