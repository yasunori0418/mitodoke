---
id: "ADR-eb7c126c-1507-4764-a86e-b05123eb10e6"
type: adr
name: "frontmatter の形の契約は、generated と verified の形と、型が宣言したフィールドと relation の値の型を確かめる"
description: "構造の契約の frontmatter の形は、generated と verified の要素が mapping で by と at が文字列であることと、その型が宣言したフィールドと relation の値が宣言の型と合うことの 2 つを確かめ、独自の date と item_ref のフィールドは値が文字列かだけを見る。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
references:
  - "ADR-a777cb18-5b0e-4c55-af79-28772e1528cf"
  - "ADR-19c08c83-6f43-476e-a051-b551b05d727b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:19+09:00"
---
# frontmatter の形の契約は、generated と verified の形と、型が宣言したフィールドと relation の値の型を確かめる

- ステータス: stable
- 日付: 2026-12-25
- 関連: [組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md), [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

構造の契約の列挙には「frontmatter の形」があるが、何を違反にするかの定義がどの文書にも無かった。
[組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md) の根拠は、例として `generated` と `verified` を挙げている。

sara-core は、宣言の型と合わない任意のフィールドと relation の値を、何も知らせずに捨てる。たとえば `risk_exempt` に数値を
書いた `requirement` は、免除が無いものとして扱われる。

## 決定

「frontmatter の形」は、次の 2 つを確かめる。

- `generated` が mapping であり、`verified` の要素が mapping であり、それぞれの `by` と `at` が文字列であること
- その型が宣言したフィールドと、その型の item で受け付ける relation の値が、宣言の型と合うこと。relation の値は、文字列 1 つか
  文字列の列とする

列の中の null は、宣言の型と合わない値として違反にする。独自の date と `item_ref` のフィールドは、値が文字列かだけを見て、
書式は見ない。

## 根拠

構造の契約の列挙は閉じているので、捨てられる値を知らせるには、列挙のどれかの項目に入れる必要がある。値の型の誤りは
frontmatter の形の誤りなので、この項目に入れる。

列の中の null は、sara-core がその要素だけを捨てる。違反にすれば、書いた要素が消えたことに気づける。

date と `item_ref` の書式は、sara-core が見ずに受け付ける。sara でできる書き方を狭めない。

## 棄却した代替案

### generated と verified の形だけを確かめる

宣言の型と合わない値が、何も知らせずに捨てられたままになる。あとで足すには、閉じた列挙の ADR の置き換えが要る。

### 宣言したフィールドと relation の値の型だけを確かめる

[組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md) の根拠が挙げる `generated` と `verified` の例と合わなくなる。

### 列の中の null を違反にしない

書いた要素が消えたことに気づけない。

### 独自の date と item_ref のフィールドは、new と同じく書式も見る

sara-core が受け付ける値を拒む。
