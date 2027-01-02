---
id: "ADR-a07a9bd8-e278-4899-957e-35a502e38ebe"
type: adr
name: "keep の結果は、書いた記録のファイル 1 つを item にする"
description: "keep の結果は、ほかの書くサブコマンドと同じく、書いた据え置きの記録のファイル 1 つを item 1 つにし、changes に並べ、dryRun を false にする。"
section: json-output
status: stable
sources:
  - id: "issue-438"
    resource: "https://github.com/yasunori0418/mitodoke/issues/438"
    title: "epic: 再確認待ちの判定の伝わり方を見直し、直す可能性のある下流を必須でなく列挙できるようにする"
justifies:
  - "REQ-d97dc7f2-36d9-4677-ab39-5cae92843bc5"
references:
  - "ADR-2b4bb97f-93d4-4e99-b715-552d32a99c43"
  - "ADR-26447f75-8fbe-4d26-b1fc-7a64b15feb57"
  - "ADR-827080c3-4f78-46c9-83e2-b56a8589e9e7"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:31:50+09:00"
---
# keep の結果は、書いた記録のファイル 1 つを item にする

- ステータス: stable
- 日付: 2027-01-02
- 関連: [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), [据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md), [据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md), GitHub Issue #438
- 起点: issue #438 の計画の grilling（2027-01-02）で確定

## 背景

ファイルを書くサブコマンドは、書いたファイル 1 つを item 1 つにする
（[changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md)）。
`keep` は、下流の item を 1 つ取り
（[据え置きの記録は、下流の item を 1 つ取る keep で、当たる記録の無い見直しの候補のすべてに 1 度に書く](keep-records-unrecorded-candidates-of-one-item-at-once.md)）、
その文書でなく、据え置きの記録のファイルを書く
（[据え置きの記録は、設定ファイルのあるディレクトリの .mitodoke/keep.toml 1 つに、下流と上流の ID の順で並べて置く](keep-records-in-one-toml-file-sorted-by-item-and-upstream.md)）。
結果の item を、渡された下流の文書にするか、書いたファイルにするかを決める必要がある。

## 決定

- `keep` の結果の item は、書いた据え置きの記録のファイル 1 つとする
- `changes[]` には、そのファイルの `add` か `modify` を並べ、`dryRun` は `false` にする
- item の `key` と `label` は、文書の ID を持たない item と同じく、設定ファイルのあるディレクトリからの相対パスにする

## 根拠

結果を読む側は、ほかの書くサブコマンドと同じ読み方で、どのファイルが変わったかを読める。

## 棄却した代替案

### 渡された下流の文書を item にする

書くサブコマンドの結果の形が 2 通りになる。
