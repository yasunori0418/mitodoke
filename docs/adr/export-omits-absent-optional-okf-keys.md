---
id: "ADR-4a7879a0-87c3-49d0-b7b1-411cd0a59119"
type: adr
name: "export の info では、文書が持たない任意の OKF のキーを省く"
description: "export の item の info では、文書が持たない任意の OKF のキー（verified・sources・stale_after）を null や空の値で出さずに省く。"
section: json-output
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "2026-12-04 の grilling（issue #160 の項目 28）で確定"
justifies:
  - "REQ-4ac9181f-5394-4617-b05e-be2387228008"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:51:35+09:00"
---
# export の info では、文書が持たない任意の OKF のキーを省く

- ステータス: stable
- 日付: 2026-12-04
- 関連: [export は sara 0.12 の items[] の形を写して固定し、OKF のキーを加える](export-shape-fixed-from-sara-items.md), GitHub Issue #160
- 起点: 2026-12-04 の grilling（issue #160 の項目 28）で確定

## 背景

`export` は、item ごとに `info` の下へ、sara 0.12 の JSON の `items[]` から写した形に OKF のキー（`generated`・
`verified`・`sources`・`stale_after`）を加えて出す。このうち `verified`・`sources`・`stale_after` は、文書が
持たないことのある任意のキーである。文書がこれらを持たないときに、キーを省くのか、null で出すのかを決めた文書は
無かった。写し元の sara 0.12 は、値の無い `description`・`relations`・`fields` を null にせず省いている。

## 決定

`export` の item の `info` では、文書が持たない任意の OKF のキー（`verified`・`sources`・`stale_after`）を省く。
null や空の値では出さない。

## 根拠

`export` の形は sara 0.12 の形を写して固定すると決めてあり、値の無いキーを省くことはその形の一部である。OKF の
キーだけを null で出すと、1 つの item の中に 2 つの流儀が並ぶ。

## 棄却した代替案

### null で出す

文書が持たない任意のキーを null で出す案。キーの集合が item に依らず同じになるので、読む側は扱いやすい。
しかし、写し元の形と食い違い、sara が省くキーとの間で流儀が分かれるので採らない。

### 空の値（空のリストなど）で出す

文書が持たない任意のキーを、空のリストのような空の値で出す案。「記録が無い」と「空の記録がある」を区別できなく
なる。`stale_after` には空の値に当たる形が無いので採らない。
