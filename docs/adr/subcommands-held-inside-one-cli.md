---
id: "ADR-7bea8abc-2ccf-4010-9903-323e936e58f3"
type: adr
name: "検査・起票・生成を、別の実行ファイルに分けず 1 つの CLI のサブコマンドとして持つ"
description: "契約ごとの検査・item の起票・派生するファイルの生成を、独立した実行ファイルや shell script として CLI の外に置かず、1 つの CLI のサブコマンドとして内部に持つ。"
section: product-scope
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-1477f1b9-06c6-4f55-8bce-7239bba01d9c"
supersedes:
  - "ADR-f3d7ea3d-2959-41ec-8170-9678815196d0"
references:
  - "ADR-7950f7a8-ecc6-4045-bf82-19317aef497e"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T19:00:33+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:13+09:00"
---
# 検査・起票・生成を、別の実行ファイルに分けず 1 つの CLI のサブコマンドとして持つ

- ステータス: stable
- 日付: 2026-12-20
- 関連: [サブコマンドごとに入力・出力・exit code を定め、外から組み合わせられるようにする](subcommands-define-inputs-outputs-and-exit-codes.md), [実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md), [1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../requirements/single-cli-subcommand-contracts.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。検査・起票・生成を 1 つの CLI のサブコマンドとして持つ ADR の「決定」節のうち、検査をサブコマンドとして内部に持つ決定と、shell script の検査を CLI の中へ移す決定を書き直した

## 背景

mitodoke は、文書の契約と関係を検査し、item を起こし、index.md などを生成する道具である。手本にした文書管理の仕組みでは、
これらの検査と生成が複数の shell script に分かれ、frontmatter の読み方も script ごとに分かれていた。

「別の言語で CLI を作り、各契約を守るツールを呼び出す」という構想を文字どおりに読むと、CLI は振り分けだけを行い、
契約ごとの独立した実行ファイルを呼ぶ形になる。検査・起票・生成をどこに持つかを決める必要がある。

## 決定

1 つの CLI が、契約ごとの検査・item の起票・派生するファイルの生成を、サブコマンドとして内部に持つ。検査・起票・生成を、
別の実行ファイルや shell script として CLI の外に置かない。

CLI が実行中に呼ぶ外部のプロセスは、[実行中に呼ぶ外部のプロセスは、git と設定のコマンドだけにする](external-processes-limited-to-git-and-configured-commands.md) が決める。

## 根拠

どの検査も、同じモデル・設定・frontmatter を読む。1 つの CLI に持てば、読み込みを 1 か所にまとめられ、script ごとに
分かれていた読み方がそろう。適用先の製品へ配る物も 1 つで済む。

## 棄却した代替案

### CLI は振り分けだけを行い、契約ごとに独立した実行ファイルを呼ぶ

構想を文字どおりに読んだ形。どの検査も同じモデル・設定・frontmatter を読むので、実行ファイルを分けても読み込みの部品は
共有することになる。分けた分だけ、配る物とバージョンの組み合わせが増える。

### CLI を新しく作り、中では既存の shell script を当面そのまま呼ぶ

移行の途中の形。script ごとの読み込みがそのまま残るので、読み込みを 1 か所にまとめて読み方をそろえる利点が得られない。
