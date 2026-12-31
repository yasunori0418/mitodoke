---
id: "ADR-8a8eae47-4cdb-4bd5-80c9-f697ae84909c"
type: adr
name: "使い方の表示と引数の誤りは先に現れたほうで決め、使い方の表示が決めた実行は --json があっても使い方だけを出す"
description: "引数を左から読み、--help と引数の誤りは先に現れたほうで終わり方を決め、--help が決めた実行は --json があっても使い方の text を出して exit code 0 で終わり、エンベロープを出さない。"
section: product-scope
status: stable
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
  - id: "issue-215-plan"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215#issuecomment-7691943209"
    title: "#215 の計画 cli-common-modules の決定（2026-12-14）"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
references:
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
  - "ADR-f27ed60d-f38b-4187-adb7-5d6a651a89a8"
  - "ADR-b13e4beb-303c-4428-9d5c-c0cb165c3039"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:30+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:44+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:52+09:00"
---
# 使い方の表示と引数の誤りは先に現れたほうで決め、使い方の表示が決めた実行は --json があっても使い方だけを出す

- ステータス: stable
- 日付: 2026-12-14
- 関連: [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [未知のオプション、余分な引数、足りない引数、値の無いオプションを、入力の誤りとして扱う](argument-errors-exit-as-input-errors.md), [すべてのサブコマンドの --json を outturn のエンベロープにし、standalone まで適合させる](all-subcommand-json-as-outturn-envelope-up-to-standalone.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

`--help` は使い方を標準出力に出して exit code 0 で終わり、ほかの入力が欠けていても誤りにしない。未知の
オプション、余分な引数、値の無いオプションは、入力の誤りとして exit code 2 で終わる。`--json` を指定された
サブコマンドは、outturn のエンベロープを出す。

`--help` と引数の誤りを一緒に渡した実行と、`--help` と `--json` を一緒に渡した実行の終わり方は、決まって
いなかった。

## 決定

`--help` と引数の誤りを一緒に渡した実行と、`--help` と `--json` を一緒に渡した実行の終わり方を、次のとおり
決める。

- 引数を左から読み、`--help` と引数の誤りは先に現れたほうで決める。`--help` が先なら使い方を出して exit code 0
  で終わり、引数の誤りが先なら exit code 2 で終わる
- `--help` が決めた実行は、`--json` があっても使い方の text を標準出力に出し、エンベロープを出さない

## 根拠

先に現れたほうで決めれば、引数を読む crate が左から読む順のまま決まり、`--help` を引数の読み取りの前に自分で
探さずに済む。足りない引数は最後に分かるので、`--help` を渡せば、ほかの入力が欠けていても使い方が出る。

使い方を載せる欄は outturn のエンベロープに無く、`--json` の出力を読む側は使い方を必要としない。

## 棄却した代替案

### `--help` がどこにあっても優先する

引数を読む前に `--help` を自分で探すことになり、`--help` がオプションの値の位置にある入力の扱いを別に決める
必要が出る。

### `--json` と併せたときは使い方を載せたエンベロープを出す

使い方を載せる欄が outturn のエンベロープに無く、`--json` の出力を読む側が使い方を必要としない。
