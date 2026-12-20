---
id: "REQ-a69187a5-ad91-4cee-bf29-efa34e79f812"
type: requirement
name: "generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む"
description: "generated.by の値は書式を限らず、空の値と二重引用符・バックスラッシュ・改行を含む値だけを、起票の入力と check による既存の item の検査の両方で拒み、値を判定には使わない。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:35:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:05:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:35+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:22+09:00"
---
# generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む

## 仕様

- `generated.by` の値は、書式を限らない自由な文字列とする
- 拒むのは、空の値と、`"`・`\`・改行を含む値だけとする。改行は LF と CR の両方を指す。タブなどのほかの制御文字は拒まない
- 空の値は、長さ 0 の文字列だけを指す。空白だけの値は受け付ける
- これらの値は起票の入力と、`check` が既存の item を検査するときの両方で拒む
- `mitodoke` は、`generated.by` の値を判定に使わない

## 出典

根拠の決定は次の ADR が持つ。

- [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](../adr/generated-by-free-form-except-empty-quote-backslash-line-break.md)
- [generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける](../adr/empty-generated-by-is-zero-length-only.md)
