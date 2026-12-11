---
id: "ADR-8e8f2afc-ead4-4388-8ad8-f1741e31f166"
type: adr
name: "説明に使う本文の段落の取り出し方と、改行のつなぎ方を定める"
description: "description を持たない item の説明に使う本文の段落の取り出し方と、段落の行のつなぎ方を定める。"
section: doc-layout
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-22777b11-c3be-4c74-b4f6-49885253b6e1"
references:
  - "ADR-affbedf9-d769-4554-ae5f-86cbf732bb39"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:16:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:25+09:00"
---
# 説明に使う本文の段落の取り出し方と、改行のつなぎ方を定める

- ステータス: stable
- 日付: 2026-12-09
- 関連: [OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる](okf-index-generated-and-mismatch-warned-in-ci.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

[OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる](okf-index-generated-and-mismatch-warned-in-ci.md) は、`description` を持たない item の説明を、本文の最初の段落で代用すると決めている。どこを
段落として取り出すかと、段落の改行をどうつなぐかは、ADR にも要件にも無かった。

写した契約テストは、取り出した段落とつないだ結果を、1 行の全文の一致で期待している。

## 決定

- 代用する段落は、H1 の見出しの後にある最初の散文の塊とする。見出し・箇条書き・表・引用の行、HTML の行、
  字下げした行、コードフェンスの中身は段落に数えない。段落の途中に見出し・箇条書き・表・引用の行が来たら、
  段落はその前で終わる
- 段落の行は前後の空白を除いてつなぐ。改行の両側が ASCII の文字のときだけ空白 1 つを入れ、それ以外は空白を
  入れない

## 根拠

`index --check` は、生成した結果とコミットされた `index.md` をバイトで比べる。取り出し方とつなぎ方が
決まっていないと、実装の版によって `index.md` が変わり、差分になる。写した契約テストの期待も読み替えずに
済む。

## 棄却した代替案

### 本文の最初の段落で代用することだけを定める

実装を替えたときに説明の文が変わっても、受け入れテストでも要件でも見つからない。
