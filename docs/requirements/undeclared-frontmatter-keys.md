---
id: "REQ-9c54aa84-e2db-42d7-87af-f1fec5c64a63"
type: requirement
name: "宣言の無い frontmatter のキーは構造の契約の違反とする"
description: "sara の組み込みのキー、OKF の 4 つのキー、その item の型で宣言されたフィールドと relation、その型を張り先に宣言した relation の逆向きの名前のどれでもない frontmatter のキーを構造の契約の違反とする。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:27:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:43:02+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:53+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:25+09:00"
---
# 宣言の無い frontmatter のキーは構造の契約の違反とする

## 仕様

item の frontmatter で受け付けるキーは、次のものだけとする。

- sara の組み込みのキー（`id`・`type`・`name`・`description`）
- OKF の 4 つのキー（`generated`・`verified`・`sources`・`stale_after`）
- その item の型で宣言されたフィールドと relation
- その item の型を張り先に宣言した relation の、逆向きの名前（test_condition の `is_covered_by` など）

それ以外のキーは、ほかの型だけで宣言されたフィールドと relation を含め、構造の契約の違反になる。`requirement` に書いた
`supersedes` のように、sara-core が受け付けて辺を作る relation でも、その型が宣言していなければ違反にする。
値が null のキー（値を書かないキーを含む）も、宣言が無ければ違反にする。
違反は `mitodoke check` で失敗になり、強さはほかの検査と同じく設定で変えられる。

## 出典

根拠の決定は次の ADR が持つ。

- [宣言の無い frontmatter のキーを違反にし、その型を張り先に宣言した relation の逆向きの名前は受け付ける](../adr/undeclared-frontmatter-keys-per-type-allowing-inverse-relations.md)
- [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](../adr/null-values-absent-only-for-declared-frontmatter-keys.md)
