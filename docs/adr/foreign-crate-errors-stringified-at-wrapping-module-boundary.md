---
id: "ADR-5a36fc95-a4d5-4fb7-8bb7-ac14953c44f2"
type: adr
name: "外の crate の誤りは包むモジュールの境界で文字列にし、std の誤りは型のまま持つ"
description: "外の crate の誤りは型のまま持たず、包むモジュールの境界で文字列にするか自分の variant の区別だけを残し、std の io::Error は #[source] で型のまま持つ。"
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
  - "ADR-22a2cfdf-7f6f-4315-9a73-d3067684cf8b"
  - "ADR-f507f98d-5111-44ee-9b56-ac0da7557df4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-15T01:43:20+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:26+09:00"
---
# 外の crate の誤りは包むモジュールの境界で文字列にし、std の誤りは型のまま持つ

- ステータス: stable
- 日付: 2026-12-15
- 関連: [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), [frontmatter の区切りの切り出しを sara-core に委ね、frontmatter の層は sara-core を呼ぶモジュールの関数を呼ぶ](frontmatter-delimiters-extracted-through-sara-core.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), [sara-core を呼ぶモジュールが包む関数と外へ渡す型](../design/sara-core-module-surface.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

外の crate は、それを包むモジュールを決め、crate の型を包むモジュールの外へ出さないと決めている。自分の誤りの型を入れ
子で持つと決めたので、外の crate の誤りと std の誤りをどう持つかが残る。

## 決定

外の crate（sara-core・serde_yaml・chrono・usage-rs・outturn）の誤りは、型のまま持たない。包むモジュールの境界で、文字
列にするか、自分の variant の区別だけを残す。std の `io::Error` は `#[source]` で型のまま持つ。呼び出し元が区別したい
原因は、自分の variant を増やして表す。

## 根拠

外の crate の誤りの型を variant に持つと、その crate の型が包むモジュールの外へ出る。境界で文字列か variant の区別に変
えれば、crate の誤りの型が変わったときに直すのは包むモジュールの写しだけになる。

std の `io::Error` は外の crate の型でなく、`io::ErrorKind` が「無い」「権限が無い」などの区別をすでに持つ。型のまま持
てば、その区別から共通コードを選べる。

## 棄却した代替案

### 外の crate の誤りを、中身を非公開にした自分の型に包んで `#[source]` で持つ

得られるのは原因の文を辿れることだけで、それを使う処理が無い。代わりに、包む型、連ねて表示する処理、テストの書き直しが
増える。

### 外の crate の誤りの型をそのまま variant に持つ

crate の型を包むモジュールの外へ出さないという決定と食い違う。

### `io::Error` を持たず、無い・権限が無い・ほかの 3 つの variant に分ける

`io::ErrorKind` がすでに持つ区別を自分の variant として写し直すことになり、ファイルを読み書きする誤りの型ごとに同じ 3
つが増える。

### 存在しない日時の誤りに、時刻を読む crate の誤りの文を持たせる

形は合うが存在しない日時という区別だけで、利用者が直す場所が分かる。
