---
id: "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
type: requirement
name: "generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする"
description: "mitodoke new は generated.by を MITODOKE_GENERATED_BY か --by から取り、どちらも無いときは端末からの実行に限り human:<id> を書き、端末からの実行でないときは起票を拒む。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-6"
  at: "2027-01-02T22:33:10+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-11-28T21:05:09+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-05T21:43:29+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-06T22:21:03+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:20+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:26+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:19+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-23T23:42:25+09:00"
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
- 設定に `<id>` を取るコマンドが無いときは、端末からの実行でも起票を拒む
- どちらも無く、端末からの実行でないときは、起票を拒む
- 端末からの実行は、標準入力と標準出力の両方が端末である実行を指す。`mitodoke verify` と同じ判定を使う。判定を外す環境変数は持たない
- `generated.at` は、実行した環境のローカルの UTC オフセットを付けた秒までの形（例 `2026-11-23T13:45:23+09:00`）で書く。`mitodoke verify` が書く形と同じにする
- `generated.by` と `generated.at` の値は、二重引用符で囲んで書く。frontmatter の中で `generated` を置く位置は定めない

`<id>` を取るコマンドは [人の確認に書く識別子は設定のコマンドの出力から取り、不正な出力では何も書かない](human-id-command.md) と同じものを使う。

## 出典

根拠の決定は次の ADR が持つ。

- [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](../adr/generated-by-taken-from-flag-env-then-terminal-human-id.md)
- [時刻は UTC オフセット付きで受け付けてローカルのオフセットで書き、時刻として比べる](../adr/timestamps-accepted-written-and-compared-as-instants.md)
- [端末からの実行は stdin と stdout の両方が端末であることで判定する](../adr/terminal-run-judged-by-stdin-and-stdout.md)
- [作業ディレクトリは workingDirectory に出し、設定ファイルのパスと、actor の環境変数を含む暗黙の入力の値を info に記録する](../adr/working-directory-and-implicit-inputs-including-keep-actor-recorded-in-envelope.md)
- [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](../adr/generated-by-source-chosen-by-presence.md)
- [new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む](../adr/id-command-output-rules-applied-to-new.md)
- [new は generated の by と at の値を二重引用符で囲んで書く](../adr/generated-values-written-double-quoted.md)
- [人の識別子を取るコマンドは設定のキー human_id_command に段の列で書き、シェルを通さずに段をつないで実行する](../adr/human-id-command-key-holds-stages-run-without-shell.md)
