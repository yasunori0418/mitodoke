---
id: "ADR-a51bdd4e-ae34-4de0-bbc3-f1dfa956da17"
type: adr
name: "matrix がたどる辺は、sara-core の対応表の生成を包まず、グラフの辺を relation ごとに引いて得る"
description: "matrix がたどる covers と mitigates の辺は、sara-core の TraceabilityMatrix を包まずに DocGraph::links で relation ごとに引き、有効な item への絞り込みは読み込んだ文書の status で行う。"
section: inspection
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "DSG-fb00686c-ba52-48e9-8d33-15a7e0dfa857"
references:
  - "ADR-1b30faee-25ef-40ce-ba37-752f16e957ae"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:36:37+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:53+09:00"
---
# matrix がたどる辺は、sara-core の対応表の生成を包まず、グラフの辺を relation ごとに引いて得る

- ステータス: stable
- 日付: 2026-12-29
- 関連: [matrix は test_case から covers を、その先から mitigates を 1 つずつたどり、どちらの側に書いた辺も同じに数える](matrix-follows-one-covers-and-one-mitigates-edge.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

`matrix` は、test_case から `covers` を、その先の test_condition から `mitigates` を 1 つずつたどる。sara-core には、すべての item の relation を
並べた表を作る `TraceabilityMatrix` がある。sara-core を呼ぶモジュールには、relation 1 つの辺を、どちらの側に書いたものも同じ向きに揃えて
返す `DocGraph::links` がすでにある。`matrix` が辺をどちらから得るかは決まっていなかった。

## 決定

- `covers` と `mitigates` の辺は、`DocGraph::links` で relation ごとに引く。sara-core の `TraceabilityMatrix` は包まない
- 有効な item への絞り込みは、読み込んだ文書の `status` で行う
- sara-core を呼ぶモジュールに、`matrix` のための関数を加えない

## 根拠

要る辺は 2 つの relation だけで、`DocGraph::links` はその 2 つだけを返せる。`gap` も同じ関数で辺を引くので、逆の relation で書いた辺の
数え方が揃う。

## 棄却した代替案

### sara-core の `TraceabilityMatrix` を包む

要る辺が 2 つの relation だけなのに、すべての relation の行を作らせることになる。表示用の型の名前を型の名前に戻す対応と、有効な item に
絞る突き合わせも加えることになる。
