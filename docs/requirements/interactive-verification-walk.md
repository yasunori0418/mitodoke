---
id: "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
type: requirement
name: "item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する"
description: "item を指定しない mitodoke verify は、対話で枝を選ばせ、上流から順に item を表示して人の確認を記録し、表示のビューアとコメントのエディタを mitodoke.yaml で設定できるようにする。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-01T01:22:06+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T20:59:46+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:42:10+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T22:51:50+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:16+09:00"
---
# item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する

## 仕様

- item を指定しない `mitodoke verify` は、人に対話でグラフの枝を選ばせ、選んだ枝の item を上流から順に表示する。人が確認した item に、人の確認を記録する
- どの item も、その上流の item より先に表示しない
- item の層は、枝の根からたどる最も長い経路の長さで決める。複数の経路で届く item は 1 度だけ、最も深い層で表示する
- 同じ層の中は ID の順に表示する
- `generated.at` 以降に `by` が `human:` で始まる `verified` の要素を持ち、再確認待ちでない item を、確認済みとして扱う。人の確認を持っていても、再確認待ちの item は確認済みとしない
- item が再確認待ちかは、`fresh` が再確認待ちとして報告するのと同じ条件で判定する
- `--all` を付けない実行では、`status` が `deprecated` の item と、確認済みの item は表示しない。確認済みの item は、その下に確認の対象の item が残っているときに限って、選ぶ枝として示す
- 確認を記録するときに、人はコメントを入力できる
- item の表示に使うビューアと、コメントの入力に使うエディタは、`mitodoke.yaml` で設定できる
- はじめに、確認を始める型を `solution`・`adr`・`ubiquitous_term` から人に選ばせる
- `adr` と `ubiquitous_term` を選んだときは、その型の確認の対象の item をファイル名の順（バイト順）に並べた一覧から、すべてを順に確認するか、1 本を選ばせる。すべてを選んだときは一覧の順に表示し、1 本を選んだときはその item だけを表示する。一覧には、ほかの型の item と、表示しない item を出さない
- `solution` を選んだときは、根の `solution` から、子の item を 1 段ずつ人に選ばせる。どの段でも、いま選んでいる item で枝を決められる。子の item が無い item まで降りたときは、その item で枝が決まる
- 子の item は、いま選んでいる item を、再確認待ちの判定でたどる relation で指している item とする
- 選んだ枝の確認の対象は、根から選んだ item までの経路の item と、選んだ item の下流のすべての item とする
- `status` が `deprecated` の item を経由してしか届かない item は、確認の対象にも、枝を選ぶ候補にもしない
- `--all` を付けた実行では、確認済みの item も確認の対象にして表示し、枝を選ぶ候補と `adr`・`ubiquitous_term` の一覧にも出す。`status` が `deprecated` の item は、`--all` を付けても表示せず、候補にも一覧にも出さない
- 枝を選ぶ候補と一覧に確認済みの item を出すときは、確認済みであることを示す印を付ける。再確認待ちの item には印を付けない。印の文面は定めない
- 確認の対象の item のファイルに未コミットの変更があるときは、item を表示する前に記録を拒む。確認の対象でないファイルの未コミットの変更では拒まない
- 表示した item ごとに、人は、確認を記録するか、記録せずに次へ進むか、対話を中断するかを選ぶ
- 記録せずに次へ進んだ item には何も書かず、コメントのエディタも開かない。コメントのエディタは、記録すると選んだ item ごとに開く
- 人が対話の中断を選んだときは、残りの item を表示せず、そこまでに記録した item をコミットして、exit code 0 で終わる
- 記録した item は、対話を終えるときに、記録の順にファイルごとに 1 つのコミットにする。コミットは現在のブランチに作り、ブランチの作成と push はしない
- コミットの件名は `docs(<型>): <ファイル名から .md を除いたもの>` とし、本文には、その item に入力したコメントを書く。コメントが空なら本文を書かない
- コメントは、エディタの文面から `#` で始まる行を除き、前後の空行を除いたものとする
- コミットのあとに、記録で変えたファイルの未コミットの変更を残さない
- 対話を最後まで終えたときのほか、割り込みで中断したとき、ビューアが失敗したときも、そこまでに記録した item をコミットする

再確認待ちの条件は
[下流の item の基準時刻より上流の generated.at が新しければ、下流を再確認待ちとして報告する](staleness-judgement.md)、
人の確認を記録してよい実行の条件は
[verify は端末での人の入力があるときだけ人の確認を記録する](human-verification-recording.md)、
`solution` と `use_case` で記録の前に示す確認の問いは
[verify は、solution と use_case の確認を記録する前に確認の問いを表示する](verify-shows-review-questions.md)
が定める。割り込みで中断したときと、ビューアが失敗したときの exit code は
[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](single-cli-subcommand-contracts.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](../adr/verify-dialogue-started-only-by-interactive-option.md)
- [verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](../adr/viewer-and-editor-commands-as-single-mapping-keys.md)
- [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](../adr/verify-walk-layers-by-longest-path.md)
- [人の確認を記録する対話は、再確認待ちの item を確認済みとせずに確認の対象にする](../adr/verify-targets-items-awaiting-reconfirmation-as-unconfirmed.md)
- [verify の起点に選べる型を、solution・adr・ubiquitous_term にする](../adr/verify-starts-from-solution-adr-or-term.md)
- [verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる](../adr/verify-root-lists-ordered-by-file-name.md)
- [verify の確認の対象は、根から選んだ item までの経路と、選んだ item の下流のすべてにする](../adr/verify-walk-targets-path-and-all-downstream.md)
- [deprecated の item を経由してしか届かない item は、verify の対象にも候補にもしない](../adr/verify-excludes-items-reached-only-through-deprecated.md)
- [verify の all のオプションは、確認済みの item を候補と一覧にも出し、deprecated の item は出さない](../adr/verify-all-option-offers-confirmed-items-in-candidates.md)
- [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](../adr/verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](../adr/verify-stops-when-judgement-timestamps-unreadable.md)
- [verified の at には、人が記録すると決めた時点の時刻を書く](../adr/verified-at-written-with-time-of-recording.md)
- [verify の対話は stdout に表示し、候補は番号の入力で選ばせる](../adr/verify-dialogue-shown-on-stdout-with-choices-entered-as-numbers.md)
- [verify の対話は、確認の対象が残る solution が 1 本だけなら、選ばせずに根にする](../adr/verify-starts-from-only-candidate-solution-without-asking.md)
- [verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する](../adr/missing-viewer-prints-item-and-missing-editor-records-empty-comment.md)
