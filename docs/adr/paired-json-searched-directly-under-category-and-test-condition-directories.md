---
id: "ADR-0412fb85-f534-4cd2-bcee-8107fbf9954e"
type: adr
name: "対の JSON は、区分のディレクトリと test_condition のあるディレクトリの直下だけで探す"
description: "check は、テスト設計の対の JSON を、設定の区分のディレクトリの直下と、test_condition の item が実際にあるディレクトリの直下だけで探す。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-98f5e2b0-42ca-42b6-a52c-d29c60d0a436"
references:
  - "ADR-a32f9609-41df-4091-8cfd-c2481795179a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:49+09:00"
---
# 対の JSON は、区分のディレクトリと test_condition のあるディレクトリの直下だけで探す

- ステータス: stable
- 日付: 2026-12-25
- 関連: [テスト設計の因子を、test_condition と同じ slug の対の JSON に置く](test-design-factors-in-paired-json.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

対の JSON は item ではないので、sara-core の読み込みは返さない。孤立した JSON を見つけるには、`check` が探す範囲を決める
必要がある。

## 決定

`check` は、`<slug>.test-design.json` を次のディレクトリの直下だけで探す。

- 設定の区分のディレクトリ
- test_condition の item が実際にあるディレクトリ

## 根拠

区分のディレクトリを探せば、test_condition を消したあとに残った JSON が見つかる。test_condition のあるディレクトリも探せば、
置き場所を誤った test_condition でも、隣の JSON と対になる。

## 棄却した代替案

### 区分のディレクトリの直下だけを探す

置き場所を誤った test_condition の隣にある JSON が見えず、JSON の欠けと誤る。

### テストの置き場所の下をすべて探す

別の用途で置いた同じ名前のファイルまで拾う。
