---
id: "ADR-302eadd3-65d7-41c1-a484-a627c2fb4c36"
type: adr
name: "作らないと決めた機能は、その use_case を deprecated にし、理由を散文で補う"
description: "作らないと決めた機能は、その use_case の status を deprecated にし、作らない理由を散文で補う。"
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
references:
  - "ADR-05ab6fb0-899b-46e7-a853-82ed1b6857ff"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:33+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:15+09:00"
---
# 作らないと決めた機能は、その use_case を deprecated にし、理由を散文で補う

- ステータス: stable
- 日付: 2026-12-20
- 関連: [棄却した提案の要求・要件・設計は、題と仕様節を提案の形にして deprecated で残す](rejected-proposals-kept-deprecated-in-proposal-form.md), [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md), [構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md), [規範は 1 ファイル 1 item のグラフが持ち、item の一覧は生成した index.md だけが持つ](../quality/normative-items-placement-and-authoring.md), GitHub Issue #303
- 起点: issue #303 の計画（2026-12-20）で確定。棄却した提案の要求・要件・設計は、題と仕様節を提案の形にして deprecated で残す ADR の「決定」節のうち、作らないと決めた機能の決定を書き直した

## 背景

`use_case` は `solution` の下で利用者がどう使うかを書き、[確認の問い](../ubiquitous-language/review-question.md)に
人が答える[妥当性確認](../ubiquitous-language/validation.md)でカバーする。確認の問いの 1 つは、作らないと
決めたものは何か、その判断は今も妥当か、を問う。答えるには、作らないと決めたものがグラフから読めなければならない。

## 決定

作らないと決めた機能はその `use_case` を `status: deprecated` にし、作らない理由を散文で補う。

`use_case` と `requirement` のつながりの欠けの報告は、[構造の契約は失敗、つながりの欠けと見直しの義務は報告を既定にし、stale_after の欠けを空の値に限って列挙を閉じる](default-strength-with-closed-lists-and-stale-after-limited-to-empty-value.md) が決める。

## 根拠

作らないと決めた範囲が要求の層で読め、確認の問いに答えるときの材料になる。

作らないと決めた範囲を `deprecated` で表すので、[有効な](../ubiquitous-language/active-item.md) `use_case` は満たすべき要件を持つはずである。
要件を持たない有効な `use_case` は、要件の書き漏れか、`deprecated` にし忘れた要求のどちらかだと分かる。

## 棄却した代替案

### 作らないと決めた機能を solution の散文だけに書く

要求の層で読めず、どの `use_case` の範囲で作らないと決めたかを辿れない。
