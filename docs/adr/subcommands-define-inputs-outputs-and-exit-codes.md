---
id: "ADR-f4a8a049-dec8-46c3-99cc-89c15a044da1"
type: adr
name: "サブコマンドごとに入力・出力・exit code を定め、外から組み合わせられるようにする"
description: "各サブコマンドは受け取る入力・出す出力・exit code を定め、利用者と CI はこの取り決めを頼りにサブコマンドを外から組み合わせる。"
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
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:06+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:03:05+09:00"
---
# サブコマンドごとに入力・出力・exit code を定め、外から組み合わせられるようにする

- ステータス: stable
- 日付: 2026-12-20
- 関連: [検査・起票・生成を、別の実行ファイルに分けず 1 つの CLI のサブコマンドとして持つ](subcommands-held-inside-one-cli.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), [1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](../requirements/single-cli-subcommand-contracts.md), [サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../requirements/json-outturn-envelope.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。検査・起票・生成を 1 つの CLI のサブコマンドとして持つ ADR の「決定」節のうち、サブコマンドごとに入力・出力・exit code を定める決定を書き直した

## 背景

mitodoke は、検査・起票・生成を 1 つの CLI のサブコマンドとして持つ。利用者は手元で、CI は自動の検査で、サブコマンドを
1 つずつ、またはほかのツールとつないで使う。concept §11-9 は「明確な契約と組み合わせ可能なツールを優先する」と
定めている。1 つの CLI にまとめても、外から組み合わせられる形を保つ必要がある。

## 決定

各サブコマンドは、受け取る入力・出す出力・exit code を定める。利用者と CI は、この取り決めを頼りにサブコマンドを外から
組み合わせる。

exit code の共通の規則は [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md) が、
`--json` の出力の形は要件 [サブコマンドの --json は outturn のエンベロープを出し、既定の text 出力は変えない](../requirements/json-outturn-envelope.md) が持つ。

## 根拠

concept §11-9 の「明確な契約と組み合わせ可能なツールを優先する」は、サブコマンドごとに入力・出力・exit code を定め、
外から組み合わせられるようにすることで満たす。

## 棄却した代替案

記録に理由のある別案は無い。
