---
id: "ADR-207b5e06-79c2-405f-a88e-6cac7392f926"
type: adr
name: "generated.at は本文を意味のある形で変えたときだけ動かす"
description: "generated.at は本文を最後に意味のある形で変えた時刻とし、本文を変えたら generated を更新し、frontmatter だけの変更や改名では動かさない。"
section: frontmatter-fields
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
  - "QA-611977bd-3d11-4695-9fb2-a9f7211fcfbd"
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
supersedes:
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
references:
  - "ADR-7622d793-a5fa-4fdf-bab7-554e90ccae14"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-30T13:22:36+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:38+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-31T15:02:49+09:00"
---
# generated.at は本文を意味のある形で変えたときだけ動かす

- ステータス: stable
- 日付: 2026-12-20
- 関連: [generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。item に生成者・確認の記録・期限のフィールドを持たせる ADR の「決定」節のうち `generated.at` の意味の決定を書き直した

## 背景

item を誰がいつ書いたかは、`generated` の `by` と `at` で表す。git の履歴にも書いた時刻が残るが、frontmatter だけを
直したコミットや改名のコミットも同じ履歴に並ぶので、本文を最後に変えた時刻を取り出すには手間がかかる。

鮮度の比較は、上流の `generated.at` が下流の基準時刻より新しいかを見る。どの変更で `generated.at` を動かすかを
決めないと、この比較の意味が定まらない。

## 決定

`generated.at` は、本文を最後に意味のある形で変えた時刻にする。

- 本文を変えたら `generated` を更新する
- frontmatter だけの変更や改名では `generated` を動かさない

## 根拠

`at` を本文の変更に結び付けるのは、frontmatter の機械的な書き換えで時刻が一斉に動くと、鮮度の比較に
使えなくなるためである。

本文の変更と `generated` の更新が揃っているかは、規約と、更新漏れの検査で守る。検査で何を比べるかは
[generated の更新漏れの検査は frontmatter の外の行と対の JSON を本文に数え、基準の側の読めない対の JSON は入力の誤りにする](generated-update-check-separates-unreadable-json-in-base-and-working-tree.md)
が決める。

## 棄却した代替案

### `generated` を git の履歴から毎回導く

frontmatter だけを読む OKF の読み手には届かない。
