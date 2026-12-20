---
id: "ADR-03800e65-3958-4b66-9f62-d6914acdb5c5"
type: adr
name: "generated.by で拒む改行は LF と CR を指し、ほかの制御文字は受け付けてエスケープして書く"
description: "generated.by の値で拒む改行は LF と CR の両方を指し、タブなどのほかの制御文字は拒まずに二重引用符の中でエスケープして書き、制御文字を拒む規則は new の区切りの後のオプションの値だけに当てる。"
section: commands
status: deprecated
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-a69187a5-ad91-4cee-bf29-efa34e79f812"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
references:
  - "ADR-2ef9fd58-2f13-4af7-9175-f17697f8cb2f"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:18:32+09:00"
---
# generated.by で拒む改行は LF と CR を指し、ほかの制御文字は受け付けてエスケープして書く

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 拒む「改行」は LF と CR の両方を指す → [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md)
> - ほかの制御文字は受け付け、二重引用符の中でエスケープして書く → [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md)
> - 制御文字を拒む規則は `--` の後のオプションの値だけに当てる → [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md)
> - 規範を置く場所（要件 `generated-by-format`）→ [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md)

- ステータス: deprecated
- 日付: 2026-12-19
- 関連: [generated.by は自由な文字列にする](generated-by-free-form-string.md), [generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

`generated.by` は自由な文字列とし、空の値と、`"`・`\`・改行を含む値だけを、起票の入力と `check` による既存の item の検査の
両方で拒むと決めている。「改行」が CR を含むかと、タブなどのほかの制御文字を拒むかは書いていなかった。`mitodoke new` は、
区切りの後のオプションの値では、改行とほかの制御文字を拒む。

## 決定

- `generated.by` で拒む「改行」は、LF と CR の両方を指す
- タブなどのほかの制御文字は受け付け、二重引用符の中でエスケープして書く
- 制御文字を拒む規則は、`mitodoke new` の `--` の後のオプションの値だけに当て、`generated.by` には当てない

要件 [generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md) に書く。

## 根拠

拒む値を要件のとおりに保てば、起票の入力と既存の item の検査に同じ規則を当てたまま、要件と ADR を改めずに済む。CR は LF と
同じく行を分けるので、改行として拒む。

## 棄却した代替案

### 要件を改めて、`generated.by` でも制御文字を拒む

要件 2 本と ADR 2 本を置き換えることになり、`check` の規則も変わる。
