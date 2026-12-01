---
id: "ADR-3feeb36c-bdc2-4a59-8ca3-5e08b43ed316"
type: adr
name: "組み込みの採点の軸では沈黙性を採点せず、採点する製品は軸を追加する"
description: "気付けるかどうかは組み込みの likelihood と impact では採点せず、採点したい製品は軸を追加し、追加しない製品は risk の本文に書く。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。沈黙性を risk のスコア軸にせず本文に書く ADR を書き直した"
justifies:
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
supersedes:
  - "ADR-7178b787-cf37-4753-9cea-12a0d65df410"
references:
  - "ADR-4d6b855b-e9de-42c3-99e5-b25c97ac7f25"
  - "ADR-75e3064c-1565-445a-b7e5-706ee5801eb4"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:13:51+09:00"
---
# 組み込みの採点の軸では沈黙性を採点せず、採点する製品は軸を追加する

- ステータス: stable
- 日付: 2026-11-29
- 関連: [沈黙性を risk のスコア軸にせず本文に書く](silence-not-a-score-axis.md), [適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md), [risk の impact を気付いた後に回復できるかで採点する](risk-impact-scored-by-recoverability.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。沈黙性を risk のスコア軸にせず本文に書く ADR を書き直した

## 背景

risk の `impact` は気付いた後に回復できるかで採点し、気付けるかどうかを含めない
（[risk の impact を気付いた後に回復できるかで採点する](risk-impact-scored-by-recoverability.md)）。
気付けるかどうか（沈黙性）は脅威の性質として重要な情報である。適用先の製品は採点の軸を追加できる
（[適用先の製品が risk の採点の軸を追加できるようにする](risk-score-axes-added-by-product.md)）。
沈黙性を採点に使うか、使うならどの軸で採点するかを決めなければならない。

## 決定

沈黙性は、組み込みの採点の軸 `likelihood` と `impact` では採点しない。沈黙性を採点する製品は、その
ための採点の軸を追加する。追加しない製品は、沈黙性を各 risk の本文に書く。

## 根拠

組み込みの軸はすべての製品に必須なので、ある軸で risk の集合を分けられるかが製品の領域に依るなら、
その軸は組み込みにすべきでない。脅威の大半が気付かれずに通る領域では、沈黙性の軸は飽和して順位を
付けない。気付ける脅威と気付けない脅威が分かれる領域では、順位を付ける。前者に必須の軸を課さず、
後者が軸を追加して採点できる形にする。

採点しない製品でも、本文に書けば情報は失われない。

## 棄却した代替案

### 沈黙性をどの製品でも採点しない

気付けるかどうかで脅威が分かれる製品が、順位の手がかりを失う。製品によっては likelihood 以外の
採点の観点がある。

### 沈黙性を組み込みの第 3 の軸にする

すべての製品の導出表が 27 行になる。沈黙する脅威が領域全体に広がる製品では、軸を加えても順位が
変わらない。

### impact に沈黙性を含める

気付けない脅威を `impact` の high にすると、脅威の大半が気付かれない製品では high が飽和し、`impact` で
並べても序列が付かない。
