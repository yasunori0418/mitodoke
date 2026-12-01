---
id: "ADR-2a260400-e89e-492a-b4b9-8ff2b2b2fa7e"
type: adr
name: "山括弧を含む name と見出しはコードスパンに入れる"
description: "`name` と H1 に山括弧を含む語があれば、元の `name` と H1 の側でコードスパンに入れ、契約テストで検出する。"
section: ids-and-filenames
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。フル ID は frontmatter だけに書き、item にはリンクで触れる ADR を書き直した"
justifies:
  - "QA-1dd63789-24ed-4a86-bf12-b62d8c526ba5"
supersedes:
  - "ADR-12bab183-d9d7-4210-a45b-c4e6568f297b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T06:40:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:32+09:00"
---
# 山括弧を含む name と見出しはコードスパンに入れる

- ステータス: stable
- 日付: 2026-11-30
- 関連: [フル ID は frontmatter だけに書き、item にはリンクで触れる](full-ids-in-frontmatter-only.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。フル ID は frontmatter だけに書き、item にはリンクで触れる ADR を書き直した

## 背景

item の `name` には、`<name>` のように山括弧を含む語を持つものがある。リンク文字列や H1 にそのまま
書くと、Markdown がタグに解釈し、描画で語が消える。

`name` は item へのリンク文字列や、一覧の `index.md` などの生成物にもそのまま写る。

## 決定

`name` と H1 に `<…>` を含む語があれば、元の `name` と H1 の側でコードスパンに入れる。

コードスパンに入っていない `<…>` は、契約テストが検出する。

## 根拠

元の `name` と H1 を直せば、`name` を写した生成物も一緒に直る。リンク文字列も `name` と同じ
文字列のまま書ける。

コードスパンに入っているかは文字列の形で機械的に判定できるので、レビューの目に頼らず契約テストに任せる。

## 棄却した代替案

### リンク文字列だけを `\<name\>` でエスケープする

リンク文字列の描画は直るが、`name` と H1 は直らず、`index.md` などの生成物にタグが残る。リンク文字列と
`name` の文字列も一致しなくなる。
