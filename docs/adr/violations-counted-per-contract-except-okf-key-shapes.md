---
id: "ADR-8871c6bb-9e17-4228-9cb4-564d1277c592"
type: adr
name: "1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる"
description: "1 つの誤りが 2 つの契約に当たるときは、それぞれの契約が独立に数える。例外として、OKF のキーの誤りは 1 つの形を 1 つの契約にだけ割り当て、solution の空の stale_after は sara check の項目だけに数える。"
section: inspection
status: stable
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-da3bf704-20f3-4c26-bd7a-c25adb45b733"
  - "REQ-3fbd69bb-e638-40c2-b586-521e702b31d3"
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
references:
  - "ADR-91cef39a-0cad-42a3-81f6-3c89ed0d0f9d"
  - "ADR-eb7c126c-1507-4764-a86e-b05123eb10e6"
  - "ADR-11086e6c-0133-4db2-b757-09b14518dc67"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:27:41+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:47:11+09:00"
---
# 1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる

- ステータス: stable
- 日付: 2026-12-25
- 関連: [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md), [frontmatter の形の契約は、generated と verified の形と、型が宣言したフィールドと relation の値の型を確かめる](frontmatter-form-covers-provenance-shape-and-declared-value-types.md), [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](null-values-absent-only-for-declared-frontmatter-keys.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

構造の契約の項目には、同じ誤りに当たるものがある。たとえば `requirement` に書いた `covers` は、宣言の無いキーでもあり、
sara の検査が見つける不正な relation でもある。

OKF のキーは、「frontmatter の形」「OKF のキーの形と値」「OKF に重ねる制約」の 3 つの項目が見る。`generated.by` の欠けを
1 件だけ数えることは [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](missing-generated-by-counted-as-okf-constraint.md) が決めているが、ほかの誤りをどの項目に
数えるかは決まっていなかった。

## 決定

1 つの誤りが 2 つの契約に当たるときは、それぞれの契約が独立に数える。例外は次の 2 つである。

- OKF のキーの誤りは、1 つの形を、上の 3 つの項目のうち 1 つにだけ割り当てる。割り当ての表は要件
  [OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](../requirements/okf-key-inspection.md) が持つ。`verified` の要素の `by` と `at` の欠けは「OKF に重ねる制約」に、未来の
  `generated.at` と `verified` の `at` は「OKF のキーの形と値」に数える
- `solution` の空の文字列の `stale_after` は、構造の契約の「`sara check`」の項目だけに数える

## 根拠

契約ごとに独立に数えれば、契約の結果がほかの契約の結果と強さの設定に依らない。

OKF のキーを見る 3 つの項目は、同じキーの同じ欠けを別の言い方で表す。割り当てを 1 つに決めれば、1 つの欠けを 1 件で
報告できる。`verified` の要素の欠けは、`generated` の `by` と `at` の欠けと同じ項目に置く。

## 棄却した代替案

### 契約に優先の順を決め、1 件だけ出す

報告に下げた契約が、失敗の契約の指摘を隠しうる。

### 例外を置かず、当たる契約のすべてに数える

同じ欠けを 2 度数える。

### verified の要素の by と at の欠けを、OKF のキーの形と値に数える

`generated` の欠けと契約が割れる。
