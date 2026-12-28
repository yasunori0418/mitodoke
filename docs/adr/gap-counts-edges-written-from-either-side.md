---
id: "ADR-3ce405ab-fc58-4267-98fa-e2197943a48e"
type: adr
name: "gap は上流と下流のどちらの item に書いた辺も同じに数える"
description: "gap は、下流の item に書いた relation と、上流の item に逆の relation で書いた relation を、sara-core のグラフが持つ同じ辺として数える。"
section: inspection
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
references:
  - "ADR-2a8529b3-13a9-4e23-b996-aa777414fe2d"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T20:24:22+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-29T00:38:29+09:00"
---
# gap は上流と下流のどちらの item に書いた辺も同じに数える

- ステータス: stable
- 日付: 2026-12-23
- 関連: [有効な item だけを gap・fresh・check の 1:1 で数え、構造の契約のほかの項目は deprecated の item にも働かせる](active-items-counted-in-gap-fresh-and-one-to-one.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

sara-core は、`covers` のような上流への relation を下流の item に書く形のほかに、`is_covered_by` のような逆の relation を
上流の item に書く形も受け付ける。どちらの形でも、グラフには同じ 2 つの item をつなぐ辺ができる。`gap` は両端が有効な辺だけを
数えると決めているが、上流の item に書いた辺を数えるかは決まっていなかった。

## 決定

`gap` は、sara-core のグラフが持つ辺を使い、上流と下流のどちらの item に書いた辺も同じに扱う。書いた側は、辺を数えるかを
決める条件にしない。どの型の item のどの辺を数えるかは、[つながりの欠けの契約と到達率を契約のモジュールに置き、強さを持たない指摘を check と gap に返す](../design/connection-contracts-shared-by-check-and-gap.md) が
持つ。

逆の relation のキーを `check` が宣言の無いキーとして拒むかは、この決定に含めない。

## 根拠

sara-core が受け付けた辺は、書いた側に依らず同じ 2 つの item のつながりを表す。書いた側で扱いを変えなければ、グラフにある辺と
`gap` の報告が食い違わない。

## 棄却した代替案

### 下流の item に書いた辺だけを数える

sara-core が受け付けた辺があるのに、欠けとして報告する。
