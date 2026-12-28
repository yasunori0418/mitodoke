---
id: "ADR-3eb8d6e0-35ad-4426-b910-d817ba1596db"
type: adr
name: "ID が重複した文書の違反は、どの契約でもファイルを表す item にする"
description: "同じ ID を 2 つ以上のファイルが持つとき、その文書の違反は、どの契約でも、key と label を設定ファイルのあるディレクトリからの相対パスにした、ファイルを表す item にする。"
section: json-output
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-20444d65-9264-4095-b9a8-bebbf337e9c1"
  - "ADR-6f2020c5-dc77-44c6-8471-1bd2f72f1f48"
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:12+09:00"
---
# ID が重複した文書の違反は、どの契約でもファイルを表す item にする

- ステータス: stable
- 日付: 2026-12-25
- 関連: [check は、sara の指摘を、relation を張る側の文書、循環に入る文書ごと、ID が重複したファイルごとの item にする](sara-findings-placed-on-declaring-document-cycle-members-and-files.md), [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

ID の重複があるグラフでも、`check` は item 1 つで判定できる契約を働かせる。文書を表す item の `key` は文書の ID である。
同じ ID を持つ 2 つのファイルが同じ契約に反すると、`kind` と `key` が同じになり、1 つの item にまとまる。

## 決定

同じ ID を 2 つ以上のファイルが持つとき、その文書の違反は、どの契約でもファイルを表す item にする。`key` と `label` は、
設定ファイルのあるディレクトリからの相対パスになる。

## 根拠

ファイルごとに item が分かれるので、どちらのファイルのどの違反かを読める。ID の重複そのものを表す item とも形が揃う。

[check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md) は、`key` を文書の ID にすると決めている。重複した ID は文書を
1 つに決められないので、文書の ID を持たない item の規則を当てる。item の単位は契約と文書の組のままなので、この ADR は
置き換えない。

## 棄却した代替案

### 1 つの item にまとまるままにする

後のファイルの違反が、別のファイルのものと読まれる。
