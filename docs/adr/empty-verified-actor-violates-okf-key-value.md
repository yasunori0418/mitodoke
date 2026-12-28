---
id: "ADR-514e0375-7c58-4cc2-a3c4-63f7661b0f14"
type: adr
name: "verified の要素の空の by を、OKF のキーの値の違反にする"
description: "check は、verified の要素の by が長さ 0 の文字列である item を、OKF のキーの形と値の違反にする。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
references:
  - "ADR-b9a7b27b-57ea-41cc-9509-126bea9d6d3e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:12+09:00"
---
# verified の要素の空の by を、OKF のキーの値の違反にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [human: 以外の verified も受け付け、基準時刻には数えるが人の確認には数えない](non-human-verified-accepted-not-counted-as-human.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

`verified` の要素の `by` は、確認した actor を表す。[human: 以外の verified も受け付け、基準時刻には数えるが人の確認には数えない](non-human-verified-accepted-not-counted-as-human.md) は、人でない
actor の `verified` も受け付ける。`by` が空の文字列の要素を違反にするかは決まっていなかった。

## 決定

`check` は、`verified` の要素の `by` が空の文字列の item を、OKF のキーの形と値の違反にする。

## 根拠

`verified` の要素は、actor を問わず再確認待ちの基準の時刻を進める。違反にすれば、誰の確認か分からない記録に気づける。

## 棄却した代替案

### 違反にしない

誰の確認か分からない記録で、基準の時刻が進む。
