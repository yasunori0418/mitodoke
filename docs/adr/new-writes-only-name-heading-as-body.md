---
id: "ADR-b43b260e-c3cb-4509-9da3-dbf6d2b39e51"
type: adr
name: "new が書く item の本文は `# <name>` の 1 行だけにする"
description: "mitodoke new は起票した item の本文を name の見出しの 1 行だけにし、sara の雛形の見出しと仮の文を書かない。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:37+09:00"
---
# new が書く item の本文は `# <name>` の 1 行だけにする

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

`mitodoke new` は起票した item のファイルを書く。frontmatter の後の本文に何を書くかは決めていなかった。sara の起票の雛形は、
英語の見出しと仮の文を本文に持つ。`fresh` は本文の変化で更新を判定し、`index` は `description` の無い item の本文の段落を
一覧の説明に使う。

## 決定

起票した item の本文は `# <name>` の 1 行だけにする。

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。

## 根拠

本文に仮の文を残さないので、書き手が消し忘れても、本文を読むサブコマンドが仮の文を本文として読まない。

## 棄却した代替案

### sara の雛形を書く

英語の見出しと仮の文が残り、消し忘れると `fresh` や `index` が仮の文を本文として読む。
