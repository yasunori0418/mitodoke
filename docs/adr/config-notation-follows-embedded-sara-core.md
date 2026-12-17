---
id: "ADR-4588def6-00c5-49cc-a923-bdd2098c8aa4"
type: adr
name: "設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする"
description: "設定の書き方のすべては、組み込む版の sara-core が model.yaml として受け付ける書き方を指し、YAML のアンカーとエイリアスも含む。"
section: model-config
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-26df91d3-8166-4192-9b78-7b4b82c306c8"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-17T22:47:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:47:54+09:00"
---
# 設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にする

> **廃止（2026-12-17）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 設定の書き方のすべては、組み込む版の sara-core が model.yaml として受け付ける書き方を指す → mitodoke が不正と定めた書き方を除く決定に変えて [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く](config-notation-from-embedded-sara-core-except-rejected.md)
> - YAML のアンカーとエイリアスも含む → [設定の書き方の正本を、組み込む sara-core の版が model.yaml として受け付ける書き方にし、mitodoke が不正と定めた書き方だけを除く](config-notation-from-embedded-sara-core-except-rejected.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

要件は、独自の型・relation・フィールドを、sara の model.yaml が受け付ける書き方のすべてで設定ファイルに
書けることを求める。しかし、名指していたのは `!enum` と `!list text` だけで、「書き方のすべて」が何を指すかの
出どころが無かった。sara の版によって受け付ける書き方は変わりうるので、どの版の書き方かも決まっていなかった。

## 決定

設定の「書き方のすべて」は、mitodoke が組み込む版の sara-core が model.yaml として受け付ける書き方を指す。
YAML のアンカーとエイリアスも、その sara-core が受け付けるので含まれる。

## 根拠

[設定ファイルを mitodoke.yaml にし、独自の定義は sara の model.yaml と同じ書き方にする](config-file-mitodoke-yaml.md)
は、書き方を別に決めて変換しないことを根拠にしている。組み込む sara-core の版を正本にすれば、mitodoke は
書き方を自分で列挙せずに済み、組み込む版を上げたときも要件を書き直さずに済む。

## 棄却した代替案

### 書き方を要件に列挙する

sara の版を上げるたびに要件が古くなる。書き方を変換しないという、設定ファイルの書き方を決めた ADR の根拠とも
食い違う。
