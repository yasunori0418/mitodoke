---
id: "ADR-b44e879d-082c-4ce5-8a53-42edd187da40"
type: adr
name: "verify は記録した item をファイルごとにコミットし、人のコメントをコミットの本文にする"
description: "verify は、記録した item を記録の順にファイルごとに 1 つのコミットにし、件名を docs(<型>): <ファイル名から .md を除いたもの>、本文を人が入力したコメントにする。確認の対象のファイルに未コミットの変更があれば、表示の前に記録を拒む。"
section: verification
status: deprecated
sources:
  - id: "issue-183"
    resource: "https://github.com/yasunori0418/mitodoke/issues/183"
    title: "docs: 写した契約テストの期待にだけある挙動を、要件に起こすか扱わないと決める"
justifies:
  - "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
  - "REQ-47318ae1-da64-4e9e-9345-60f39648ff05"
references:
  - "ADR-07b4beb7-5cbc-4d32-91f4-743acccc1f1c"
  - "ADR-5475649a-5578-4ccf-82ac-e878d5c37b57"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2026-12-31T23:49:46+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:14:30+09:00"
---
# verify は記録した item をファイルごとにコミットし、人のコメントをコミットの本文にする

> **廃止（2027-01-01）**: 本 ADR の決定は次の後継へ移った。以下の本文は当時の記録として読む。
>
> - 記録した item を、記録の順にファイルごとに 1 つのコミットにし、件名の形を決め、コメントを本文にする。対話では、対話を終えるときにコミットする → [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
> - コメントは、エディタの文面から `#` で始まる行と前後の空行を除いたものとする → [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
> - 現在のブランチにコミットし、ブランチの作成と push はしない → [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
> - コミットのあとに、記録で変えたファイルの未コミットの変更を残さない → コミットに失敗したときの扱いを加える決定に変えて [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
> - 中断したときとビューアが失敗したときも、そこまでに記録した item をコミットする → 対話を始めたあとのほかの失敗にも広げる決定に変えて [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
> - 確認の対象のファイルに未コミットの変更があれば、表示の前に拒む。対象でないファイルの変更では拒まない → 追跡していないファイルと ignore されたファイルも数える決定に変えて [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
> - `mitodoke verify <item>` も同じ件名の形でコミットする。コメントを入力できるかは決めない → コメントの受け方を別の ADR に任せる決定に変えて [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)

- ステータス: deprecated
- 日付: 2026-12-09
- 関連: [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md), [verify は端末からの実行でだけ人の確認を記録し、item を渡した実行そのものを確認の入力とみなす](verify-records-human-verification-only-in-terminal-runs.md), GitHub Issue #183
- 起点: issue #183 の grilling（2026-12-09）で確定。写した契約テストの期待にだけある verify の挙動を、要件に起こすと決めた

## 背景

要件 [item を指定しない verify は、対話で選んだ枝を上流から順にたどって人の確認を記録する](../requirements/interactive-verification-walk.md)
は、確認を記録するときに人がコメントを入力できると定める。コメントの行き先と、記録をコミットするかは定めていない。
[verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](verify-dialogue-started-only-by-interactive-option.md)
も、コメントの行き先と、記録をコミットまで自動でするかは決めていない。

写した契約テストは、記録した item を、対話を終えるときに記録の順でファイルごとに 1 つのコミットにすることを期待する。
件名は `docs(<型>): <ファイル名から .md を除いたもの>`、本文はその item に人が入力したコメントである。現在のブランチに
コミットし、未コミットの変更を残さない。確認の対象のファイルに未コミットの変更があれば、何も表示せずに拒む。今の
コメントの行き先は、コミットの本文だけである。

## 決定

`verify` は、記録した item を自動でコミットする。

- 記録した item は、記録の順に、ファイルごとに 1 つのコミットにする。item を指定しない対話では、対話を終えるときにコミットする
- コミットの件名は `docs(<型>): <ファイル名から .md を除いたもの>` にする
- コミットの本文は、その item に人が入力したコメントにする。コメントは、エディタの文面から `#` で始まる行を除き、前後の空行を除いたものとする。コメントが空なら本文を書かない
- コミットは現在のブランチに作る。ブランチの作成と push はしない
- コミットのあとに、記録で変えたファイルの未コミットの変更を残さない
- 対話を最後まで終えたときのほか、中断を選んだとき、割り込みで中断したとき、ビューアが失敗したときも、そこまでに記録した item をコミットする
- 確認の対象の item のファイルに未コミットの変更があるときは、item を表示する前に記録を拒む。確認の対象でないファイルの未コミットの変更では拒まない
- item を指定する `verify <item>` も、記録した item を同じ件名の形でコミットする。コメントを入力できるかはこの ADR では決めず、コメントが無いときは本文を書かない

## 根拠

- コミットしなければ、入力したコメントの行き先が無くなる
- 件名の形を決めておけば、人の確認の記録を履歴から探すときの手がかりが要件から決まり、受け入れテストが件名を確かめられる
- 確認の対象のファイルに未コミットの変更があるまま記録すると、記録と別の変更が同じコミットに入る。表示の前に拒めば、人が確認を始める前に止められる
- item を決めたあとの書き込みは、item を指定する実行と対話の実行で同じなので、コミットも同じ形にする

件名は Conventional Commits の形に固定され、適用先のリポジトリの流儀と合わないことがありうる。

## 棄却した代替案

### 自動でコミットするが、件名の形は定めない

外から見えるコミットの件名が実装しだいになり、受け入れテストが件名を確かめられなくなる。

### コミットしない

コメントの行き先が無くなり、人が記録のたびに自分でコミットする手間が残る。

### 件名の形を設定で変えられるようにする

写した契約テストに無い挙動で、この決定では加えない。
