---
id: "ADR-54122cf3-5682-4ed0-84a4-bf9ce6ba7967"
type: adr
name: "new は指定しなかった必須の欄のうち、モデルが仮の値を持つものに仮の値を書く"
description: "mitodoke new は status、risk の likelihood・impact・level、test_case の resource のように、指定しなかった必須の欄のうちモデルが仮の値を持つものに、モデルの仮の値を書く。"
section: commands
status: stable
sources:
  - id: "issue-216"
    resource: "https://github.com/yasunori0418/mitodoke/issues/216"
    title: "epic: 起票と一覧の生成を実装する — new・index"
justifies:
  - "REQ-9e6d6c12-4c70-42fe-a843-98f47bdb2b61"
  - "DSG-b857397d-045c-427e-8746-bdbf3a651151"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-19T13:03:27+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T12:19:33+09:00"
---
# new は指定しなかった必須の欄のうち、モデルが仮の値を持つものに仮の値を書く

- ステータス: stable
- 日付: 2026-12-19
- 関連: [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md), [new は section を持つ型の section、solution の stale_after、risk の quality_characteristic を省いた起票を拒む](../requirements/new-requires-section-stale-after-quality-characteristic.md), GitHub Issue #216
- 起点: issue #216 の計画の grilling（2026-12-18）で確定

## 背景

OKF に重ねる制約で `status` はすべての型で必須とし、型によっては risk の採点の欄や test_case の `resource` も必須になる。
要件は `section`・`stale_after`・`quality_characteristic` を省いた起票を拒むと定めるが、ほかの必須の欄を省いた起票の扱いは
定めていなかった。モデルは必須の欄の一部に仮の値を持つ。

## 決定

指定しなかった必須の欄（`status`、risk の `likelihood`・`impact`・`level`、test_case の `resource`）には、モデルの仮の値を
書く。

要件 [new は区切りの後のオプションで新しい item の frontmatter の値を受け取る](../requirements/new-field-options.md) に書く。

## 根拠

起票した直後の item が、必須の欄の欠けで検証に失敗しない。`--status` を省いた起票を受け付けるので、要件が名指す欄より
広く拒むことにならない。

## 棄却した代替案

### 省いた起票を拒む

要件が名指す 4 つより広く拒むことになり、`--status` を省いた起票を受け付ける test_condition の前提と食い違う。

### 欄を書かない

起票した直後の item が、必須の欄の欠けで検証に失敗する。
