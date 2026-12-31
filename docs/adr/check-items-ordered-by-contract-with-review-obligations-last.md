---
id: "ADR-5571f87e-d344-4cde-a136-a116da3c9adf"
type: adr
name: "check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる"
description: "check の item を、読み飛ばし、sara check の 8 つの契約、構造の契約のほかの項目、つながりの欠け、見直しの義務の順に並べ、同じ契約の中は key の順、品質特性はモデルの enum の順に並べる。"
section: json-output
status: stable
sources:
  - id: "issue-218"
    resource: "https://github.com/yasunori0418/mitodoke/issues/218"
    title: "epic: 再確認待ちと見直しの義務の報告を実装する — fresh"
justifies:
  - "REQ-ebc63f3a-1d6f-4001-9f74-ce7157371cd7"
supersedes:
  - "ADR-a6e03059-ada2-4fd2-a21f-0487c265061c"
references:
  - "ADR-017d042e-623c-4dff-a19f-8a29707bf285"
  - "ADR-c5b0d324-1077-4401-a881-482b82222147"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:36+09:00"
---
# check の item は、見直しの義務を最後に置く契約の順に並べ、同じ契約の中は key の順に並べる

- ステータス: stable
- 日付: 2026-12-30
- 関連: [gap と fresh の結果の item と、fresh が添える上流は、ID の順に並べる](gap-and-fresh-items-ordered-by-id.md), [sara の検証の種類ごとに契約名を割り当て、kind とコードを契約名から導く](contract-name-per-sara-validation-kind.md), GitHub Issue #218
- 起点: issue #218 の計画の grilling（2026-12-30）で確定。check の item は、契約の順に並べ、同じ契約の中は key の順に並べる ADR を書き直した

## 背景

`gap` と `fresh` の文書を表す item は、節ごとに文書の ID の順に並べると決めている。`check` は、契約の数が多く、ファイルを表す
item も出す。`check` は見直しの義務も検査するので、その 6 つの契約の置き場所と、`fresh` の節の順も決める必要がある。

## 決定

`check` の item は、契約の順に並べる。順は次のとおりである。

1. 読み飛ばし
2. 構造の契約の「`sara check`」の項目の 8 つの契約
3. 構造の契約のほかの項目。要件の列挙の順にする
4. つながりの欠け。`gap` の節の順にする
5. 見直しの義務。要件の列挙の順にする

`fresh` の節も、見直しの義務の要件の列挙の順に並べる。

同じ契約の中は、`key` の順に並べる。有効な risk を持たない品質特性だけは、`gap` と同じく、モデルの enum の順にする。

## 根拠

`gap` と `fresh` の節の順と揃う。読み飛ばしと「`sara check`」の違反という、先に直すものが先頭に来る。見直しの義務は、文書の
誤りではなく人の作業を促すものなので、最後に置く。

## 棄却した代替案

### 契約をまたいで、key の順に並べる

同じ契約の指摘が散らばり、text 出力の契約ごとの見出しと合わない。
