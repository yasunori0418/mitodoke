---
id: "ADR-3ae0dc20-a73d-4dcc-a8fd-b1c6430f26bb"
type: adr
name: "対象外の品質特性の宣言は、quality_characteristic と reason を持つ組の列で書く"
description: "設定のキー quality_characteristic_exclusions の値は、品質特性を quality_characteristic、理由を reason のキーに書いた組の列にする。"
section: model-config
status: stable
sources:
  - id: "issue-217"
    resource: "https://github.com/yasunori0418/mitodoke/issues/217"
    title: "epic: 検査を実装する — check・gap・matrix、テスト資産の一覧、検査の強さ"
justifies:
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-f81a18ff-267f-47fb-9041-c34fcbd36469"
  - "ADR-881c7b19-0160-46d1-93b1-d4e10dc653e8"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-23T00:54:34+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-23T23:40:32+09:00"
---
# 対象外の品質特性の宣言は、quality_characteristic と reason を持つ組の列で書く

- ステータス: stable
- 日付: 2026-12-23
- 関連: [対象外の品質特性は、設定ファイルに特性と理由の組の一覧で宣言する](quality-characteristic-exclusions-declared-in-config.md), [stale_after の間隔は stale_after_days、対象外の品質特性の宣言は quality_characteristic_exclusions のキーに書く](stale-after-days-and-quality-characteristic-exclusions-keys.md), GitHub Issue #217
- 起点: issue #217 の計画の grilling（2026-12-23）で確定

## 背景

対象外の品質特性は設定ファイルに特性と理由の組の一覧で宣言し、`quality_characteristic_exclusions` のキーに書くと決めている。
組の中のキーの名前は決まっていなかった。

## 決定

`quality_characteristic_exclusions` の値は組の列にし、組は `quality_characteristic`（品質特性の値）と `reason`（対象外にする
理由）の 2 つのキーを持つ。どちらも必須で、ほかのキーは定めていないキーとして拒む。

## 根拠

`quality_characteristic` は、`risk` が品質特性を書くフィールドと同じ名前である。設定と `risk` で同じ値を同じ名前で書ける。

## 棄却した代替案

記録に理由のある別案は無い。
