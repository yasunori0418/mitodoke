---
id: "ADR-75e3064c-1565-445a-b7e5-706ee5801eb4"
type: adr
name: "risk の impact を気付いた後に回復できるかで採点する"
description: "impact は、脅威が実現して誰かが気付いた後にどこまで回復できるかで採点し、気付けるかどうかを含めない。"
section: risk-test-defect
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。risk の impact を検出後の回復可能性で採点する ADR を書き直した"
justifies:
  - "QA-b14e0a14-b9c9-4cc6-9b7a-0ce95d30d289"
supersedes:
  - "ADR-0fd284d6-60dc-4c04-a413-3d7926ae10ac"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-29T23:56:12+09:00"
---
# risk の impact を気付いた後に回復できるかで採点する

- ステータス: stable
- 日付: 2026-11-29
- 関連: [risk の impact を検出後の回復可能性で採点する](risk-impact-as-recoverability.md), [組み込みの採点の軸では沈黙性を採点せず、採点する製品は軸を追加する](silence-not-scored-on-builtin-axes.md), [自動検証の形骸化は守っていた対象の impact を引き継ぎ、引き継ぎ元をリンクで名指しする](check-decay-inherits-guarded-impact.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。risk の impact を検出後の回復可能性で採点する ADR を書き直した

## 背景

risk の `impact` は、脅威が実現したときの損失の大きさを問う。損失の大きさを何で測るかを決めなければ
ならない。気付かれないまま通る脅威を重く採る読み方もあり得るので、気付けるかどうかを `impact` に含める
かも決めなければならない。

## 決定

risk の `impact` は、脅威が実現して誰かが気付いた後に、どこまで回復できるかの一軸で採点する。気付ける
かどうかは `impact` に含めない。

- `medium` の行は、気付かれるかどうかを問わないと明記し、その主語を出荷物に限る
- `medium` と `low` の分界の例外は、自動検証の形骸化に当てる引き継ぎの規則
  （[自動検証の形骸化は守っていた対象の impact を引き継ぎ、引き継ぎ元をリンクで名指しする](check-decay-inherits-guarded-impact.md)）だけとする

行の定義は規範 [risk の level は likelihood と impact から導き、手で決めない](../quality/risk-level-derived-from-likelihood-and-impact.md) が持つ。

## 根拠

回復できるか（利用者の環境や実データを壊すか、再実行で戻せるか、開発の中に閉じるか）は、どの製品でも
脅威ごとに差が出る性質で、損失の大きさを直接表す。

「気付いた後に」と断ることで、気付けるかどうかを `impact` から切り離す。沈黙性を採点する製品が追加する
軸（[組み込みの採点の軸では沈黙性を採点せず、採点する製品は軸を追加する](silence-not-scored-on-builtin-axes.md)）と
二重に数えない。

`medium` に「気付かれるかどうかを問わない」と書かないと、気付かれないなら high という読み方が暗黙に残る。
主語を出荷物に限らないと、開発の中の脅威まで `medium` に吸い込まれ、`low` を選べなくなる。

## 棄却した代替案

### 気付けない脅威を impact の high にする

脅威の大半が気付かれない製品では high が飽和し、`impact` で並べても序列が付かない。沈黙性は、追加した
採点の軸で採点できる。

### level の導出表で high の出現を絞る

`impact` の偏りは変わらず、原因ではなく症状に対処するだけになる。
