---
id: "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
type: requirement
name: "OKF の定義に重ねて 5 つの制約を持つ"
description: "OKF v0.2 の定義に重ねた 5 つの制約を持ち、verified の形と generated を構造の契約として検査し、status の欠けは読み飛ばしとして check が常に失敗にし、description の欠けは mitodoke new が起票で拒み、人の確認は generated.at 以降の verified だけを数える。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-28T12:27:32+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:43:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-28T17:48:28+09:00"
---
# OKF の定義に重ねて 5 つの制約を持つ

## 仕様

OKF v0.2 の定義に従っているかの検査に重ねて、次の 5 つの制約を持つ。

- `verified` はリストに限り、その要素は `by` と `at` を持つ。1 つの mapping と、要素の `by` か `at` のキーの欠けは、構造の契約の違反にする
- `generated` はすべての item で必須にし、`generated` は `by` と `at` を持つ。`generated.at` に未来の時刻を書くことを禁じる。構造の契約として検査する。未来の時刻は、[OKF のキーは型を問わず受け付け、OKF v0.2 の形と値を検査する](okf-key-inspection.md) の値の違反として 1 件だけ数える。`generated.by` が null の item とキーが欠けた item は、この制約の違反として 1 件だけ数え、[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](generated-by-format.md) の空の値としては数えない
- `description` は、`mitodoke new` が `description` の無い起票を拒むことで必須にする。`mitodoke check` は、既存の item の `description` の欠けを違反にしない
- `status` はすべての型で必須にする。`status` のキーが無い item と、値が空の文字列か一覧に無い値の item は、構造の契約では検査せず、読み飛ばしとして `check` が強さの設定に依らず失敗にする
- 人の確認として数えるのは、`at` が `generated.at` 以降の `verified` の要素だけにする。これは数え方の規則で、`at` が `generated.at` より前の `verified` の要素があっても違反にしない

値が null のキーは、宣言のあるキー（OKF のキーを含む）に限り、キーが無いのと同じに扱う。`generated`・`generated.at` と、
`verified` の要素の `by`・`at` の null は、キーの欠けと同じ違反になる。`verified` の null は違反にしない。

1 つの mapping の `verified` を 1 要素のリストとして読む OKF v0.2 の読み手の義務には沿わない。

## 出典

根拠の決定は次の ADR が持つ。

- [OKF より厳しい 5 つの制約を引き継ぎ、status の欠けは構造の契約でなく読み飛ばしとして扱う](../adr/stricter-than-okf-constraints-with-missing-status-as-scan-skip.md)
- [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](../adr/missing-generated-by-counted-as-okf-constraint.md)
- [1 つの誤りが 2 つの契約に当たるときは契約ごとに数え、OKF のキーの誤りだけは 1 つの契約に割り当てる](../adr/violations-counted-per-contract-except-okf-key-shapes.md)
- [値が null のキーをキーが無いのと同じに扱うのは、宣言のある frontmatter のキーに限る](../adr/null-values-absent-only-for-declared-frontmatter-keys.md)
