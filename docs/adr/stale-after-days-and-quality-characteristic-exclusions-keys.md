---
id: "ADR-881c7b19-0160-46d1-93b1-d4e10dc653e8"
type: adr
name: "stale_after の間隔は stale_after_days、対象外の品質特性の宣言は quality_characteristic_exclusions のキーに書く"
description: "型ごとの stale_after の間隔は stale_after_days のキーに型の名前から日数への対応で書き、対象外の品質特性の宣言は quality_characteristic_exclusions のキーに書く。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-08714a6d-aa8c-40df-8d09-553879930a59"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:49+09:00"
---
# stale_after の間隔は stale_after_days、対象外の品質特性の宣言は quality_characteristic_exclusions のキーに書く

- ステータス: stable
- 日付: 2026-12-15
- 関連: [init が作る設定ファイルは、solution の stale_after の間隔を 90 日にする](init-sets-solution-interval-to-90-days.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

型ごとの `stale_after` の間隔と、対象外の品質特性の宣言は、設定ファイルに書くと決めている。キーの名前は要件に書かないので、どこかで決める必要があった。`init` が作る設定ファイルは `solution` の間隔を持つ。

## 決定

型ごとの `stale_after` の間隔は `stale_after_days` のキーに、型の名前から日数への対応で書く。対象外の品質特性の宣言は `quality_characteristic_exclusions` のキーに書く。

## 根拠

`init` の雛形が `solution` の間隔を持つので、間隔のキーの名前が要る。定めていないキーを拒む設定では、名前の無いキーを雛形に書けない。対象外の品質特性のキーも同じ規則で名前を決めておけば、読む処理を加えるときに名前を決め直さずに済む。

## 棄却した代替案

記録に理由のある別案は無い。
