---
id: "ADR-59853625-6967-403f-b82f-bc2d67ab80bd"
type: adr
name: "gap は item が 0 件のグラフでも、対象外に宣言していない品質特性を報告する"
description: "gap は item が 0 件のグラフに特別な分岐を置かず、risk を持たず対象外にも宣言していない品質特性を該当として報告して exit code 1 で終える。"
section: inspection
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "REQ-05cc6e6a-6440-429f-8447-16bd7b192d9c"
references:
  - "ADR-f81a18ff-267f-47fb-9041-c34fcbd36469"
  - "ADR-4fcaca23-95a6-483f-a62b-e59dca0857d0"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:39:54+09:00"
---
# gap は item が 0 件のグラフでも、対象外に宣言していない品質特性を報告する

- ステータス: stable
- 日付: 2026-12-23
- 関連: [対象外の品質特性は、設定ファイルに特性と理由の組の一覧で宣言する](quality-characteristic-exclusions-declared-in-config.md), [モデルを読めなければ exit 2 で終え、組み込みの型へ戻らない](unreadable-model-exits-without-builtin-fallback.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

要件は、item が 0 件であることだけを理由に exit code を 0 以外にしないと定めている。一方、有効な `risk` を 1 本も持たない
品質特性は、対象外に宣言していなければつながりの欠けである。item が 0 件のグラフには `risk` も無いので、`gap` が品質特性を
報告するかを決める必要がある。

## 決定

`gap` は、item が 0 件のグラフに特別な分岐を置かない。有効な `risk` を持たず、対象外にも宣言していない品質特性を該当として
報告し、exit code 1 で終える。9 つの品質特性をすべて対象外に宣言していれば、該当が無いので exit code 0 で終える。

## 根拠

exit code が 1 になる理由は、`risk` を持たない品質特性が宣言なしに残っていることで、item が 0 件であることではない。`risk` が
0 本でほかの型の item が 1 本あるグラフと、同じ規則で同じ結果になる。

## 棄却した代替案

### 品質特性の節を働かせず、exit code 0 で終える

`risk` が 0 本でほかの型の item が 1 本あるグラフでは品質特性を報告するので、item が 0 件のグラフとの境に説明が付かない。
