---
id: "ADR-00dcae49-a733-482b-8c49-35c6d36bda03"
type: adr
name: "引数の読み取りに usage-rs を使う"
description: "CLI の引数の読み取りに usage-rs の derive を版を固定して使い、未知のオプションを誤りにし、--version と使い方の仕様を出すサブコマンドと help サブコマンドを持たない。"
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
references:
  - "ADR-22a2cfdf-7f6f-4315-9a73-d3067684cf8b"
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
  - "ADR-f27ed60d-f38b-4187-adb7-5d6a651a89a8"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:12+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:44:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:31+09:00"
---
# 引数の読み取りに usage-rs を使う

- ステータス: stable
- 日付: 2026-12-14
- 関連: [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [未知のオプション、余分な引数、足りない引数、値の無いオプションを、入力の誤りとして扱う](argument-errors-exit-as-input-errors.md), [サブコマンドが共通に使うモジュールが外へ公開する関数と型](../design/cli-common-module-surface.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-14）で確定

## 背景

CLI は Rust で書き、10 のサブコマンドを持つ。どのサブコマンドも `--help` を受け付け、未知のオプション、余分な
引数、足りない引数、値の無いオプションを入力の誤りとして exit code 2 で終える。この挙動はサブコマンドの間で
揃える必要がある。

引数を読む crate はまだ決まっていなかった。

## 決定

引数の読み取りには usage-rs の derive を使い、版を `=7.6.0` に固定する。`unknown_flags = "error"` を書いて
未知のオプションを誤りにする。`spec_endpoint = false`・`disable_version_flag`・`disable_help_subcommand` を書き、
使い方の仕様を出すサブコマンド、`--version`、`help` サブコマンドを持たない。`-h` は `--help` の短い形として
残す。usage-rs の型は、引数を読むモジュールの外へ出さない。

## 根拠

使い方の本文と引数の誤りの扱いを crate に任せれば、サブコマンドを作る作業がそれぞれ手で書かずに済み、要件が
揃えたい挙動が食い違いにくい。usage-rs は増える package が 3 つで、使い方の仕様を出す手段も持つ。仕様を出す手段は、補完や man とあわせて
あとで決めるので、今は外す。

usage-rs は短い期間に major の版が何度も上がっている。版を固定し、上げるたびに破壊的変更を確かめる。
`unknown_flags = "error"` の書き忘れは、受け入れテストが未知のオプションを確かめることで見つける。

## 棄却した代替案

### clap を必要な features だけで加える

要件は満たすが、使い方の仕様を出せず、増える package が 6 つで usage-rs より多い。

### usage-lib を加え、仕様を KDL で書く

型付きの値への移し替え、誤りの構造の取り出し、出力と exit code を自分で書く量が多い。

### clap と clap_usage を加える

公開版の clap_usage が古い usage-lib に依存し、増える package が 56 になる。

### lexopt を使うか、crate を加えずに引数を自分で読む

使い方の本文と引数の誤りの扱いを、サブコマンドを作る作業が 1 つずつ手で書くことになり、要件が揃えたい挙動が
食い違いやすくなる。
