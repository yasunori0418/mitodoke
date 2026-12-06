---
id: "QA-96fe5f3e-37bb-4094-bcf8-b9eeddbcf45b"
type: quality
name: "use_case の確認の問い"
description: "use_case に人の確認を記録する前に人が答える、3 つの確認の問い。"
review_question_for: use_case
status: stable
derives_from:
  - "SOL-951ca4d0-8d09-4e41-967b-71315dbf5cf3"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-06T18:53:13+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:14:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:50:52+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:24:49+09:00"
---
# use_case の確認の問い

## 仕様

この item は、`use_case` の[妥当性確認](../ubiquitous-language/validation.md)で人が答える
[確認の問い](../ubiquitous-language/review-question.md)を持つ。`review_question_for` が `use_case` の
`quality` の item は、どれも `use_case` の確認の問いとして読む。適用先の製品は
`review_question_for` に `use_case` を持つ自分の `quality` の item で問いを足す。

### 確認の問い

1. この要求は、`solution` の方向性とずれていないか
2. この要求を満たすことに、既存の製品では得られない価値があるか
3. この要求の範囲で、作らないと決めたものは何か。その判断は今も妥当か

答えの中身は mitodoke が判断しない。人の確認を記録する前に、問いのそれぞれに答える。答えはグラフに置かず、
問いに答えて確かめた事実だけを、人の確認として `verified` に記録する。

## 出典

根拠の決定は次の ADR が持つ。

- [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](../adr/upper-layers-validated-by-review-questions.md)
