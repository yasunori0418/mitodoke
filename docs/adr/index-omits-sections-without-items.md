---
id: "ADR-b1769397-9767-4d28-94fe-c0b917977f13"
type: adr
name: "index.md の section の節は、item が無ければ出さない"
description: "section の節に分けた index.md は item の無い節を出さず、どの節にも item が無ければ題だけにする。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-4e92d0b5-7674-4956-854d-dd5da9cf42bb"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:35+09:00"
---
# index.md の section の節は、item が無ければ出さない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [index.md の節は 6 つの型で item の section から生成する](index-sections-in-six-types.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`section` の節に分ける型の `index.md` は、設定に書いた値ごとの節を持つ。item の無い値の節を出すかは、ADR
にも要件にも無かった。

写した契約テストは、item の無い節を出さないことを全文の一致で期待している。区分の `index.md` の 2 つの
見出しは、item が無くても出すことを期待している。

## 決定

`section` の節に分けた `index.md` は、item の無い節を出さない。どの節にも item が無い `index.md` は、題だけに
する。

## 根拠

`section` の節は設定の値の数だけあり、空の節を出すと一覧が見出しで埋まる。区分の `index.md` の 2 つの節は
型ごとの固定の 2 つなので、事情が違う
（[区分の index.md は、テスト条件とテストケースの見出しを item が無くても出す](category-index-always-shows-condition-and-case-headings.md)）。写した契約テストの期待も読み替えずに済む。

## 棄却した代替案

### item の無い節も常に出す

設定の値が多い型で空の見出しが並ぶ。写した契約テストの全文の期待も読み替えることになる。
