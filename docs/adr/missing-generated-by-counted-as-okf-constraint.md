---
id: "ADR-91cef39a-0cad-42a3-81f6-3c89ed0d0f9d"
type: adr
name: "generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える"
description: "check は generated.by が null の item とキーが欠けた item を、generated は by と at を持つという OKF に重ねる制約の違反として 1 件だけ数え、generated.by の空の値としては数えない。"
section: inspection
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
supersedes:
  - "ADR-996af7b5-ed7c-4bb6-826f-0de50052f53e"
references:
  - "ADR-5d4e9ad2-5bff-4458-b350-28362cfc63de"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-25T21:21:09+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:53:32+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:46:41+09:00"
---
# generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える

- ステータス: stable
- 日付: 2026-12-04
- 関連: [OKF より厳しい 5 つの制約を引き継ぎ、status の欠けは構造の契約でなく読み飛ばしとして扱う](stricter-than-okf-constraints-with-missing-status-as-scan-skip.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

OKF の定義に重ねる 5 つの制約の 1 つに、「`generated` はすべての item で必須にする」がある。`check` は
これを構造の契約として検査する。また `check` は、既存の item の `generated.by` の拒む値（空の値と、
二重引用符・バックスラッシュ・改行を含む値）を違反にする。

`generated.by` が null の item と、`generated` に `by` のキーが無い item を、どの違反として数えるかは
決まっていなかった。2 つの規則のどちらにも当たるように読める。

## 決定

`check` は、`generated.by` が null の item と、`by` のキーが欠けた item を違反にする。数えるのは、OKF に
重ねる制約の違反として 1 件だけにする。

- OKF に重ねる制約の「`generated` は必須」の中身として、「`generated` は `by` と `at` を持つ」と定める。
  制約の数（5 つ）は変えない
- `generated.by` の空の値としては数えない

この扱いは、OKF の仕様が `by` の欠けを違反にするかに依らない。

## 根拠

null とキーの欠けは、値の書式の誤りでなく、`generated` が形として揃っていない誤りである。`generated` の
形の制約の側で 1 件だけ数えれば、同じ欠けを 2 か所で数えずに済む。

## 棄却した代替案

### null とキーの欠けを generated.by の空の値として数える

`generated` の形の違反と同じ欠けを、2 か所で数えることになる。
