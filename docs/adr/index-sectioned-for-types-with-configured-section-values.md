---
id: "ADR-e5a7ce60-d40f-4034-ad37-5292830aa2fa"
type: adr
name: "index.md を section の節に分けるのは、設定が section の値と見出しを持つ型にする"
description: "index.md を section の節に分けるのは、設定が section の値と見出しを持つ型にし、risk は区分の一覧から節を作る。"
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
  - "ADR-a8ba58e1-b92b-481a-b566-49d9b303dcd9"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:37+09:00"
---
# index.md を section の節に分けるのは、設定が section の値と見出しを持つ型にする

- ステータス: stable
- 日付: 2026-12-09
- 関連: [index.md の節は 6 つの型で item の section から生成する](index-sections-in-six-types.md), [model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

[model.yaml を設定ファイルから生成してコミットし、差分が無いことを確かめる](model-generated-from-config.md) は、設定ファイルに型ごとの `section` の値と見出しを書くと決めている。どの型の `index.md` を
`section` の節に分けるかは、製品の要件にも製品の ADR にも無かった。[index.md の節は 6 つの型で item の section から生成する](index-sections-in-six-types.md) は節に分ける型を固定の
型の列挙で決めているが、開発用のスクリプトの決定として書かれている。

写した契約テストは、requirement・ubiquitous_term・adr の `index.md` を節に分け、quality の `index.md` は
分けないことを期待している。

## 決定

`index.md` を `section` の節に分けるのは、設定が `section` の値と見出しを持つ型にする。

- 節の見出しは、その型の値に設定した見出しにし、節は設定に書いた値の順に並べる。同じ値でも、型が違えば
  それぞれの型に設定した見出しを使う
- 設定が `section` の値を持たない型の `index.md` は、節に分けない
- risk は、設定の `section` の項目ではなく、区分の一覧から節を作る

## 根拠

`section` の値と見出しを設定に持たせているので、節に分けるかも同じ設定から決まる。独自の型も、設定に値と
見出しを書けば節に分けられる。写した契約テストの期待は、設定がその型に値と見出しを持つかどうかで同じ結果に
なる。

## 棄却した代替案

### 固定の型（requirement・design・ubiquitous_term・adr・risk）を節に分ける

設定に `section` の値を書いた独自の型や、列挙の外の型が節に分かれず、設定と `index.md` の形が食い違う。

### `section` を持つ item が 1 件でもある型を節に分ける

値はあるが見出しの無い型の扱いが決まらず、見出しを持たない値で止まる条件と食い違う。
