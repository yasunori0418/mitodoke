---
id: "ADR-9f9dacef-086c-446c-a9d1-d47b7a64a7e9"
type: adr
name: "テストの置き場所の index.md は、区分を区分の一覧に書いた順に並べる"
description: "テストの置き場所の index.md は、区分ごとの index.md へのリンクを、設定の区分の一覧に書いた順に並べる。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-5cc4a493-1c96-4703-a2b1-19e43bf95a30"
  - "ADR-f8692e4c-55d4-4ef4-a5c6-dc7c80a2c25c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:23+09:00"
---
# テストの置き場所の index.md は、区分を区分の一覧に書いた順に並べる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [risk の節はテストの区分と同じ語彙にする](risk-sections-follow-test-categories.md), [テストの区分を製品の概念にし、中身は設定で決める](test-categories-configured-per-product.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

テストの置き場所の `index.md` は、区分ごとの `index.md` へのリンクを並べ、item を並べない。区分の一覧は
設定ファイルの 1 つの一覧が持つ（[テストの区分を製品の概念にし、中身は設定で決める](test-categories-configured-per-product.md)）が、リンクの並び順は決めていなかった。

写した契約テストは、リンクが区分の一覧の順に並ぶことを期待している。risk の `index.md` の節を区分の一覧の
順に並べることは、[risk の節はテストの区分と同じ語彙にする](risk-sections-follow-test-categories.md) が決めている。

## 決定

テストの置き場所の `index.md` は、区分ごとの `index.md` へのリンクを、区分の一覧に書いた順に 1 行ずつ並べる。

## 根拠

区分の一覧は利用者が順を付けて書く設定で、同じ一覧から導く risk の `index.md` の節とも順が揃う。設定に
書いた順を使えば、利用者が一覧に付けた順がそのまま `index.md` に出る。

## 棄却した代替案

### 区分の名前のバイト順に並べる

risk の `index.md` の節の順と食い違い、利用者が一覧に付けた順が `index.md` に出なくなる。
