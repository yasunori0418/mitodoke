---
id: "ADR-300d48a2-1612-45fb-a537-19e320114a8f"
type: adr
name: "verify は、status が deprecated の quality が持つ確認の問いを表示しない"
description: "verify が solution と use_case で表示する確認の問いに、status が deprecated の quality の問いを数えない。その型を指す quality がすべて deprecated なら、問いを出さずに記録する。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-05ab6fb0-899b-46e7-a853-82ed1b6857ff"
  - "ADR-19ef27ce-84d9-4c35-bcbc-f6988106de37"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:35:37+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:05+09:00"
---
# verify は、status が deprecated の quality が持つ確認の問いを表示しない

- ステータス: stable
- 日付: 2026-12-31
- 関連: [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md), [確認の問いを持つ quality が無い型では、問いを出さずに記録できる](recording-allowed-without-review-questions.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定

## 背景

[solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md)
は、`review_question_for` を持つ `quality` の item を、確認の問いとした。適用先の製品は、`quality` の item を足して問いを
増やし、使わなくなった問いの item を `deprecated` にする。`deprecated` の `quality` の問いを `verify` が表示するかは、
決まっていなかった。

## 決定

`verify` は、`status` が `deprecated` の `quality` を、確認の問いを持つ item に数えない。対話でも、item を渡した実行でも
同じにする。

その型を指す `quality` がすべて `deprecated` のときは、その型を指す `quality` が無いときと同じく、問いを表示せずに
記録する（[確認の問いを持つ quality が無い型では、問いを出さずに記録できる](recording-allowed-without-review-questions.md)）。

## 根拠

`deprecated` の `quality` は、廃止した規範である。表示する問いを有効な規範に限れば、人は、いまの製品が求める問いだけに
照らして確かめられる。

## 棄却した代替案

### `deprecated` の `quality` の問いも数える

廃止した問いを、人に答えさせることになる。
