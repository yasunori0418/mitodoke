---
id: "ADR-54c9d12b-865b-44f3-b10b-eced9c117da0"
type: adr
name: "verify に渡す item は、ID の完全一致、ファイルのパスの順に解決する"
description: "mitodoke verify に渡す item は、まず ID の完全一致で探し、無ければ実行したディレクトリからの相対パスか絶対パスとして item のファイルを探す。どちらでも見つからなければ exit code 2 で終わる。"
section: commands
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
references:
  - "ADR-00ad0187-4182-400c-a826-0ed3e2b55c1b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:48:31+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:29+09:00"
---
# verify に渡す item は、ID の完全一致、ファイルのパスの順に解決する

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[verify に item を渡した実行は、対話を持たずに 1 本の人の確認を記録する](verify-with-item-records-without-dialogue.md)
は、記録する item を引数で受ける。item は ID でもファイルのパスでも指せる。ID は UUID を含む長い文字列で、
`fresh` や `check` の出力の `key` に出る。どちらを受け付け、どの順に探すかを決める必要があった。

## 決定

`mitodoke verify <item>` の `<item>` は、ID とパスの両方を受け付け、次の順に探す。

1. ID が完全に一致する item
2. 1 が無ければ、`<item>` を、実行したディレクトリからの相対パスか絶対パスとして読み、そのパスのファイルを持つ item

どちらでも見つからなければ、何も書かずに exit code 2 で終わる。

## 根拠

- パスを受け付ければ、人はシェルの補完でファイルを指せる
- ID を受け付ければ、`fresh` や `check` の出力の `key` をそのまま渡せる
- 完全一致に限るので、ID の一部を渡しても別の item に当たらない

## 棄却した代替案

### ID だけを受け付ける

UUID の付いた ID を手で打つことになる。

### パスだけを受け付ける

`fresh` や `check` の出力の `key` を渡せない。
