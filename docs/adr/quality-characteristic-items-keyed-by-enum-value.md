---
id: "ADR-0bc3232e-0011-4063-8502-8f144fbf6576"
type: adr
name: "有効な risk を持たない品質特性を表す item は、key と label を品質特性の値にする"
description: "有効な risk を持たない品質特性を表す item は、key と label の両方を、モデルの enum にある品質特性の値にする。"
section: json-output
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:37:53+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:01+09:00"
---
# 有効な risk を持たない品質特性を表す item は、key と label を品質特性の値にする

- ステータス: stable
- 日付: 2026-12-09
- 関連: [check・gap・fresh の item を契約 × 文書の単位にする](result-items-per-contract-and-document.md), [changes・dryRun・label はファイルを書くかで分け、ID の無い item はパスで表す](envelope-changes-dry-run-label-and-path-keys.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定

## 背景

有効な risk を持たない品質特性は `gap` のつながりの欠けで、該当すれば `gap` は exit code 1 で終わる。exit
code 1 になる該当は、`status` が `failed` の item で表す。

要件は、item の `key` を文書の ID にし、文書の ID を持たない item の `key` と `label` を設定ファイルのある
ディレクトリからの相対パスにすると定めている。品質特性は文書でもファイルでもないので、どちらにも当たらない。
写した契約テストは、この節を品質特性の値の配列で確かめている。

## 決定

有効な risk を持たない品質特性を表す item は、`key` と `label` の両方を、品質特性の値（`functional_suitability`
など、モデルの enum の値）にする。

## 根拠

`key` と `label` が写した契約テストの配列の要素と同じ値になるので、受け入れテストの読み替えが単純になる。

## 棄却した代替案

### label を品質特性の日本語名にする

`key` を品質特性の値にし、`label` を JIS X 25010 の日本語名にする案。`label` は表示の名前で、text 出力の見出しと
診断を英語にする要件と並べたとき、言語が混ざる。日本語名を持つのは ADR の中だけで、要件に名前の表が無い。

### item にせず result.info の配列に置く

exit code 1 になる該当が item に現れず、受け入れテストの「exit code 1 になる該当は、`status` が `failed` の
item として確かめる」と合わない。
