---
id: "ADR-8fbbc634-aa44-4ab3-a56c-176c9e30f4b4"
type: adr
name: "製品の index は最上位の目次の index.md を生成しない"
description: "index は型ごとの置き場所・区分・テストの置き場所の index.md だけを生成し、型ごとの index への最上位の目次の index.md を生成しない。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-958fd2ec-836d-41ae-b67f-4d316ddabf4b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:28+09:00"
---
# 製品の index は最上位の目次の index.md を生成しない

- ステータス: stable
- 日付: 2026-12-09
- 関連: [item の一覧は生成した index.md だけが持つ](item-lists-held-by-generated-index.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

`index` が生成する `index.md` には、型ごとの置き場所の `index.md`、区分ごとの `index.md`、テストの置き場所の
`index.md` がある。開発用のスクリプトは、これらに加えて、型ごとの `index.md` への目次になる最上位の
`index.md` も書く。その題と型ごとの説明の文は、スクリプトを持つリポジトリに固有の文言である。

写した契約テストは、最上位の `index.md` の中身を確かめていない。製品の要件にも、最上位の `index.md` の文は
無い。

## 決定

製品の `index` は、最上位の目次の `index.md` を生成しない。生成する `index.md` は、型ごとの置き場所の
`index.md`、区分ごとの `index.md`、テストの置き場所の `index.md` に限る。

## 根拠

写した契約テストが期待しておらず、題と説明の文は 1 つのリポジトリに固有なので、製品の仕様に写す元の挙動が
無い。生成する集合を閉じておけば、`index --check` が残った `index.md` を見るときに、最上位の `index.md` を
生成の対象と読むかどうかも決まる。

最上位の目次が要る製品は、型ごとの `index.md` へのリンクだけを持つ文書として手で書ける。
[item の一覧は生成した index.md だけが持つ](item-lists-held-by-generated-index.md) の決定は item の一覧についてのもので、型ごとの `index.md` へのリンクだけなら食い違わない。

## 棄却した代替案

### 生成する。題と説明の文は設定に持たせる

設定の項目を新しく起こすことになり、写した契約テストにも一次の文書にも無い挙動を加える。

### 要件では定めない

生成するかが決まらず、`index --check` が最上位の `index.md` を余分なファイルと読むかも決まらない。
