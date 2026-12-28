---
id: "ADR-a9c0cfde-2e1c-464a-882e-6e5bbb6073d7"
type: adr
name: "置き場所を設定に持たない独自の型の item は、new が拒む場所にあるときだけ置き場所の違反にする"
description: "check は、置き場所を設定に持たない独自の型の item を new と同じ規則で判定し、ほかの型の置き場所か docs/test の下にあれば型と置き場所の一致の違反にし、それ以外の場所にあれば違反にしない。"
section: model-config
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-5c52b41a-9015-4c68-8143-b813f13064fa"
references:
  - "ADR-0a7b07d5-0170-48b9-af2b-dfa7a4dfd93c"
  - "ADR-f900c722-23d9-4dcb-8407-97b4eb98b92a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:08+09:00"
---
# 置き場所を設定に持たない独自の型の item は、new が拒む場所にあるときだけ置き場所の違反にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [new は置き場所を設定に持たない独自の型を、走査の範囲の下で、ほかの型とテストの置き場所の外に限って起票する](new-places-types-without-location-inside-scan-range.md), [型と置き場所の一致を構造の契約にし、型ごとの置き場所を設定に持つ](type-location-match-is-structural-contract.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

独自の型の置き場所は、設定に書かなくてよい。[new は置き場所を設定に持たない独自の型を、走査の範囲の下で、ほかの型とテストの置き場所の外に限って起票する](new-places-types-without-location-inside-scan-range.md) は、置き場所を設定に
持たない独自の型の起票を、ほかの型の置き場所と `docs/test` の外に限って受け付ける。その item を `check` が型と置き場所の
一致でどう判定するかは決まっていなかった。

## 決定

`check` は、置き場所を設定に持たない独自の型の item を、`new` と同じ規則で判定する。

- ほかの型の置き場所かその下、`docs/test` かその下にあれば、型と置き場所の一致の違反にする
- それ以外の場所にあれば、違反にしない

## 根拠

`new` が書いた item は `check` で違反にならず、`new` が拒む場所に手で置いた item は違反になる。2 つのサブコマンドの判定が
食い違わない。

## 棄却した代替案

### この型の item の置き場所を検査しない

`new` が拒む場所の item を違反にしない。

### 置き場所を設定に持たないことを、常に違反にする

`new` が書いた item が必ず失敗する。
