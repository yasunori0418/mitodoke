---
id: "ADR-62978a60-3840-447c-8fef-382f78b98320"
type: adr
name: "CLI を 1 つの crate にして役割ごとのモジュールに分け、frontmatter の書き込みは sara-core を呼ぶモジュールが持つ"
description: "CLI を workspace に分けない 1 つの crate にし、sara-core・frontmatter・読み込み・設定・outturn・git・時刻と端末・契約・サブコマンドの役割ごとのモジュールに分け、frontmatter の書き込みを sara-core を呼ぶモジュールに置き、ライブラリとして公開しない。"
section: product-scope
status: deprecated
sources:
  - id: "issue-215"
    resource: "https://github.com/yasunori0418/mitodoke/issues/215"
    title: "epic: CLI の基盤を作る — Cargo・flake・CI、sara-core を呼ぶモジュール、読み込みの一本化、エンベロープ、受け入れテストの仕組み"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-aa3377ef-efc1-496d-aa90-c00139be8f84"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-12T17:19:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-13T00:43:53+09:00"
---
# CLI を 1 つの crate にして役割ごとのモジュールに分け、frontmatter の書き込みは sara-core を呼ぶモジュールが持つ

> **廃止（2026-12-20）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - CLI は 1 つの crate にし、workspace に分けない → [CLI を workspace に分けない 1 つの crate にし、ライブラリとして公開しない](cli-built-as-one-unpublished-crate.md)
> - ライブラリとして公開しない → [CLI を workspace に分けない 1 つの crate にし、ライブラリとして公開しない](cli-built-as-one-unpublished-crate.md)
> - 役割ごとのモジュールに分け、名前は実装のときに決める → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - sara-core を呼ぶモジュールに、モデルの install・走査・検証・グラフ・起票・frontmatter の書き込みを集める → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - ほかのモジュールは sara-core を直接使わない → [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md)
> - 書き込みは、変えるキーの entry だけを書き換えた文字列を返し、ほかの行とコメントを残す → [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる](frontmatter-layer-reads-and-builds-entries.md)
> - frontmatter の層は OKF のキーと宣言の無いキーを読み、書き込みの entry の文字列を作り、ファイルを書かない → [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる](frontmatter-layer-reads-and-builds-entries.md)
> - サブコマンドは item を読み込みのモジュールからだけ得る → [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる](frontmatter-layer-reads-and-builds-entries.md)
> - 読み込みを 1 つにまとめるモジュールが、「有効な item」の判定と読み飛ばしの扱いを持つ → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - 設定ファイルを探して読み、検証するモジュールを置く → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - outturn のエンベロープを組み立ててコードを持ち、text 出力もその結果から作るモジュールを置く → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - git を呼ぶモジュールを置く → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - 時刻の読み書きと比較、端末からの実行の判定を持つ小さな共通のモジュールを置く → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - 契約を 1 つずつ持つモジュールを置き、`check` と単体の `gap` や `fresh` が同じ実装を呼ぶ → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)
> - サブコマンドのモジュールが引数を読む → 引数の型を呼び分けの処理と同じモジュールに置く決定に変えて [組み込みの定義を Rust の定数で持ち、独自の定義は設定と生成のモジュールの間で YAML の値のまま渡す](builtin-definitions-as-rust-constants-and-custom-passed-as-yaml-values.md)
> - サブコマンドのモジュールは、上のモジュールを組み合わせるだけにする → [CLI を役割ごとのモジュールに分け、サブコマンドのモジュールはそれを組み合わせるだけにする](cli-split-into-role-modules-combined-by-subcommands.md)

