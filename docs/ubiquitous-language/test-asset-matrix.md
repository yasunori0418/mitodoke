---
id: "UBQ-9619f1a7-93bd-44fe-93d9-0b62392a9101"
type: ubiquitous_term
name: "test asset matrix"
description: "テスト資産ごとに、その資産を指す test_case と、その先の test_condition と risk を並べた表。"
name_ja: "テスト資産の対応表"
section: inspection
status: stable
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-30T00:34:30+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:43+09:00"
---
# test asset matrix

## Definition

A table that lists, for each [test asset](./test-asset.md), the test cases whose `resource`
names that asset, the test conditions those test cases cover, and the risks those test
conditions mitigate. It also shows the test assets that no test case names and the test
cases that name no listed asset, so that a missing correspondence can be seen in the table
itself. It is a different thing from a table of every relation between items. Where the
context makes it clear, it is written simply as "matrix".

## 定義

[テスト資産](./test-asset.md)ごとに、その資産を `resource` で指すテストケース、そのテストケースが
`covers` するテスト条件、そのテスト条件が `mitigates` するリスクを並べた表。テストケースの無い
資産と、一覧に無い資産を指すテストケースも載せ、対応の欠けを表そのものから読めるようにする。
item どうしのすべての relation を並べた表とは別のものである。文脈から分かる所では「対応表」と
短く書いてよい。
