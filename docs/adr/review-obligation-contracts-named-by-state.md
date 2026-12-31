---
id: "ADR-50bb666f-6ebc-4278-aa62-98b8c1cd2fa1"
type: adr
name: "見直しの義務の契約名は、見直しが要る状態を表す名前にする"
description: "見直しの義務の 6 つの契約名を、item の見直しが要る状態を表す名前にし、写した script の JSON のキーをそのまま使わない。"
section: json-output
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "DSG-ffb10a4e-2815-4179-b197-8f68d408e1d4"
references:
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
  - "ADR-6c7d2684-1721-4e5d-bbe4-c2f509bbc8ac"
  - "ADR-8ecff574-4751-4b2d-a008-1899bc17a096"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T14:13:39+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:03+09:00"
---
# 見直しの義務の契約名は、見直しが要る状態を表す名前にする

- ステータス: stable
- 日付: 2026-12-30
- 関連: [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), [構造の契約の契約名は、列挙の 1 項目に 1 つ、違反の状態を表す名前にする](structural-contracts-named-by-violation-state.md), [つながりの欠けの契約名には、欠けを調べる型か品質特性の名前を入れる](connection-contracts-named-with-type-names.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定

## 背景

item の `kind` とコードは契約名から導き、契約名の一覧はそれぞれの契約を実装するときに決めると決めている。構造の契約の名前は違反の状態を、
つながりの欠けの名前は欠けを調べる型を表す。見直しの義務は 6 項目あり、まだ名前が無い。写した script の JSON のキーには、`stale` や
`expired` のような、形容詞 1 語のものがある。

## 決定

見直しの義務の契約名は、見直しが要る状態を表す名前にする。期限切れなら `expired_item` にする。6 つの名前は
[見直しの義務の 6 つの契約を契約のモジュールに置き、基準の側の内容は決まった回数の git で読んで、check と fresh に同じ指摘を返す](../design/review-obligation-contracts-shared-by-check-and-fresh.md) が持つ。

## 根拠

契約名は item の `kind` とコードと text 出力の見出しになる。何がどの状態かが名前に入っていれば、結果を読む側が、契約名だけで何を見直すかを
読み取れる。

## 棄却した代替案

### 写した script の JSON のキーをそのまま契約名にする

`stale` と `expired` は形容詞 1 語で、コードにしたときに、何が再確認待ちか、何が期限切れかを表さない。
