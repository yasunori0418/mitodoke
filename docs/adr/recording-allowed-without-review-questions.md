---
id: "ADR-19ef27ce-84d9-4c35-bcbc-f6988106de37"
type: adr
name: "確認の問いを持つ quality が無い型では、問いを出さずに記録できる"
description: "その型を指す quality が無いとき、verify は確認の問いを表示せずに人の確認を記録する。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-05ab6fb0-899b-46e7-a853-82ed1b6857ff"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:10:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:06+09:00"
---
# 確認の問いを持つ quality が無い型では、問いを出さずに記録できる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件 [verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../requirements/verify-shows-review-questions.md)
は、記録する前に問いを表示することだけを定め、その型を指す `quality` が無いときの扱いを定めない。
[solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md)
は、問いを `solution` 用と `use_case` 用に 1 本ずつ製品に同梱すると決めている。問いが無くなるのは、適用先が
同梱の問いを消したときなどである。

写した契約テストは、`use_case` を指す問いの `quality` を消したグラフで、`use_case` には問いを出さずに記録でき、
記録すると選べばコメントのエディタを開くことを期待する。

## 決定

その型を指す `quality` の item が無いときは、確認の問いを表示せずに人の確認を記録する。

## 根拠

問いを外したのは適用先の判断で、記録まで止める根拠は要件にも ADR にも無い。

## 棄却した代替案

### 記録を拒む

問いの item を整えるまで、上位 2 層の確認を記録できなくなる。
