---
id: "ADR-8991b9d5-e3f4-4e60-8618-d2d41cabc864"
type: adr
name: "人の識別子は、設定に定義したコマンドの出力から取る"
description: "mitodoke verify が書く human:<id> の <id> は、mitodoke.yaml に定義したコマンドを利用者の環境で実行した出力から取り、不正な出力では何も書かない。"
section: commands
status: deprecated
sources:
  - id: "issue-4"
    resource: "https://github.com/yasunori0418/mitodoke/issues/4"
    title: "#4"
origin: "2026-11-17 の grilling（Q28）で確定"
justifies:
  - "REQ-fa6eaf70-fdfb-4a93-9922-37ec17a625e6"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:57:01+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:30:16+09:00"
---
# 人の識別子は、設定に定義したコマンドの出力から取る

> **廃止（2026-12-04）**: 本 ADR の決定は次の後継へ移った。
>
> - 全体 → [人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](human-id-from-command-output-after-one-trailing-newline.md)

- ステータス: deprecated
