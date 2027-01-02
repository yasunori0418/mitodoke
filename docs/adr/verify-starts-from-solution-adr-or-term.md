---
id: "ADR-91d9d35f-bfba-47bf-b2ba-038c740a76df"
type: adr
name: "verify の起点に選べる型を、solution・adr・ubiquitous_term にする"
description: "item を指定しない verify は、はじめに、確認を始める型を solution・adr・ubiquitous_term の 3 つから人に選ばせる。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-42c43dd0-3393-40f5-97cb-05159ae4e3b0"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:40+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:34+09:00"
---
# verify の起点に選べる型を、solution・adr・ubiquitous_term にする

- ステータス: stable
- 日付: 2026-12-09
- 関連: [親を持たない型を solution・adr・ubiquitous_term に限る](roots-limited-to-solution-adr-term.md), [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

item を指定しない `verify` は、対話で枝を選ばせる。要件も ADR も、どの型から確認を始めるかを定めていない。
[親を持たない型を solution・adr・ubiquitous_term に限る](roots-limited-to-solution-adr-term.md)
は親を持たない型を 3 つに限るが、`verify` には触れない。設定で親を持たない独自の型を足せるかは、要件にも ADR にも
見つからない。

写した契約テストは、起動すると `solution`・`adr`・`ubiquitous_term` のどれから確認するかを選び、`adr` と
`ubiquitous_term` では型の一覧から選ぶことを期待する。

## 決定

item を指定しない `verify` は、はじめに、確認を始める型を `solution`・`adr`・`ubiquitous_term` の 3 つから人に選ばせる。

- `solution` を選んだときは、根の `solution` から枝を選ばせる
- `adr` と `ubiquitous_term` を選んだときは、その型の確認の対象の item の一覧から、すべてを順に確認するか、1 本を選ばせる。すべてを選んだときは一覧の順に表示し、1 本を選んだときはその item だけを表示する
- 一覧には、ほかの型の item と、表示しない item を出さない

一覧の並びは
[verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる](verify-root-lists-ordered-by-file-name.md)
が決める。

## 根拠

親を持たない型は 3 つに限られている。3 つを名指せば、受け入れテストが起点の候補を具体的に期待にできる。

## 棄却した代替案

### 起点を「親を持たない型」と書き、3 つは例にする

親を持たない独自の型を足せるかが決まっていないので、起点の候補が文から決まらない。
