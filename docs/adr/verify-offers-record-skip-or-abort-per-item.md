---
id: "ADR-2659ccac-d062-4134-8e4b-c6d86549ad92"
type: adr
name: "verify は item ごとに、記録する・次へ進む・中断するを選ばせる"
description: "item を指定しない verify は、表示した item ごとに、確認を記録するか、記録せずに次へ進むか、対話を中断するかを人に選ばせる。記録せずに次へ進んだ item には何も書かず、コメントのエディタも開かない。"
section: verification
status: stable
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-d9fcb647-d672-4925-be78-fc5f47154b02"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-09T17:35:45+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:36+09:00"
---
# verify は item ごとに、記録する・次へ進む・中断するを選ばせる

- ステータス: stable
- 日付: 2026-12-09
- 関連: [item を指定しない verify は、対話で選んだ枝を上流から順にたどり、ビューアとエディタを設定で選べる](verify-walks-branch-interactively.md), [verify は記録した item をファイルごとにコミットし、人のコメントをコミットの本文にする](verify-commits-recorded-items-per-file-with-comment-body.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
と
[item を指定しない verify は、対話で選んだ枝を上流から順にたどり、ビューアとエディタを設定で選べる](verify-walks-branch-interactively.md)
は、表示した item に人の確認を記録すると定める。item ごとに人が何を選べるか、記録しない item をどう扱うか、
対話を途中でやめる手段は定めていない。飛ばした item に何も書かないことは、test_condition にだけある。

写した契約テストは、item ごとに記録する・飛ばす・中断するを選び、飛ばした item には何も書かずにエディタも
開かず、中断を選ぶとそこまでの記録を残して exit code 0 で終わることを期待する。

## 決定

- 表示した item ごとに、人は、確認を記録するか、記録せずに次へ進むか、対話を中断するかを選ぶ
- 記録せずに次へ進んだ item には何も書かず、コメントのエディタも開かない。コメントのエディタは、記録すると選んだ item ごとに開く
- 対話の中断を選んだときは、残りの item を表示せず、そこまでに記録した item をコミットして、exit code 0 で終わる
- 選択肢の名前は定めない

記録した item のコミットの形は
[verify は記録した item をファイルごとにコミットし、人のコメントをコミットの本文にする](verify-commits-recorded-items-per-file-with-comment-body.md)
が決める。

## 根拠

人が記録すると選んだ item にだけ書けば、表示しただけの item に確認が残らない。

中断を選んで終えた実行は、人が選んだ終わり方で、入力や環境の誤りではないので exit code 0 にする。すべての item を
記録せずに終えた実行も 0 で終わり、書き込みの成功に、書いた件数が 0 の場合を含めて読む。

## 棄却した代替案

検討の記録に、この決定と比べた別案は無い。
