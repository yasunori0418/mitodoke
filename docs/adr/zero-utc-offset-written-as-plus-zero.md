---
id: "ADR-f58391de-5a8f-4817-b7cd-d629a77b58c2"
type: adr
name: "UTC オフセットがゼロのときも、時刻を +00:00 の数値のオフセットで書く"
description: "new と verify は、ローカルの UTC オフセットがゼロのときも Z を使わず、+00:00 の数値のオフセットで時刻を書く。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
origin: "issue #160 の grilling（2026-12-04）で確定"
justifies:
  - "DSG-e5c2e54c-e8e3-429b-b640-9f30f74c223f"
references:
  - "ADR-ebb5a01a-8a40-4661-b253-7862b8b00afd"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T06:56:05+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:58:55+09:00"
---
# UTC オフセットがゼロのときも、時刻を +00:00 の数値のオフセットで書く

- ステータス: stable
- 日付: 2026-12-04
- 関連: [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](timestamps-accepted-written-and-compared-as-instants.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

`new` が書く `generated.at` と `verify` が書く `verified[].at` は、実行した環境のローカルの UTC オフセットを
付けた、秒までの形にすると決めてある。示した例は `+09:00` だけで、ローカルのオフセットがゼロのときに `+00:00` と
`Z` のどちらを書くかが決まっていなかった。

## 決定

ローカルの UTC オフセットがゼロのときも `+00:00` を書く。オフセットの値に依らず、常に符号と時と分の数値で
オフセットを書き、`Z` は書かない。読む側が `Z` を受け付けることは変えない。

## 根拠

オフセットがゼロのときだけ書く形を変える理由が無い。読む側は `Z` も受け付けるので、どちらを書いても機能の差は
無い。書く形を 1 通りにしておけば、`new` と `verify` が書く形を同じ規則で確かめられる。

## 棄却した代替案

### ゼロのときは Z を書く

オフセットがゼロのときだけ形が変わる。読む側は `Z` も受け付けるので機能の差は無いが、形を 2 通りにする理由も
無い。
