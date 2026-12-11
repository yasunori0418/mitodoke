---
id: "ADR-6c825379-02d9-4286-947f-9bc1794cb4fd"
type: adr
name: "確認の問いは、quality の本文の最初の仕様の節の中身を出す"
description: "verify が表示する確認の問いは quality の本文の最初の「## 仕様」節の中身とし、節を持たない quality では H1 を含む本文の全体とする。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-66929fa6-592d-4abd-8fcb-d46cad085c59"
  - "ADR-05ab6fb0-899b-46e7-a853-82ed1b6857ff"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T18:10:55+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:12+09:00"
---
# 確認の問いは、quality の本文の最初の仕様の節の中身を出す

- ステータス: stable
- 日付: 2026-12-09
- 関連: [規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md), [solution と use_case は、確認の問いに人が答える妥当性確認でカバーする](upper-layers-validated-by-review-questions.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件 [verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../requirements/verify-shows-review-questions.md)
は、確認の問いを `review_question_for` がその型を指す `quality` の item から読むと定めるが、item のどの部分を問いとして
表示するかは定めない。
[規範は本文の仕様節に置き、frontmatter に規範文のフィールドを持たない](norms-held-in-body-specification-section.md)
は、根拠に、節の全体を規範として扱えば問いとして節を丸ごと表示する決定と範囲がそろうと書く。節を丸ごと表示する
ことを決めた ADR は無く、「## 仕様」節を持たない `quality` の扱いもどこにも無い。`quality` に「## 仕様」節を
求める要件も無い。

写した契約テストは、「## 仕様」節を持つ `quality` では最初の節の中身を、節を持たない `quality` では H1 を含む本文の
全体を問いとして出すことを期待する。

## 決定

- 確認の問いとして表示するのは、`quality` の item の本文の最初の「## 仕様」節の中身とする
- 節の見出しと、中身の前後の空行は表示しない。節の中の小節は含める
- 節は、次の `##` の見出しの前か、本文の末尾で終わる
- 「## 仕様」節を持たない `quality` の item は、H1 を含む本文の全体を問いとして表示する

## 根拠

- 規範として扱う範囲と、問いとして表示する範囲がそろう
- 節を持たない `quality` でも本文の全体を出せば、適用先の製品が節を付けずに足した問いも表示から漏れない。要件の
  「適用先の製品が足した問いも表示する」に沿う

## 棄却した代替案

### 「## 仕様」節を持たない quality の問いは出さない

適用先の製品が足した問いが、黙って表示されなくなる。

### 「## 仕様」節を持たない quality があれば拒む

確認の記録が、問いの書き方の誤りで止まる。
