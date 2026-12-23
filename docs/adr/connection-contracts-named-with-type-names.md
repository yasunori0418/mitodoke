---
id: "ADR-8ecff574-4751-4b2d-a008-1899bc17a096"
type: adr
name: "つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる"
description: "つながりの欠けの 8 つの契約名は、欠けを調べる型か品質特性の名前を入れて、契約名だけで何の欠けかが分かる形にし、名前の一覧は設計の item が持つ。"
section: json-output
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
  - "DSG-9a4e8702-51dc-4336-8444-772f9c3c0d54"
references:
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
  - "ADR-480f0022-6e15-47fe-a4a6-ecfbb264f488"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:43+09:00"
---
# つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる

- ステータス: stable
- 日付: 2026-12-23
- 関連: [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

item の `kind` とコードは契約名から導き、契約名の一覧はそれぞれの契約を実装するときに決めると決めている。つながりの欠けは
8 項目あり、`gap` は項目ごとに別の契約名の `kind` で該当を表す。写した script の JSON のキーは `uncovered`・`unmitigated`・
`unfollowed` のような、型を書かない語である。

## 決定

つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる。covers されない test_condition なら
`uncovered_test_condition` にする。8 つの名前は [つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](../design/connection-contracts-shared-by-check-and-gap.md) が持つ。

## 根拠

契約名は item の `kind` とコードと text 出力の見出しになる。型の名前が入っていれば、結果を読む側が、どの型の何の欠けかを
契約名だけで読み取れる。

## 棄却した代替案

### 写した script の JSON のキーをそのまま契約名にする

script の `unfollowed` は `follows` を 1 本も持たない test_case も含むが、`gap` の節は `follows` の先がすべて `deprecated` の
test_case だけを報告するので、同じ名前で意味がずれる。どの型の欠けかも名前から分からない。
