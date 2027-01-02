---
id: "REQ-423d8274-73e8-41d7-93d0-72bb4972e1c0"
type: requirement
name: "verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する"
description: "mitodoke verify -i は、対話で枝を選ばせ、上流から順に item を表示して人の確認を記録し、表示のビューアとコメントのエディタを mitodoke.yaml で設定できるようにする。"
section: commands
status: stable
derives_from:
  - "UC-12a8f452-5377-4e63-8e38-4ddda1be8e72"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T23:03:20+09:00"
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
  - by: "human:yasunori0418"
    at: "2027-01-02T14:23:52+09:00"
---
# verify -i は、対話で選んだ枝を上流から順にたどって人の確認を記録する

## 仕様

- `mitodoke verify` の対話は、`-i`（`--interactive`）を渡したときだけ始める。人に対話でグラフの枝を選ばせ、選んだ枝の item を上流から順に表示し、人が記録すると選んだ item に人の確認を記録する
- どの item も、その上流の item より先に表示しない
- item の層は、枝の根からたどる最も長い経路の長さで決める。複数の経路で届く item は 1 度だけ、最も深い層で表示する
- 同じ層の中は ID の順に表示する

### 確認の対象

- `generated.at` 以降に `by` が `human:` で始まる `verified` の要素を持ち、再確認待ちでない item を、確認済みとして扱う。人の確認を持っていても、再確認待ちの item は確認済みとしない
- item が再確認待ちかは、`fresh` が再確認待ちとして報告するのと同じ条件で判定する
- 確認済みの item は、確認の対象にせず、表示せず、`adr`・`ubiquitous_term` の一覧にも出さない。確認済みの item を確認し直すときは `mitodoke verify <item>` を使う
- 確認済みの item は、その下に確認の対象の item が残っているときに限って、枝を選ぶ候補に、確認済みであることを示す印を付けて出す。再確認待ちの item には印を付けない。印の文面は定めない
- `status` が `deprecated` の item は表示せず、候補にも一覧にも出さない。`deprecated` の item を経由してしか届かない item も、確認の対象にも候補にもしない

### 起点と枝の選び方

- はじめに、確認を始める型を `solution`・`adr`・`ubiquitous_term` から人に選ばせる
- `adr` と `ubiquitous_term` を選んだときは、その型の確認の対象の item をファイル名の順（バイト順）に並べた一覧から、すべてを順に確認するか、1 本を選ばせる。すべてを選んだときは一覧の順に表示し、1 本を選んだときはその item だけを表示する。一覧には、ほかの型の item と、表示しない item を出さない。一覧に出す item が無いときは、exit code 0 で終わる
- `solution` を選んだときの根の候補は、確認の対象が自分か下流に残る `solution` とする。候補が 1 本なら選ばせずに根にし、2 本以上なら ID の順の一覧から選ばせ、0 本なら確認の対象が無いとして exit code 0 で終わる
- 根の `solution` からは、子の item を 1 段ずつ人に選ばせる。どの段でも、いま選んでいる item で枝を決められる。子の item が無い item まで降りたときは、その item で枝が決まる
- 子の item は、いま選んでいる item を、伝播する relation で指している item とする。伝播する relation は、組み込みの `refines`・`derives_from`・`satisfies`・`threatens`・`mitigates`・`covers`・`follows` の 7 つと、設定で伝播を宣言した独自の relation である。`refines` だけを辿る再確認待ちの判定とは別に決める
- 選んだ枝の確認の対象は、根から選んだ item までの経路の item と、選んだ item の下流のすべての item とする
- 候補には番号を付けて並べ、番号と Enter の行入力で選ばせる。不正な入力は、誤りで終わらずに訊き直す。番号を打っても、Enter を押す前に入力が終わったときは、その番号を選ばずに、対話の中断を選んだものとして扱う
- 対話の表示（候補、確認の問い、入力を促す行）は、すべて標準出力に出す

### ビューアとエディタ

