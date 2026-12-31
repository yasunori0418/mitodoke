---
id: "ADR-f4e6599c-a5e2-42c0-88e1-931b95ea62fe"
type: adr
name: "stale_after を持たない item は、期限切れと間隔の超過のどちらでも検査しない"
description: "fresh は、stale_after を持たない item を、期限切れとしても間隔の超過としても検査しない。"
section: verification
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-f27d4510-f215-403e-beda-b39fa824e368"
references:
  - "ADR-518a3910-4e6e-4e41-9ece-f6f4ea7b1700"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:57+09:00"
---
# stale_after を持たない item は、期限切れと間隔の超過のどちらでも検査しない

- ステータス: stable
- 日付: 2026-12-04
- 関連: [solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md), [init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする](init-sets-solution-interval-to-90-days.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

`mitodoke fresh` は、`stale_after`（見直しの期限）について 2 つを報告する。期限が現在時刻より前の item
（期限切れ）と、期限が「起点 + N 日」より先に置かれた item（間隔の超過）である。N は型ごとの間隔で、
設定ファイルが持つ。

[solution に stale_after を必須にし、期限までの間隔を 90 日以内にする](solution-requires-stale-after-within-interval.md)
で、`solution` は `stale_after` を必須にし、ほかの型では任意のまま残すと決めた。`solution` の `stale_after` の
欠けは構造の契約の違反になる。`stale_after` を持たない item を、期限切れと間隔の超過でどう扱うかは決めて
いなかった。

## 決定

`stale_after` を持たない item は、期限切れと間隔の超過のどちらでも検査しない。型に間隔を設定していても
同じである。

規範は [fresh は、人の確認の無い high の risk・solution・use_case、期限切れ、期限の間隔の超過を報告する](../requirements/fresh-reports-unverified-validation-and-expiry.md)
が定める。

## 根拠

- 期限が無いことを、期限切れとも「期限が間隔より先にある」とも読まない。写した `sara-fresh` の動作とも合う
- 欠けを違反にするのは `solution` の必須の 1 つだけで、構造の契約が持つ。間隔の設定で検査の対象を増やさないので、構造の契約の閉じた列挙と、ほかの型で `stale_after` を任意のまま残す決定が保たれる

## 棄却した代替案

### 間隔を設定した型では stale_after の欠けを構造の契約の違反にする

設定によって構造の契約が増えることになる。構造の契約の閉じた列挙と、`solution` のほかの型では任意のまま
残すという決定に反するので採らなかった。

### stale_after を持たない item を、間隔の超過として報告する

期限が無いことを「期限が間隔より先にある」と読むことになり、写した `sara-fresh` の動作とも食い違うので
採らなかった。
