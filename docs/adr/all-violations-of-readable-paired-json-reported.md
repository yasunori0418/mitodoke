---
id: "ADR-79bba1b3-e208-4cca-938d-121ccac755e9"
type: adr
name: "読めない対の JSON はその違反だけを、読める対の JSON は当たる違反をすべて報告する"
description: "check は、1 つの対が 2 つ以上の違反に当たるとき、JSON として読めなければその違反だけを、読めれば当たる違反をすべて報告する。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
references:
  - "ADR-3195431b-9b50-4ed0-aeaa-174ca293a305"
  - "ADR-ec05800c-d80c-44c2-821b-95b55b8b29ff"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:44:00+09:00"
---
# 読めない対の JSON はその違反だけを、読める対の JSON は当たる違反をすべて報告する

- ステータス: stable
- 日付: 2026-12-25
- 関連: [対の JSON が Schema に合うかは、JSON を Rust の型で読んで確かめる](paired-json-schema-checked-by-reading-into-rust-types.md), [対の JSON の違反は、同じ slug の test_condition があればその文書の item に、無ければ JSON のファイルの item にする](paired-json-violations-placed-on-same-slug-test-condition.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

テスト設計の対の JSON の違反は 5 つある。1 つの対は、`technique` の不一致と Schema に合わないことのように、2 つ以上に当たる
ことがある。このとき何を報告するかは決まっていなかった。

## 決定

- JSON として読めない対の JSON は、その違反だけを報告する
- 読める対の JSON は、当たる違反をすべて報告する

## 根拠

JSON として読めなければ、`technique` の一致も Schema への適合も確かめられない。読める JSON の違反をすべて出せば、1 回の実行で
直す所が揃う。

## 棄却した代替案

### 最初に見つけた違反 1 つだけを報告する

直すたびに実行し直しになる。
