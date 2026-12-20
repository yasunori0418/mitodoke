---
id: "ADR-40dfdf0c-0d99-4a01-b07b-c1e273f66c9b"
type: adr
name: "自分の誤りの型は、上の層の誤りの型に入れ子で持つ"
description: "自分の誤りの型どうしは、上の層の誤りの型の variant に入れ子にして #[from] か #[source] で持ち、呼び出し元は variant の match で下の層の誤りを取り出す。"
section: product-scope
status: stable
sources:
  - id: "issue-254"
    resource: "https://github.com/yasunori0418/mitodoke/issues/254"
    title: "誤りを型として扱う方式を統一する（thiserror の導入）"
justifies:
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
  - "DSG-1d1676d2-b5e1-4115-a0ab-6b6054e45d1b"
references:
  - "ADR-ecb1a16e-20d9-4842-a56b-f7b6a86d8b82"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:01:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:58+09:00"
---
# 自分の誤りの型は、上の層の誤りの型に入れ子で持つ

- ステータス: stable
- 日付: 2026-12-15
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), [sara-core を呼ぶモジュールが包む関数と外へ渡す型](../design/sara-core-module-surface.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

CLI は役割ごとのモジュールに分かれ、上の層のモジュールは下の層のモジュールの誤りを受けて、自分の誤りとして返す。今の誤
りの型は、下の層の誤りを受けたモジュールが、下の層の区別を自分の variant として写し直すか、文字列にまとめている。写し
直した区別は下の層の型で辿れず、下の層に区別が増えると写し直しも直すことになる。

## 決定

自分の誤りの型どうしは、上の層の誤りの型の variant に入れ子で持ち、`#[from]` か `#[source]` を付ける。呼び出し元は、上
の層の variant を match して下の層の誤りを取り出す。

## 根拠

入れ子で持てば、下の層の区別を上の層で写し直さずに済み、上の層の呼び出し元も下の層の型で原因を区別できる。下の層に区別
が増えても、上の層の型は変わらない。

`#[error(transparent)]` の variant では、`source()` は下の層の誤りそのものでなく、その誤りの原因を返す。下の層の誤りは
`source()` でなく、variant の match で取り出す。

## 棄却した代替案

### derive への置き換えだけにし、今の平らな variant のままにする

自分の誤りの型どうしの写し直しと、下の層の区別を型で辿れない状態が残る。
