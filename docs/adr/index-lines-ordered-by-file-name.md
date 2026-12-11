---
id: "ADR-574e56d3-8c20-4dc6-a01e-8b0b710771a8"
type: adr
name: "index.md の節の中の行は、ファイル名のバイト順に並べる"
description: "index.md の節の中の行は、item のファイル名のバイト順に並べる。節に分けない並びと末尾の節も同じにする。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:32+09:00"
---
# index.md の節の中の行は、ファイル名のバイト順に並べる

- ステータス: stable
- 日付: 2026-12-09
- 関連: GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`index.md` の節の中の行の並び順は、要件にも製品の ADR にも無かった。写した契約テストは、ファイル名の順の
並びを期待している。

ID は UUID で、ID の順は人には意味を持たない。`index.md` は、人が読んで item を探す一覧である。

## 決定

`index.md` の節の中の行は、item のファイル名の順（バイト順）に並べる。節に分けない型の `index.md` の並びと、
有効でない item をまとめる末尾の節の並びも同じにする。

## 根拠

人が読んで探す一覧は、名前から引けるファイル名の順にする。並び順が決まっていれば、同じ入力から同じ
`index.md` が生成され、`index --check` の差分の判定が成り立つ。

## 棄却した代替案

### ID の順に並べる

`index.md` の並びが人には無作為に見える。

### 並び順を定めない

出力が実行ごとに変わりうることになり、`index --check` の差分の判定が成り立たない。
