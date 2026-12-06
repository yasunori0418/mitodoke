---
id: "ADR-7f32077f-d8c9-4eea-b412-96b097b94120"
type: adr
name: "ADR の起点は本文の起点の行にだけ書き、frontmatter に持たない"
description: "adr は frontmatter に origin を持たず、起点は本文の冒頭の「- 起点:」の行に書く。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-181"
    resource: "https://github.com/yasunori0418/mitodoke/issues/181"
    title: "epic: frontmatter から specification・specification_ja・origin を外し、規範を本文の「仕様」節に置く"
justifies:
  - "QA-6de13779-f0bc-4e47-8ffd-3d58de265762"
supersedes:
  - "ADR-c5dd9c1d-aaa0-44fd-b1d8-e0544f01b0dd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:33:50+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-06T22:25:47+09:00"
---
# ADR の起点は本文の起点の行にだけ書き、frontmatter に持たない

- ステータス: stable
- 日付: 2026-12-06
- 関連: [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md), GitHub Issue #181
- 起点: issue #181 の grilling（2026-12-06）で確定。独自の型・relation・フィールドは追加だけを許す ADR を、独自の定義の追加の決定と起点の置き場所の決定に分けて書き直した

## 背景

`adr` は、起点になったセッションなどの散文を frontmatter の任意フィールド `origin` に持ち、本文の冒頭の
「- 起点:」の行にも起点を書いている。起点は人が経緯として読む散文で、機械が読む処理は無い。

前の ADR は、独自の型・relation・フィールドの追加と、`origin` を製品の任意フィールドにすることを 1 本で
決めていた。起点の置き場所は追加だけを許す決定と別に覆せるので、この ADR に分けた。

## 決定

`adr` は frontmatter に `origin` を持たない。起点は本文の冒頭の「- 起点:」の行に書く。

## 根拠

起点は人が経緯として読む散文で、機械が読む処理が無い。機械が読まないものを frontmatter に置く理由が無い。

## 棄却した代替案

### `origin` を残し、本文の行を消す

起点は人が経緯として読む散文で、機械が読む処理が無い。機械が読まないものを frontmatter に置く理由が無い。

### 起点を `sources` に入れる

URL の無い起点が多く、`resource` が空の要素になる。

### 規範を本文の仕様節に置く ADR の題と決定を「frontmatter に散文のフィールドを持たない」に広げる

規範の置き場所と起点の置き場所は別々に覆せるので、1 本の ADR が 2 つの決定を抱える。

### 独自の定義の追加だけを許す ADR の後継に書く

その後継は独自の定義の追加を決める ADR で、起点の置き場所は主題が違う。
