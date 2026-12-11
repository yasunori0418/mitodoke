---
id: "ADR-75d3a9fe-9457-4b16-aadc-49736a71d77b"
type: adr
name: "index.md の行はリンク文字列の角括弧をエスケープし、説明が無ければ説明の部分を省く"
description: "index.md の行のリンク文字列の角括弧はバックスラッシュでエスケープし、description も本文の段落も持たない item の行は説明の部分を省いてリンクだけにする。"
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
  at: "2026-12-09T18:16:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:13:30+09:00"
---
# index.md の行はリンク文字列の角括弧をエスケープし、説明が無ければ説明の部分を省く

- ステータス: stable
- 日付: 2026-12-09
- 関連: [OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる](okf-index-generated-and-mismatch-warned-in-ci.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

[OKF の index.md を sara check の出力から生成してコミットし、生成結果との食い違いは CI の warning で知らせる](okf-index-generated-and-mismatch-warned-in-ci.md) は、`index.md` の 1 行に item の `name`・`description`・`status` とファイルへのリンクを載せ、
`description` を持たない item は本文の最初の段落で代用すると決めている。リンク文字列の `name` が角括弧を
含むときと、`description` も本文の段落も無いときの行の形は、決めていなかった。

`index --check` は、生成した結果とコミットされた `index.md` をバイトで比べる。写した契約テストは、角括弧を
エスケープした行と、説明の部分を省いた行を全文の一致で期待している。

## 決定

- リンク文字列の角括弧（`[` と `]`）は、バックスラッシュでエスケープする
- `description` も本文の段落も持たない item の行は、` - ` と説明を省き、リンクだけにする。`adr` の行は
  行末の `status` を残す

## 根拠

角括弧をエスケープしないと、`name` の角括弧がリンクの記法と重なり、リンクが壊れる。説明が無いときに区切りの
` - ` だけを残しても、読み手には意味を持たない。行の形が決まっていれば、`--check` の比較が実装に依らず
成り立つ。

## 棄却した代替案

### 角括弧をエスケープしない

`name` に角括弧を持つ item の行で、リンクが壊れる。

### 説明が無いときも ` - ` を残す

区切りの後ろに何も無い行になり、読み手には意味を持たない。
