---
id: "ADR-7a8b93d5-1ffe-4402-acd6-34ed83823f96"
type: adr
name: "組み込みの型に独自のフィールドを加えることを許し、組み込みのフィールドや OKF のキーと同じ名前は変更として拒む"
description: "組み込みの型に独自のフィールドを加えることは組み込みの定義の変更に当たらない。組み込みのフィールドや OKF のキーと同じ名前のフィールドを加える設定は、変更として拒む。"
section: model-config
status: deprecated
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:55:15+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:09+09:00"
---
# 組み込みの型に独自のフィールドを加えることを許し、組み込みのフィールドや OKF のキーと同じ名前は変更として拒む

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 組み込みの型に独自のフィールドを加えることは、組み込みの定義の変更に当たらない → [独自の型・relation・フィールドは、組み込みの型へのフィールドの追加を含めて追加だけを許し、組み込みの定義は変えさせない](custom-definitions-additive-only-including-fields-on-builtin-types.md)
> - 組み込みのフィールドや OKF のキーと同じ名前のフィールドを加える設定は、組み込みの定義の変更として拒む → 拒む名前の一覧を広げ、独自の型の定義にも当てる決定に変えて [独自のフィールドに使えない名前の一覧を、組み込みの型への追加と独自の型の定義の両方に当てる](reserved-field-names-rejected-on-all-types.md)

- ステータス: deprecated
- 日付: 2026-12-04
- 関連: [独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md), [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](builtin-types-gain-only-custom-relations-to-custom-types.md), [不正な設定と組み込みの定義を変える設定は、設定を読むサブコマンドが処理を始める前に exit 2 で拒む](invalid-config-rejected-before-processing.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

要件は、設定ファイルが組み込みの型と、その relation・フィールドを削除も変更もしてはならないと書き、許す例外を
relation の追加だけにしていた。字義どおりに読むと、組み込みの型に独自のフィールドを加えることも禁じられる。
しかし、[独自の型・relation・フィールドは追加だけを許す](custom-definitions-additive-only.md) は
`infrastructure.dod` を適用先の製品が設定に書く独自のフィールドとし、risk の採点の導出表の要件は risk の型に
採点の軸のフィールドを加えることを許している。また、加えるフィールドが組み込みのフィールドと同じ名前のときの
扱いも決まっていなかった。

## 決定

組み込みの型に独自のフィールドを加えることは、組み込みの定義の変更に当たらない。

ただし、組み込みのフィールドや OKF のキーと同じ名前のフィールドを加える設定は、組み込みの定義の変更として
拒む。

## 根拠

組み込みの型へのフィールドの追加は、すでに 2 つの決定が前提にしているので、要件の文面をそれに揃える。

組み込みのフィールドや OKF のキーと同じ名前のフィールドを加えると、名前は同じでも定義が組み込みと違う
フィールドができ、組み込みのフィールドの定義を書き換えるのと同じ結果になる。そのため、名前が重なる追加は
変更として扱う。

## 棄却した代替案

### 字義どおりに読み、組み込みの型への独自のフィールドの追加も禁じる

`infrastructure.dod` を独自のフィールドにする決定と、risk の型に採点の軸のフィールドを加えられるとする要件の
どちらとも食い違う。
