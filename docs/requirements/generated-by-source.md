---
id: "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
type: requirement
name: "generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする"
description: "mitodoke new は generated.by を MITODOKE_GENERATED_BY か --by から取り、どちらも無いときは端末からの実行に限り human:<id> を書き、端末からの実行でないときは起票を拒む。"
specification: |
  mitodoke new SHALL take the value of generated.by from the environment variable
  MITODOKE_GENERATED_BY or the argument --by. When both are given, mitodoke new SHALL use the value
  of --by. mitodoke new SHALL choose a source by whether a value is given for it, not by whether
  the value is empty, so a source given with an empty value SHALL be chosen. When the value of the
  chosen source is empty, mitodoke new SHALL refuse to create the item and SHALL NOT move on to the
  next source. When neither is given, mitodoke new SHALL, only when it
  is run from a terminal, build `human:<id>` from the output of the command defined in the
  configuration for obtaining `<id>`, and SHALL write it as generated.by. To the output of that
  command, mitodoke new SHALL apply the same rules as mitodoke verify: after removing one trailing
  newline, counting a trailing CRLF as one newline, it SHALL reject output that is empty, spans more
  than one line, or contains a double quote, a backslash, or a newline, SHALL reject, as a newline,
  a CR that remains after the removal, and SHALL reject a failure of the command. When it rejects
  the output, mitodoke new SHALL NOT create the item, SHALL NOT record the identifier in `info`, and
  SHALL end with exit code 2. When neither is given and
  the command is not run from a terminal, mitodoke new SHALL refuse to create the item. A run from
  a terminal SHALL mean a run in which both the standard input and the standard output are
  terminals, and mitodoke new SHALL use the same judgement as mitodoke verify. mitodoke SHALL NOT
  provide an environment variable that disables this judgement. mitodoke new SHALL write `generated.at` as a time to the second with the local
  UTC offset of the environment in which it runs (for example `2026-11-23T13:45:23+09:00`), in
  the same form as mitodoke verify writes.
specification_ja: |
  mitodoke new は、generated.by の値を環境変数 MITODOKE_GENERATED_BY か引数 --by から取らなければ
  ならない。両方があるときは、mitodoke new は --by の値を使わなければならない。mitodoke new は、
  出どころを値が空かどうかではなく指定があるかで選ばなければならず、空の値でも指定があればその
  出どころを選ばなければならない。選んだ出どころの値が空なら、mitodoke new は起票を拒まなければ
  ならず、次の出どころへ移ってはならない。どちらも無いときは、端末からの実行に限り、設定に定義した `<id>` を取るコマンドの出力から
  `human:<id>` を作り、generated.by に書かなければならない。mitodoke new は、そのコマンドの出力に
  mitodoke verify と同じ規則を当てなければならない。末尾の改行（末尾の CRLF は 1 つの改行と
  する）を 1 つ取り除いたあとの出力が空のとき、複数行のとき、二重引用符・バックスラッシュ・改行を含むとき、
  取り除いたあとに CR が残るとき、またはコマンドが失敗したときは、出力を拒まなければならない。出力を拒んだときは、mitodoke new は起票せず、`info` に識別子を記録せず、
  exit code 2 で終わらなければならない。どちらも無く、端末からの実行でない
  ときは、mitodoke new は起票を拒まなければならない。端末からの実行は、標準入力と標準出力の両方が
  端末である実行でなければならず、mitodoke new は mitodoke verify と同じ判定を使わなければならない。
  mitodoke は、この判定を外す環境変数を持ってはならない。mitodoke new は、
  `generated.at` を、実行した環境のローカルの UTC オフセットを付けた秒までの形（例
  `2026-11-23T13:45:23+09:00`）で、mitodoke verify と同じ形で書かなければならない。
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-04T07:18:51+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:05:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:29+09:00"
---
# generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする

## 仕様

- `mitodoke new` は、`generated.by` の値を環境変数 `MITODOKE_GENERATED_BY` か引数 `--by` から取る
- 両方があるときは、`--by` の値を使う
- 出どころは、値が空かどうかではなく、指定があるかで選ぶ。空の値でも、指定があればその出どころを選ぶ
- 選んだ出どころの値が空なら、起票を拒む。次の出どころへは移らない。`--by x` を渡し、環境変数が空のときは、`--by` を選ぶので `x` を書く
- どちらも無いときは、端末からの実行に限り、設定に定義した `<id>` を取るコマンドの出力から `human:<id>` を作り、`generated.by` に書く
- 人の識別子を作るときは、コマンドの出力に `mitodoke verify` と同じ規則を当てる。末尾の改行（末尾の CRLF は 1 つの改行とする）を 1 つ取り除いたあとの出力が空のとき、複数行のとき、`"`・`\`・改行を含むとき、取り除いたあとに CR が残るとき、またはコマンドが失敗したときは、出力を拒む
- 出力を拒んだときは、起票せず、`info` に識別子を記録せず、exit code 2 で終わる
- どちらも無く、端末からの実行でないときは、起票を拒む
- 端末からの実行は、標準入力と標準出力の両方が端末である実行を指す。`mitodoke verify` と同じ判定を使う。判定を外す環境変数は持たない
- `generated.at` は、実行した環境のローカルの UTC オフセットを付けた秒までの形（例 `2026-11-23T13:45:23+09:00`）で書く。`mitodoke verify` が書く形と同じにする

`<id>` を取るコマンドは [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](human-id-command.md) と同じものを使う。

## 出典

根拠の決定は次の ADR が持つ。

- [generated.by は環境変数か引数で受け取り、無ければ端末に限り人の識別子にする](../adr/generated-by-from-env-or-flag.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [端末からの実行は stdin と stdout の両方が端末であることで判定する](../adr/terminal-run-judged-by-stdin-and-stdout.md)
- [作業ディレクトリは workingDirectory に出し、設定ファイルのパスは常に info に記録する](../adr/working-directory-field-and-config-path-always-recorded.md)
- [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](../adr/generated-by-source-chosen-by-presence.md)
- [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](../adr/id-command-output-rules-applied-to-new.md)
