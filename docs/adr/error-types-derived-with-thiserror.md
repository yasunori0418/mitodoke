---
id: "ADR-8db78807-7f00-4935-a2b0-be8bf956b47c"
type: adr
name: "誤りの型を thiserror の derive で書く"
description: "誤りの型の Display・source・下の層の誤りからの変換を thiserror の derive の属性で型の定義の場所に書き、Display と std::error::Error を手で実装しない。"
section: product-scope
status: stable
sources:
  - id: "issue-254"
    resource: "https://github.com/yasunori0418/mitodoke/issues/254"
    title: "誤りを型として扱う方式を統一する（thiserror の導入）"
justifies:
  - "DSG-049eb22a-5278-4809-8407-445b21bb70d7"
references:
  - "ADR-22a2cfdf-7f6f-4315-9a73-d3067684cf8b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-15T01:42:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-15T20:21:22+09:00"
---
# 誤りの型を thiserror の derive で書く

- ステータス: stable
- 日付: 2026-12-15
- 関連: [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), [誤りの型の書き方と、入力や環境の誤りへの写し](../design/error-types-and-run-error-mapping.md), GitHub Issue #254
- 起点: issue #254 の計画の grilling（2026-12-15）で確定

## 背景

CLI の誤りの型は、どれも `Display` と `std::error::Error` を手で実装している。誤りの型の書き方を決めた規範が無く、原因
の持ち方と文の書き方が型ごとに分かれている。サブコマンドを加えると、誤りの型はさらに増える。

## 決定

誤りの型は thiserror の derive で書く。誤りの文は `#[error(...)]`、原因は `#[source]`、下の層の誤りからの変換は
`#[from]` で、型の定義の場所に書く。`Display` と `std::error::Error` を手で実装しない。

## 根拠

derive の属性で `Display`・`source`・`From` を型の定義の場所に書けるので、誤りの文と原因の持ち方が型の定義を見れば分か
り、型ごとに実装を書き分けずに済む。

thiserror は、組み込んでいる sara-core の依存としてすでに依存の木にある。加えても依存の木は増えない。

## 棄却した代替案

### 手で `Display` と `std::error::Error` を実装し続ける

型ごとに実装を書くことになり、原因の持ち方と文の書き方が型ごとに分かれる。今の誤りの型がその状態である。

### ほかの derive の crate（snafu、derive_more など）を使う

thiserror は組み込んでいる sara-core の依存としてすでに依存の木にあり、加えても依存の木が増えない。ほかの crate は依存
が増える。
