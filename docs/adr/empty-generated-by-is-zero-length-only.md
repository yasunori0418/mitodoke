---
id: "ADR-c4cf467c-a712-4fd4-95d8-d1ea2b405081"
type: adr
name: "generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける"
description: "generated.by の拒む値のうち空の値は長さ 0 の文字列だけを指し、空白だけの値は空の値に数えずに受け付ける。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-a69187a5-ad91-4cee-bf29-efa34e79f812"
references:
  - "ADR-85654ec4-ea92-4a1b-a8eb-0cfeacc5a179"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:35:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:48:13+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:23+09:00"
---
# generated.by の空の値は長さ 0 の文字列だけとし、空白だけの値は受け付ける

- ステータス: stable
- 日付: 2026-12-04
- 関連: [generated.by は自由な文字列とし、空の値と二重引用符・バックスラッシュ・LF・CR を含む値だけを拒む](generated-by-free-form-except-empty-quote-backslash-line-break.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

`generated.by` は書式を限らない自由な文字列で、拒むのは空の値と、二重引用符・バックスラッシュ・改行を
含む値だけである。この判定は、起票の入力と、`check` が既存の item を検査するときの両方に当てる。

空白だけの値が「空の値」に入るかは決まっていなかった。

## 決定

`generated.by` の空の値は、長さ 0 の文字列だけを指す。空白だけの値は空の値に数えず、受け付ける。

起票の入力と、`check` が既存の item を検査するときの両方で、同じ定義を使う。

## 根拠

長さ 0 かどうかは、文字の種類に依らずに 1 通りに判定できる。空白だけの値を空に数えると、どの文字を空白に
数えるかという規則が新しく要る。

## 棄却した代替案

### 空白だけの値も空とみなして拒む

写した起票のスクリプトの動作（空白だけの値を受け付ける）と食い違う。どの文字を空白に数えるか（全角の
空白など）という規則が新しく要る。
