---
id: "ADR-7d91a497-b4bf-4792-8f26-811cce97d30c"
type: adr
name: "自動検証の形骸化は守っていた対象の impact を引き継ぎ、引き継ぎ元をリンクで名指しする"
description: "自動検証が何も確かめなくなる risk の impact は、その検証が守っていた退行の impact を引き継ぎ、引き継ぎ元をリンクで名指しする。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。自動検証の形骸化は守備対象の impact を継承し、継承元をリンクで名指しする ADR を書き直した"
justifies:
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
supersedes:
  - "ADR-432a0189-5838-4b6f-93da-fd0f6067ddda"
references:
  - "ADR-75e3064c-1565-445a-b7e5-706ee5801eb4"
  - "ADR-3feeb36c-bdc2-4a59-8ca3-5e08b43ed316"
  - "ADR-1a02013e-c57b-4079-9c72-8e9fe99e499a"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:12+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:08:37+09:00"
---
# 自動検証の形骸化は守っていた対象の impact を引き継ぎ、引き継ぎ元をリンクで名指しする

- ステータス: stable
- 日付: 2026-11-29
- 関連: [自動検証の形骸化は守備対象の impact を継承し、継承元をリンクで名指しする](gate-risk-inherits-impact-by-link.md), [risk の impact を気付いた後に回復できるかで採点する](risk-impact-scored-by-recoverability.md), [組み込みの採点の軸では沈黙性を採点せず、採点する製品は軸を追加する](silence-not-scored-on-builtin-axes.md), [複数の失敗方向を持つ risk は最も重い方向で採点する](risk-heaviest-direction.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。自動検証の形骸化は守備対象の impact を継承し、継承元をリンクで名指しする ADR を書き直した

## 背景

自動検証が気付かれないまま形骸化する risk（テストは成功するのに何も確かめていない類）は、その自動検証
自身が開発の中で完結する。
[risk の impact を気付いた後に回復できるかで採点する](risk-impact-scored-by-recoverability.md) と
[組み込みの採点の軸では沈黙性を採点せず、採点する製品は軸を追加する](silence-not-scored-on-builtin-axes.md)
の 2 つの決定の下では、この類型はそのまま読めば `low` になる。

## 決定

自動検証が何も確かめなくなる risk の `impact` は、その自動検証が捕まえるはずの退行の `impact` を
引き継ぐ。自動検証が開発の中で完結することを理由に `low` へ下げない。1 つの自動検証が複数の退行を
守るときは、[複数の失敗方向を持つ risk は最も重い方向で採点する](risk-heaviest-direction.md) に従い、
最も重い守っていた対象を引き継ぐ。

引き継ぎ元は item の本文で、その退行を持つ risk への Markdown リンクで名指しする。

## 根拠

テストの検出力が失われた影響は、守っていた脅威が無防備になる形でしか現れない。重さは自動検証では
なく、守っていた対象で決まる。

引き継いだ値は引き継ぎ元の値に従う。引き継ぎ元を名指ししておかないと、引き継ぎ元を採点し直したときに
追従すべき item を辿れない。リンクなら、読み手は引き継ぎ元を名前で読め、その item へそのまま移動できる。

## 棄却した代替案

### 自動検証の形骸化を一律に low とする

開発の中で完結するという見かけで採点すると、守っていた対象が実データの破壊でも `low` になり、
テストの劣化が見過ごされる。

### 沈黙するので一律に high とする

組み込みの `impact` では沈黙性を採点しない決定と矛盾する。守っていた対象が軽い自動検証まで `high` に
並び、序列が付かなくなる。
