---
id: "ADR-72c9ac66-2dfa-4cde-995f-945cd6b96ea5"
type: adr
name: "mitodoke 自身の文書では、- ステータス: で始まる行を更新漏れの比較から除く"
description: "mitodoke 自身のリポジトリの文書では、generated の更新漏れの比較で、設定で除く行として - ステータス: で始まる行を除く。"
section: verification
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
references:
  - "ADR-78303c64-c0db-43c7-aa6a-ed7c4f9a3b3c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:39:18+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:48+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:57+09:00"
---
# mitodoke 自身の文書では、- ステータス: で始まる行を更新漏れの比較から除く

- ステータス: stable
- 日付: 2026-12-04
- 関連: [更新漏れの比較で固定で除く行はコードフェンスの外の H1 と空白だけの差にし、ほかに除く行は設定の行の先頭の文字列で決める](update-check-excludes-unfenced-h1-whitespace-and-configured-prefixes.md), [sara check を strict モードで回す](sara-check-strict-mode.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

generated の更新漏れの比較で、固定で除く行は H1 の行と空白だけの差の 2 つになった。ほかに除く行は、
設定に行の先頭の文字列の一覧として書き、一覧の既定は空にする。

mitodoke 自身の ADR は、本文の冒頭に `- ステータス:` で始まる行を置き、frontmatter の `status` を写して
いる。この行は、これまで固定で除いていた。mitodoke 自身のリポジトリには、まだ設定ファイルが無い。
規範から `- ステータス:` を外すと、mitodoke 自身がこの行を比較から除くことを書いた文書が無くなる。

## 決定

mitodoke 自身のリポジトリの文書では、generated の更新漏れの比較で、`- ステータス:` で始まる行を除く。
これは、設定で除く行の一覧に `- ステータス:` を書くことで行う。

mitodoke 自身のリポジトリだけの決定で、適用先の製品の既定には入れない。

## 根拠

`- ステータス:` の行は frontmatter の `status` を写した行で、写しただけの変更では `generated` を
更新しない。mitodoke 自身の文書の書式に合わせた規則なので、製品の規則でなく、mitodoke 自身の
リポジトリの設定の値として決める。mitodoke 自身のリポジトリだけの決定を ADR にした先例に、
[sara check を strict モードで回す](sara-check-strict-mode.md) がある。

## 棄却した代替案

### 設定ファイルを置く後の作業に送る

それまでの間、規範と、写したスクリプトの動作（この行を固定で除く）の食い違いを説明する文書が無い。
