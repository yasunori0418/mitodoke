---
id: "ADR-3e1dba8b-d91a-4828-aebb-401354c09463"
type: adr
name: "誤りの型は、返す関数と同じモジュールに置く"
description: "誤りの型を、それを返す関数と同じモジュールに置き、誤りの型を 1 つのファイルに集めない。"
section: product-scope
status: stable
sources:
  - id: "issue-254"
    resource: "https://github.com/yasunori0418/mitodoke/issues/254"
    title: "誤りを型として扱う方式を統一する（thiserror の導入）"
justifies:
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
references:
  - "ADR-ecb1a16e-20d9-4842-a56b-f7b6a86d8b82"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:01:52+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:24+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:30+09:00"
---
# 誤りの型は、返す関数と同じモジュールに置く

- ステータス: stable
- 日付: 2026-12-15
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

CLI は役割ごとのモジュールに分かれ、外の crate の誤りを自分の誤りの型へ写すのは、その crate を包むモジュールである。誤
りの型の置き場所は、返す関数のモジュールに置く方式と、1 つのファイルに集める方式がある。

## 決定

誤りの型は、それを返す関数と同じモジュールに置く。誤りの型を 1 つのファイルに集めない。

## 根拠

外の crate の誤りを写す処理は包むモジュールにあるので、誤りの型も同じモジュールにあれば、型と写しが同じ場所に揃う。モ
ジュールを読めば、そのモジュールの関数が返しうる誤りが分かる。

## 棄却した代替案

### 誤りの型を 1 つのファイルに集める

外の crate の誤りを写す処理が包むモジュールの外へ出るか、型と写しが別のファイルに分かれる。
