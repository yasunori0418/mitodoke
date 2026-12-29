---
id: "ADR-71306272-d1f6-4c3f-9080-2f71bef70231"
type: adr
name: "matrix の対応表に載せる test_case・test_condition・risk は、有効なものだけにする"
description: "matrix の対応表には、どの一覧でも、test_case・test_condition・risk のどの型でも、status が deprecated でない有効な文書だけを載せる。"
section: inspection
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
references:
  - "ADR-2a8529b3-13a9-4e23-b996-aa777414fe2d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:25:38+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:58+09:00"
---
# matrix の対応表に載せる test_case・test_condition・risk は、有効なものだけにする

- ステータス: stable
- 日付: 2026-12-29
- 関連: [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

`gap` と `fresh` と、`check` の 1:1 の契約は、有効な item だけを数える。`matrix` の対応表に `deprecated` の test_case・test_condition・
risk を載せるかは決まっていなかった。

## 決定

対応表に載せる test_case・test_condition・risk は、どの一覧でも、有効なものだけにする。`deprecated` の test_case しか指していない資産は、
test_case の無い資産として出す。一覧に無い資産を指す test_case の一覧にも、`deprecated` の test_case は出さない。

## 根拠

`check` の 1:1 の契約と同じ数え方にすれば、`check` が test_case の無い資産として違反にする資産と、対応表で test_case が空になる資産が
一致する。

## 棄却した代替案

### `deprecated` の文書も載せ、状態の欄で区別する

廃止した test_case が欄を埋め、`check` が違反にする資産が表では対応済みに見える。

### test_case だけを有効なものに絞る

1 つの表の中で、数える item が型ごとに 2 通りになる。
