---
id: "REQ-dde5eee8-1d60-4c78-a6de-e7aaf000e6c6"
type: requirement
name: "new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す"
description: "new は ID を型の ID の書式に従って採番し、起票に成功したときに、書いた item の ID と書いたファイルのパスを id: と file: の 2 行でこの順に出す。"
section: commands
status: stable
derives_from:
  - "UC-7575b60a-c45b-4d2c-9c88-3cf68a884a35"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T17:13:30+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-12T01:01:47+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T12:21:37+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:28:29+09:00"
---
# new は採番した ID と書いたファイルのパスを id: と file: の 2 行で出す

## 仕様

- `new` は、新しい item の ID を型の ID の書式に従って採番する。組み込みの型は `<型の prefix>-<UUIDv4>` の形になる。`adr` も同じ形で採番し、連番を使わない
- 連番の書式の型では、既存の item のうち、その型の書式に合う ID の最大の番号の次を採番する
- `--` の後の `--id` で ID を指定したときは、採番せずにその ID を書く。英数字・`-`・`_` だけからなる ID の形でない値を指定した起票は拒む
- 採番した ID と指定した ID のどちらでも、ほかのファイルが既に持つ ID なら、ほかの型の item のものでも起票を拒む
- `--json` の無い実行では、起票に成功したときに、標準出力に `id: <ID>` と `file: <パス>` の 2 行をこの順に出す
- `id:` の値は、書いた item の frontmatter の `id` と同じ値にする。`file:` の値は、書いたファイルの `<置き場所>/<slug>.md` にする。置き場所は、引数を畳んだ形の、設定ファイルのあるディレクトリからの相対パスにし、`--json` の結果に出すパスと同じ値にする

## 出典

根拠の決定は次の ADR が持つ。

- [ADR も UUID で採番する](../adr/adr-numbered-by-uuid.md)
- [new は型の ID の書式に従って採番し、採番と ID の重複の確かめは既存の item のグラフを渡して sara-core に任せる](../adr/new-numbers-ids-by-type-id-format-with-existing-items-graph.md)
- [フル ID を frontmatter の id と relation と据え置きの記録だけに書き、本文では item にリンクで触れる](../adr/full-ids-written-only-in-frontmatter-and-keep-records.md)
- [写した契約テストを CLI の受け入れテストにし、写した fixture と同じ期待で確かめる](../adr/copied-contract-tests-run-as-cli-acceptance-with-same-expectations.md)
- [new は引数の置き場所を畳んでから型の置き場所と要素ごとに比べ、畳んだ形を file: に出す](../adr/new-location-folded-and-matched-by-element.md)
- [new は起票に成功したときの 2 行を id: → file: の順に固定する](../adr/new-prints-id-line-then-file-line.md)
