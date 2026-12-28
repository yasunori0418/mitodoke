---
id: "UBQ-47b6fec6-89c4-4e1f-b790-04d0d680d964"
type: ubiquitous_term
name: "asset identifier"
description: "1 つのテスト資産を一意に指す文字列。"
name_ja: "資産識別子"
section: inspection
status: stable
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-29T00:46:19+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:48:29+09:00"
---
# asset identifier

## Definition

A string that uniquely names one [test asset](./test-asset.md). The `resource` of a
[test case](./test-case.md) and the first column of the test asset inventory carry it in
the same spelling. It is compared as the string that was written and is not interpreted
as a path, so two spellings that would point to the same file are two different asset
identifiers. Within the inventory, lines that share an asset identifier are tests of one
test asset.

## 定義

1 つの[テスト資産](./test-asset.md)を一意に指す文字列。[テストケース](./test-case.md)の
`resource` と、テスト資産の一覧の 1 列目に、同じ表記で書く。書かれたままの文字列として比べ、
パスとして解釈しない。このため、同じファイルを指す 2 通りの表記は、別の資産識別子になる。
一覧の中で資産識別子が同じ行は、1 つのテスト資産が持つ複数のテストを表す。