- item の表示に使うビューアと、コメントの入力に使うエディタは、`mitodoke.yaml` のトップレベルのキー `viewer_command` と `editor_command` で設定できる。どちらのキーも省ける
- 値は、`command` と、省ける `args` を持つ対応 1 つにする（例 `viewer_command: {command: less, args: [-R]}`）。空の対応と null は、キーを省いたときと同じに扱う。null か空の列の `args` だけを持つ対応（`{args: ~}` と `{args: []}`）も、空の対応と同じに扱う。中身のある `args`（要素が 1 つ以上の列）を持って `command` を欠く値、空の `command`、定めていないキーを持つ値は、不正な設定として拒む
- コマンドはシェルを介さずに起動し、開くファイルの絶対パスを引数の最後に足す。標準入力・標準出力・標準エラーは端末をそのまま渡し、作業ディレクトリは `mitodoke` を実行したディレクトリにする
- `viewer_command` が無ければ、item のファイルの中身をそのまま標準出力に出す。`editor_command` が無ければ、エディタを開かず、コメントを空として記録する。環境変数 `EDITOR` と `PAGER` は読まない
- 無いキーごとに、`warning:` で始まる英語の警告 1 行を、対話の前に 1 回だけ標準エラーに出す。エディタの警告は、記録を 1 件も選ばない対話でも出す

### 記録とコミット

- 表示した item ごとに、人は、確認を記録するか、記録せずに次へ進むか、対話を中断するかを選ぶ
- 記録すると選んだときは、`editor_command` があればコメントのエディタを開き、エディタが正常に終わってから `verified` に書く。無ければすぐに書く
- 記録せずに次へ進んだ item には何も書かず、コメントのエディタも開かない
- 人が対話の中断を選んだときは、残りの item を表示せず、そこまでに記録した item をコミットして、exit code 0 で終わる。入力の終わり（Ctrl-D）は、中断を選んだものとして扱う
- エディタの初期の文面は、`#` で始まる行に item のパスを載せる。`solution` と `use_case` では、さらに確認の問いを載せる。コメントは、文面から `#` で始まる行と、前後の空行を除いたものとする
- 記録した item は、対話を終えるときに、記録の順にファイルごとに 1 つのコミットにし、そのファイルだけをコミットに入れる。コミットは現在のブランチに作り、ブランチの作成と push はしない。hook と署名は利用者の設定のままにする
- コミットの件名は `docs(<型>): <ファイル名から .md を除いたもの>` とし、本文には、その item に入力したコメントを書く。コメントが空なら本文を書かない
- コミットのあとに、記録で変えたファイルの未コミットの変更を残さない

### 拒む条件と途中で終わるとき

- 次のどちらかに当たれば、item を表示する前に、何も書かずに exit code 2 で終わる
  - 確認の対象の item のファイルに未コミットの変更がある。追跡していないファイルと ignore されたファイルも、未コミットの変更に数える。確認の対象でないファイルの変更では拒まない
  - git リポジトリでないか、git を起動できない。誤りのコードは `E_IO` にする
- 対話を割り込みで中断したときと、対話を始めたあとにビューア、エディタ、入力の読み取り、`verified` の書き込み、コミットのどれかが失敗したときも、そこまでに記録した item をコミットする。エディタが失敗したか割り込みで終わった item には、記録を書かない
- 1 本のコミットが失敗しても、残りのファイルのコミットを試みる。コミットに失敗したファイルは、記録を作業ツリーに残し、すべて診断に並べて、exit code 2 で終わる。割り込みで中断したあとのコミットの失敗でも 2 にする

再確認待ちの条件は
[refines で指す上流の generated.at が下流の基準時刻より新しければ、下流を再確認待ちとして報告する](staleness-judgement.md)、
人の確認を記録してよい実行の条件、`verified` の書き方、`verified` の形と時刻で拒む条件は
[verify は端末での人の入力があるときだけ人の確認を記録する](human-verification-recording.md)、
`solution` と `use_case` で記録の前に示す確認の問いは
[verify は、solution と use_case の確認を記録する前に確認の問いを表示する](verify-shows-review-questions.md)
が定める。割り込みとみなす条件と、途中で失敗したときの exit code は
[1 つの CLI が、サブコマンドごとに入力・出力・exit code を定める](single-cli-subcommand-contracts.md)
が定める。

