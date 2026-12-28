---
id: "ADR-11086e6c-0133-4db2-b757-09b14518dc67"
type: adr
name: "値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る"
description: "check は、宣言のある frontmatter のキーの null をキーが無いのと同じに扱い、宣言の無いキーは値が null でも undeclared_frontmatter_key の違反にする。"
section: inspection
status: stable
sources:
  - id: "issue-369"
    resource: "https://github.com/yasunori0418/mitodoke/issues/369"
    title: "epic: #336（check）が残した課題を解決する"
justifies:
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
  - "REQ-9c54aa84-e2db-42d7-87af-f1fec5c64a63"
supersedes:
  - "ADR-b6cf5473-7160-458c-90bb-d2720ca6ccdd"
references:
  - "ADR-75d8929a-aaa8-4e90-a4c3-cd83b59dfb39"
  - "ADR-91cef39a-0cad-42a3-81f6-3c89ed0d0f9d"
  - "ADR-19c08c83-6f43-476e-a051-b551b05d727b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:27:41+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:46+09:00"
---
# 値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る

- ステータス: stable
- 日付: 2026-12-28
- 関連: [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](empty-exempt-and-judgement-values-treated-as-absent.md), [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md), [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md), GitHub Issue #369
- 起点: issue #369 の計画の grilling（2026-12-28）で確定。frontmatter の値が null のキーは、キーが無いのと同じに扱う ADR を書き直した

## 背景

frontmatter の値は、キーが無い、null、空の文字列、型が違う、のどれかで欠ける。`risk_exempt` などの 3 つの欄の null を欄が
無いものとして扱うことは [risk_exempt・infrastructure_exempt・human_judgement の空の値は、欄を持たないものとして扱う](empty-exempt-and-judgement-values-treated-as-absent.md) が、`generated.by` の null を欠けに
数えることは [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md) が決めている。

受け付けるキーの範囲と、それ以外のキーを違反にすることは [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md) が決めている。
YAML では、`foo: ~` だけでなく、値を書かない `foo:` も null になる。宣言の無いキーの null までキーが無いのと同じに扱うと、
綴りを誤ったキーに値を書かなかった item でも `check` が成功する。

## 決定

`check` は、frontmatter の値が null のキーを、宣言の有無で分けて扱う。

- 宣言のあるキーの null は、キーが無いのと同じに扱う。任意のキーなら違反にしない。`generated`、`generated.at`、`verified` の要素の
  `by` と `at`、`sources` の要素の `resource` なら、キーの欠けと同じ違反に数える
- 宣言の無いキーは、値が null でも `undeclared_frontmatter_key` の違反にする
- 列の中の null の要素は、この決定に含めない

## 根拠

宣言のあるキーの扱いは、3 つの欄と `generated.by` で決まっている扱いと揃う。sara-core も、任意のフィールドの null を値が無いものと
して受け付ける。

宣言の無いキーを違反にするのは、書いた時点で誤りに気づけるようにするためである。null を違反から外すと、値を書かなかった
キーでは誤りに気づけない。sara-core は宣言の無いキーを値に依らず無視するので、違反にしても sara でできることは狭まらない。

## 棄却した代替案

### null を、宣言の型と合わない値として違反にする

`risk_exempt` などの null を違反にしない決定と割れる。

### OKF のキーの null だけを違反にする

宣言のあるキーの null の規則が 2 つになる。

### 宣言の無いキーの null も、キーが無いのと同じに扱う

綴りを誤ったキーに値を書かなかった item を見逃す。
