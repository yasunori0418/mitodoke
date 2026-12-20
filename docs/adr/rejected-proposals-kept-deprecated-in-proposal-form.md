---
id: "ADR-3e266040-ae71-4005-a79a-c3c6606da77e"
type: adr
name: "棄却した提案の要求・要件・設計は、題と仕様節を提案の形にして deprecated で残す"
description: "棄却した提案の use_case・requirement・design は、提案の形の題で status を deprecated にして残し、本文の先頭に棄却した旨を書き、「## 仕様」節も提案の形で書く。肯定の規範に否定が付随するだけの item は対象にしない。"
section: authoring
status: stable
sources:
  - id: "issue-303"
    resource: "https://github.com/yasunori0418/mitodoke/issues/303"
    title: "epic: ADR の重複と食い違いを整理する — 生きている決定を 1 か所に置き、supersedes を張らない変更をなくす"
justifies:
  - "QA-67715bb3-1162-4ccf-8441-2f44257a57da"
supersedes:
  - "ADR-ac43ac6a-82e8-41d4-9bba-d5e174103ee5"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:05:21+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:27:05+09:00"
---
# 棄却した提案の要求・要件・設計は、題と仕様節を提案の形にして deprecated で残す

- ステータス: stable
- 日付: 2026-12-20
- 関連: [作らないと決めた機能は、その use_case を deprecated にし、理由を散文で補う](features-not-built-recorded-as-deprecated-use-cases.md), [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), [規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ](../quality/normative-items-placement-and-authoring.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。棄却した提案の要求・要件・設計は、題と仕様節を提案の形にして deprecated で残す ADR の「決定」節のうち、棄却した提案の書き方と対象の範囲の決定を書き直した

## 背景

提案を棄却した決定は、提案の形の題の ADR を `deprecated` にして残す。要求・要件・設計の item で棄却した提案も、
どの形で残すかを決める必要がある。規範は本文の「## 仕様」節に書くので、題だけでなくこの節の書き方も決める。

## 決定

- `use_case`・`requirement`・`design` で棄却した提案は、提案の形の題で `status` を `deprecated` にして残す。
  本文の先頭に棄却した旨を書き、「## 仕様」節を持つ型では「## 仕様」節も提案の形で書く
- 肯定の規範が中心で否定が付随するだけの item は対象にしない。題に否定が入っているなら、決定の形に
  改めるだけにする

## 根拠

棄却 ADR と同じ読み方になる。`name` が提案を表し、`status` が棄却を表す。

## 棄却した代替案

### 否定の題のまま `stable` で残す

「提供しない」という否定が、有効な要求や要件と同じ扱いで並ぶ。棄却 ADR とも書き方が一致しない。

### 「## 仕様」節は否定の形のまま残す

提案の形の題と本文が逆向きになる。
