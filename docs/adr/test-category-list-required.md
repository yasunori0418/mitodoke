---
id: "ADR-9cc2f21e-6100-4856-a576-d280e878fff3"
type: adr
name: "区分の一覧を必須にし、一覧の無い設定を空の一覧と同じく拒む"
description: "テストの区分の一覧は必須の設定にし、一覧を持たない設定を空の一覧と同じく不正な設定として拒む。"
section: model-config
status: stable
sources:
  - id: "issue-30"
    resource: "https://github.com/yasunori0418/mitodoke/issues/30"
    title: "epic: モデルと script に埋まった layat の製品構成を、製品ごとに決められる形にする — section の値・テストの区分・index の見出し"
justifies:
  - "REQ-9ab110e1-6a93-4c21-b5c3-d9023a77d5c1"
  - "DSG-e02985c9-ac6e-49c2-9c21-0c4170ce65c2"
references:
  - "ADR-d452ba06-b99d-4ac8-8b8f-cd20a2a51baf"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-16T09:25:35+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-17T00:52:54+09:00"
---
# 区分の一覧を必須にし、一覧の無い設定を空の一覧と同じく拒む

- ステータス: stable
- 日付: 2026-12-15
- 関連: [区分の一覧は空でなく重複せず、どの値もディレクトリの名前 1 つとして使えるものに限る](test-category-list-shape-validated.md), GitHub Issue #30
- 起点: issue #30 の計画の grilling（2026-12-15）で確定

## 背景

区分の一覧は空でなく重複せず、どの値もディレクトリの名前 1 つとして使えるものに限ると決めている。一覧そのものが無い設定の扱いは決まっていなかった。

## 決定

テストの区分の一覧は必須にする。一覧を持たない設定は、空の一覧と同じく不正な設定として拒む。

## 根拠

区分の一覧はテストの置き場所・risk の section の値・index の見出しのどれもが導く元で、空の一覧は拒むと決めている。一覧が無い設定を受け付けると、空の一覧と同じ欠けを別の形で通すことになる。

## 棄却した代替案

記録に理由のある別案は無い。
