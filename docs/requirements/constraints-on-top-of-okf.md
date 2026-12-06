---
id: "REQ-d740fa25-bd04-4f84-847f-1f9c842f72d4"
type: requirement
name: "OKF の定義に重ねて、verified のリスト限定など 5 つの制約を検査する"
description: "OKF v0.2 の定義に重ねた 5 つの制約を持ち、verified の形・generated・status を構造の契約として検査し、description の欠けは mitodoke new が起票で拒み、人の確認は generated.at 以降の verified だけを数える。"
section: inspection
status: stable
derives_from:
  - "UC-630b51c7-5880-4cbb-b2b4-b05422061b0c"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:00:01+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-23T13:43:23+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:28:03+09:00"
---
# OKF の定義に重ねて、verified のリスト限定など 5 つの制約を検査する

## 仕様

OKF v0.2 の定義に従っているかの検査に重ねて、次の 5 つの制約を持つ。

- `verified` はリストに限る。1 つの mapping は構造の契約の違反にする
- `generated` はすべての item で必須にし、`generated` は `by` と `at` を持つ。`generated.at` に未来の時刻を書くことを禁じる。構造の契約として検査する。`generated.by` が null の item とキーが欠けた item は、この制約の違反として 1 件だけ数え、[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](generated-by-format.md) の空の値としては数えない
- `description` は、`mitodoke new` が `description` の無い起票を拒むことで必須にする。`mitodoke check` は、既存の item の `description` の欠けを違反にしない
- `status` はすべての型で必須にする。構造の契約として検査する
- 人の確認として数えるのは、`at` が `generated.at` 以降の `verified` の要素だけにする。これは数え方の規則で、`at` が `generated.at` より前の `verified` の要素があっても違反にしない

1 つの mapping の `verified` を 1 要素のリストとして読む OKF v0.2 の読み手の義務には沿わない。

## 出典

根拠の決定は次の ADR が持つ。

- [OKF より厳しい 5 つの制約を引き継ぎ、description は起票で拒み、verified の数え方は違反の条件にしない](../adr/stricter-than-okf-constraints-and-inspection-points.md)
- [generated.by が null かキーが欠けた item は、OKF に重ねる制約の違反として 1 件だけ数える](../adr/missing-generated-by-counted-as-okf-constraint.md)
