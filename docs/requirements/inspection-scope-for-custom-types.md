---
id: "REQ-fe865691-be47-4ddf-b878-01fc88c0a549"
type: requirement
name: "検査が独自の型に及ぶ範囲を、全型に働く契約と組み込みの型だけに働く契約に分ける"
description: "組み込みの型・relation・フィールドの名前を条件に持つ契約は組み込みの型の item だけに、それ以外の契約は独自の型を含むすべての型の item に働かせる。"
section: model-config
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:44:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:55+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-17T00:56:11+09:00"
---
# 検査が独自の型に及ぶ範囲を、全型に働く契約と組み込みの型だけに働く契約に分ける

## 仕様

mitodoke の検査は、独自の型の item に及ぶかどうかで次の 2 つに分ける。

- 組み込みの型だけに働かせる: 組み込みの型・relation・フィールドの名前を条件に持つ契約
- 独自の型を含むすべての型に働かせる: それ以外の契約

組み込みのフィールドは、組み込みの型の定義が持つフィールドのうち、`status`・`stale_after`・`section` を除いたものを
指す。この 3 つは mitodoke が独自の型にも生成する（`section` は、設定が値を持つ型だけに生成する）ので、これらの
名前だけを条件に持つ契約は、独自の型の item にも働く。

## 出典

根拠の決定は次の ADR が持つ。

- [組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](../adr/builtin-only-contracts-closed-by-rule.md)
- [組み込みのフィールドは status・stale_after・section を除いたものを指し、この 3 つは mitodoke が独自の型にも生成する](../adr/builtin-fields-exclude-status-stale-after-and-section.md)
