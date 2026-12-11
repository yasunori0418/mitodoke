---
id: "ADR-fc106c52-cdc8-4af5-baa4-6f519c4478b7"
type: adr
name: "同じ型を指す確認の問いが複数あるときは、quality の ID の順につないで出す"
description: "同じ型を指す quality が複数あるとき、verify はその確認の問いを quality の ID の順に続けて表示する。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-9f885cda-dec7-4535-8f69-d967c7e8a72b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:26:04+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:14+09:00"
---
# 同じ型を指す確認の問いが複数あるときは、quality の ID の順につないで出す

- ステータス: stable
- 日付: 2026-12-09
- 関連: [verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる](verify-root-lists-ordered-by-file-name.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件 [verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../requirements/verify-shows-review-questions.md)
は、その型を指す `quality` の問いを、適用先の製品が足した問いも含めて表示すると定めるが、複数あるときの並びは
定めない。

写した契約テストは、同じ型を指す `quality` の問いを ID の順につないで出すことを期待する。fixture は ID の順と
ファイル名の順が逆になる 2 本を置き、期待は ID の順を見分ける。
[verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる](verify-root-lists-ordered-by-file-name.md)
は、根拠に、人が読んで探すものはファイル名の順にし、機械が読む結果は key である ID の順にすると挙げている。

## 決定

同じ型を指す `quality` の item が複数あるときは、その確認の問いを `quality` の ID の順に続けて表示する。

## 根拠

- 写した契約テストの期待のとおりで、期待の読み替えが要らない
- 問いは探すためではなく、順に読むための表示である。ファイル名の順にする理由（人が探す）が当たらない

## 棄却した代替案

### ファイル名の順に並べる

写した契約テストの期待を読み替えることになる。
