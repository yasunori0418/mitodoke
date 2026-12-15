---
id: "ADR-fd014844-8980-4904-a6c7-e3e55d014f88"
type: adr
name: "誤りの型の名前を Error で終える"
description: "誤りの型の名前を Error で終え、Failure で終わる今の誤りの型の名前を改める。"
section: product-scope
status: stable
sources:
  - id: "issue-254"
    resource: "https://github.com/yasunori0418/mitodoke/issues/254"
    title: "誤りを型として扱う方式を統一する（thiserror の導入）"
justifies:
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-15T01:43:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:21+09:00"
---
# 誤りの型の名前を Error で終える

- ステータス: stable
- 日付: 2026-12-15
- 関連: [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

CLI の誤りの型の名前は、`Error` で終わるものと `Failure` で終わるものの 2 通りがある。新しい誤りの型を加えるときに、ど
ちらに合わせるかが決まっていない。

## 決定

誤りの型の名前は `Error` で終える。`Failure` で終わる今の誤りの型は改める。起票の誤りは `InitError` に、グラフの検証と
組み立てが返す誤りは `GraphError` にする。

## 根拠

名前が 1 通りなら、新しい型の名前をどちらに合わせるかを決めずに済み、名前を見れば誤りの型だと分かる。

## 棄却した代替案

### 名前を変えない

`Error` と `Failure` の 2 通りが残り、新しい型の名前をどちらに合わせるかが決まらない。
