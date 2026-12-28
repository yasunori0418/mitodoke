---
id: "ADR-2a8529b3-13a9-4e23-b996-aa777414fe2d"
type: adr
name: "有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる"
description: "status が deprecated でない item を有効な item と 1 か所で定義し、gap と fresh のすべての節と、check の構造の契約の「test_case とテスト資産の 1:1」は有効な item だけを数え、構造の契約のほかの項目は deprecated の item にも働かせる。"
section: inspection
status: stable
sources:
  - id: "issue-356"
    resource: "https://github.com/yasunori0418/mitodoke/issues/356"
    title: "epic: テスト資産の一覧と matrix を実装する（#336 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
supersedes:
  - "ADR-394484db-988a-4fe0-b390-805e79bccec1"
references:
  - "ADR-c158253e-34e3-491b-b4d7-067bc4dceb25"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:21+09:00"
---
# 有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる

- ステータス: stable
- 日付: 2026-12-28
- 関連: [deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](deprecated-items-listed-unsectioned-at-index-end.md), [一覧に無い資産の除外と、test_case を持つ資産の除外は、構造の契約の 1:1 の項目の違反として数える](exclusion-mismatches-counted-under-one-to-one.md), GitHub Issue #356
- 起点: issue #356 の計画の grilling（2026-12-28）で確定。有効な item だけを gap と fresh で数え、辺は両端が有効なものだけを数える ADR を書き直した

## 背景

`gap` と `fresh` は有効な item だけを数え、`check` の構造の契約は `deprecated` の item にも働かせると決めていた。構造の契約の
項目には「test_case とテスト資産の 1:1」がある。この規則を字義どおりに当てると、1:1 も `deprecated` の test_case を数える。

テストを消して test_case を `deprecated` にすると、`resource` が指す資産は一覧から無くなる。`resource` は test_case の必須の
フィールドなので、test_case から外せない。

## 決定

「有効な item」を「`status` が `deprecated` でない item」と 1 か所で定義し、次のように使い分ける。

- `gap` と `fresh` は、すべての節で有効な item だけを数える。辺は、両端が有効な item のものだけを数える
- `check` の構造の契約のうち「test_case とテスト資産の 1:1」は、有効な test_case だけを数える。`deprecated` の test_case の
  `resource` は調べない。設定で外していない資産が有効な test_case を持たなければ、test_case の無い資産の違反にする。設定で
  外した資産に test_case があるかの突き合わせも、有効な test_case だけを数える
- `check` の構造の契約のほかの項目は、`deprecated` の item にも働かせる
- `index` は、[deprecated の item は index.md の末尾の節に、主題で分けずにまとめる](deprecated-items-listed-unsectioned-at-index-end.md)
  のとおりにする

## 根拠

定義を 1 か所に置けば、検査と報告のどれも同じ item の集合を数え、要件ごとの書き方の違いで結果が食い違わない。

`deprecated` の item は、もう読まなくてよい成果物なので、それが残す辺で欠けを埋めたことにすると欠けを見逃す。`deprecated` の
risk からの `threatens` で requirement を覆ったことにすると、有効な risk の無い requirement を報告しなくなる。

構造の契約のほかの項目は、文書が読める形であるかを見るので、`deprecated` の item にも働かせる。`deprecated` の ADR も、
`justifies` が無ければ失敗にする。1:1 は文書の形でなく、いまあるテスト資産との対応を見るので、この理由は当たらない。もう有効で
ない test_case を対応に数えると、有効な test_case を持たない資産を見逃す。

## 棄却した代替案

### 1:1 でも `deprecated` の test_case を数える

テストを消して test_case を `deprecated` にすると、資産の無い `resource` の違反が残り続ける。`resource` は必須なので、違反を
消すには文書を削るしかなくなる。

### 除外との突き合わせだけ、`deprecated` の test_case も数える

1 つの項目の中で数える test_case が 2 通りになる。文書を削るしかない状態が、除外の側に残る。

### 辺の数え方を issue #81 に任せ、この決定は「有効な item」の定義だけを持つ

決定は小さくなるが、辺の数え方が script の修正の中で決まり、CLI の実装と script の結果が食い違いうる。
