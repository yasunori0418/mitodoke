---
id: "ADR-a72b6af7-c5d7-4d79-9192-30b0914cbe14"
type: adr
name: "組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る"
description: "組み込みの型に加えてよい独自の relation を direction が upstream のものに限り、peer と downstream の relation を組み込みの型に加える設定を組み込みの定義の変更として拒み、独自の型が組み込みの relation で組み込みの型へ張る定義は受け付ける。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-69c1c6b2-bbb7-425b-8256-9f340d9ad36f"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
supersedes:
  - "ADR-31104a30-7bf2-4198-a492-9a3e93e36455"
references:
  - "ADR-e7f77675-7d60-4905-851b-7764754d3225"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:09+09:00"
---
# 組み込みの型に加えてよい独自の relation を、direction が upstream のものに限る

- ステータス: stable
- 日付: 2026-12-15
- 関連: [組み込みの型に加えてよい relation を、張り先が独自の型だけの独自の relation に限る](builtin-types-gain-only-custom-relations-to-custom-types.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

組み込みの型に加えてよい relation は、張り先が独自の型だけの独自の relation に限ると決めている。sara-core は、peer の relation が張れるかを型の単位で決める。

## 決定

組み込みの型に加えてよい独自の relation は、`direction` が `upstream` のものに限る。

- `peer` と `downstream` の relation を組み込みの型に加える設定は、組み込みの定義の変更として拒む
- 独自の型が、組み込みの relation で組み込みの型へ張る定義は受け付ける

## 根拠

組み込みの型に独自の peer の relation を加えると、sara-core では組み込みの `depends_on` なども独自の型へ張れるようになる。これは、組み込みの relation の張り先に独自の型を加えることに当たり、組み込みの定義を変えさせない要件に反する。

## 棄却した代替案

### peer を受け付け、組み込みの peer の relation が独自の型へ張れることを仕様に書く

設定で組み込みの relation の意味が変わり、要件と食い違う。

### peer を受け付け、mitodoke の検査で組み込みの peer の relation の張り先を別に確かめる

sara の CLI では張れてしまい、`sara check` と `check` の合否が揃わなくなる。
