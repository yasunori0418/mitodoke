---
id: "ADR-5b1f779e-e1da-457f-81cb-ec2fa764de18"
type: adr
name: "matrix は、検証の前段の違反があるグラフでも止めず、検証せずに組み立てたグラフで対応表を出す"
description: "ID の重複か必須のフィールドの空の値があるグラフでも、matrix は止めず、検証せずに組み立てたグラフで対応表を出し、テスト資産の一覧も読む。"
section: inspection
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
references:
  - "ADR-8d1fd57d-979d-44ed-8a95-d0203dee0359"
  - "ADR-c3ce16e8-b047-4cbb-a64b-6b04f8c0169c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:15:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:36:02+09:00"
---
# matrix は、検証の前段の違反があるグラフでも止めず、検証せずに組み立てたグラフで対応表を出す

- ステータス: stable
- 日付: 2026-12-29
- 関連: [構造の契約の sara check の項目に違反するグラフでは、gap・fresh・verify が処理を始めずに終える](sara-check-violations-stop-gap-fresh-and-verify.md), [1:1 と重複の契約を働かせないグラフでは、テスト資産の一覧を読まない](test-asset-inventory-not-read-on-partial-graph.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

グラフが構造の契約の「`sara check`」の項目に違反していても、`matrix` は止めないと決めている。この項目の違反のうち、ID の重複と、
必須のフィールドの空の値は、sara-core の検証の前段で見つかる。前段に違反があると、検証はグラフを作らずに指摘だけを返すので、
`matrix` が何から対応表を作るかが決まっていなかった。

検証せずに組み立てたグラフなら、この入力でも作れる。辺は ID の単位なので、同じ ID の文書は辺を共有し、どちらの文書にも同じ
`covers` の先が出る。

## 決定

検証の前段の違反があるグラフでも、`matrix` は止めず、検証せずに組み立てたグラフで対応表を出す。テスト資産の一覧も読む。

## 根拠

違反を見つける役目は `check` が持ち、`matrix` は読めたものを表にする。壊れた参照があるグラフも、辺が欠けたまま止めずに表にするので、
前段の違反でも扱いが揃う。

対応表の行はテスト資産なので、一覧を読まなければ表を作れない。`check` がこのグラフで一覧を読まないのは、一覧を使う契約を
働かせないためで、`matrix` には当たらない。

## 棄却した代替案

### 前段の違反のときだけ、入力の誤りとして exit code 2 で終える

`matrix` はこの項目の違反では止めないという決定の置き換えが要る。壊れた参照でも辺は欠けるのに止めないと決めているので、前段の
違反だけで止めると、止める規則が 2 つに割れる。
