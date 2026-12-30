---
id: "ADR-a6e03059-ada2-4fd2-a21f-0487c265061c"
type: adr
name: "check の item は、契約の順に並べ、同じ契約の中は key の順に並べる"
description: "check の item を、読み飛ばし、sara check の 8 つの契約、構造の契約のほかの項目、つながりの欠けの順に並べ、同じ契約の中は key の順、品質特性はモデルの enum の順に並べる。"
section: json-output
status: deprecated
sources:
  - id: "issue-336"
    resource: "https://github.com/yasunori0418/mitodoke/issues/336"
    title: "epic: check と検査の強さを実装する（#217 から分離した epic）"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
references:
  - "ADR-017d042e-623c-4dff-a19f-8a29707bf285"
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T20:50:54+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-28T17:45:57+09:00"
---
# check の item は、契約の順に並べ、同じ契約の中は key の順に並べる

> **廃止（2026-12-30）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - item を契約の順に並べ、読み飛ばし・sara check の 8 つの契約・構造の契約のほかの項目・つながりの欠けの順にする → 見直しの義務を最後に加える決定に変えて [check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる](check-items-ordered-by-contract-with-review-obligations-last.md)
> - 同じ契約の中は key の順に、品質特性はモデルの enum の順に並べる → [check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる](check-items-ordered-by-contract-with-review-obligations-last.md)

- ステータス: deprecated
- 日付: 2026-12-25
- 関連: [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](gap-and-fresh-items-ordered-by-id.md), [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), GitHub Issue #336
- 起点: issue #336 の計画の grilling（2026-12-25）で確定

## 背景

`gap` と `fresh` の文書を表す item は、節ごとに文書の ID の順に並べると決めている。`check` の item の並びは決まって
いなかった。`check` は、契約の数が多く、ファイルを表す item も出す。

## 決定

`check` の item は、契約の順に並べる。順は次のとおりである。

1. 読み飛ばし
2. 構造の契約の「`sara check`」の項目の 8 つの契約
3. 構造の契約のほかの項目。要件の列挙の順にする
4. つながりの欠け。`gap` の節の順にする

同じ契約の中は、`key` の順に並べる。有効な risk を持たない品質特性だけは、`gap` と同じく、モデルの enum の順にする。

## 根拠

`gap` の節の順と揃う。読み飛ばしと「`sara check`」の違反という、先に直すものが先頭に来る。

## 棄却した代替案

### 契約をまたいで、key の順に並べる

同じ契約の指摘が散らばり、text 出力の契約ごとの見出しと合わない。
