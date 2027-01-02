---
id: "ADR-3248e0c3-0147-4c4e-89b7-26f46007f2f3"
type: adr
name: "verify は git を直接起動せず、git のモジュールの関数だけを通して呼ぶ"
description: "verify が未コミットの変更を調べる呼び出しと、記録したファイルをコミットする呼び出しを git のモジュールの 2 つの関数に置き、verify のモジュールは git を直接起動しない。"
section: product-scope
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
  - "DSG-d50c3734-69a7-44d3-8b8a-fca9143b0a46"
references:
  - "ADR-ecb1a16e-20d9-4842-a56b-f7b6a86d8b82"
  - "ADR-d263b399-a3e6-4239-8bcd-b524b5e28a7a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T08:45:47+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:22+09:00"
---
# verify は git を直接起動せず、git のモジュールの関数だけを通して呼ぶ

- ステータス: stable
- 日付: 2027-01-01
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

`verify` は、対象のファイルに未コミットの変更があるかを確かめるときと、記録したファイルをコミットするときに git を使う。
[CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
は、git を呼ぶモジュールを置くと決めた。`verify` の 2 つの呼び出しをどこに置くかは決まっていなかった。

## 決定

`verify` が使う git の呼び出しは、git のモジュールの 2 つの関数に置く。1 つは対象のファイルの未コミットの変更を調べ、
もう 1 つは 1 つのファイルだけをコミットする。`verify` のモジュールは git を直接起動しない。

git に渡す引数と、終わり方の扱いは、design
[verify に item を渡した実行は、拒む条件を確かめてから 1 本を記録し、git のモジュールを通してコミットする](../design/verify-records-one-item-and-commits-through-git.md)
が持つ。

## 根拠

- git の起動の仕方と失敗の文が 1 か所に揃い、`check`・`fresh` と `verify` で分かれない
- git の呼び出しを、一時ディレクトリのリポジトリを使う git のモジュールの単体のテストだけで確かめられる

## 棄却した代替案

### `verify` のモジュールから git を直接起動する

git を呼ぶ箇所を 1 つのモジュールに置く設計と食い違う。
