---
id: "ADR-a8bd36dc-2f4d-4b1d-8f8b-88400149c98c"
type: adr
name: "sources の要素は、resource があることと時刻の書式だけを確かめる"
description: "check は sources の要素の resource の欠け・null・文字列でない値と、last_modified と usage_window の時刻の書式の誤りを違反にし、空の文字列の resource とほかの任意のキーの値は違反にしない。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
references:
  - "ADR-e0faef6d-5dd6-46a9-a8d8-42d63003ce99"
  - "ADR-08cb2042-fac3-4f07-a767-b86971a28d09"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:01+09:00"
---
# sources の要素は、resource があることと時刻の書式だけを確かめる

- ステータス: stable
- 日付: 2026-12-25
- 関連: [OKF のキーは型を問わず受け付け、OKF v0.2 の定義に従うかを検査する](okf-keys-accepted-on-all-types.md), [写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

OKF v0.2 は、`sources` の要素に `resource` だけを必須とし、`id`・`title`・`last_modified`・`usage_window` などを任意とする。
[写した契約テストから受け入れテストに引き継ぐ範囲を、行数を持たない期待の種類ごとに決める](acceptance-scope-inherited-by-expectation-kind.md) は、`sources` の空の `resource` と `id` の重複を、製品の `check` に
入れないと決めている。`resource` のキーの欠けと、任意のキーをどこまで見るかは決まっていなかった。

## 決定

`check` は、`sources` の要素のキーについて、次の 2 つだけを確かめる。

- `resource` のキーの欠け、null、文字列でない値を、OKF のキーの形と値の違反にする。空の文字列は違反にしない
- 時刻のキーは、`last_modified` と、`usage_window` の時刻の書式だけを見る。ほかの任意のキーの値は見ない

## 根拠

`resource` は、OKF が `sources` の要素でただ 1 つ必須とするキーである。時刻のキーを見れば、OKF のキーの時刻の書式を定めた
要件に例外ができない。

## 棄却した代替案

### resource の欠けも見ない

OKF が `sources` でただ 1 つ必須とするキーを見ないことになる。

### 任意のキーを何も見ない

時刻の書式の要件に例外ができる。
