---
id: "ADR-0d9b73ca-055b-44be-a9f2-6d58f35478c9"
type: adr
name: "new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む"
description: "new が設定のコマンドの出力から human:<id> を作るときも、verify と同じ規則で不正な出力とコマンドの失敗を拒み、起票せずに終わる。"
section: commands
status: stable
sources:
  - id: "issue-160"
    resource: "https://github.com/yasunori0418/mitodoke/issues/160"
    title: "docs: #77 の計画で見つけた、要件の曖昧さと文書どうしの食い違いを片づける"
justifies:
  - "REQ-6ae12339-4f49-45f9-8b8a-b39d2da58a85"
references:
  - "ADR-4cbb4837-44f7-474e-bf56-805dd237e325"
generated:
  by: "claude-code/claude-opus-5-5"
  at: "2026-12-20T16:35:44+09:00"
verified:
  - by: "human:yasunori0418"
    at: "2026-12-05T21:52:49+09:00"
  - by: "human:yasunori0418"
    at: "2026-12-20T23:26:45+09:00"
---
# new が識別子のコマンドの出力から人の識別子を作るときも、verify と同じ規則で出力を拒む

- ステータス: stable
- 日付: 2026-12-04
- 関連: [generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md), [人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](human-id-from-command-output-after-one-trailing-newline.md), [generated.by の出どころは指定があるかで選び、選んだ値が空なら次の出どころへ移らずに起票を拒む](generated-by-source-chosen-by-presence.md), GitHub Issue #160
- 起点: issue #160 の grilling（2026-12-04）で確定

## 背景

`mitodoke new` は、`--by` も環境変数 `MITODOKE_GENERATED_BY` も無いときに、端末からの実行に限り、設定に
定義したコマンドの出力から `human:<id>` を作って `generated.by` に書く
（[generated.by は --by、環境変数、端末からの実行に限る人の識別子の順に取る](generated-by-taken-from-flag-env-then-terminal-human-id.md)）。
`mitodoke verify` も、同じコマンドの出力から確認の記録の `human:<id>` を作る。

出力を拒む規則（空、複数行、二重引用符・バックスラッシュ・改行を含む、コマンドの失敗）は、主語が
`mitodoke verify` だけだった。`mitodoke new` では、空の出力から作った `human:` と、失敗したコマンドの出力から
作った値を受け付けることになる。

## 決定

`mitodoke new` が設定のコマンドの出力から `human:<id>` を作るときも、`mitodoke verify` と同じ規則で出力を拒む。
拒むのは、出力が空のとき、複数行のとき、二重引用符・バックスラッシュ・改行を含むとき、コマンドが失敗した
ときである。末尾の改行の扱いも `mitodoke verify` と同じにする
（[人の識別子は設定のコマンドの出力から末尾の改行を 1 つ除いて取り、残る改行や不正な出力では何も書かない](human-id-from-command-output-after-one-trailing-newline.md)）。

拒んだときは、`mitodoke new` は起票せず、`info` に識別子を記録せず、exit code 2 で終わる。

取り方の規範は [generated.by は環境変数か引数から取り、どちらも無ければ端末からの実行に限り人の識別子とする](../requirements/generated-by-source.md) が定める。

## 根拠

空の出力から作った `human:` は空の値ではないので、`generated.by` の書式の判定では拒まれない。出力を拒む
規則を `new` にも当てれば、誰が起票したかが分からない記録を残さない。失敗したコマンドの出力も同じである。

## 棄却した代替案

### new は generated.by の書式の判定だけに任せる

`new` では出力を拒む規則を当てず、
[generated.by は自由な文字列とし、空の値と引用符・バックスラッシュ・改行を含む値だけを拒む](../requirements/generated-by-format.md)
の判定だけに任せる案。空の出力から作った `human:` は空の値でないので、書式の判定で拒まれない。誰が起票したかが
分からない記録が残るので採らなかった。
