---
id: "ADR-67f9ad73-ac1e-4e30-bc6f-57d396142ed5"
type: adr
name: "verify は verified の末尾に要素を足すだけで、ほかのキーと generated を変えない"
description: "verify は、人の確認を verified のリストの末尾に要素を 1 つ足して書き、既存の要素と、generated を含むほかのキーを変えない。"
section: verification
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
references:
  - "ADR-207b5e06-79c2-405f-a88e-6cac7392f926"
  - "ADR-118fc416-3137-43b9-ab5b-49899dd4b2dc"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:37:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:28+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:21+09:00"
---
# verify は verified の末尾に要素を足すだけで、ほかのキーと generated を変えない

> **廃止（2026-12-31）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - `verified` の末尾に要素を 1 つ足し、既存の要素を変えない → 同じ `by` の要素があれば最後の 1 つの `at` を書き換え、無ければ末尾に足す決定に変えて [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](verify-updates-own-latest-verified-element-or-appends-in-block-style.md)
> - ほかのキーと `generated` を変えない → [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](verify-updates-own-latest-verified-element-or-appends-in-block-style.md)
> - `verified` を持たない item には、リストを加えて要素を書く → [verify は同じ人の最後の verified の要素の at だけを書き換え、無ければ末尾に要素を足す](verify-updates-own-latest-verified-element-or-appends-in-block-style.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md), [verify は、端末で人が確認を入力したときだけ確認の記録を書く](verify-records-human-only-from-terminal.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[verify は端末での人の入力があるときだけ人の確認を記録する](../requirements/human-verification-recording.md)
は、人の確認を item の `verified` に書くと定める。記録で既存の要素とほかのキーを保つことは、要件にも ADR にも文として
無く、test_condition と risk にだけある。

[generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md)
は、`generated` を frontmatter だけの変更や改名では動かさないと決めている。

## 決定

- `verified` への記録は、`verified` のリストの末尾に要素を 1 つ足すだけとし、既存の要素と、ほかのキーは変えない
- `generated` も変えない
- `verified` を持たない item には、`verified` のリストを加えて要素を書く

`generated` を変えない点は、
[generated.at は本文を意味のある形で変えたときだけ動かす](generated-at-moves-only-when-body-changes.md)
の決定による。この ADR は、既存の要素とほかのキーを保つ点を決める。

## 根拠

既存の要素を変えると、過去の人の確認の記録が失われる。人の確認の記録は frontmatter だけの変更なので、
`generated` は動かさない。`generated.at` を動かすと、記録した item の下流が再確認待ちになる。

## 棄却した代替案

検討の記録に、この決定と比べた別案は無い。
