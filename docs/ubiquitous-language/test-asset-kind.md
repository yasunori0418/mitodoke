---
id: "UBQ-f434e380-c202-414c-b743-f797ffc4596e"
type: ubiquitous_term
name: "test asset kind"
description: "テスト資産の一覧の 2 列目に書く、資産の種類を表す文字列。"
name_ja: "テスト資産の種別"
section: inspection
status: stable
generated:
  by: "claude-code/claude-fable-5-2"
  at: "2026-12-30T00:34:29+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:39+09:00"
---
# test asset kind

## Definition

A string, written in the second column of the test asset inventory, that names what sort
of [test asset](./test-asset.md) a line describes. A procedure that a person follows is
written `procedure` and a test charter is written `charter`; every other value is chosen
by the product. It is kept as the string that was written, and its value is not validated.
Where the context makes it clear, it is written simply as "kind".

## 定義

テスト資産の一覧の 2 列目に書く、[テスト資産](./test-asset.md)の種類を表す文字列。人が従う
手順書は `procedure`、テストチャーターは `charter` と書き、ほかの値は製品が決める。書かれた
ままの文字列として扱い、値は検証しない。文脈から分かる所では「種別」と短く書いてよい。
