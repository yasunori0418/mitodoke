---
id: "ADR-332b408a-1e4d-4680-9128-a415484030ee"
type: adr
name: "CLI を workspace に分けない 1 つの crate にし、ライブラリとして公開しない"
description: "CLI を workspace に分けない 1 つの crate にし、Rust のライブラリとして公開する API を持たない。"
section: product-scope
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "DSG-93a931af-2ced-40de-8860-6f07c8a816ae"
supersedes:
  - "ADR-62978a60-3840-447c-8fef-382f78b98320"
references:
  - "ADR-22a2cfdf-7f6f-4315-9a73-d3067684cf8b"
  - "ADR-7707ddc2-ee32-49a1-9316-918fe860394c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:33:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:13+09:00"
---
# CLI を workspace に分けない 1 つの crate にし、ライブラリとして公開しない

- ステータス: stable
- 日付: 2026-12-20
- 関連: [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md), [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), [Nix flake を主な配布にし、sara の CLI を同じタグで一緒に配る](distributed-by-nix-flake-with-sara-cli.md), [CLI のモジュールを役割で分け、依存の向きを決める](../design/module-roles-and-dependency-direction.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。CLI を 1 つの crate にして役割ごとのモジュールに分け、frontmatter の書き込みは sara-core を呼ぶモジュールが持つ ADR の「決定」節のうち、1 つの crate にする決定と、ライブラリとして公開しない決定を書き直した

## 背景

CLI は Rust で書き、sara-core を crate として組み込む。crates.io への公開は、出力が固まってからにすると
[Nix flake を主な配布にし、sara の CLI を同じタグで一緒に配る](distributed-by-nix-flake-with-sara-cli.md) で決めている。
CLI の実装を、いくつの crate に分けるかを決める必要がある。

## 決定

CLI は 1 つの crate にし、workspace に分けない。ライブラリとして公開しない。

## 根拠

使う側が mitodoke の CLI だけなので、crate を分けて公開する API を持つ理由が無い。

## 棄却した代替案

### 検査や読み込みを持つライブラリの crate と、引数を読む CLI の crate に分ける

ほかのツールから Rust のライブラリとして使えるが、crates.io への公開は出力が固まってからと決めているので、
今は公開する API を持つ理由が無い。
