---
id: "ADR-13da89a5-66ea-4640-a612-87a86eae78b7"
type: adr
name: "new は generated の by と at の値を二重引用符で囲んで書く"
description: "new は generated の by と at の値を二重引用符で囲んで書き、frontmatter の中の位置は定めない。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:38:23+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:10+09:00"
---
# new は generated の by と at の値を二重引用符で囲んで書く

- ステータス: stable
- 日付: 2026-12-09
- 関連: [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../requirements/generated-by-source.md), GitHub Issue #183
- 起点: issue #183 の仕分けの第 4 ラウンド（2026-12-09）で、写した契約テストの期待にだけある new の挙動を要件に起こすと決め、確定

## 背景

写した契約テストは、起票した item の frontmatter の末尾の 3 行が、`generated:`・`by: "..."`・`at: "..."` で
あることを期待する。要件は `generated` の値の出どころと時刻の形を定め、
[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md) は拒む値（空の値と、`"`・`\`・改行を含む値）を定めるが、
値を引用するかと、`generated` を置く位置を定めていなかった。

## 決定

`new` は `generated.by` と `generated.at` の値を二重引用符で囲んで書く。frontmatter の中で `generated` を置く
位置は定めない。

要件 [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../requirements/generated-by-source.md) に書く。

## 根拠

拒む値の集合は、二重引用符の中で YAML として壊れる文字とちょうど同じである。引用の形を決めないと、拒む値の
根拠が要件の中で閉じない。位置は YAML の読み手には意味を持たず、更新漏れの検査も frontmatter を本文に数えない。

## 棄却した代替案

### 位置と引用の両方を要件に書く

位置に依る読み手が要件にも設計にも無く、実装を縛るだけになる。

### どちらも引き継がない

拒む値の規則の前提（二重引用符で書くこと）が、risk の文の中にしか残らない。
