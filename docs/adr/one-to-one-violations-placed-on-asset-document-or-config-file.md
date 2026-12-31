---
id: "ADR-8da6acf0-ab84-40c0-ab0d-8644b5a7e79d"
type: adr
name: "1:1 と重複の違反は、直す場所に当たる資産・test_case の文書・設定ファイルの item にする"
description: "test_case とテスト資産の 1:1 とテスト資産の重複の違反は、直す場所に当たるテスト資産・test_case の文書・設定ファイルのどれかの item にし、テスト資産を表す item の key と label は資産識別子にする。"
section: json-output
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
  - "ADR-0bc3232e-0011-4063-8502-8f144fbf6576"
  - "ADR-5571f87e-d344-4cde-a136-a116da3c9adf"
  - "ADR-3ec80a6d-cc67-41da-91b9-07a4125816fc"
  - "ADR-2a8529b3-13a9-4e23-b996-aa777414fe2d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:39+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:59+09:00"
---
# 1:1 と重複の違反は、直す場所に当たる資産・test_case の文書・設定ファイルの item にする

- ステータス: stable
- 日付: 2026-12-28
- 関連: [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), [有効な risk を持たない品質特性を表す item は、key と label を品質特性の値にする](quality-characteristic-items-keyed-by-enum-value.md), [check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる](check-items-ordered-by-contract-with-review-obligations-last.md), [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md), [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定

## 背景

`check` の item は、契約と文書の組を単位とする。「test_case とテスト資産の 1:1」の違反には、test_case の側にあるもの、資産の側に
あるもの、除外の設定の側にあるものがある。「テスト資産の重複」の違反には文書が無い。テスト資産は文書でもファイルを表す item でも
なく、違反をどの item にするかと、資産を表す item の `key` は決まっていなかった。

## 決定

違反は、直す場所に当たるものの item にする。

| 違反 | item の対象 |
|---|---|
| test_case の無い資産 | その資産 |
| 資産の無い `resource` | その test_case の文書 |
| 同じ資産を指す 2 本以上の test_case | それぞれの test_case の文書 |
| 一覧に無い資産の除外、test_case を持つ資産の除外 | 設定ファイル |
| テスト資産の重複 | その資産 |

- テスト資産を表す item の `key` と `label` は、資産識別子にする
- 対象の `key` に資産識別子が出ない違反では、指摘の文が資産識別子を名指す。同じ資産を指す 2 本以上の test_case では、ほかの
  test_case も名指す
- 1 つの資産が 2 つ以上の違反に当たるときは、当たる違反をすべて出す

## 根拠

直す場所を item にすれば、読む人は item の `key` から直すファイルへ進める。資産の無い `resource` は test_case の文書を、合わない
除外は設定ファイルを直す。test_case の無い資産と重複には直す文書が決まらないので、資産そのものを指す。

資産識別子は、一覧と test_case の `resource` の両方で資産を指す値である。1 つの資産に行がいくつあっても 1 つに決まる。

## 棄却した代替案

### どの違反も資産の item にする

直す場所が文書か設定ファイルである違反で、item がその場所を指さない。

### 資産を表す item を設けず、設定ファイルの item にする

違反が 1 つの item にまとまり、資産ごとに数えられない。

### 資産の item の `label` を、一覧のテスト名にする

テスト名は 1 つの資産に複数あり、空でもよいので、1 つに決まらない。

### 1 つの資産の違反は、最初の 1 つだけを出す

直すたびに実行し直しになる。
