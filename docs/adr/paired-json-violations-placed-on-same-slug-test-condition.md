---
id: "ADR-ec05800c-d80c-44c2-821b-95b55b8b29ff"
type: adr
name: "対の JSON の違反は、同じ slug の test_condition があればその文書の item に、無ければ JSON のファイルの item にする"
description: "テスト設計の対の JSON の違反は、同じ slug の test_condition があれば technique の有無に依らずその文書の item にし、無ければ JSON のファイルを表す item にする。"
section: json-output
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
  - "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:51+09:00"
---
# 対の JSON の違反は、同じ slug の test_condition があればその文書の item に、無ければ JSON のファイルの item にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

テスト設計の対の JSON は item ではないファイルで、同じ slug の test_condition と対になる。対の契約の違反には、
test_condition の側だけにあるもの（JSON の欠け）、JSON の側だけにあるもの（孤立した JSON）、両方にまたがるもの
（`technique` の不一致）がある。違反をどちらの item にするかは決まっていなかった。

## 決定

- 同じ slug の test_condition があれば、その文書の item にする。test_condition が `technique` を持たないときも同じである
- 同じ slug の test_condition が無ければ、JSON のファイルを表す item にする

## 根拠

対になる文書があれば、違反を文書の ID で指せて、ほかの契約の item と同じ形になる。`technique` を持たない test_condition の
隣に JSON があるときは、test_condition に `technique` を書けば直ることがある。文書の item なら、直す文書を指せる。

## 棄却した代替案

### 技法を持たない test_condition との組を、常に JSON のファイルの item にする

`technique` を書けば直る場合に、直す文書を指さない。
