---
id: "ADR-af87b20e-0490-411d-ab71-4e19e1b37c8a"
type: adr
name: "手順書の種別は procedure、テストチャーターの種別は charter と書き、種別の値は検証しない"
description: "テスト資産の一覧で、手順書の種別は procedure、テストチャーターの種別は charter と書く。ほかの種別の値は製品が決め、mitodoke は種別の値を検証しない。"
section: commands
status: stable
sources:
  - id: "issue-392"
    resource: "https://github.com/yasunori0418/mitodoke/issues/392"
    title: "epic: matrix を実装する（#356 から分離した epic）"
justifies:
  - "REQ-3e39ec3b-6f45-4b66-a31a-0b9d489a0076"
references:
  - "ADR-0d66e149-c0c7-41c0-8ff4-ed06f5f2155b"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-29T22:16:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-30T00:35:51+09:00"
---
# 手順書の種別は procedure、テストチャーターの種別は charter と書き、種別の値は検証しない

- ステータス: stable
- 日付: 2026-12-29
- 関連: [テスト系 item をテスト資産・検証テーマ・脅威の 3 段で起こし、人が行うテストも CASE にする](test-items-in-three-tiers-by-asset-theme-threat.md), GitHub Issue #392
- 起点: issue #392 の計画の grilling（2026-12-29）で確定

## 背景

テスト資産の一覧の各行は種別を持ち、手順書とテストチャーターの種別は 2 つの値で表すと決めている。一覧に書く文字列は、どの文書にも
無かった。値が決まっていないと、手順書とテストチャーターがほかの資産と区別されることを確かめられない。

## 決定

- 手順書の種別は `procedure`、テストチャーターの種別は `charter` と書く
- ほかの種別の値は、製品が自由に決める
- mitodoke は種別を書かれたままの文字列として持ち、値を検証しない

## 根拠

人が行うテストの 2 つの種別だけ綴りを定めれば、どの製品の一覧でも同じ値で区別できる。自動のテストの種別は製品ごとに違うので、
製品に任せる。

## 棄却した代替案

### 綴りを定めない

要件とテスト条件の「2 つの値で表す」「ほかの資産と区別される」を確かめようが無い。

### 種別を決まった値の集合に限る

自動のテストの種別は製品ごとに違い、値を限ると、製品が自分の種別を書けなくなる。
