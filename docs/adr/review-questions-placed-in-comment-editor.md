---
id: "ADR-b93e54ed-7899-456f-90fd-508afbec4173"
type: adr
name: "コメントのエディタの初期の文面に、確認の問いをコメントの行として載せる"
description: "verify はコメントのエディタの初期の文面に、表示した確認の問いを # で始まる行として載せる。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-73949e27-20a9-4df4-9265-a7d7048d22fe"
references:
  - "ADR-d263b399-a3e6-4239-8bcd-b524b5e28a7a"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:36:48+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:10+09:00"
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:18+09:00"
---
# コメントのエディタの初期の文面に、確認の問いをコメントの行として載せる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件 [verify は、solution と use_case の確認を記録する前に確認の問いを表示する](../requirements/verify-shows-review-questions.md)
は、記録する前に確認の問いを表示すると定めるだけで、コメントのエディタには触れない。
[verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
は、コメントをエディタの文面から `#` で始まる行を除いたものとする。

写した契約テストは、コメントのエディタの初期の文面に、確認の問いを `#` を付けた行で載せることを期待する。

## 決定

コメントのエディタを開くときは、その初期の文面に、表示した確認の問いを `#` で始まる行として載せる。

## 根拠

- 端末に出した問いは、エディタを開くと見えなくなる。エディタに残せば、問いを見ながらコメントを書ける。要件が問いを
  表示する目的（問いに照らして確かめる）に沿う
- `#` で始まる行はコメントに含めないので、載せた問いはコメントに入らない

## 棄却した代替案

### 引き継がない（エディタの文面は実装に任せる）

エディタに問いを載せる契約テストの期待が引き継がれずに消える。
