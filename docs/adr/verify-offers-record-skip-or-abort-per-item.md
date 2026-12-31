---
id: "ADR-2659ccac-d062-4134-8e4b-c6d86549ad92"
type: adr
name: "verify は item ごとに、記録する・次へ進む・中断するを選ばせる"
description: "item を指定しない verify は、表示した item ごとに、確認を記録するか、記録せずに次へ進むか、対話を中断するかを人に選ばせる。記録せずに次へ進んだ item には何も書かず、コメントのエディタも開かない。"
section: verification
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:36+09:00"
---
# verify は item ごとに、記録する・次へ進む・中断するを選ばせる

> **廃止（2027-01-01）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - item ごとに、記録する・次へ進む・中断するを選ばせる。選択肢の名前は定めない → [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)
> - 記録せずに次へ進んだ item には何も書かず、エディタも開かない → [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)
> - コメントのエディタは、記録すると選んだ item ごとに開く → `editor_command` があるときだけ開く決定に変えて [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)
> - 中断を選んだときは、そこまでに記録した item をコミットして exit code 0 で終わる → 入力の終わりも中断とみなす決定に変えて [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [verify は記録した item をファイルごとにコミットし、人のコメントをコミットの本文にする](verify-commits-recorded-items-per-file-with-comment-body.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件
[item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
と
[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)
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
