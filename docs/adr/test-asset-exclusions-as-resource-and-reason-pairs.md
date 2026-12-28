---
id: "ADR-c9d12626-06eb-4e41-87f6-b26406532016"
type: adr
name: "テスト資産の除外は、resource と reason を持つ組の列で書く"
description: "設定のキー test_asset_exclusions の値は、外す資産の資産識別子を resource、外す理由を reason のキーに書いた組の列にし、長さ 0 の resource と同じ resource の重なりを拒む。"
section: model-config
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-701e68e1-f08e-4a6a-ade1-eccf26751f8e"
  - "ADR-beea4989-2605-4f06-82a0-14ada2f46b9e"
  - "ADR-3ae0dc20-a73d-4dcc-a8fd-b1c6430f26bb"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:04+09:00"
---
# テスト資産の除外は、resource と reason を持つ組の列で書く

- ステータス: stable
- 日付: 2026-12-28
- 関連: [テスト資産の出どころと除外は、test_asset_commands・test_asset_files・test_asset_exclusions の 3 つのキーに書く](test-asset-commands-files-and-exclusions-as-three-keys.md), [test_case はテスト資産の識別子を resource に持つ](test-case-resource-holds-asset-identifier.md), [対象外の品質特性の宣言は、quality_characteristic と reason を持つ組の列で書く](quality-characteristic-exclusions-as-characteristic-and-reason-pairs.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

テスト資産の一覧から外す資産は、外す理由とともに設定のキー `test_asset_exclusions` に書くと決めている。1 つの除外をどの形で
書くかと、理由のほかに何を拒むかは決まっていなかった。

## 決定

`test_asset_exclusions` の値は組の列にし、組は `resource`（外す資産の資産識別子）と `reason`（外す理由）の 2 つのキーを持つ。
どちらも必須で、ほかのキーは定めていないキーとして拒む。長さ 0 の `resource` と、同じ `resource` を 2 回書いた設定も、不正な設定と
して拒む。

## 根拠

`resource` は、test_case が資産識別子を書くフィールドと同じ名前である。設定と test_case で同じ値を同じ名前で書ける。
組の列は、対象外の品質特性の宣言と同じ形である。

長さ 0 の `resource` が指す資産は無い。同じ資産を 2 回書くと、どちらの理由が正しいかを決められない。

## 棄却した代替案

### 資産識別子のキーの名前を `asset` にする

test_case の `resource` と同じ値を書く欄に、別の名前が付く。
