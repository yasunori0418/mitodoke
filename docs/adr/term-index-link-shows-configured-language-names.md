---
id: "ADR-66d47608-df88-44ff-9b51-511fb8680445"
type: adr
name: "用語のリンク文字列には、設定で選んだ言語ごとの名前を設定の順に添える"
description: "用語の行のリンク文字列には、設定で選んだ言語ごとの名前を、設定に書いた言語の順に全角の括弧の中へ「、」で区切って添える。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-376f1a7d-ecfd-4d44-b4ca-e2f23aa4e1ec"
  - "ADR-3d1a66d2-7abd-4afb-a2d6-25510b52fd2d"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:21+09:00"
---
# 用語のリンク文字列には、設定で選んだ言語ごとの名前を設定の順に添える

- ステータス: stable
- 日付: 2026-12-09
- 関連: [用語の index.md はリンク文字列に name_ja を添える](term-index-shows-name-ja.md), [用語の別言語の名前は、設定で選んだ言語ごとのフィールドに持つ](term-name-fields-generated-per-configured-language.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

[用語の index.md はリンク文字列に name_ja を添える](term-index-shows-name-ja.md) は、用語の `index.md` のリンク文字列に日本語の名前を添えると決めているが、開発用のスクリプトの
決定として、日本語の名前のフィールドに固定して書かれている。製品は、用語の別言語の名前を、設定で選んだ
言語ごとのフィールドに持つ（[用語の別言語の名前は、設定で選んだ言語ごとのフィールドに持つ](term-name-fields-generated-per-configured-language.md)）。日本語を選ばない設定と、2 つ以上の言語を選んだ設定で、
リンク文字列をどうするかは決めていなかった。

## 決定

ubiquitous_term の行のリンク文字列には、設定で選んだ言語ごとの名前を、設定に書いた言語の順に、全角の括弧の
中へ「、」で区切って添える。

- 値を持たない言語は飛ばす。別言語の名前を 1 つも持たない語は、`name` だけにする
- ほかの型のリンク文字列は変えない

## 根拠

言語を 1 つ選んだ設定では、写した契約テストの期待と同じ形になる。2 つ以上の言語でも、設定で選んだ言語の
名前がすべて `index.md` から読め、どの綴りからでも語を見つけられる。

## 棄却した代替案

### 設定に書いた最初の言語の名前だけを添える

2 つ目以降の言語の名前が `index.md` から読めず、設定で選んだのに出ない言語が生じる。

### 別言語の名前を添えない

写した契約テストの期待を引き継がないことになり、用語を別言語の名前で探す手段が `index.md` から消える。
