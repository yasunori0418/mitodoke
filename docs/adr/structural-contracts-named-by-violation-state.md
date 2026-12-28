---
id: "ADR-6c7d2684-1721-4e5d-bbe4-c2f509bbc8ac"
type: adr
name: "構造の契約の契約名は、列挙の 1 項目に 1 つ、違反の状態を表す名前にする"
description: "構造の契約の「sara check」のほかの項目に契約名を 1 つずつ置き、違反の状態を表す名前にして、index.md の差分には index --check と同じ outdated_file を使う。"
section: json-output
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "DSG-c2ad7066-d676-4231-b4dd-9e00f3db2892"
references:
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
  - "ADR-eec351ff-63ad-4ba8-9e80-1f23c1eaa3f3"
  - "ADR-d325c096-2a83-4598-8fb1-718a196df82b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T22:27:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:05+09:00"
---
# 構造の契約の契約名は、列挙の 1 項目に 1 つ、違反の状態を表す名前にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), [検査の強さは、契約名を単位に設定する](inspection-strength-set-per-contract-name.md), [index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](index-check-reports-leftover-file-as-outdated-file.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

item の `kind` とコードは契約名から導き、契約名の一覧はそれぞれの契約を実装するときに決めると決めている。検査の強さの設定も
契約名を単位にするので、契約名は利用者が結果で読み、設定に書く名前になる。

構造の契約の「`sara check`」のほかの項目には、契約名がまだ無かった。すでにある契約名は、`orphan_item` や
`uncovered_test_condition` のように、どれも違反の状態を表す。

## 決定

- 構造の契約の「`sara check`」のほかの項目には、要件の列挙の 1 項目に契約名を 1 つだけ置く。1 つの項目の中の違反の種類は、指摘の
  文で区別する
- 契約名は、違反の状態を表す名前にする。ID の置き場所の項目なら `misplaced_id` にする
- `index.md` の差分の契約名は、`index --check` と同じ `outdated_file` にする

テスト資産の一覧に依らない 11 の契約名は [構造の契約を契約のモジュールに置き、item 1 つで判定できる契約と、ほかの item かファイルが要る契約に分ける](../design/structural-contracts-judged-per-item-or-on-whole-graph.md) が持つ。

## 根拠

違反の状態を表す名前なら、コードだけで誤りの中身が分かる。すでにある契約名とも名付けが揃う。

[index の検査の実行は、残った index.md を kind が outdated_file の failed の item にし、指摘の文を is not a generated file にする](index-check-reports-leftover-file-as-outdated-file.md) は、`index.md` の差分を `outdated_file` で表す。同じファイルの同じ差分を
`check` でも同じ名前にすれば、2 つのサブコマンドの結果を同じ `kind` で読める。

## 棄却した代替案

### 検査の項目を表す名前にする

`id_placement` のように付ける案。コードが誤りの中身を表さない綴りになり、契約名の一覧に 2 通りの名付けが並ぶ。

### 違反の種類ごとに契約名を分ける

契約名が 30 前後に増え、1 つの項目の中で強さを分けられることになる。

### `index.md` の差分だけ、新しい名前にする

同じ差分が `index --check` と `check` で別の `kind` になる。
