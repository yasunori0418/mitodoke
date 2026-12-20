---
id: "ADR-95e43ebc-08ad-458a-aba3-ed0c4b9be02f"
type: adr
name: "new は必須で仮の値を持たないフィールドを省いた起票を、1 つの規則で拒む"
description: "mitodoke new は、モデルが必須にして仮の値を持たないフィールドを省いた起票を拒み、section・risk の quality_characteristic・solution の stale_after と独自のフィールドに同じ規則を当てる。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-69e3ce56-c0ac-4f84-8c08-072bbaf494e8"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:23+09:00"
---
# new は必須で仮の値を持たないフィールドを省いた起票を、1 つの規則で拒む

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む](../requirements/new-requires-section-stale-after-quality-characteristic.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-19）で確定

## 背景

要件は、`section` を持つ型の `section`、solution の `stale_after`、risk の `quality_characteristic` を省いた起票を拒むと定める。
設定で加えた独自のフィールドも必須にでき、モデルが仮の値を持たないことがある。sara の起票の処理は、仮の値の無い必須の
フィールドに `TBD` か選択肢の先頭の値を書く。

## 決定

必須で、モデルが仮の値を持たないフィールドを省いた起票は拒む。要件が名指す `section`・risk の `quality_characteristic`・
solution の `stale_after` も、独自のフィールドも、同じ規則で拒む。

要件 [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む](../requirements/new-requires-section-stale-after-quality-characteristic.md) に書く。

## 根拠

書き手が選んでいない値を item に入れない。1 つの規則にすれば、型やフィールドを加えても、拒むかどうかが規則から決まる。

## 棄却した代替案

### `TBD` か選択肢の先頭の値を書く

書き手が選んでいない値が item に入り、検査では見分けられない。
