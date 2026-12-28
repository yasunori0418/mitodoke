---
id: "ADR-b6cf5473-7160-458c-90bb-d2720ca6ccdd"
type: adr
name: "frontmatter の値が null のキーは、キーが無いのと同じに扱う"
description: "check は frontmatter の値が null のキーをキーが無いのと同じに扱い、任意のキーなら違反にせず、generated と generated.at のような必須のキーなら欠けに数える。"
section: inspection
status: deprecated
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
references:
  - "ADR-75d8929a-aaa8-4e90-a4c3-cd83b59dfb39"
  - "ADR-91cef39a-0cad-42a3-81f6-3c89ed0d0f9d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
---
# frontmatter の値が null のキーは、キーが無いのと同じに扱う

> **廃止（2026-12-28）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 値が null のキーを、キーが無いのと同じに扱う → 宣言のあるキーに限る決定に変えて [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](null-values-absent-only-for-declared-frontmatter-keys.md)
> - 列の中の null の要素は含めない → [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](null-values-absent-only-for-declared-frontmatter-keys.md)

- ステータス: deprecated
- 日付: 2026-12-25
- 関連: [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](empty-exempt-and-judgement-values-treated-as-absent.md), [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

frontmatter の値は、キーが無い、null、空の文字列、型が違う、のどれかで欠ける。`risk_exempt` などの 3 つの欄の null を欄が
無いものとして扱うことは [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](empty-exempt-and-judgement-values-treated-as-absent.md) が、`generated.by` の null を欠けに
数えることは [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md) が決めている。ほかのキーの null の扱いは決まって
いなかった。

## 決定

`check` は、frontmatter の値が null のキーを、キーが無いのと同じに扱う。

- 任意のキーなら違反にしない
- `generated` と `generated.at` なら、キーの欠けと同じ違反に数える。`verified` の要素の `by` と `at`、`sources` の要素の
  `resource` も同じに扱う

列の中の null の要素は、この決定に含めない。

## 根拠

3 つの欄と `generated.by` で決まっている扱いと揃い、規則が 1 つで済む。sara-core も、任意のフィールドの null を値が無いものと
して受け付ける。

## 棄却した代替案

### null を、宣言の型と合わない値として違反にする

`risk_exempt` などの null を違反にしない決定と割れる。

### OKF のキーの null だけを違反にする

規則が 2 つになる。
