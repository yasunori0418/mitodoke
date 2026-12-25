---
id: "REQ-9c54aa84-e2db-42d7-87af-f1fec5c64a63"
type: requirement
name: "宣言の無い frontmatter のキーは構造の契約の違反とする"
description: "sara の組み込みのキー、OKF の 4 つのキー、その item の型で宣言されたフィールドと relation のどれでもない frontmatter のキーを構造の契約の違反とする。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-23T10:54:50+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:43:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:53+09:00"
---
# 宣言の無い frontmatter のキーは構造の契約の違反とする

## 仕様

item の frontmatter で受け付けるキーは、sara の組み込みのキー、OKF の 4 つのキー（`generated`・`verified`・
`sources`・`stale_after`）、その item の型で宣言されたフィールドと relation だけとする。それ以外のキーは、
ほかの型だけで宣言されたフィールドを含め、構造の契約の違反になる。
違反は `mitodoke check` で失敗になり、強さはほかの検査と同じく設定で変えられる。

## 出典

根拠の決定は次の ADR が持つ。

- [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](../adr/undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md)
