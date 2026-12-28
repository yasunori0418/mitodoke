---
id: "ADR-90b6f002-07f1-429e-ac0b-3adf9b4d4e56"
type: adr
name: "テスト資産の 2 つの契約名は、test_asset_not_one_to_one と duplicate_test_asset にする"
description: "構造の契約の項目「test_case とテスト資産の 1:1」の契約名を test_asset_not_one_to_one、「テスト資産の重複」の契約名を duplicate_test_asset にする。"
section: json-output
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "DSG-c2ad7066-d676-4231-b4dd-9e00f3db2892"
references:
  - "ADR-6c7d2684-1721-4e5d-bbe4-c2f509bbc8ac"
  - "ADR-eec351ff-63ad-4ba8-9e80-1f23c1eaa3f3"
  - "ADR-3ec80a6d-cc67-41da-91b9-07a4125816fc"
  - "ADR-5c632adc-281b-4b5b-9d24-910b9ffb3f3e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:35:19+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:58+09:00"
---
# テスト資産の 2 つの契約名は、test_asset_not_one_to_one と duplicate_test_asset にする

- ステータス: stable
- 日付: 2026-12-28
- 関連: [構造の契約の契約名は、列挙の 1 項目に 1 つ、違反の状態を表す名前にする](structural-contracts-named-by-violation-state.md), [検査の強さは、契約名を単位に設定する](inspection-strength-set-per-contract-name.md), [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md), [テスト資産の重複は資産識別子を鍵に出どころの間だけで判定し、1 つの出どころの中の同じ資産識別子は受け付ける](inventory-duplicates-judged-across-sources-by-asset-id.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

構造の契約の「test_case とテスト資産の 1:1」と「テスト資産の重複」の項目には、契約名がまだ無かった。契約名は、item の `kind` と
コードになり、検査の強さの設定にも書く名前である。

## 決定

- 「test_case とテスト資産の 1:1」の契約名は `test_asset_not_one_to_one` にする。除外の設定の 2 つの違反も、この契約名で表す
- 「テスト資産の重複」の契約名は `duplicate_test_asset` にする

## 根拠

[構造の契約の契約名は、列挙の 1 項目に 1 つ、違反の状態を表す名前にする](structural-contracts-named-by-violation-state.md) の規則に従い、
列挙の 1 項目に 1 つ、違反の状態を表す名前になる。

1:1 の違反には、test_case の無い資産、資産の無い `resource`、同じ資産を指す 2 本以上の test_case、合わない除外がある。
`test_asset_not_one_to_one` は、どの違反にも共通する「1:1 になっていない」状態を表す。

`duplicate_test_asset` は、同じ資産が 2 か所以上の出どころから出たことを表す。ID の重複の `duplicate_identifier` とも名付けが揃う。

## 棄却した代替案

### 1:1 の契約名を `mismatched_test_asset` にする

何と食い違うのかが、名前から読めない。
