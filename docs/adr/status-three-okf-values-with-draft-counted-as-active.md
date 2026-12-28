---
id: "ADR-e913527f-d1d4-43be-b474-5fd42317e665"
type: adr
name: "status を OKF の 3 値にし、deprecated でない item を有効な item とする"
description: "status の値を OKF の draft・stable・deprecated にし、検討中・定まった・もう有効でないを表し、draft と stable の item を有効な item とする。提案を棄却した ADR も deprecated にし、棄却したことは決定節に書く。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-4f6b70dc-c524-4b80-a40f-bb45e6d21797"
references:
  - "ADR-2a8529b3-13a9-4e23-b996-aa777414fe2d"
  - "ADR-bab72f31-7cb1-47a3-bb2d-7876757d86fb"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:11+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:44+09:00"
---
# status を OKF の 3 値にし、deprecated でない item を有効な item とする

- ステータス: stable
- 日付: 2026-12-20
- 関連: [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md), [OKF v0.2 と互換の frontmatter キーを item に足す](okf-compatible-frontmatter.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。status を OKF の 3 値にし、いまも有効かだけを表す ADR を書き直した

## 背景

item がいまも有効かは、frontmatter の `status` で表す。OKF の `status` は `draft` / `stable` /
`deprecated` の 3 値である。検討中の item を有効な item に数えるかも、値の意味とあわせて決めておく
必要がある。

ADR には、採用した決定の記録のほかに、提案を棄却した決定の記録もある。棄却の記録をどの値にするかを
決める必要がある。

## 決定

`status` の値は OKF の `draft` / `stable` / `deprecated` の 3 つにする。

- `draft` は検討中の item、`stable` は定まった item、`deprecated` はもう有効でない item を表す
- `draft` と `stable` の item は、どちらも [有効な item](../ubiquitous-language/active-item.md) である。検査と報告での
  数え方は [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md) が決める
- 提案を棄却した決定の記録も `deprecated` にする。棄却したことは本文の決定節に書く

## 根拠

全ての型が同じ値を持てば、型を問わず「いま有効か」を同じキーで絞り込める。OKF の読み手も、値の意味を
OKF の定義で解釈できる。

棄却の記録は「採らない」という決定がいまも有効だという点で `stable` にも近いが、`stable` にすると
何かを採用した記録と読まれる。ADR のステータスが表すのは採用したものがいまも有効かで、棄却の記録はその外に
あるので `deprecated` に寄せる。置き換えと棄却の区別が要る読み手は、本文の決定節を読む。

棄却の記録は後継を持たないので、`deprecated` の ADR が必ず後継を持つとは限らない。

## 棄却した代替案

### 独自の値を持ち、OKF の値は生成物を作るときに写す

frontmatter と生成物で、同じ item のステータスが違って見える。値の対応表が生成器の中に隠れる。

### 棄却の記録を `stable` にする

ステータスだけを見た読者が、何かを採用した記録だと受け取る。
