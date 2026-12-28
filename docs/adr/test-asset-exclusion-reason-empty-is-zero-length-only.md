---
id: "ADR-3eb3640c-1002-455f-bcd1-b5195693d91b"
type: adr
name: "テスト資産の除外の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける"
description: "テスト資産の除外で不正な設定として拒む空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける。"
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
  - "ADR-c9d12626-06eb-4e41-87f6-b26406532016"
  - "ADR-decdc2dc-33f4-4652-a5dd-d18a530bcd38"
  - "ADR-dfbf8496-47e2-4697-9d78-5a26fb14db2d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:39:01+09:00"
---
# テスト資産の除外の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける

- ステータス: stable
- 日付: 2026-12-28
- 関連: [テスト資産の除外は、resource と reason を持つ組の列で書く](test-asset-exclusions-as-resource-and-reason-pairs.md), [外す理由が空の除外の設定は、不正な設定として拒む](exclusion-without-reason-rejected-as-invalid-config.md), [対象外の品質特性の宣言の空の理由は長さ 0 の文字列だけとし、空白だけの理由は受け付ける](quality-characteristic-exclusion-reason-empty-is-zero-length-only.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

テスト資産の除外は、理由が空なら不正な設定として拒むと決めている。空白だけの理由を空に数えるかは決まっていなかった。

## 決定

空の理由とみなすのは、長さ 0 の文字列だけにする。空白だけの理由は受け付ける。

## 根拠

対象外の品質特性の宣言の理由は、長さ 0 の文字列だけを空とし、空白だけの値を値として扱う。同じ規則にすれば、除外の理由の扱いが
キーごとに割れない。

## 棄却した代替案

### 空白だけの理由も空として拒む

対象外の品質特性の宣言の扱いと割れる。どの文字を空白に数えるかの規則も要る。
