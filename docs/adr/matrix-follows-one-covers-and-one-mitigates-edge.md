---
id: "ADR-1b30faee-25ef-40ce-ba37-752f16e957ae"
type: adr
name: "matrix は test_case から covers を、その先から mitigates を 1 つずつたどり、どちらの側に書いた辺も同じに数える"
description: "matrix の対応表の test_condition は test_case から covers を 1 つ、risk はその test_condition から mitigates を 1 つたどった先とし、上流と下流のどちらの文書に書いた辺も同じに数える。"
section: inspection
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-815ed66d-90b4-46ea-8c8c-d381052d9a03"
references:
  - "ADR-3ce405ab-fc58-4267-98fa-e2197943a48e"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:15:50+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:54+09:00"
---
# matrix は test_case から covers を、その先から mitigates を 1 つずつたどり、どちらの側に書いた辺も同じに数える

- ステータス: stable
- 日付: 2026-12-29
- 関連: [gap は上流と下流のどちらの item に書いた辺も同じに数える](gap-counts-edges-written-from-either-side.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

`matrix` は、テスト資産を指す test_case から、test_condition と risk をたどって並べる。どの relation をいくつたどるかと、逆の relation で
上流の文書に書いた辺を数えるかは決まっていなかった。

## 決定

- test_condition は、test_case から `covers` の辺を 1 つたどった先とする
- risk は、その test_condition から `mitigates` の辺を 1 つたどった先とする
- 辺は、上流と下流のどちらの文書に書いてあっても、同じに数える

## 根拠

test_case・test_condition・risk は `covers` と `mitigates` の辺で直に結ばれるので、1 つずつたどれば対応がすべて出る。

書いた側を問わないのは `gap` と同じ数え方である。数え方が違うと、`gap` がつながっているとみなす文書が、対応表には出ないことになる。

## 棄却した代替案

記録に、比べた代替案は無い。
