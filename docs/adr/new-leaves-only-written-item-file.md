---
id: "ADR-9cae52e3-5233-476c-9a3f-8b23cc7b9dab"
type: adr
name: "成功した起票は、書いた item のファイルと作った置き場所のディレクトリのほかに何も残さない"
description: "成功した起票は、書いた item のファイルと作った置き場所のディレクトリのほかに、ファイルもディレクトリも残さない。"
section: commands
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-61d75487-4b5d-4b45-aadc-05c9a0ee6390"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:38:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:53+09:00"
---
# 成功した起票は、書いた item のファイルと作った置き場所のディレクトリのほかに何も残さない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md), GitHub Issue #183
- 起点: issue #183 の仕分けの第 4 ラウンド（2026-12-09）で、写した契約テストの期待にだけある new の挙動を要件に起こすと決め、確定

## 背景

写した契約テストは、成功した起票のあとに、置き場所に item のファイルが 1 つだけあり、一時ディレクトリが
残らないことを期待する。拒んだ起票でファイルを書かないことは
[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../requirements/single-cli-subcommand-contracts.md) の exit code 2 の規則にあるが、成功した起票で
余分なファイルを残さないことは、要件に無かった。

## 決定

成功した起票は、書いた item のファイルと、作った置き場所のディレクトリのほかに、ファイルもディレクトリも
残さない。一時ディレクトリの名前は定めない。

要件 [new は item を置き場所と slug から決まるファイルに書き、使えない slug と既にある出力先を拒む](../requirements/new-slug-filename.md) に書く。

## 根拠

余分なファイルは、`--json` の `changes[]` に載らない書き込みになり、利用者のリポジトリを汚す。残すかどうかは
外から確かめられ、一時ファイルの名前に依らずに書ける。

## 棄却した代替案

### 実装の都合として、まとめて引き継がない

置き場所に残った一時ファイルが走査の範囲に入ると、次の実行の読み込みで読み飛ばしになりうる。読み飛ばしは、
グラフを読むサブコマンドを止める。この懸念を確かめる期待が無くなる。
