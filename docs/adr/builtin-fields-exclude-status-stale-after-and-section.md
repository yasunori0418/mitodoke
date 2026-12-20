---
id: "ADR-6106f717-390d-4eed-af6b-e79a2a914c8c"
type: adr
name: "組み込みのフィールドは status・stale_after・section を除いたものを指し、この 3 つは mitodoke が独自の型にも生成する"
description: "組み込みのフィールドは組み込みの型の定義が持つフィールドのうち status・stale_after・section を除いたものを指し、status と stale_after は独自の型にも、section は値を持つ型に生成する。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-fe865691-be47-4ddf-b878-01fc88c0a549"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
references:
  - "ADR-a777cb18-5b0e-4c55-af79-28772e1528cf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:06+09:00"
---
# 組み込みのフィールドは status・stale_after・section を除いたものを指し、この 3 つは mitodoke が独自の型にも生成する

- ステータス: stable
- 日付: 2026-12-15
- 関連: [組み込みの型・relation・フィールドの名前を条件に持つ契約を、組み込みの型の item だけに働かせる](builtin-only-contracts-closed-by-rule.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

組み込みの型・relation・フィールドの名前を条件に持つ契約は、組み込みの型の item だけに働かせると決めている。「組み込みのフィールド」が指す範囲は決まっていなかった。要件は `status` をすべての型で必須にする。

## 決定

組み込みのフィールドは、組み込みの型の定義が持つフィールドのうち、`status`・`stale_after`・`section` を除いたものを指す。

- `status`（必須）は、独自の型にも生成する
- `stale_after` は、組み込みの型では組み込みの定義のとおり（`solution` では必須）にし、独自の型には任意のフィールドとして生成する
- `section` は、設定が値を持つ型に生成する

## 根拠

`status` を組み込みのフィールドに数えると、すべての型で必須にする要件が組み込みの型だけに狭まり、独自の型の item が有効かを判定できなくなる。3 つを独自の型にも生成すれば、これらを条件に持つ契約はどの型の item にも働く。

## 棄却した代替案

### 組み込みの型が持つすべてのフィールドを指し、`status` の必須を組み込みの型だけに働かせる

要件の「すべての型で必須」と食い違い、独自の型の item が有効かどうかを判定できなくなる。
