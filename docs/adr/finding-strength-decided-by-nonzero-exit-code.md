---
id: "ADR-ac18e753-abae-4da3-aa12-1d57c5bb8f4f"
type: adr
name: "指摘に働く強さを、その実行の exit code を 0 でなくするかで決める"
description: "その実行で指摘に働く強さを、その指摘がその実行の exit code を 0 でなくするかで決め、0 でなくするなら失敗、しないなら報告とする。"
section: json-output
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
supersedes:
  - "ADR-941d3900-029c-4806-bac8-79ae5e9df389"
references:
  - "ADR-715b563f-eedd-48d0-b456-0b5d6af65647"
  - "ADR-b18afd5e-bd8a-4d49-b60c-5ee4b55fbea9"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:34+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:16+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:44+09:00"
---
# 指摘に働く強さを、その実行の exit code を 0 でなくするかで決める

- ステータス: stable
- 日付: 2026-12-20
- 関連: [失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す](findings-as-failed-items-or-success-item-warnings-by-strength.md), [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md), [exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。報告の指摘は success の item の警告で表し、働く強さは exit code で決める ADR の「決定」節のうち、指摘に働く強さの決め方の決定を書き直した

## 背景

契約の違反と報告のコードは、その実行で指摘に働く強さが失敗か報告かで接頭辞を切り替える。同じ契約の指摘を、単体の
`gap` や `fresh` も、強さの設定を持つ `check` も出す。「その実行で指摘に働く強さ」が何で決まるかを、サブコマンドに
依らずに決める必要がある。

## 決定

「その実行で指摘に働く強さ」は、その指摘がその実行の exit code を 0 でなくするかどうかで決まる。0 でなくするなら
失敗、しないなら報告である。

## 根拠

強さを exit code で定義すれば、同じ契約の指摘が、単体の `gap` や `fresh` では失敗、`check` では設定によって報告に
なることを、1 つの規則で説明できる。

どの指摘が exit code を 0 でなくするかは、[exit code の規則を共通の規則として要件に置き、読めない対の JSON は作業ツリーの側だけを強さの設定に従わせる](exit-code-rule-shared-with-unreadable-base-paired-json-as-input-error.md)
が決める。この規則では、単体の `gap` と `fresh` は該当があれば 1 を返すので、該当した組はすべて失敗になる。
`check` は、失敗の強さの指摘か読み飛ばしがあるときだけ 1 を返すので、報告の指摘だけなら 0 で終わる。

## 棄却した代替案

元の ADR に、この決定と比べた別案は無い。