- ステータス: deprecated
- 日付: 2026-12-12
- 関連: [CLI を 1 つの crate にし、役割ごとのモジュールに分ける](single-crate-split-into-role-modules.md), [Rust で書き、sara-core を crate として組み込む](rust-cli-embedding-sara-core.md), [Nix flake を主な配布にし、sara の CLI を同じタグで一緒に配る](distributed-by-nix-flake-with-sara-cli.md), [sara-core を使う箇所を 1 つのモジュールに集める](../design/sara-core-confined-to-one-module.md), [frontmatter の層は読むことと entry の文字列を作ることを持ち、読み込みを 1 つにまとめる](frontmatter-layer-reads-and-builds-entries.md), GitHub Issue #215
- 起点: issue #215 の計画の grilling（2026-12-12）で確定。CLI を 1 つの crate にし、役割ごとのモジュールに分ける ADR を書き直した

## 背景

CLI の実装の前に、機能をまたぐ構造を決めておかないと、子の epic が並列に進んだときに、読み込み方と出力の
形が食い違う。sara-core を使う箇所は 1 つのモジュールに集めると、既存の `design` で決めている。crates.io
への公開は、出力が固まってからにすると決めている。

frontmatter の `generated` と `verified` の書き込みは sara-core の `patch_frontmatter` で行い、frontmatter の層は
entry の文字列だけを作ると決めている。

## 決定

CLI は 1 つの crate にし、役割ごとのモジュールに分ける。workspace に分けず、ライブラリとして公開しない。
モジュールは次のとおりである。名前は実装のときに決める。

- sara-core を呼ぶモジュール。モデルの install、走査、検証、グラフ、起票、frontmatter の書き込みをここに
  集める。書き込みは、文書の文字列を受けて変えるキーの entry だけを書き換えた文字列を返し、ほかの行とコメントを
  残す。ほかのモジュールは sara-core を直接使わない
- frontmatter を YAML として読み、書き込みの entry を作るモジュール（frontmatter の層）。OKF のキーと宣言の
  無いキーを読み、`generated` と `verified` を書くための entry の文字列を作る。ファイルは書かない
- 読み込みを 1 つにまとめるモジュール。上の 2 つを合わせた結果を作り、「有効な item」の判定と読み飛ばしの
  扱いを持つ。サブコマンドは item をこのモジュールからだけ得る
- 設定ファイルを探して読み、検証するモジュール
- outturn のエンベロープを組み立て、コードを持つモジュール。text 出力もここの結果から作る
- git を呼ぶモジュール
- 時刻の読み書きと比較、端末からの実行の判定を持つ、小さな共通のモジュール
- 契約を 1 つずつ持つモジュール。`check` と、単体の `gap` や `fresh` が同じ実装を呼ぶ
- サブコマンドごとのモジュール。引数を読み、上のモジュールを組み合わせるだけにする

## 根拠

使う側が mitodoke の CLI だけなので、crate を分けて公開する API を持つ理由が無い。1 つの crate の中で
モジュールの役割と依存の向きを決めれば、子の epic が同じモジュールを並列に使っても、読み込み方と出力の
形が食い違わない。

frontmatter の書き込みを sara-core を呼ぶモジュールに置くのは、書き込みに使う `patch_frontmatter` が sara-core
の関数で、ほかのモジュールは sara-core を直接使わないからである。

契約を 1 つずつ持つモジュールを `check` と単体の `gap` や `fresh` が共有すれば、同じ契約の判定が 2 通りに
ならない。サブコマンドのモジュールを組み合わせるだけにすれば、読み込みと出力の扱いがサブコマンドごとに
分かれない。

## 棄却した代替案

### 検査や読み込みを持つライブラリの crate と、引数を読む CLI の crate に分ける

ほかのツールから Rust のライブラリとして使えるが、crates.io への公開は出力が固まってからと決めているので、
今は公開する API を持つ理由が無い。

### frontmatter のモジュールが YAML を自分で書き戻す

変えるキーのほかの行とコメントを残して書き戻す仕組みを mitodoke が持つことになる。sara-core の
`patch_frontmatter` は、変えるキーの entry だけを書き換えてほかの行・コメント・引用符を残し、入れ子の
`verified` も書けることを実験で確かめた。同じ仕組みを 2 つ持つ理由が無い。
