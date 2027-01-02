---
id: "ADR-a894e64e-189a-4f07-9273-3852e2a00c1d"
type: adr
name: "verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く"
description: "verify の対話は、表示した item ごとに、記録するか、記録せずに次へ進むか、中断するかを選ばせる。記録すると選んだときだけ設定のエディタを開き、正常に終わってから書く。入力の終わりは中断を選んだものとする。"
section: verification
status: stable
sources:
  - id: "issue-408"
    resource: "https://github.com/yasunori0418/mitodoke/issues/408"
    title: "epic: 人の確認の記録を実装する — verify（#218 から分離した epic）"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
supersedes:
  - "ADR-2659ccac-d062-4134-8e4b-c6d86549ad92"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
  - "ADR-e915bda7-f8e2-4315-8516-53ec53997073"
  - "ADR-d263b399-a3e6-4239-8bcd-b524b5e28a7a"
  - "ADR-0afee61a-fe8c-4f56-8da5-1156875e9d78"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T02:37:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2027-01-02T14:22:31+09:00"
---
# verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く

- ステータス: stable
- 日付: 2026-12-31
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する](missing-viewer-prints-item-and-missing-editor-records-empty-comment.md), [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md), [verified の at には、人が記録すると決めた時点の時刻を書く](verified-at-written-with-time-of-recording.md), GitHub Issue #408
- 起点: issue #408 の計画の grilling（2026-12-31）で確定。item ごとに記録する・次へ進む・中断するを選ばせる ADR を書き直した

## 背景

[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)
は、表示した item に人の確認を記録すると決めた。item ごとに人が何を選べるか、コメントのエディタをいつ開くか、
対話を途中でやめる手段は決めていない。

## 決定

表示した item ごとに、人は次の 3 つから選ぶ。選択肢の名前は定めない。

- 記録する: `editor_command` があれば、コメントのエディタを開く。エディタが正常に終わってから `verified` に書き、エディタが失敗したか割り込みで終わった item には書かない。`editor_command` が無ければ、エディタを開かずにすぐ書く
- 記録せずに次へ進む: 何も書かず、エディタも開かない
- 中断する: 残りの item を表示せず、そこまでに記録した item をコミットして、exit code 0 で終わる

対話の入力の終わり（Ctrl-D）は、「中断する」を選んだものとして扱う。

`editor_command` が無いときのコメントと警告は
[verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する](missing-viewer-prints-item-and-missing-editor-records-empty-comment.md)、
書く時刻は
[verified の at には、人が記録すると決めた時点の時刻を書く](verified-at-written-with-time-of-recording.md)、
コミットの形と、コミットに失敗したときの exit code は
[verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
が決める。

## 根拠

- 人が記録すると選んだ item にだけ書けば、表示しただけの item に確認が残らない
- エディタが終わってから書けば、エディタが失敗した item のファイルを元に戻さずに済む
- 「中断する」を選んで終えた実行は、人が選んだ終わり方で、入力や環境の誤りではない。すべての item を記録せずに終えた実行も 0 で終わり、書き込みの成功に、書いた件数が 0 の場合を含めて読む

## 棄却した代替案

検討の記録に、3 つの選択肢と比べた別案は無い。エディタが失敗した item も記録に含める案を棄却した理由は
[verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
が持つ。