## 出典

根拠の決定は次の ADR が持つ。

- [verify の対話は -i のオプションを渡したときだけ始め、選んだ枝を上流から順にたどる](../adr/verify-dialogue-started-only-by-interactive-option.md)
- [verify のビューアとエディタは、設定のキー viewer_command と editor_command にコマンド 1 つずつで書く](../adr/viewer-and-editor-commands-as-single-mapping-keys.md)
- [省けるキーの空の値は省いたときと同じに扱い、言語の値と間隔の日数の規則に反する設定を拒む](../adr/empty-optional-keys-and-value-rules-for-languages-and-intervals.md)
- [item を指定しない verify は、枝の根からの最も長い経路で層を決め、どの item もその上流より先に示さない](../adr/verify-walk-layers-by-longest-path.md)
- [verify の対話は、再確認待ちの item を確認済みとせずに確認の対象にする](../adr/interactive-verify-offers-items-awaiting-reconfirmation-as-unconfirmed.md)
- [verify の起点に選べる型を、solution・adr・ubiquitous_term にする](../adr/verify-starts-from-solution-adr-or-term.md)
- [verify が起点に出す adr と用語の一覧は、ファイル名の順に並べる](../adr/verify-root-lists-ordered-by-file-name.md)
- [verify の対話は、再確認待ちの判定とは別に、伝播する relation のすべてをたどって経路と下流を確認の対象にする](../adr/verify-walk-follows-propagating-relations-apart-from-stale-judgement.md)
- [deprecated の item を経由してしか届かない item は、verify の対象にも候補にもしない](../adr/verify-excludes-items-reached-only-through-deprecated.md)
- [verify は all のオプションを持たず、対話は確認済みの item を確認の対象にしない](../adr/verify-has-no-all-option-and-never-targets-confirmed-items.md)
- [verify の対話は、item ごとに記録する・次へ進む・中断するを選ばせ、記録するときに設定のエディタを開く](../adr/verify-offers-record-skip-or-abort-and-opens-configured-editor-on-record.md)
- [verify は記録した item をファイルごとにコミットし、コミットに失敗したら、対話では記録を残し、item を渡した実行では元の内容に戻す](../adr/verify-commits-recorded-items-per-file-and-handles-failed-commits-by-run-kind.md)
- [verify は、有効な item の時刻を fresh と同じ範囲で確かめ、読めなければ item を表示する前に終える](../adr/verify-stops-when-judgement-timestamps-unreadable.md)
- [verified の at には、人が記録すると決めた時点の時刻を書く](../adr/verified-at-written-with-time-of-recording.md)
- [verify の対話は stdout に表示し、候補は番号の入力で選ばせる](../adr/verify-dialogue-shown-on-stdout-with-choices-entered-as-numbers.md)
- [verify の対話は、確認の対象が残る solution が 1 本だけなら、選ばせずに根にする](../adr/verify-starts-from-only-candidate-solution-without-asking.md)
- [verify の対話は、ビューアの設定が無ければ item の中身を stdout に出し、エディタの設定が無ければ空のコメントで記録する](../adr/missing-viewer-prints-item-and-missing-editor-records-empty-comment.md)
- [verify の対話を始めたあとの失敗と、model・index・new の書き込みの途中の失敗では、それまでに書いたものを残して入力や環境の誤りで終える](../adr/written-files-kept-when-verify-fails-after-start-or-model-index-new-write-fails.md)
- [verify に item を渡した実行のコメントは、-m・-f・-e のどれか 1 つで渡し、渡さなくてもよい](../adr/verify-item-comment-given-by-message-file-or-editor-option.md)
