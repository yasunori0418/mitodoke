---
id: "ADR-15f2ad51-7339-41a9-9f03-0c8f26e806e5"
type: adr
name: "失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す"
description: "失敗の指摘は failed の item の error に、報告の指摘は success の item の warnings に置き、報告の指摘だけを持つ契約と文書の組も item にする。"
section: json-output
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
  - "REQ-0abd8c28-b3ef-46ee-b111-bd5bd38e4e89"
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
supersedes:
  - "ADR-941d3900-029c-4806-bac8-79ae5e9df389"
  - "ADR-4de11190-40c0-442d-890b-ed92f3c786b9"
references:
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
  - "ADR-715b563f-eedd-48d0-b456-0b5d6af65647"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:13:28+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:35+09:00"
---
# 失敗の指摘は failed の item の error で、報告の指摘は success の item の warnings で表す

- ステータス: stable
- 日付: 2026-12-20
- 関連: [指摘に働く強さを、その実行の exit code を 0 でなくするかで決める](finding-strength-decided-by-nonzero-exit-code.md), [gap の情報の節と到達率は item にせず result.info に置き、節の該当は failed の item だけで表す](gap-info-sections-and-reach-in-result-info-not-items.md), [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。報告の指摘は success の item の警告で表し、働く強さは exit code で決める ADR の「決定」節のうち、失敗の指摘と報告の指摘の表し方の決定と、サブコマンドの --json は outturn のエンベロープにし、standalone まで適合させる ADR の「決定」節のうち、該当ありの表し方の決定を書き直した

## 背景

`check`・`gap`・`fresh` の結果は、契約と文書の組を単位とする item で表す。指摘には失敗と報告の 2 つの強さがあり、
強さごとに、どの `status` の item の、どこに指摘を置くかを決める必要がある。

outturn では、トップレベルの `status` が `success` であることと exit code 0 が対応する。`failed` の item は `error` を
必ず持ち、`success` の item は `warnings` を持てる。警告は `status` の集約に影響しない。

## 決定

- 失敗の指摘は、`failed` の item の `error` で表す。サブコマンドが該当ありで exit code 1 を返すときの該当も、これに
  当たる
- 報告の指摘は、`success` の item の `warnings` で表す。報告の指摘だけを持つ組も item にする

コードの綴りは [契約の違反と報告をツール別のコードで表し、強さで接頭辞だけを切り替える](tool-specific-error-and-warning-codes.md) が、成り立った組を item に
しないことは [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md) が決める。

## 根拠

報告の指摘も item にすれば、`kind` と `key` を持てるので、どの文書のどの契約の指摘かを、失敗の指摘と同じ形で
読める。`success` の item の警告にすれば、outturn の `status` の集約に影響せず、exit code 0 と食い違わない。

## 棄却した代替案

### 報告の指摘を item にせず、`results[]` の要素の `warnings` に並べる

item は失敗だけになるが、警告は `kind` と `key` を持てないので、どの文書の指摘かを `info` で運ぶことになり、失敗と
報告で読み方が分かれる。
