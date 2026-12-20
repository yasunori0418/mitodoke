---
id: "ADR-4f6b70dc-c524-4b80-a40f-bb45e6d21797"
type: adr
name: "status を OKF の 3 値にし、いまも有効かだけを表す"
description: "status の値を OKF の draft・stable・deprecated にし、検討中・有効・もう有効でないを表す。提案を棄却した ADR も deprecated にし、棄却したことは決定節に書く。"
section: frontmatter-fields
status: deprecated
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
justifies:
  - "QA-030f926b-5ae7-4543-b8cb-e66aae5e2b5e"
supersedes:
  - "ADR-7967c58b-2d03-40d6-89b4-680be30fa5d1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:59:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:14:02+09:00"
---
# status を OKF の 3 値にし、いまも有効かだけを表す

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `status` の値は OKF の `draft` / `stable` / `deprecated` の 3 つにし、`draft` は検討中でまだ有効でない、`stable` は有効な、`deprecated` はもう有効でない item を表す → `draft` の item も有効な item とする決定に変えて [status を OKF の 3 値にし、deprecated でない item を有効な item とする](status-three-okf-values-with-draft-counted-as-active.md)
> - 提案を棄却した決定の記録も `deprecated` にし、棄却したことは本文の決定節に書く → [status を OKF の 3 値にし、deprecated でない item を有効な item とする](status-three-okf-values-with-draft-counted-as-active.md)

- ステータス: deprecated
- 日付: 2026-11-29
- 関連: [status を OKF の 3 値にし全ての型に持たせる](status-okf-values.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。status を OKF の 3 値にし全ての型に持たせる ADR を書き直した

## 背景

item がいまも有効かは、frontmatter の `status` で表す。OKF の `status` は `draft` / `stable` /
`deprecated` の 3 値である。

ADR には、採用した決定の記録のほかに、提案を棄却した決定の記録もある。棄却の記録をどの値にするかを
決める必要がある。

## 決定

`status` の値は OKF の `draft` / `stable` / `deprecated` の 3 つにする。

- `draft` は検討中でまだ有効でない item、`stable` は有効な item、`deprecated` はもう有効でない item
  を表す
- 提案を棄却した決定の記録も `deprecated` にする。棄却したことは本文の決定節に書く

## 根拠

全ての型が同じ値を持てば、型を問わず「いま有効か」を同じキーで絞り込める。OKF の読み手も、値の意味を
OKF の定義で解釈できる。

棄却の記録は「採らない」という決定がいまも有効だという点で `stable` にも近いが、`stable` にすると
何かを採用した記録と読まれる。ステータスが表すのは採用したものがいまも有効かで、棄却の記録はその外に
あるので `deprecated` に寄せる。置き換えと棄却の区別が要る読み手は、本文の決定節を読む。

棄却の記録は後継を持たないので、`deprecated` の ADR が必ず後継を持つとは限らない。

## 棄却した代替案

### 独自の値を持ち、OKF の値は生成物を作るときに写す

frontmatter と生成物で、同じ item のステータスが違って見える。値の対応表が生成器の中に隠れる。

### 棄却の記録を `stable` にする

ステータスだけを見た読者が、何かを採用した記録だと受け取る。
