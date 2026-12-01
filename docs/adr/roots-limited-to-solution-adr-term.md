---
id: "ADR-42c43dd0-3393-40f5-97cb-05159ae4e3b0"
type: adr
name: "親を持たない型を solution・adr・ubiquitous_term に限る"
description: "親を持たない型を solution・adr・ubiquitous_term に限り、ほかの型の item は upstream relation を 1 本以上張る。"
section: graph-model
status: stable
sources:
  - id: "issue-27"
    resource: "https://github.com/yasunori0418/mitodoke/issues/27"
    title: "epic: 写した規範・ADR・infrastructure item を、製品の形態に依らない普遍的な文章にする — layat の語・パス・例を外す"
origin: "issue #27 の grilling（2026-11-29）で確定。用語は ubiquitous_term の item で管理し、一覧は生成した index.md が持つ ADR を書き直した"
justifies:
  - "INF-dee49f6e-3499-4d26-9a97-2cd6e03a5d0f"
supersedes:
  - "ADR-00554aea-e9c1-445a-bdf2-d64f6508fb0b"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-11-30T06:43:21+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-01T22:13:16+09:00"
---
# 親を持たない型を solution・adr・ubiquitous_term に限る

- ステータス: stable
- 日付: 2026-11-30
- 関連: [用語は ubiquitous_term の item で管理し、一覧は生成した index.md が持つ](ubiquitous-terms-listed-by-generated-index.md), GitHub Issue #27
- 起点: issue #27 の grilling（2026-11-29）で確定。用語は ubiquitous_term の item で管理し、一覧は生成した index.md が持つ ADR を書き直した

## 背景

グラフの検証は、`parent_types` が空で upstream relation を持たない型を根と判定し、その item を
接続漏れにしない。親を持つ型の item が upstream relation を 1 本も張っていなければ、接続漏れになる。

根の型を増やすと、その型の item は親が無くても接続漏れにならない。どの型を根にするかで、
張り忘れが接続漏れとして見える範囲が決まる。

## 決定

親を持たない型は solution・adr・ubiquitous_term の 3 型だけにする。それ以外の型は `parent_types` を持ち、
各 item は upstream relation を 1 本以上張る。型と relation の定義は `docs/model.yaml` に置く。

## 根拠

3 型は、親が無いことにどれも理由がある。solution はグラフの根で、親を持たないのが定義である。adr は
規範の外にある決定の記録で、`justifies` で規範へつながる。ubiquitous_term は、どの item にも依存させない。

それ以外の型に親が無いのは、受け皿の型が欠けているか張り忘れのどちらかである。どちらも strict の
接続漏れとして見えるほうがよい。根をこの 3 型に限れば、「張り忘れ = 接続漏れ」が全型で成り立つ。

## 棄却した代替案

### 接続漏れの報告を型単位で抑止する

抑止した型では、本物の張り忘れも見えなくなる。

### 受け皿の無い item を根の型に置いたままにする

その型の item は親を張り忘れても接続漏れにならず、接続漏れの報告が張り忘れの信号としてはたらかなくなる。
